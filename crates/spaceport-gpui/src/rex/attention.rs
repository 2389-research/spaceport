// ABOUTME: Keep the agent events worth finding later in one bounded inbox.
// ABOUTME: Deduplicate a reconnect reading the same record, and hold a snooze to its reading.
//! Agents finish, fail and ask for a decision while nobody watches the window,
//! and a reconnect can read the same record again. This keeps those events per
//! verified device, with a stable name each, so a reader can tell one failed
//! build from the same build failing again later.
//!
//! What is kept is what a fleet row already carries: the device, the session
//! and block IDs, the report's own ID, its state, its bounded title and reason,
//! the server's timestamp for it, and when this app first and last saw it. No
//! transcript, prompt or cell is read, and acknowledging an item changes
//! nothing outside this file.
//!
//! Every decision takes the reading it is judged at, so a clock that moves is
//! testable: an item stays snoozed until the deadline its own reading promised,
//! and a reading before the snooze was asked for shows the item again rather
//! than hiding it for a clock nobody can trust.

use super::fleet::{self, Agent, Device};
use crate::notifications::safe_text;
use serde::{Deserialize, Serialize};
use spaceport_rex_client::State;

mod error;
pub(crate) use error::Error;
mod global;
pub(crate) use global::Attention;
mod store;

/// The schema every saved file and every control reply declares, so a reader
/// can tell the shape it knows from one it must refuse.
const SCHEMA: &str = "rex.attention.v1";
/// The most events the inbox keeps. Behind that, the oldest acknowledged ones
/// go first, so a device reporting for months cannot grow the file unbounded.
const MAX_ITEMS: usize = 200;
/// How long an event stays after the last time the app saw it.
const RETENTION_SECONDS: u64 = 7 * 24 * 60 * 60;
/// The longest snooze a caller can ask for, so a mistyped duration cannot hide
/// an event for a year.
const MAX_SNOOZE_SECONDS: u64 = 30 * 24 * 60 * 60;
/// The most characters one saved event's text can take.
const MAX_TEXT_CHARS: usize = 256;
/// The most characters one ID or target can take.
const MAX_ID_CHARS: usize = 128;

/// Whether an agent in this state is worth finding later: it finished, it
/// failed, or it is waiting for a decision.
fn attended(state: State) -> bool {
    matches!(state, State::Blocked | State::Error | State::Done)
}

/// Which events a listing shows.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
pub(crate) struct Filter {
    /// Text an item must name: a device, session, block, report, kind, title,
    /// reason or state.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) query: Option<String>,
    /// Only the events of this verified device.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) target: Option<String>,
    /// Only what nobody acknowledged.
    #[serde(default)]
    pub(crate) unread: bool,
    /// Everything kept, snoozed events included: the history, not the inbox.
    #[serde(default)]
    pub(crate) history: bool,
    /// Keep snoozed events in the listing.
    #[serde(default)]
    pub(crate) snoozed: bool,
}

/// One event, as a reader sees it and as the file keeps it.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub(crate) struct Item {
    /// The name a command settles this event by: its pane, report, state and
    /// the server's timestamp, hashed. The same record read again names the
    /// same event.
    pub(crate) id: String,
    /// The verified device this happened on, as its saved target. Empty for a
    /// window's own surface, so two hosts with the same IDs stay apart.
    pub(crate) target: String,
    pub(crate) session_id: String,
    pub(crate) block_id: String,
    /// The server's hierarchical report ID: the child under an idle parent.
    pub(crate) report_id: String,
    pub(crate) state: State,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) reason: Option<String>,
    /// Unix seconds of the report itself, when the server sent a readable one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) observed_at: Option<u64>,
    /// Unix seconds this app first and last read the event.
    pub(crate) first_seen: u64,
    pub(crate) last_seen: u64,
    /// Unix seconds when the user acknowledged it. Never any authority.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) acknowledged_at: Option<u64>,
    /// Unix seconds it stays out of the inbox until, and the reading it was
    /// asked for at. Both go together.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) snoozed_at: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) snoozed_until: Option<u64>,
}

impl Item {
    /// Whether this event is held out of the inbox at `now`. A reading before
    /// the snooze was asked for cannot judge the deadline, so the event shows.
    pub(crate) fn snoozed(&self, now: u64) -> bool {
        match (self.snoozed_at, self.snoozed_until) {
            (Some(at), Some(until)) => at <= now && now < until,
            _ => false,
        }
    }

    pub(crate) fn acknowledged(&self) -> bool {
        self.acknowledged_at.is_some()
    }

