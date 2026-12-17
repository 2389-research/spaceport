// ABOUTME: Prepares one session's briefing status for a later command to report.
// ABOUTME: States status, age, review and gaps, or why this app reports none.
//! The status one session reports to a caller outside its window: what this
//! window's Briefing reading says about it, how old that reading is, and how
//! much of the interval since the last check the person has not read.
//!
//! A status answers four questions and nothing else:
//!
//! - What does the source say the session asks of the person now?
//!   [`Status::label`].
//! - How long ago did this app read that? [`Status::age`].
//! - How much arrived after the review marker? [`Status::unread`].
//! - Which stretches of that interval are unknown? [`Status::gaps`].
//!
//! # One reading, prepared once
//!
//! The label, the unread count and the gaps are not derived again here. They are
//! the [`Catchup`] this window prepared for the same row, narrowed to what a
//! caller reports, so a command and the detail a person is looking at cannot
//! disagree about one session.
//!
//! # What it refuses
//!
//! A status is reported only while the caller's own Briefing entry is on and
//! this window's reading still names the session exactly once:
//!
//! - [`Refusal::Disabled`]: Briefing is off, so this app holds no reading and
//!   claims none. Nothing is inferred from a disabled entry, and no status is
//!   read out of a list the window is not using.
//! - [`Refusal::Ambiguous`]: the reading counts a listing it could not
//!   attribute, or names the session more than once. The daemon listed two
//!   readings for one place and no rule here prefers either, so the caller is
//!   answered with the refusal rather than with a reading that may hide a
//!   request.
//! - [`Refusal::Stale`]: the window's reading does not name the session asked
//!   about, so nothing here is reported about it. A caller asks for a fresh
//!   choice instead of a substitute: the session may have been replaced, or the
//!   reading may have been taken in a connection this window no longer holds.
//!
//! # What it never holds
//!
//! No wording a person or an agent typed, no structured request, no terminal
//! cell, no path, no draft and no key: not the session key, not the host, not
//! the daemon boot, not the snapshot revision, not the review marker. A
//! [`Status`] is a label, an age, a count and the reasons an interval is
//! unknown, so nothing private is reachable from it by construction and a caller
//! that prints one cannot quote any of it. A command that answers with a status
//! names the boundary it was read as of beside it, and that boundary is a
//! position in the window's own record ([`Marker`](crate::briefing_history::Marker))
//! rather than the marker a person's review holds: a status keeps neither.
//!
//! # What bounds it
//!
//! A status is as bounded as the catch-up it narrows: [`Unknown`] names each
//! reason an interval is unknown at most once, and the unread count cannot
//! exceed the facts one record keeps
//! ([`MAX_EVENTS`](crate::briefing_history::MAX_EVENTS)).
//!
//! Nothing here reads a clock, a terminal, a connection, a store or a file. The
//! caller supplies the time it asks at, so a client and a test decide every age,
//! and a reading later than that time states no age rather than a negative one.
//! Nothing is generated, sent, focused, attached to, answered or marked
//! reviewed.

use crate::{
    briefing_attention::Attention,
    briefing_catchup::{Catchup, Unknown},
    briefing_roster::Roster,
    session_key::SessionKey,
};

/// How long before the caller's own `now_ms` this app read the status it
/// reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Age {
    /// This app read the reading `ms` milliseconds before the caller's
    /// `now_ms`, on that same caller's clock.
    Elapsed {
        /// The distance between the reading and the question asked about it.
        ms: u64,
    },
    /// The caller's clock reads earlier than the reading itself, so no age is
    /// stated. [`Self::Elapsed`] with no milliseconds would claim the reading
    /// was taken just now, which a clock that stepped back cannot support.
    Unstated,
}

/// Why this app reports no status for the session a caller asked about.
///
/// A refusal is a decision, not a fault: the caller says what is missing and
/// asks for a fresh choice instead of reporting a substitute. Its text belongs
/// to the client, which localizes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Briefing is off in this installation, so this app holds no reading to
    /// report and claims none.
    Disabled,
    /// This window's reading does not name the session asked about, so it
    /// answers for nothing: the session may have been replaced, or the reading
    /// may belong to another host, daemon boot or connection.
    Stale,
    /// This window's reading names the session more than once, or counts a
    /// listing it could not attribute. One of two readings is not chosen, so
    /// the answer is this refusal rather than a reading that may hide a request.
    Ambiguous,
}

/// One session's status, as a caller outside its window reports it.
///
/// The four fields are the whole of it, so the value carries nothing a caller
/// may not print. It is prepared from the catch-up the window already holds for
/// that session, which is why its label, count and gaps are the ones the detail
/// shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Status {
    age: Age,
    gaps: Vec<Unknown>,
    label: Attention,
    unread: usize,
}

impl Status {
    /// The status for `session`, as `roster` read it and `catchup` prepared it,
    /// asked at `now_ms` by the caller's own clock.
    ///
    /// `enabled` is the caller's reading of its own Briefing entry; this module
    /// keeps no preference of its own. `catchup` is the catch-up this window
    /// prepared for that same row, so the answer is the detail's own facts
    /// narrowed, and `session` is the session the caller asked about, so a
    /// reading that no longer names it is refused instead of reported.
    pub fn of<H, T, C, R>(
        enabled: bool,
        roster: &Roster<H, T, C, R>,
        session: &SessionKey<H, T, C>,
        catchup: &Catchup,
        now_ms: u64,
    ) -> Result<Self, Refusal>
    where
        H: PartialEq,
        T: PartialEq,
        C: PartialEq,
    {
        if !enabled {
            return Err(Refusal::Disabled);
        }
        if roster.ambiguous() > 0 {
            return Err(Refusal::Ambiguous);
        }
        match roster
            .rows()
            .iter()
            .filter(|row| row.session() == session)
            .count()
        {
            1 => {}
            0 => return Err(Refusal::Stale),
            _ => return Err(Refusal::Ambiguous),
        }
        Ok(Self {
            age: Age::of(catchup.observed_at_ms(), now_ms),
            gaps: catchup.unknown().to_vec(),
            label: catchup.label(),
            unread: catchup.changes().len(),
        })
    }

    /// How long before the caller's `now_ms` this app read the reading the
    /// status rests on.
    pub fn age(&self) -> Age {
        self.age
    }

    /// The stretches of the interval since the last check that this app cannot
    /// account for, in the order [`Unknown`] lists them. Each reason appears at
    /// most once, so a caller reads them before drawing the status as quiet.
    pub fn gaps(&self) -> &[Unknown] {
        &self.gaps
    }

    /// What the source says the session asks of the person now. A status is the
    /// daemon's whole claim: it is not an outcome, a fraction or a request.
    pub fn label(&self) -> Attention {
        self.label
    }

    /// How many kept changes arrived after the review marker. The changes
    /// themselves stay in the catch-up: this value says how much is unread, and
    /// the detail lists it.
    pub fn unread(&self) -> usize {
        self.unread
    }
}

impl Age {
    /// The age of a reading this app took at `observed_at_ms`, asked about at
    /// `now_ms`.
    ///
    /// Both times come from the caller's one clock. A reading later than the
    /// question asked about it contradicts itself, so it states no age instead
    /// of being reordered into a fresh one.
    ///
    /// A caller that draws a list of readings asks this for each of its rows, so
    /// every age it states is this one rule rather than a second subtraction
    /// beside it.
    pub fn of(observed_at_ms: u64, now_ms: u64) -> Self {
        match now_ms.checked_sub(observed_at_ms) {
            Some(ms) => Self::Elapsed { ms },
            None => Self::Unstated,
        }
    }
}
