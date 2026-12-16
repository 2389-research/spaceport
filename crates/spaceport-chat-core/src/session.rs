// ABOUTME: Applies fenced chat transcripts and owns pending command delivery.
// ABOUTME: Distinguishes socket writes from queued work and acknowledgements.
//! What a client knows of one chat: the transcript as of its cursor, and
//! the commands the program has not acknowledged yet. Pure state, applied
//! from a link's messages, so ordering and fencing are tested without a
//! socket. A command is either written again until a writer takes it or
//! written once, as [`Replay`] says, so a prompt composed while the link was
//! down still goes out and a confirmed answer never runs twice.

use super::{Error, MAX_PENDING, Result};
use spaceport_chat_protocol::{
    ClientMessage, Command, CommandId, Cursor, EntryId, Rejection, Replica, ServerMessage, Touched,
    Transcript, VERSION,
};
use std::collections::HashMap;

/// A command waiting for its acknowledgement.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Pending {
    command: Command,
    epoch: Option<uuid::Uuid>,
    id: CommandId,
    replay: Replay,
    stage: Stage,
}

/// Whether a command may be written again on a later connection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Replay {
    /// Written again on the next live connection until a writer takes it, so
    /// a prompt composed while the link was down still goes out.
    Resend,
    /// Written on the one connection it was submitted on, so a confirmed
    /// answer the program may already hold cannot run twice. A connection
    /// that ends before a writer takes it settles it unsent; one a writer
    /// took settles it uncertain.
    Once,
}

/// How far a command's write got on the connection that carried it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Queued,
    Writing,
    AwaitingAck,
}

/// Where one submitted command stands, from the evidence this client holds.
/// The window keeps this beside the exact payload, so a prompt it cannot
/// confirm is neither lost nor sent again on its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delivery {
    /// Submitted; nothing has proved the program took it.
    Pending,
    /// The program acknowledged it, so it ran or was queued there.
    Accepted,
    /// It did not run: no writer took its write before the connection ended.
    /// Only a command written once settles here, and nothing was or will be
    /// sent in its place.
    NotSent,
    /// It did not run: the program refused it, or the conversation it was
    /// composed for is gone.
    Refused(Refusal),
    /// Its write may have reached the program; nothing proves either way.
    Uncertain,
}

#[derive(Debug, Default, PartialEq, Eq)]
enum Attachment {
    #[default]
    Unwelcomed,
    Welcomed,
    Current,
}

/// Local delivery uncertainty is distinct from the program refusing a command.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Refusal {
    #[error(
        "The chat command was not acknowledged. It may have run. Check the conversation before trying again."
    )]
    DeliveryUnconfirmed,
    #[error(transparent)]
    Remote(Rejection),
    #[error(
        "The conversation changed before the chat command was acknowledged. Check the conversation before trying again."
    )]
    SessionChanged,
}

enum Transition {
    Submit {
        command: Command,
        id: CommandId,
        epoch: Option<uuid::Uuid>,
        replay: Replay,
    },
    Begin,
    Written(CommandId),
    Uncertain(CommandId),
    Disconnect,
    Dispatch,
    Epoch(uuid::Uuid),
    Ack {
        id: CommandId,
        rejected: Option<Rejection>,
    },
}

#[derive(Debug, Default)]
pub struct Session {
    /// The agent the program greeted with, until a transcript names one.
    agent: String,
    /// Commands whose delivery settled, for the window that keeps their
    /// payload. The window takes them after every poll it applies, so this
    /// holds no more than the commands one poll can settle.
    concluded: Vec<(CommandId, Delivery)>,
    pending: Vec<Pending>,
    /// The last command the program refused, shown until the next one.
    rejection: Option<Refusal>,
    /// Conversation of the last completed write lost before acknowledgement.
    uncertain_epoch: Option<uuid::Uuid>,
    /// The transcript and the stream position it reflects. It holds no
    /// position when the next connection must start from a snapshot.
    replica: Replica,
    /// The revision each entry last changed at, so the view redraws only
    /// the entries that did.
    revisions: HashMap<EntryId, u64>,
    revision: u64,
    /// Snapshots applied, so the view starts its list over after one.
    snapshots: u64,
    /// Whether a snapshot brought a different last entry than the session
    /// held, until the view takes it.
    tail_changed: bool,
    /// Whether the current connection has greeted.
    attachment: Attachment,
}