    /// What a reader searches: every word this event carries, and its state.
    fn matches(&self, query: &str) -> bool {
        let has = |text: &str| text.to_lowercase().contains(query);
        [
            Some(self.target.as_str()),
            Some(self.session_id.as_str()),
            Some(self.block_id.as_str()),
            Some(self.report_id.as_str()),
            self.kind.as_deref(),
            self.title.as_deref(),
            self.reason.as_deref(),
        ]
        .into_iter()
        .flatten()
        .any(has)
            || has(fleet::state_word(self.state, true))
    }

    /// Whether a file's item is one this inbox can hold, so a damaged or
    /// hand-edited file cannot put control characters on a terminal.
    fn valid(&self) -> bool {
        let id_ok = |text: &str| !text.is_empty() && bounded(text, MAX_ID_CHARS);
        let text_ok =
            |text: &Option<String>| text.as_deref().is_none_or(|t| bounded(t, MAX_TEXT_CHARS));
        id_ok(&self.id)
            && id_ok(&self.session_id)
            && id_ok(&self.block_id)
            && id_ok(&self.report_id)
            && self.target.chars().count() <= MAX_ID_CHARS
            && !self.target.chars().any(char::is_control)
            && text_ok(&self.kind)
            && text_ok(&self.title)
            && text_ok(&self.reason)
            && attended(self.state)
    }
}

/// Every event the app keeps, in the order it was first read.
#[derive(Debug, Default)]
pub(crate) struct Inbox {
    items: Vec<Item>,
}

impl Inbox {
    pub(crate) fn of(items: Vec<Item>) -> Self {
        Self { items }
    }

    pub(crate) fn items(&self) -> &[Item] {
        &self.items
    }

    pub(crate) fn item(&self, id: &str) -> Option<&Item> {
        self.items.iter().find(|item| item.id == id)
    }

    /// Reads one device's agents at `now`, keeping every event worth finding
    /// later that is not already kept. Returns how many were new.
    pub(crate) fn observe(&mut self, device: &Device, now: u64) -> usize {
        let target = device.target.as_deref().unwrap_or_default();
        let mut added = 0;
        for agent in &device.agents {
            for report in &agent.reports {
                if !attended(report.state) || report.id.is_empty() {
                    continue;
                }
                let id = identity(target, agent, report);
                if let Some(seen) = self.items.iter_mut().find(|item| item.id == id) {
                    // The same record, read again after a reconnect: it stays
                    // one event, and stays acknowledged if it was.
                    seen.last_seen = now;
                    continue;
                }
                self.items.push(Item::of(id, target, agent, report, now));
                added += 1;
            }
        }
        self.prune(now);
        added
    }

    /// Drops what retention no longer keeps: the events not seen for
    /// [`RETENTION_SECONDS`], then the oldest acknowledged ones over
    /// [`MAX_ITEMS`]. A reading earlier than one already taken prunes nothing.
    pub(crate) fn prune(&mut self, now: u64) {
        let horizon = now.saturating_sub(RETENTION_SECONDS);
        self.items.retain(|item| item.last_seen >= horizon);
        while self.items.len() > MAX_ITEMS {
            let oldest_acknowledged = self
                .items
                .iter()
                .enumerate()
                .filter(|(_, item)| item.acknowledged())
                .min_by_key(|(_, item)| item.last_seen)
                .map(|(index, _)| index);
            let index = oldest_acknowledged.unwrap_or_else(|| {
                self.items
                    .iter()
                    .enumerate()
                    .min_by_key(|(_, item)| item.last_seen)
                    .map_or(0, |(index, _)| index)
            });
            self.items.remove(index);
        }
    }

    /// Settles one event as read at `now`. Returns false for an event this
    /// inbox does not keep.
    pub(crate) fn acknowledge(&mut self, id: &str, now: u64) -> bool {
        let Some(item) = self.items.iter_mut().find(|item| item.id == id) else {
            return false;
        };
        item.acknowledged_at = Some(now);
        // A settled event is not also held back: it is history now.
        item.snoozed_at = None;
        item.snoozed_until = None;
        true
    }

    /// Holds one event out of the inbox for `seconds` from `now`, at most
    /// [`MAX_SNOOZE_SECONDS`]. Zero asks for it back at once. Returns false for
    /// an event this inbox does not keep.
    pub(crate) fn snooze(&mut self, id: &str, seconds: u64, now: u64) -> bool {
        let Some(item) = self.items.iter_mut().find(|item| item.id == id) else {
            return false;
        };
        if seconds == 0 {
            item.snoozed_at = None;
            item.snoozed_until = None;
            return true;
        }
        let seconds = seconds.min(MAX_SNOOZE_SECONDS);
        item.snoozed_at = Some(now);
        item.snoozed_until = Some(now.saturating_add(seconds));
        true
    }

    /// How many events nobody acknowledged and no snooze is holding back.
    pub(crate) fn unread(&self, now: u64) -> usize {
        self.items
            .iter()
            .filter(|item| !item.acknowledged() && !item.snoozed(now))
            .count()
    }

