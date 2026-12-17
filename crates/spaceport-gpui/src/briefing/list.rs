// ABOUTME: Prepares the rows one endpoint's Briefing list draws and what it states instead.
// ABOUTME: Keys each row by its session, marks only the selection and states each age.
//! What one endpoint's Briefing list holds: the rows a person chooses a session
//! from, each keyed by the session it names rather than by where it was drawn,
//! with what the source last said about it and how long ago that was.
//!
//! The list is read from the roster in hand ([`Roster`]), which is one
//! endpoint's newest reading of one connection, so a window draws it and never
//! asks a daemon for a list. Every entry is a row that reading holds, in the
//! order the daemon listed it, and an entry's key is the session's ([`Key`]: the
//! host, the daemon boot and the pane). A roster replaced whole therefore draws
//! the same session at its new place, and whichever session lands in a row's old
//! place is its own row instead of inheriting that row's identity.
//!
//! # The states a list keeps apart
//!
//! A person has to know what they are looking at, so cases a shorter reading
//! would merge stay separate:
//!
//! - [`List::Unread`] is a connection that has published no reading yet. It
//!   claims nothing about any session, which is a different fact from a daemon
//!   that listed none.
//! - a reading with no entries and nothing it could not attribute is an empty
//!   list: the daemon says no agent is running.
//! - a reading with no entries and a listing it could not attribute is neither
//!   empty nor unread. The daemon listed sessions and this reading could not
//!   make a row of them, so the person is not told no agent is running.
//! - a reading that holds entries and dropped some is a partial list: its
//!   `ambiguous` count named a pane the daemon listed twice, and its
//!   `unidentified` count named no place, so neither entry got a row and the
//!   list is not presented as the whole reading.
//! - the reading's `host` is the device it was read from, so a view can name the
//!   machine that listed no agent instead of saying "this device" for every one.
//! - [`Chosen`] is the person's selection: the entry drawn as theirs, nothing
//!   selected at all, or why no entry of this reading is the session they
//!   picked — gone, ambiguous, empty or another host's.
//! - [`Link`] is whether the endpoint's connection still refreshes the reading.
//!   A retained list draws what the daemon last reported, with each age as the
//!   time since, rather than claiming those rows are what it says now.
//!
//! # What it never does
//!
//! Nothing here opens a record, prepares a detail, marks anything reviewed,
//! focuses or attaches to a terminal, asks a daemon, sends input, answers a
//! request or persists anything: a list is prepared state, and the person's next
//! act belongs to [`Visit`](super::visit). It holds no record at all, so drawing
//! a list cannot move a place a mark measures or make a session look read.
//!
//! It reads no clock: the caller passes the time it asks at. Each entry's label
//! is [`attention`], the one label the client derives from an observation, and
//! each age is [`Age`], so a list and the detail of one session cannot disagree
//! about what the source said or when. The four facts a
//! [`Status`](spaceport_client::briefing_status::Status) reports belong to the
//! session a person opened, which [`status_of`](super::status::status_of) answers
//! from that visit; a list adds no second answer to the same row.

#![allow(
    dead_code,
    reason = "2026-12-16: no view draws the roster list yet (#752)"
)]

use super::{
    Roster,
    selection::{self, Key, Row, Selection},
};
use spaceport_client::{
    ConnectTarget,
    briefing_attention::{Attention, Failure, attention},
    briefing_status::Age,
};

/// What one endpoint's Briefing list shows a person.
pub(crate) enum List {
    /// No reading has arrived for this endpoint's connection yet, so the list
    /// claims nothing about any session and states no selection.
    Unread,
    /// The reading in hand, whose entries are the sessions a person chooses
    /// from.
    Read {
        /// How many listed entries named a pane the daemon listed twice. Neither
        /// entry gets a row, so this count is what says the entries here are not
        /// the whole reading.
        ambiguous: usize,
        /// How the person's selection stands against this reading.
        chosen: Chosen,
        /// One entry per row the reading holds, in the daemon's order.
        entries: Vec<Entry>,
        /// The device this reading was made from. A view names the machine an
        /// empty list is about from it, so the words are the reading's own and
        /// never another device's.
        host: ConnectTarget,
        /// Whether this endpoint's link still refreshes the reading these
        /// entries were made from.
        link: Link,
        /// How many listed entries named no place, so no row can hold them.
        unidentified: usize,
    },
}

