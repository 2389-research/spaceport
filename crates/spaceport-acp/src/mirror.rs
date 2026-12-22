//! A read-only view of one explicitly selected CLI transcript. No agent is
//! spawned, no Herdr reports are sent, and no transcript command is executed.

mod error;
pub(crate) mod transcript;

pub use error::{Error, Result};

use std::{collections::HashMap, time::Duration};

use crossbeam_channel::Sender;
use spaceport_chat_protocol::{Change, Cursor, Rejection, ServerMessage, Transcript, VERSION};

use crate::session::{ConnId, Input};

/// How often a watched transcript is checked for changes.
pub(crate) const POLL: Duration = Duration::from_secs(1);
const MAX_CLIENTS: usize = 8;

pub(crate) struct Mirror {
    clients: HashMap<ConnId, Sender<ServerMessage>>,
    cursor: Cursor,
    pane: Option<String>,
    transcript: Transcript,
}

impl Mirror {
    pub(crate) fn new(transcript: Transcript, pane: Option<String>) -> Self {
        Self {
            clients: HashMap::new(),
            cursor: Cursor::new_epoch(),
            pane,
            transcript,
        }
    }

    fn snapshot(&self) -> ServerMessage {
        ServerMessage::Snapshot {
            cursor: self.cursor,
            transcript: Box::new(self.transcript.clone()),
        }
    }

    pub(crate) fn input(&mut self, input: Input) {
        match input {
            Input::Attach(attach) => {
                if self.clients.len() >= MAX_CLIENTS {
                    return;
                }
                let welcome = ServerMessage::Welcome {
                    agent: self.transcript.agent.clone(),
                    pane: self.pane.clone(),
                    // A watched transcript answers no question of its own.
                    questions: None,
                    version: VERSION,
                };
                if attach.outbox.try_send(welcome).is_ok()
                    && attach.outbox.try_send(self.snapshot()).is_ok()
                {
                    self.clients.insert(attach.conn, attach.outbox);
                }
            }
            Input::Detach(conn) => {
                self.clients.remove(&conn);
            }
            Input::Command { conn, id, .. } | Input::Unsupported { conn, id } => {
                // This applies to every command, including Cancel and Answer:
                // old log records never become actionable permission requests.
                if let Some(client) = self.clients.get(&conn)
                    && client
                        .try_send(ServerMessage::Ack {
                            id,
                            rejected: Some(Rejection::NotReady),
                        })
                        .is_err()
                {
                    self.clients.remove(&conn);
                }
            }
            Input::Agent(_)
            | Input::AgentExited { .. }
            | Input::Deadline { .. }
            | Input::Shutdown => {}
        }
    }

    fn broadcast(&mut self, message: &ServerMessage) {
        self.clients
            .retain(|_, client| client.try_send(message.clone()).is_ok());
    }

    pub(crate) fn update(&mut self, next: Transcript) {
        if next == self.transcript {
            return;
        }
        let Some(changes) = changes(&self.transcript, &next) else {
            // Rewrites/rotation can remove or reorder history. A new epoch
            // makes every client replace it instead of merging two histories.
            self.cursor = Cursor::new_epoch();
            self.transcript = next;
            self.broadcast(&self.snapshot());
            return;
        };
        self.transcript = next;
        for change in changes {
            self.cursor.seq += 1;
            self.broadcast(&ServerMessage::Change {
                change,
                cursor: self.cursor,
            });
        }
    }
}

/// The existing reducer keeps scroll position and prepared bodies stable on
/// ordinary appends; only a rewritten file needs another snapshot.
fn changes(previous: &Transcript, next: &Transcript) -> Option<Vec<Change>> {
    let mut changes = Vec::new();
    let first = next.entries.first()?.id;
    let retained: Vec<_> = previous
        .entries
        .iter()
        .filter(|entry| entry.id >= first)
        .collect();
    if retained.len() > next.entries.len()
        || retained
            .iter()
            .zip(&next.entries)
            .any(|(old, new)| old.id != new.id)
        || (previous.truncated && !next.truncated)
    {
        return None;
    }
    if retained.len() < previous.entries.len() {
        changes.push(Change::Truncate { before: first });
    }
    for (old, new) in retained.iter().zip(&next.entries) {
        if **old != *new {
            changes.push(Change::Replace { entry: new.clone() });
        }
    }
    for entry in next.entries.iter().skip(retained.len()) {
        changes.push(Change::Push {
            entry: entry.clone(),
        });
    }
    if previous.session != next.session {
        changes.push(Change::Session {
            session: next.session.clone(),
        });
    }
    if previous.options != next.options {
        changes.push(Change::Options {
            options: next.options.clone(),
        });
    }
    if previous.usage != next.usage {
        changes.push(Change::Usage {
            usage: next.usage.clone(),
        });
    }
    // The reducer only adds and replaces activities; one that is gone needs
    // a snapshot.
    if previous
        .activities
        .iter()
        .any(|old| next.activity(&old.call_id).is_none())
    {
        return None;
    }
    for activity in &next.activities {
        if previous.activity(&activity.call_id) != Some(activity) {
            changes.push(Change::Activity {
                activity: activity.clone(),
            });
        }
    }
    // If truncation was caused by skipping a record, rather than dropping an
    // entry, only a snapshot can carry the flag accurately.
    if next.truncated
        && !previous.truncated
        && !changes
            .iter()
            .any(|change| matches!(change, Change::Truncate { .. }))
    {
        return None;
    }
    Some(changes)
}

#[cfg(test)]
mod tests;
