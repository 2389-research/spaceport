// ABOUTME: Correlate one request and retain interleaved events in connection order.
// ABOUTME: Replay status above each reply's own boundary, and name each changed layout.
use super::Error;
use crate::{MAX_ROSTER_BYTES, Object, Roster, events};
use serde::Deserialize;
use serde_json::value::RawValue;
use std::collections::HashMap;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    Changed,
    /// Only this session's view changed. Re-read it instead of the whole catalog.
    Rescan(String),
    /// Creation, removal or reordering needs a whole catalog pass.
    Refresh,
    Unchanged,
}

/// Most event bodies one reply may retain before the queue refuses the next.
/// It protects an unanswered request from holding unbounded events: a peer
/// that passes it is refused with `Backlog` and the epoch ends, instead of the
/// queue growing behind a reply that may never arrive.
pub(super) const RETENTION: usize = 256;

/// Most event frames one reply may pass over while keeping no body at all. A
/// reader that only checks order still does work per frame, so a stream that
/// never stops is refused with `Backlog` rather than read until its reply
/// happens to arrive.
const CROSSING: usize = 1024;

/// Most bytes of event bodies one reply may retain. It shares
/// `MAX_ROSTER_BYTES` with the publisher and one message, so retention stays
/// inside a single diagnostic read; a reply that would pass it is refused with
/// `Backlog`, never truncated, because a truncated body is not what the
/// connection sent.
const RETAINED_BYTES: usize = MAX_ROSTER_BYTES;

/// The bound a connection refused at, reported as a stalled stream. A UI shows
/// this instead of presenting the cells it still holds as live.
#[cfg(all(test, any(target_os = "macos", target_os = "linux")))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Overload {
    /// Event bodies still retained when the next one was refused.
    pub(crate) retained: usize,
    /// Newest event seq accepted, so a report can show events stayed in order.
    pub(crate) last: u64,
}

#[derive(Default)]
pub(crate) struct Inbox {
    bytes: usize,
    discarded: Option<usize>,
    events: Vec<(u64, Box<RawValue>)>,
    pub(super) last: u64,
    pub(super) pending: bool,
    #[cfg(all(test, any(target_os = "macos", target_os = "linux")))]
    refused: Option<Overload>,
    /// Set when an event a discarded channel passed over names a terminal's
    /// resume record changing, so the read that follows can be asked for.
    pub(super) resume_changed: bool,
    watermark: u64,
}

pub(crate) struct Reply {
    pub(super) body: Box<RawValue>,
    pub(crate) seq: u64,
}

#[derive(Deserialize)]
struct Message {
    #[serde(rename = "type")]
    kind: String,
    id: Option<String>,
    seq: Option<u64>,
    payload: Option<Box<RawValue>>,
    error: Option<Object<Failure>>,
}

#[derive(Deserialize)]
struct Failure {
    code: String,
    status: u16,
}

#[derive(Deserialize)]
struct Kind {
    #[serde(rename = "type")]
    name: String,
}

impl Inbox {
    pub(crate) fn receive(&mut self, text: &str, expected: &str) -> Result<Option<Reply>, Error> {
        let Object(message): Object<Message> = serde_json::from_str(text)?;
        match message.kind.as_str() {
            "event" => {
                let seq = message.seq.ok_or(Error::Sequence)?;
                if self.last.checked_add(1) != Some(seq) {
                    return Err(Error::Sequence);
                }
                let body = message.payload.ok_or(Error::Invalid)?;
                let Object(kind): Object<Kind> = serde_json::from_str(body.get())?;
                if kind.name == "event_dropped" {
                    return Err(Error::Sequence);
                }
                // A screen read can cross more than RETENTION events without
                // storing any. Bound that work per reply as well as the queue.
                let bytes = if self.discarded.is_some() {
                    text.len()
                } else {
                    body.get().len()
                };
                if self.events.len() >= RETENTION
                    || self.discarded == Some(CROSSING)
                    || self.bytes + bytes > RETAINED_BYTES
                {
                    #[cfg(all(test, any(target_os = "macos", target_os = "linux")))]
                    {
                        self.refused = Some(Overload {
                            retained: self.events.len(),
                            last: self.last,
                        });
                    }
                    return Err(Error::Backlog);
                }
                self.bytes += bytes;
                if let Some(discarded) = &mut self.discarded {
                    *discarded += 1;
                    // A channel that keeps no events still names the one
                    // change its caller asked to hear about.
                    self.resume_changed |= super::resume::names_resume_change(body.get());
                } else {
                    self.events.push((seq, body));
                }
                self.last = seq;
                Ok(None)
            }
            "response" => {
                if expected.is_empty() || message.id.as_deref() != Some(expected) {
                    return Err(Error::Correlation);
                }
                let seq = message.seq.ok_or(Error::Sequence)?;
                if seq < self.watermark {
                    return Err(Error::Sequence);
                }
                self.watermark = seq;
                // A correlated refusal also completes the request. A roster scan
                // may need a fresh view after a concurrent layout change.
                self.pending = false;
                if self.discarded.is_some() {
                    self.discard_observations();
                }
                if let Some(Object(failure)) = message.error {
                    return Err(if message.payload.is_some() {
                        Error::Invalid
                    } else if failure.code == "refused" || matches!(failure.status, 401 | 403) {
                        Error::Denied
                    } else if failure.code == "method_not_found" {
                        // The server is answering; it just does not serve this
                        // method, which is a version difference, not a loss.
                        Error::Unsupported
                    } else if matches!(
                        failure.code.as_str(),
                        "session_not_found" | "not_found" | "conflict"
                    ) {
                        Error::Moving
                    } else {
                        Error::Refused(failure.status)
                    });
                }
                Ok(Some(Reply {
                    body: message.payload.ok_or(Error::Invalid)?,
                    seq,
                }))
            }
            "welcome" | "hello" | "request" | "" => Err(Error::Invalid),
            _ => Ok(None),
        }
    }

