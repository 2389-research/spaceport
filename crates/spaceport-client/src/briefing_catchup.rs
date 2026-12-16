// ABOUTME: Prepares one session's catch-up from the facts a client kept.
// ABOUTME: States its label, last observation, changes and every unknown interval.
//! What "Since last checked" shows for one session, prepared from what this
//! client holds, so the desktop snapshot reader and the mobile projection tell
//! the same story from the same facts.
//!
//! A catch-up answers four questions and nothing else:
//!
//! - What does the source say about the session now? [`Catchup::label`], from
//!   the reading and any failure that source reported.
//! - When was it last observed? [`Catchup::observed_at_ms`] is when this client
//!   read it, and [`Catchup::last_seen_ms`] is when the source last reported it.
//! - What changed since the person last marked it reviewed?
//!   [`Catchup::changes`], oldest first.
//! - Which stretches of that interval are unknown? [`Catchup::unknown`], one
//!   entry for each reason this client cannot account for part of it.
//!
//! # An empty record is not a quiet one
//!
//! A record that kept nothing lists no fact, and a list of no facts reads as
//! "nothing happened". It is not: this client never observed the session, or it
//! lost what it had. Every such case becomes an [`Unknown`] interval instead, so
//! "nothing changed" is only ever [`Catchup::is_quiet`], which holds when
//! nothing arrived and every interval is accounted for. The rule covers a first
//! visit, a record that dropped facts to stay within its ceilings, a record that
//! replaced the one the review was measured against, a stretch that was read
//! without a fresh answer, and a reading the record has not kept at all: one
//! newer than its newest fact, one it refused as already reported past, or one
//! under a daemon boot it cannot keep.
//!
//! # What decides it
//!
//! The label and the two times come from the observation: it is the latest word
//! about the session, even where the record has not kept it yet. The changes and
//! the lost interval come from the record, which owns the interval since the
//! last check. A reading's [`Coverage`](crate::briefing_observation::Coverage)
//! is not consulted, because the record already answers that question and two
//! answers to one question could disagree.
//!
//! The record answers only for the readings it kept, so a label from one it did
//! not keep is not the record's last word either: the catch-up states
//! [`Unknown::Unrecorded`] rather than ending the interval quietly at a reading
//! the record never read.
//!
//! Nothing here reads a clock, a terminal, a connection or a store, and nothing
//! focuses, resizes, attaches, sends, answers or marks anything read: a catch-up
//! is prepared state that a client renders. Its values are typed and carry no
//! wording, so each client writes and localizes its own word for a [`Change`], an
//! [`Unknown`] interval and an [`Attention`] label. Nothing is generated and no
//! text a person typed is read: the same facts give the same value every time,
//! and the English examples a client's wording follows are pinned in
//! `tests/briefing_catchup.rs`.

use crate::{
    briefing_attention::{Attention, Failure, attention},
    briefing_history::History,
    briefing_observation::{Observation, Reading},
    briefing_review::Review,
    protocol::AgentStatus,
};

/// One session's catch-up: everything a client shows in "Since last checked",
/// prepared from the facts that client holds.
///
/// The caller builds it from the observation it just read, the record that kept
/// its readings, and the review marker for that record. Recording the
/// observation first is what makes the changes end at the label's own reading,
/// so a person who has read them is answered quietly. Recording it later is not
/// wrong: the label is still what the source last said, and the reading the
/// record has not kept is stated as [`Unknown::Unrecorded`] rather than drawn as
/// a quiet end to the interval.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Catchup {
    changes: Vec<Change>,
    label: Attention,
    last_seen_ms: Option<u64>,
    observed_at_ms: u64,
    unknown: Vec<Unknown>,
}

impl Catchup {
    /// The catch-up for the session `observation` reads, as `history` kept it and
    /// `review` marked it; `failure` is the fact the source that owns the
    /// session's turn reported about it.
    ///
    /// [`Failure::Reported`] is passed only for a failure that source reported and
    /// still holds as the latest word about the session; it replaces the label and
    /// never changes a listed change, which is what was read at its own time.
    pub fn of<I, R>(
        observation: &Observation<I, R>,
        history: &History,
        review: &Review,
        failure: Failure,
    ) -> Self {
        let unread = review.since(history);
        // A reading with no fresh answer says the end of the interval was not
        // observed, whatever the review already covered: the fact it carries was
        // reviewed, the stretch it covers was not read.
        let offline = matches!(observation.reading(), Reading::Offline(_));
        let mut changes = Vec::new();
        let mut no_answer = offline;
        for event in unread.events() {
            match event.reading() {
                Reading::Reported(report) => changes.push(Change::Status {
                    observed_at_ms: event.observed_at_ms(),
                    status: report.status(),
                }),
                Reading::Absent { .. } => changes.push(Change::Unlisted {
                    observed_at_ms: event.observed_at_ms(),
                }),
                // A retained report says this client could not see the session at
                // that reading, not that its status moved, so it is an unknown
                // stretch rather than a change.
                Reading::Offline(_) => no_answer = true,
            }
        }
        let replaced = unread.replaced();
        let empty = history.events().next().is_none();
        let mut unknown = Vec::new();
        if empty {
            unknown.push(Unknown::NoRecord);
        }
        if replaced {
            unknown.push(Unknown::Replaced);
        } else if unread.gap() {
            unknown.push(Unknown::Lost);
        }
        if no_answer {
            unknown.push(Unknown::NoAnswer);
        }
        // A record that kept nothing answers above, and a reading with no fresh
        // answer is stated above. What else the record cannot answer for is the
        // end of the interval: a reading it never kept, so its own facts stop
        // before the reading this label comes from.
        if !offline && !empty && !holds_latest_reading(observation, history) {
            unknown.push(Unknown::Unrecorded);
        }
        Self {
            changes,
            label: attention(observation, failure),
            last_seen_ms: observation.last_seen_ms(),
            observed_at_ms: observation.observed_at_ms(),
            unknown,
        }
    }