impl Session {
    /// A new connection: it must greet before anything else counts, and no
    /// command the previous connection carried is written on it.
    pub fn begin(&mut self) {
        self.attachment = Attachment::Unwelcomed;
        self.transition(Transition::Begin);
    }

    /// The connection ended. After a change that did not fit, the next one
    /// asks for a snapshot; the transcript stays on screen meanwhile.
    pub fn lost(&mut self, error: &Error) {
        self.attachment = Attachment::Unwelcomed;
        self.transition(Transition::Disconnect);
        // `receive` forgot the position already when it returned such an
        // error; this covers one that reaches the session any other way.
        if error.desynced() {
            self.replica.lose();
        }
    }

    /// Where the next connection resumes.
    pub fn since(&self) -> Option<Cursor> {
        self.replica.since()
    }

    /// Whether a transcript has arrived since the session began.
    pub fn synced(&self) -> bool {
        self.snapshots > 0
    }

    /// Greeted, with the connection's current transcript epoch validated.
    pub fn live(&self) -> bool {
        self.attachment == Attachment::Current && self.replica.since().is_some()
    }

    pub fn transcript(&self) -> &Transcript {
        self.replica.transcript()
    }

    /// A log observer cannot infer live execution state from historical text.
    /// Its daemon supplies status without changing the transcript wire cursor.
    pub fn set_observed_status(&mut self, status: spaceport_chat_protocol::Status) -> bool {
        let transcript = self.replica.transcript_mut();
        if !transcript.read_only || transcript.status == status {
            return false;
        }
        transcript.status = status;
        true
    }

    pub fn agent(&self) -> &str {
        let transcript = self.transcript();
        if transcript.agent.is_empty() {
            &self.agent
        } else {
            &transcript.agent
        }
    }

    pub fn rejection(&self) -> Option<Refusal> {
        self.rejection
    }

    /// Whether this client asked the program to end the turn and has not been
    /// told it heard that. A receipt of the write is not an answer, so this
    /// lasts until the acknowledgement.
    pub fn stopping(&self) -> bool {
        self.pending
            .iter()
            .any(|pending| matches!(pending.command, Command::Cancel | Command::Stop))
    }

    pub fn snapshots(&self) -> u64 {
        self.snapshots
    }

    /// Whether a snapshot changed the last entry since this was last asked.
    /// A snapshot drops the revisions, so only it can tell a reply that grew
    /// while the connection was down from the same reply sent again.
    pub fn take_tail_changed(&mut self) -> bool {
        std::mem::take(&mut self.tail_changed)
    }

    /// Each entry with the revision it last changed at. A sub-agent's call
    /// lists its steps, so it changes with the latest of them too.
    pub fn keys(&self) -> Vec<(EntryId, u64)> {
        let revision = |id: &EntryId| self.revisions.get(id).copied().unwrap_or(0);
        let mut steps: HashMap<&str, u64> = HashMap::new();
        for entry in &self.transcript().entries {
            if let spaceport_chat_protocol::EntryKind::Tool(tool) = &entry.kind
                && let Some(parent) = &tool.parent
            {
                let latest = steps.entry(parent).or_default();
                *latest = (*latest).max(revision(&entry.id));
            }
        }
        self.transcript()
            .entries
            .iter()
            .map(|entry| {
                let own = revision(&entry.id);
                let steps = match &entry.kind {
                    spaceport_chat_protocol::EntryKind::Tool(tool) => {
                        steps.get(tool.call_id.as_str()).copied().unwrap_or(0)
                    }
                    _ => 0,
                };
                (entry.id, own.max(steps))
            })
            .collect()
    }

