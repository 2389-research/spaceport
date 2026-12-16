// ABOUTME: Keeps one session's review marker: the newest fact its person read.
// ABOUTME: Advances it only on an explicit mark, and only to the fact that was shown.
//! What one person has actually read of one session's record, kept for their
//! next visit.
//!
//! This is the marker behind "Mark reviewed" and "Since last checked". It is one
//! position in one [`History`]: everything up to it was shown to the person and
//! they said so; everything after it arrived and has not been read. Opening the
//! agent's terminal to answer what they were already told has not thereby read
//! the change that came after, and hiding or clearing a row is not a reading of
//! anything, so neither reaches this marker. Only
//! [`Review::mark_reviewed`] moves it.
//!
//! # What advances it
//!
//! An explicit mark, to the fact the person was shown — never to the newest fact
//! the record happens to hold. A change that arrives while the detail is open is
//! therefore still unread after a mark of what was on screen
//! ([`Marked::Advanced`]), and so is a loss that arrives then: the mark states a
//! gap for the interval through what was shown, not through what came after. A
//! position the review already covers moves nothing
//! ([`Marked::Unchanged`]), so marking one interval twice is harmless, and a
//! position this record never issued moves nothing either
//! ([`Marked::Refused`]). Positions only move forward; a caller that offers an
//! older one has not unread anything by offering it.
//!
//! # Which record a marker belongs to
//!
//! A [`Marker`] names the record that issued it as well as a position in that
//! record's stream. Two records count from the same first position, so a marker
//! is meaningful only to the record that issued it, and a second record that
//! counted to the same place still refuses it. A caller keeps one review beside
//! the [`History`] it measures, in the record it keys by the
//! [`SessionKey`](crate::session_key::SessionKey) it revalidates and drops when
//! a fresh reading no longer names that session. Another pane, another host,
//! another daemon boot, another connection generation or a replaced conversation
//! is another record, and no marker is carried to it.
//!
//! A record that never issued the marker a review holds has replaced the one it
//! was measured against. Nothing here draws that as "nothing new":
//! [`Review::since`] lists the record's facts from its start and states the
//! interval as lost ([`Unread::replaced`], [`Unread::gap`]). Only an explicit
//! mark of a position this record did issue starts the marker again, and it says
//! the interval the marker now covers includes a loss
//! ([`Marked::AfterGap`]) rather than quietly reading past it. A record that
//! dropped facts to stay within a ceiling, and a daemon that started again, are
//! losses inside one record: the facts kept are still listed against the same
//! marker, with the gap stated.
//!
//! # What it does not hold
//!
//! No time. A review is a position, never a moment, so a caller's clock stepping
//! backwards cannot unread a fact, read one early, or expire the marker; a caller
//! that shows when something was reviewed keeps that reading of its own clock
//! beside the observation that supplied it. Nothing here is sent, persisted or
//! shared, and nothing here answers a request, focuses, attaches to or reads a
//! terminal: a mark records what a person read, and a request keeps the route its
//! owner authorized.

use crate::briefing_history::{Event, History, Marker, Since};
use std::collections::vec_deque;

/// What an explicit mark did to a review.
///
/// Only [`Self::Advanced`] and [`Self::AfterGap`] move the marker: both were an
/// offer of a position this record issued and the review had not reached. The
/// other two change nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Marked {
    /// The marker moved forward, over an interval this record kept whole.
    Advanced,
    /// The marker moved forward, and part of the interval it now covers — from
    /// the marker it held through the fact that was shown — was never observed:
    /// the record dropped facts to stay within a ceiling, the daemon started
    /// again, or the record that issued the older marker was replaced. A loss
    /// that arrived after the fact that was shown is not part of this interval;
    /// it stays unread, and [`Review::since`] states it.
    AfterGap,
    /// Everything up to the offered position was already reviewed, so nothing
    /// moved. Marking one interval twice is harmless.
    Unchanged,
    /// The offered position is one this record never issued, so it is not a
    /// place in this stream and nothing moved. A position another record issued
    /// is refused here too, however far that record counted.
    Refused,
}