    /// What the source says the session asks of the person now.
    pub fn label(&self) -> Attention {
        self.label
    }

    /// When this client read the observation, by its own clock.
    pub fn observed_at_ms(&self) -> u64 {
        self.observed_at_ms
    }

    /// When the source last reported the session, or `None` when it never did.
    /// A retained report was still a report; it is just not a fresh one.
    pub fn last_seen_ms(&self) -> Option<u64> {
        self.last_seen_ms
    }

    /// The kept facts after the reviewed ones, oldest first. They are part of the
    /// interval, not a summary of it: read [`Self::unknown`] before drawing their
    /// absence as nothing having happened.
    pub fn changes(&self) -> &[Change] {
        &self.changes
    }

    /// The stretches of the interval since the last check that this client cannot
    /// account for, in the order [`Unknown`] lists them: what was never kept,
    /// then why part of the interval is missing, then a stretch read without a
    /// fresh answer, then whether the record holds the reading the label comes
    /// from.
    ///
    /// Each reason appears at most once, whatever number of facts it covers.
    pub fn unknown(&self) -> &[Unknown] {
        &self.unknown
    }

    /// Whether there is nothing to tell: no fact arrived after the reviewed ones
    /// and no interval in that stretch is unknown.
    ///
    /// This is the only state in which a client says nothing changed. A record
    /// with no facts, a replaced record, a dropped interval, an unread stretch
    /// and a reading the record does not hold all answer `false`, because an
    /// absence is not evidence of quiet.
    pub fn is_quiet(&self) -> bool {
        self.changes.is_empty() && self.unknown.is_empty()
    }
}

/// One fact that arrived after the person last marked the session reviewed.
///
/// Each entry says what the source said at its own reading, never what it means:
/// a client words it, and the list is the record's order, oldest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// The source reported the session with this status.
    ///
    /// A status is the daemon's whole claim: it is not an outcome, a fraction or
    /// a request, and an [`AgentStatus::Blocked`] here never becomes a question.
    Status {
        /// When this client read the status, by its own clock.
        observed_at_ms: u64,
        /// The status the source reported, verbatim.
        status: AgentStatus,
    },
    /// The source answered and did not list the session, so it has no supported
    /// terminal now.
    Unlisted {
        /// When this client read the answer, by its own clock.
        observed_at_ms: u64,
    },
}

/// A stretch of the interval since the person last checked that this client
/// cannot account for.
///
/// The variants are kept apart because a client says something different for
/// each, and none of them is "nothing happened".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unknown {
    /// This client never kept a fact about the session, so it has no interval to
    /// report: a first visit is not a quiet one.
    NoRecord,
    /// The record the review marker was measured against is gone, so the facts
    /// kept now were never read against it. They are listed as changes, and none
    /// of them is drawn as read.
    Replaced,
    /// Part of the interval was not kept: the record dropped facts to stay within
    /// its ceilings, or the daemon started again and its earlier facts belong to
    /// a daemon that is gone.
    Lost,
    /// A kept fact read no fresh answer, so the stretch it covers was not
    /// observed. The status that fact retained is not a change. The observation's
    /// own reading is one of these whether or not a review already covered it.
    NoAnswer,
    /// The newest fact the record keeps is not the reading the label comes from:
    /// the reading is newer than that fact and not recorded yet, the daemon had
    /// already reported past it when it was read, or its boot is one the record
    /// cannot keep. The record's facts stop before the reading this catch-up is
    /// about, so their being all read is no evidence about that reading.
    Unrecorded,
}

/// Whether the newest fact `history` keeps is the reading `observation` read.
///
/// [`History::record`] appends a reading it does not already hold, adds nothing
/// for one that repeats its newest fact, and refuses one the daemon had already
/// reported past ([`History::is_stale_revision`]) or one under a boot it cannot
/// keep. A reading this answers `false` for is therefore not in the record,
/// either not recorded yet or kept out of it. A reading with no fresh answer is
/// asked about as [`Unknown::NoAnswer`], not here.
fn holds_latest_reading<I, R>(observation: &Observation<I, R>, history: &History) -> bool {
    let Some(newest) = history.latest() else {
        return false;
    };
    let source = observation.source();
    if history.boot_id() != Some(source.boot_id()) || history.is_stale_revision(source.revision()) {
        return false;
    }
    match (newest.reading(), *observation.reading()) {
        // A session the source does not list stays one fact while it stays
        // unlisted, whatever last-seen time it has kept for it.
        (Reading::Absent { .. }, Reading::Absent { .. }) => true,
        // One state change reported again at a later revision is the same fact,
        // so polling an unchanged session stays quiet. A status the source
        // changed, or a new state change under the same status, is not.
        (Reading::Reported(kept), Reading::Reported(read)) => {
            kept.status() == read.status() && newest.sequence() == source.sequence()
        }
        _ => false,
    }
}