    /// Dispatch commands whose frames have never reached a writer, in order.
    /// This is the first and only write of a command submitted with
    /// [`Self::submit_once`]: every later connection holds it concluded
    /// rather than queued, so it is never dispatched a second time.
    pub fn resend(&mut self) -> Vec<ClientMessage> {
        if self.attachment != Attachment::Current {
            return Vec::new();
        }
        let messages = self
            .pending
            .iter()
            .filter(|pending| pending.stage == Stage::Queued)
            .map(|pending| ClientMessage::Command {
                command: pending.command.clone(),
                id: pending.id,
            })
            .collect();
        self.transition(Transition::Dispatch);
        messages
    }

    /// Each command whose delivery settled since this was last asked, with
    /// the evidence that settled it. The window keeps a submitted prompt's
    /// payload until its delivery settles, so it takes these after every poll
    /// it applies: a prompt the program took leaves it, and one that was
    /// refused or may have run keeps its payload for a person to recover.
    pub fn take_concluded(&mut self) -> Vec<(CommandId, Delivery)> {
        std::mem::take(&mut self.concluded)
    }

    /// Records `command` as waiting and returns the message that sends it.
    pub fn submit(&mut self, command: Command) -> Result<ClientMessage> {
        self.submit_with(command, Replay::Resend)
    }

    /// Records `command` as waiting once and returns the message that sends
    /// it. A command written once leaves the pending list when the connection
    /// that carried it ends, settled unsent or uncertain, so no later
    /// connection writes it again.
    pub(crate) fn submit_once(&mut self, command: Command) -> Result<ClientMessage> {
        self.submit_with(command, Replay::Once)
    }

    fn submit_with(&mut self, command: Command, replay: Replay) -> Result<ClientMessage> {
        if self.transcript().read_only {
            return Err(Error::ReadOnly);
        }
        // A displayed transcript with no cursor has lost its epoch fence.
        // Keep new input in the composer until a snapshot restores it.
        if self.synced() && self.since().is_none() {
            return Err(Error::NotAttached);
        }
        if self.pending.len() >= MAX_PENDING {
            return Err(Error::Busy);
        }
        let id = CommandId::random();
        self.transition(Transition::Submit {
            command: command.clone(),
            id,
            epoch: self.since().map(|cursor| cursor.epoch),
            replay,
        });
        Ok(ClientMessage::Command { command, id })
    }

    /// Applies one message, returning whether anything shown changed. An
    /// error ends the connection; the session keeps the transcript it had,
    /// and after a change that did not follow or fit, no stream position.
    pub fn receive(&mut self, message: ServerMessage) -> Result<bool> {
        match message {
            ServerMessage::Welcome { agent, version, .. } => {
                if version != VERSION {
                    return Err(Error::Version(version));
                }
                self.agent = agent;
                self.attachment = Attachment::Welcomed;
                Ok(true)
            }
            _ if self.attachment == Attachment::Unwelcomed => Err(Error::Handshake),
            ServerMessage::Snapshot { cursor, transcript } => {
                self.transition(Transition::Epoch(cursor.epoch));
                self.attachment = Attachment::Current;
                self.tail_changed |= self.transcript().entries.last() != transcript.entries.last();
                self.replica.reset(cursor, *transcript);
                self.revisions.clear();
                self.snapshots += 1;
                Ok(true)
            }
            ServerMessage::Change { change, cursor } => {
                let touched =
                    self.replica
                        .follow(&change, cursor)
                        .map_err(|error| match error {
                            spaceport_chat_protocol::Error::StreamGap { after, got } => {
                                Error::Stream { after, got }
                            }
                            misfit => Error::Apply(misfit),
                        })?;
                self.touch(touched);
                self.transition(Transition::Epoch(cursor.epoch));
                self.attachment = Attachment::Current;
                Ok(true)
            }
            ServerMessage::Ack { id, rejected } => {
                let before = self.rejection;
                self.transition(Transition::Ack { id, rejected });
                Ok(self.rejection != before)
            }
            ServerMessage::Bye { reason } => Err(Error::Bye(reason)),
        }
    }

    /// Applies writer receipts before a link's final end becomes visible.
    pub fn delivered(&mut self, outcome: super::link::WriteOutcome) -> bool {
        let before = self.rejection;
        self.transition(match outcome {
            super::link::WriteOutcome::Written(id) => Transition::Written(id),
            super::link::WriteOutcome::Uncertain(id) => Transition::Uncertain(id),
        });
        self.rejection != before
    }