/// The facts a review has not read, and whether any of that interval was lost.
#[derive(Clone, Debug)]
pub struct Unread<'a> {
    replaced: bool,
    since: Since<'a>,
}

impl<'a> Unread<'a> {
    /// The kept facts after the reviewed ones, oldest first. They are part of
    /// the interval, not a summary of it: read [`Self::gap`] before drawing
    /// their absence as nothing having happened.
    pub fn events(&self) -> vec_deque::Iter<'a, Event> {
        self.since.events()
    }

    /// Whether part of the interval between the reviewed facts and the newest
    /// one was not kept: a fact dropped to stay within a ceiling, a daemon boot
    /// that started again, or a record that replaced the one the marker was
    /// measured against.
    pub fn gap(&self) -> bool {
        self.replaced || self.since.gap()
    }

    /// Whether the marker the review holds was never issued by this record, so
    /// [`Self::events`] lists the record from its start rather than from the
    /// marker. What this record holds may all be new, and none of it is drawn as
    /// read.
    pub fn replaced(&self) -> bool {
        self.replaced
    }

    /// Whether there is nothing to add: no kept fact arrived and no part of the
    /// interval was lost.
    pub fn is_empty(&self) -> bool {
        !self.gap() && self.since.events().next().is_none()
    }
}

/// One session's review marker: everything its record listed up to here was
/// shown to the person and marked reviewed.
#[derive(Debug, Default)]
pub struct Review {
    reviewed: Marker,
}

impl Review {
    pub fn new() -> Self {
        Self::default()
    }

    /// The newest fact the person marked reviewed. Ask the history with it to
    /// see what arrived since; it is the only position this review claims.
    pub fn marker(&self) -> Marker {
        self.reviewed
    }

    /// The facts `history` listed after the reviewed ones, and whether any of
    /// that interval was lost.
    ///
    /// A history that never issued this marker answers with every fact it keeps,
    /// from its first, and states the interval as lost: a record that replaced
    /// the reviewed one has not been read, however much of it there is.
    pub fn since<'a>(&self, history: &'a History) -> Unread<'a> {
        Unread {
            replaced: history.position(self.reviewed).is_none(),
            since: history.since(self.reviewed),
        }
    }

    /// Marks everything up to `seen` reviewed, where `seen` is the newest fact
    /// the person was actually shown in `history`.
    ///
    /// `seen` is the caller's report of what was on screen, not what the record
    /// holds now: passing the newest fact the record happens to list would read
    /// a change that arrived while the person was looking away. A position this
    /// record never issued — from another record, however far that one counted —
    /// is refused, and a record that replaced the reviewed one starts the marker
    /// again from the position it did issue, with the loss stated.
    ///
    /// The loss it states is measured through `seen`, never through the newest
    /// fact the record holds: a fact dropped or a daemon that started again
    /// after what was shown is still unread, so [`Review::since`] states that one
    /// and this mark reads as [`Marked::Advanced`].
    pub fn mark_reviewed(&mut self, history: &History, seen: Marker) -> Marked {
        let Some(seen_at) = history.position(seen) else {
            return Marked::Refused;
        };
        // A reviewed marker from a record this one replaced covers nothing of
        // this stream, so any position here is ahead of it.
        let covered_at = history.position(self.reviewed);
        if covered_at.is_some_and(|covered| seen_at <= covered) {
            return Marked::Unchanged;
        }
        let lost = match covered_at {
            Some(covered) => history.gap_within(covered, seen_at),
            // A marker no record here issued covers no interval at all, so every
            // fact this mark now reads past was lost to the review.
            None => true,
        };
        self.reviewed = seen;
        if lost {
            Marked::AfterGap
        } else {
            Marked::Advanced
        }
    }
}