    /// The events `filter` names at `now`, most recently seen first.
    pub(crate) fn select(&self, filter: &Filter, now: u64) -> Document {
        let query = filter
            .query
            .as_deref()
            .map(str::to_lowercase)
            .filter(|query| !query.is_empty());
        let mut items: Vec<Item> = self
            .items
            .iter()
            .filter(|item| {
                if item.snoozed(now) && !(filter.history || filter.snoozed) {
                    return false;
                }
                if filter.unread && item.acknowledged() {
                    return false;
                }
                if filter
                    .target
                    .as_deref()
                    .is_some_and(|target| item.target != target)
                {
                    return false;
                }
                query.as_deref().is_none_or(|query| item.matches(query))
            })
            .cloned()
            .collect();
        items.sort_by(|left, right| {
            right
                .last_seen
                .cmp(&left.last_seen)
                .then_with(|| left.id.cmp(&right.id))
        });
        Document {
            schema: SCHEMA.into(),
            now,
            unread: self.unread(now),
            items,
        }
    }
}

impl Item {
    fn of(id: String, target: &str, agent: &Agent, report: &fleet::Report, now: u64) -> Self {
        Self {
            id,
            target: bound(target, MAX_ID_CHARS),
            session_id: bound(&agent.session_id, MAX_ID_CHARS),
            block_id: bound(&agent.block_id, MAX_ID_CHARS),
            report_id: bound(&report.id, MAX_ID_CHARS),
            state: report.state,
            kind: report.kind.as_deref().and_then(text),
            title: report.title.as_deref().and_then(text),
            reason: report.reason.as_deref().and_then(text),
            observed_at: report.updated_at,
            first_seen: now,
            last_seen: now,
            acknowledged_at: None,
            snoozed_at: None,
            snoozed_until: None,
        }
    }
}

/// The inbox as a reader gets it: the events `filter` names, the reading they
/// were judged at, and how many are still unread.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub(crate) struct Document {
    pub(crate) schema: String,
    /// Unix seconds of the reading this listing was judged at.
    pub(crate) now: u64,
    /// How many events nobody acknowledged and no snooze is holding back.
    pub(crate) unread: usize,
    #[serde(default)]
    pub(crate) items: Vec<Item>,
}

/// What settling an event answers with: the event as it now stands, and the
/// inbox it left behind.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub(crate) struct Receipt {
    pub(crate) schema: String,
    pub(crate) now: u64,
    /// The event this settled. Absent when the inbox does not keep it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) item: Option<Item>,
    pub(crate) unread: usize,
}

/// One event's stable name. The server's own timestamp for the report tells a
/// reconnect reading that record again from the same agent failing later: the
/// second failure carries a later one, so it is a new event. A server that
/// sends no timestamp leaves the report's own words to tell them apart.
fn identity(target: &str, agent: &Agent, report: &fleet::Report) -> String {
    let seen = report.updated_at.unwrap_or_else(|| {
        digest(&[
            report.kind.as_deref(),
            report.title.as_deref(),
            report.reason.as_deref(),
        ])
    });
    let named = digest(&[
        Some(target),
        Some(&agent.session_id),
        Some(&agent.block_id),
        Some(&report.id),
        Some(fleet::state_word(report.state, true)),
    ]);
    format!("{:016x}", mix(named, &seen.to_string()))
}

/// FNV-1a over fields separated by a byte no field can hold, so two fields
/// joined never hash as one.
fn digest(fields: &[Option<&str>]) -> u64 {
    fields.iter().fold(FNV_OFFSET, |hash, field| {
        mix(hash, field.unwrap_or_default())
    })
}

/// One field folded into a running FNV-1a hash, ended by the separator.
fn mix(mut hash: u64, field: &str) -> u64 {
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    for byte in field.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(PRIME);
    }
    hash ^= 0xff;
    hash.wrapping_mul(PRIME)
}

/// The FNV-1a starting value: a fixed number, so an event's name is the same
/// in the file it is saved in and the process that reads it back.
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;

/// Server text as the inbox keeps it: bounded, with control characters gone.
fn text(value: &str) -> Option<String> {
    Some(safe_text(value, MAX_TEXT_CHARS)).filter(|text| !text.is_empty())
}

/// An ID or target, bounded the same way: a row a file cannot match is one a
/// reader cannot be told about.
fn bound(value: &str, limit: usize) -> String {
    safe_text(value, limit)
}

/// Whether `value` is short enough to keep and free of control characters.
fn bounded(value: &str, limit: usize) -> bool {
    value.chars().count() <= limit && !value.chars().any(char::is_control)
}

#[cfg(test)]
mod tests;