    /// The sole writer of pending delivery state and command refusals.
    fn transition(&mut self, event: Transition) {
        match event {
            Transition::Submit {
                command,
                id,
                epoch,
                replay,
            } => {
                self.rejection = None;
                self.uncertain_epoch = None;
                self.pending.push(Pending {
                    command,
                    epoch,
                    id,
                    replay,
                    stage: Stage::Queued,
                });
            }
            Transition::Begin => self.conclude_once(),
            Transition::Written(id) => {
                if let Some(pending) = self.pending.iter_mut().find(|pending| pending.id == id)
                    && pending.stage == Stage::Writing
                {
                    pending.stage = Stage::AwaitingAck;
                }
            }
            Transition::Uncertain(id) => {
                let before = self.pending.len();
                self.pending.retain(|pending| pending.id != id);
                if self.pending.len() != before {
                    self.rejection = Some(Refusal::DeliveryUnconfirmed);
                    self.concluded.push((id, Delivery::Uncertain));
                }
            }
            Transition::Disconnect => {
                self.conclude_once();
                self.pending.retain_mut(|pending| {
                    if pending.stage == Stage::AwaitingAck {
                        self.rejection = Some(Refusal::DeliveryUnconfirmed);
                        self.uncertain_epoch = pending.epoch;
                        self.concluded.push((pending.id, Delivery::Uncertain));
                        return false;
                    }
                    pending.stage = Stage::Queued;
                    true
                });
            }
            Transition::Dispatch => {
                for pending in &mut self.pending {
                    if pending.stage == Stage::Queued {
                        pending.stage = Stage::Writing;
                    }
                }
            }
            Transition::Epoch(epoch) => {
                if self
                    .uncertain_epoch
                    .take()
                    .is_some_and(|previous| previous != epoch)
                {
                    self.rejection = Some(Refusal::SessionChanged);
                }
                self.pending.retain_mut(|pending| {
                    if pending.epoch.is_some_and(|previous| previous != epoch) {
                        self.rejection = Some(Refusal::SessionChanged);
                        self.concluded
                            .push((pending.id, Delivery::Refused(Refusal::SessionChanged)));
                        return false;
                    }
                    pending.epoch = Some(epoch);
                    true
                });
            }
            Transition::Ack { id, rejected } => {
                let before = self.pending.len();
                self.pending.retain(|pending| pending.id != id);
                if before == self.pending.len() {
                    return;
                }
                // A program that took the command, or refused it, has said
                // all it will say about it.
                self.concluded.push((
                    id,
                    match rejected {
                        Some(rejected) => Delivery::Refused(Refusal::Remote(rejected)),
                        None => Delivery::Accepted,
                    },
                ));
                // Only this client's command can change its refusal notice.
                if let Some(rejected) = rejected.filter(|r| *r != Rejection::UnknownPermission) {
                    self.rejection = Some(Refusal::Remote(rejected));
                }
            }
        }
    }

    /// Ends every command written once, which no later connection may carry:
    /// a queued one never reached a writer, so it settles unsent and owes no
    /// notice, and one a writer took settles uncertain and is shown like any
    /// command whose write the connection lost.
    fn conclude_once(&mut self) {
        self.pending.retain(|pending| {
            if pending.replay == Replay::Resend {
                return true;
            }
            let delivery = match pending.stage {
                Stage::Queued => Delivery::NotSent,
                Stage::Writing | Stage::AwaitingAck => {
                    self.rejection = Some(Refusal::DeliveryUnconfirmed);
                    self.uncertain_epoch = pending.epoch;
                    Delivery::Uncertain
                }
            };
            self.concluded.push((pending.id, delivery));
            false
        });
    }

    fn touch(&mut self, touched: Touched) {
        self.revision += 1;
        match touched {
            Touched::Entry(id) => {
                self.revisions.insert(id, self.revision);
            }
            Touched::Truncated { .. } => {
                let entries = &self.replica.transcript().entries;
                self.revisions
                    .retain(|id, _| entries.binary_search_by_key(id, |entry| entry.id).is_ok());
            }
            Touched::Other => {}
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;