    // The terminal stream owns paint and resizes, and the separate observer
    // owns the roster. The attachment checks event order but keeps no copy.
    pub(super) fn discard_observations(&mut self) {
        self.discarded = Some(0);
        self.events.clear();
        self.bytes = 0;
    }

    // Refresh discards this projection before publication. The next catalog
    // request covers all events already received on the same connection.
    pub(crate) fn reconcile(
        &mut self,
        roster: &mut Roster,
        start: u64,
        marks: &HashMap<String, u64>,
    ) -> crate::Result<Outcome> {
        self.bytes = 0;
        let mut changed = false;
        let mut pending = std::mem::take(&mut self.events).into_iter();
        while let Some((seq, raw)) = pending.next() {
            if seq <= start {
                continue;
            }
            let event: serde_json::Value = serde_json::from_str(raw.get())?;
            match event["type"].as_str() {
                Some("session_created" | "session_destroyed" | "session_moved") => {
                    return Ok(Outcome::Refresh);
                }
                Some("session_event") => {}
                _ => continue,
            }
            let inner = &event["payload"]["event"];
            if inner["type"] == "session_view_changed" {
                let id = event["payload"]["session_id"]
                    .as_str()
                    .ok_or(Error::Invalid)?;
                let revision = inner["payload"]["revision"]
                    .as_u64()
                    .ok_or(Error::Invalid)?;
                match roster.sessions.iter().find(|s| s.session_id == id) {
                    // A view at or below the revision we hold carries nothing new.
                    Some(session) if session.revision >= revision => continue,
                    // A re-read covers one session, so keep the events behind it.
                    Some(_) => {
                        self.retain(pending);
                        return Ok(Outcome::Rescan(id.to_owned()));
                    }
                    // A session the catalog never named needs the catalog pass.
                    None => return Ok(Outcome::Refresh),
                }
            }
            if inner["type"] != "block_event" {
                return Ok(Outcome::Refresh);
            }
            if !matches!(
                inner["payload"]["name"].as_str(),
                Some("program_status_changed" | "program_status_removed")
            ) {
                continue;
            }
            let (session, block, change) = events::parse(raw.get().as_bytes())?;
            let Some(target) = roster
                .sessions
                .iter_mut()
                .find(|s| s.session_id == session)
                .and_then(|s| s.blocks.iter_mut().find(|b| b.block_id == block))
                .and_then(|b| b.status.as_mut())
            else {
                return Ok(Outcome::Refresh);
            };
            if seq > *marks.get(&block).ok_or(crate::Error::Identity)? {
                changed |= target.apply(change)?;
            }
        }
        Ok(if changed {
            Outcome::Changed
        } else {
            Outcome::Unchanged
        })
    }

    // Keep the events after a targeted re-read, in connection order. Only a whole
    // catalog pass covers them, so a re-read of one session must not drop them.
    fn retain(&mut self, pending: impl Iterator<Item = (u64, Box<RawValue>)>) {
        self.events = pending.collect();
        self.bytes = self.events.iter().map(|(_, raw)| raw.get().len()).sum();
    }
}

// The retained depth and the refusal record are only read by the flood topic,
// which runs only on macOS and Linux.
#[cfg(all(test, any(target_os = "macos", target_os = "linux")))]
impl Inbox {
    /// How many event bodies this connection still holds.
    pub(crate) fn depth(&self) -> usize {
        self.events.len()
    }

    /// The bound this connection refused at, or `None` while it still takes
    /// events. A quiet connection reports `None`, so an idle stream and a
    /// stream stopped at its bound are told apart.
    pub(crate) fn overload(&self) -> Option<Overload> {
        self.refused
    }
}