impl List {
    /// The list `roster`'s reading draws for one endpoint, with `selection`
    /// drawn as the person's where it stands and every age taken at `now_ms` on
    /// the caller's own clock.
    ///
    /// `link` is whether that endpoint's connection still refreshes the reading:
    /// a list drawn from a reading the link stopped refreshing shows what the
    /// daemon last reported rather than what it says now.
    pub(crate) fn prepare(
        roster: &Roster,
        selection: Option<&Selection>,
        link: Link,
        now_ms: u64,
    ) -> Self {
        let Some(held) = roster.held() else {
            // Nothing has been read for this connection, so a selection is not
            // refused for being gone and no entry is claimed for any session.
            return Self::Unread;
        };
        // The selection is resolved once, against the same reading the entries
        // come from, so the entry marked chosen is the one the list states and no
        // row is chosen by a second, narrower answer.
        let (chosen, entry_selected) = match selection {
            None => (Chosen::Nothing, None),
            Some(selection) => match selection.drawn(roster) {
                Ok(row) => (Chosen::Row, Some(row.session().clone())),
                Err(why) => (Chosen::Refused(why), None),
            },
        };
        let entries = held
            .rows()
            .iter()
            .map(|row| Entry::of(row, entry_selected.as_ref() == Some(row.session()), now_ms))
            .collect();
        Self::Read {
            ambiguous: held.ambiguous(),
            chosen,
            entries,
            // The rows come from one attachment, and this is the device it
            // names: the roster never joins two devices' readings.
            host: held.attachment().host().clone(),
            link,
            unidentified: held.unidentified(),
        }
    }
}

/// How the person's selection is drawn in one list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Chosen {
    /// No session is selected, so no entry is drawn as the person's and nothing
    /// is stated in place of one.
    Nothing,
    /// An entry of the list is the selected session, and it is the one marked
    /// chosen ([`Entry::chosen`]).
    Row,
    /// No entry of the reading is the selected session, for the reason the
    /// selection gives: it is gone from the reading, the reading is another
    /// host's, it listed no session at all, or it counted a listing it could not
    /// attribute.
    Refused(selection::Refusal),
}

/// Whether the endpoint's connection still refreshes the reading a list draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Link {
    /// The link is up, so every entry is what the daemon said in its newest
    /// answer.
    Current,
    /// The link is down, so every entry is what the daemon last reported before
    /// it went down and each age is the time since. Nothing here claims those
    /// rows still hold.
    Retained,
}

/// One entry of a list: the session it names, what the source last said about
/// it, and how long ago that was.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Entry {
    /// How long before the caller's clock the report behind this entry was made.
    age: Age,
    /// Whether this entry is the session the person selected.
    chosen: bool,
    /// The host, daemon boot and pane this entry is, so a view keys the entry by
    /// the session rather than by the place it was drawn at.
    key: Key,
    /// What the source last said the session asks of the person.
    label: Attention,
}

impl Entry {
    /// The entry `row` of a reading draws, marked chosen when it is the
    /// person's selection, with its age taken at `now_ms`.
    fn of(row: &Row, chosen: bool, now_ms: u64) -> Self {
        // The time this entry is about is when a source last reported the
        // session, which for a fresh report is when it was read. A reading that
        // answered without reporting the session carries only the time it was
        // taken, and no roster makes one.
        let seen_ms = row.last_seen_ms().unwrap_or_else(|| row.observed_at_ms());
        Self {
            age: Age::of(seen_ms, now_ms),
            chosen,
            key: row.session().clone(),
            label: attention(row, Failure::Unreported),
        }
    }

    /// How long before the caller's clock the report this entry shows was made.
    /// [`Age::Unstated`] says a clock that reads earlier than the report, rather
    /// than claiming it was made just now.
    pub(crate) fn age(&self) -> Age {
        self.age
    }

    /// Whether this entry is the session the person selected.
    pub(crate) fn chosen(&self) -> bool {
        self.chosen
    }

    /// The session this entry names: the host, the daemon boot and the pane.
    pub(crate) fn key(&self) -> &Key {
        &self.key
    }

    /// What the source last said the session asks of the person.
    ///
    /// A Herdr 1 snapshot reports no failure of its own, so no entry here is
    /// [`Attention::Failed`]: that label comes from the source that owns a
    /// session's turn, which this reading does not ask.
    pub(crate) fn label(&self) -> Attention {
        self.label
    }
}
