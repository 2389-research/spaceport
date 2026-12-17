// ABOUTME: Keeps one session's bounded, in-memory record of what was observed.
// ABOUTME: Marks a lost interval rather than letting overflow or a reboot read as silence.
//! What one client has seen of one agent session, kept for its next visit.
//!
//! This is the record behind "Since last checked": the distinct facts a source
//! reported, oldest first, each with the time it was read and the provenance
//! that supports it. It lives only in memory, so a restart loses it, and it
//! holds no terminal cells and no wording. A status, the last time the source
//! reported one, the daemon boot, the snapshot revision and the agent's
//! state-change sequence are the whole content of a fact.
//!
//! A structured request stays with whoever owns it. The shared
//! [`Observation`] may carry one, and nothing here copies it: a request is
//! answered through the route its owner authorized, never re-offered from a
//! record that has since gone stale.
//!
//! One record belongs to one session. The caller keys its records by the
//! session key it revalidates and drops a record whose key a fresh reading no
//! longer names, so nothing here learns the key and a display name, a title or
//! a focused pane can never decide which record a reading joins.
//!
//! # What bounds it
//!
//! A record is bounded twice: [`MAX_EVENTS`] facts, and [`MAX_OWNED_BYTES`] of
//! its own bytes, which count each kept fact and the daemon boot id it kept.
//! The oldest fact makes room for a new one. Neither ceiling is allowed to read
//! as "nothing happened": a fact the record drops, and a daemon boot that starts
//! again, each leave the interval at the end of the record marked lost, so a
//! caller can say which of "nothing changed" and "part of this was not
//! observed" is true ([`Since::gap`]).
//!
//! # What orders it
//!
//! Facts are listed in the order the caller read them, which is what "since
//! last checked" means. The source's own order is guarded separately: a
//! reading the record has already counted past — a snapshot revision older
//! than the newest one an accepted reading carried, whether or not that
//! reading added a fact, or an older state-change sequence for a session the
//! source listed — is refused, because the daemon had already reported past
//! it and it carries no interval that was missed. A reading from another
//! daemon boot cannot extend the record at all: pane and session ids belong
//! to the boot that restarted. The record starts again under the new boot and
//! marks the interval between the two lost, while the markers a caller
//! already holds keep pointing where they did.
//!
//! The [`Observation::coverage`] a caller supplies describes this same record:
//! it is what the caller read back from here, together with whether it was
//! connected at all. Nothing here copies it, because two answers to one
//! question could then disagree. A record states what it lost; the caller adds
//! what only it knows.
//!
//! # Which record a marker names
//!
//! A marker names the record that issued it as well as a position in it. Two
//! records count from the same first position, so an ordinal on its own would
//! let a second record accept a marker it never issued, read the facts before
//! that position as already shown and drop the rest of the interval. A marker
//! from another record names no place here instead: [`History::since`] lists
//! every fact this record keeps and states the interval lost. The number that
//! names a record is this process's own and is stored nowhere, so a marker
//! outlives neither the record nor the process that made it. A caller that
//! keeps a position as text — [`Marker`] writes one as `ISSUER:ORDINAL` — hands
//! back a number this process made, and another process's number names no place
//! here ([`History::standing`]).
//!
//! Times are the caller's own clock, as in the shared observation; nothing here
//! reads one.

use crate::briefing_observation::{Observation, Reading, Source};
use std::{
    collections::{VecDeque, vec_deque},
    mem::size_of,
    sync::atomic::{AtomicU64, Ordering},
};

/// How many distinct facts one session's record keeps.
pub const MAX_EVENTS: usize = 32;

/// The most bytes a daemon boot id may occupy in a record. The id is the one
/// owned string a record keeps, and a daemon that names itself in more is not
/// one this record can compare readings against.
pub const MAX_BOOT_BYTES: usize = 128;

/// The most bytes one record owns: one fixed-size slot per kept fact and the
/// boot id it kept. A record for one session spends at most this, plus the whole
/// slots its deque holds spare, which [`MAX_EVENTS`] bounds.
pub const MAX_OWNED_BYTES: usize = 4 * 1024;

/// Numbers the records this process makes, so that a marker can name the one
/// that issued it. It starts at one, because zero is the position
/// [`Marker::NONE`] uses and no record issues it.
static NEXT_ISSUER: AtomicU64 = AtomicU64::new(1);

/// Which record issued a marker, among the records this process made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Issuer(u64);

impl Issuer {
    /// A number no other record in this process holds.
    fn next() -> Self {
        Self(NEXT_ISSUER.fetch_add(1, Ordering::Relaxed))
    }
}

/// A position in one record's stream of facts.
///
/// A caller keeps the marker of the newest fact it has shown, and asks what
/// came after it. Positions only move forward, and a record that dropped facts
/// or started again keeps the positions it already gave out, so an older
/// marker still asks a real question.
///
/// A marker also names the record that issued it, so two records that counted
/// to the same place still do not accept each other's markers. Markers are not
/// ordered against one another: an ordinal compares only within one record.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Marker {
    /// The record that issued this position; `None` only for [`Self::NONE`],
    /// which is before every record's first fact.
    issuer: Option<Issuer>,
    ordinal: u64,
}

impl Marker {
    /// Before the first fact of any record: nothing has been seen. It names no
    /// record, so every record places it at its own start.
    pub const NONE: Self = Self {
        issuer: None,
        ordinal: 0,
    };

    /// The position `ordinal` in the stream the record `issuer` made.
    fn at(issuer: Issuer, ordinal: u64) -> Self {
        Self {
            issuer: Some(issuer),
            ordinal,
        }
    }

    /// Where this marker sits in the record `issuer` made, if it names a place
    /// there: [`Self::NONE`] is a place in every record, and an ordinal belongs
    /// to the record that issued it alone.
    fn within(self, issuer: Issuer) -> Option<u64> {
        match self.issuer {
            None => Some(0),
            Some(own) if own == issuer => Some(self.ordinal),
            Some(_) => None,
        }
    }
}

impl std::fmt::Display for Marker {
    /// The text a caller keeps a position by, `ISSUER:ORDINAL`, so a mark can
    /// name what a reading showed it. [`Marker::NONE`] is written `0:0`: no
    /// record issues the number zero, so it names no record either.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.issuer {
            Some(Issuer(issuer)) => write!(f, "{issuer}:{}", self.ordinal),
            None => f.write_str("0:0"),
        }
    }
}

impl std::str::FromStr for Marker {
    /// Nothing a caller can do about text that is not a position: a boundary is
    /// either one this client wrote or it names no place here.
    type Err = ();

    /// The position `ISSUER:ORDINAL` names. A record the process has not made
    /// issues it, so the position it names is refused by every record in hand
    /// rather than being guessed at.
    fn from_str(text: &str) -> Result<Self, ()> {
        let (issuer, ordinal) = text.split_once(':').ok_or(())?;
        let issuer: u64 = issuer.parse().map_err(|_| ())?;
        let ordinal: u64 = ordinal.parse().map_err(|_| ())?;
        match (issuer, ordinal) {
            (0, 0) => Ok(Self::NONE),
            // No record is numbered zero, so a position that claims to be is
            // no position this client wrote.
            (0, _) => Err(()),
            (issuer, ordinal) => Ok(Self::at(Issuer(issuer), ordinal)),
        }
    }
}

/// Where a marker sits against the facts one record has issued.
///
/// A mark reaches the place a caller was shown, so a boundary is asked this
/// before anything moves: a position this record issued is one it may reach,
/// and the other two are refused rather than read into the record in hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// A position this record issued, or the start every record shares. A mark
    /// may reach it.
    Issued,
    /// This record's own numbering, ahead of every fact it has issued: the
    /// position of a fact it has not observed.
    Ahead,
    /// Another record's numbering, so no place in this one: another connection,
    /// daemon boot, window or process issued it.
    Elsewhere,
}

/// One distinct fact a record kept about its session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Event {
    marker: Marker,
    observed_at_ms: u64,
    reading: Reading,
    revision: u64,
    sequence: u64,
}

impl Event {
    /// Where this fact sits in its record's stream.
    pub fn marker(&self) -> Marker {
        self.marker
    }

    /// When the caller read this fact, by its own clock.
    pub fn observed_at_ms(&self) -> u64 {
        self.observed_at_ms
    }

    /// What the source said, verbatim. It is the daemon's status, the last time
    /// the source reported one, or the fact that the source listed the session
    /// as absent or not freshly. It carries no question, wording or action.
    pub fn reading(&self) -> Reading {
        self.reading
    }

    /// The snapshot revision this fact was read from. A later poll that adds no
    /// fact still counts its own revision as reached, but does not restate the
    /// one this fact was read at.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// The agent's own state-change sequence at that reading. An absent or
    /// offline reading has no fresh sequence of its own and carries whatever
    /// the caller held, so only a reading the source listed the session in is
    /// compared by one.
    pub fn sequence(&self) -> u64 {
        self.sequence
    }

    /// Whether this fact is what `source` and `reading` say again, so polling
    /// an unchanged session adds nothing. A source that reported the same
    /// status at a later last-seen time still says the same thing; the newer
    /// time belongs to the caller's current observation, not to a fact it has
    /// already shown.
    fn repeats(&self, source: &Source, reading: Reading) -> bool {
        match (self.reading, reading) {
            // A session the source does not list stays one fact until it lists
            // it again, whatever last-seen time it has kept for it.
            (Reading::Absent { .. }, Reading::Absent { .. }) => true,
            (Reading::Reported(kept), Reading::Reported(read))
            | (Reading::Offline(kept), Reading::Offline(read)) => {
                source.sequence() == self.sequence && kept.status() == read.status()
            }
            // A fresh reading and a retained one are different facts, and so is
            // a status the source changed at one state change.
            _ => false,
        }
    }

    /// Whether the daemon had already reported past `source` and `reading` by
    /// the agent's own state-change sequence when this fact was kept. Such a
    /// reading is older than the record, so it is refused instead of being
    /// ordered after what already supersedes it. A snapshot revision is
    /// compared against the record's own high-water mark instead, because a
    /// repeated poll carries one this fact never saw.
    fn supersedes(&self, source: &Source, reading: Reading) -> bool {
        match (self.reading, reading) {
            // Neither an absent nor an offline reading has a fresh sequence to
            // compare.
            (Reading::Absent { .. }, _) | (_, Reading::Absent { .. }) => false,
            _ => source.sequence() < self.sequence,
        }
    }
}

/// What recording one observation did to a record.
///
/// Only [`Self::Appended`] and [`Self::AfterGap`] add a fact to show; the other
/// two change nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recorded {
    /// A new fact, after a record that had lost nothing.
    Appended,
    /// A new fact, after an interval this record did not keep: it dropped
    /// older facts to stay within a ceiling, or the daemon started again.
    AfterGap,
    /// The reading said what the newest fact says, so nothing was added. Its
    /// revision still counts as reached, so a later reading below it is refused.
    Repeated,
    /// The reading was kept out, and nothing was lost by keeping it out: the
    /// daemon had already reported past it, so it says nothing the record does
    /// not already hold, or it named a daemon boot this record will not keep.
    Refused,
}

/// The facts a record kept after a marker, and whether any of that interval
/// was lost.
#[derive(Clone, Debug)]
pub struct Since<'a> {
    events: vec_deque::Iter<'a, Event>,
    gap: bool,
}

impl<'a> Since<'a> {
    /// The kept facts after the marker, oldest first. They are part of the
    /// interval, not a summary of it: read [`Self::gap`] before drawing their
    /// absence as nothing having happened. A marker this record did not issue
    /// lists every fact it keeps, because none of them is before it.
    pub fn events(&self) -> vec_deque::Iter<'a, Event> {
        self.events.clone()
    }

    /// Whether part of the interval between the marker and the newest fact was
    /// not kept. That is a fact dropped to stay within a ceiling, a daemon boot
    /// that started again, or a marker this record did not issue. A caller
    /// reporting the interval's [`Coverage`](crate::briefing_observation::Coverage)
    /// answers `Coverage::None` here; nothing else in this module decides it.
    /// A mark of what a person was shown asks the narrower question instead,
    /// through the fact that was shown.
    pub fn gap(&self) -> bool {
        self.gap
    }
}

/// What a restart cleared: the last position the boot that is gone issued, and
/// the newest loss its record held at that moment.
///
/// Kept so that a mark of what a person was shown before the restart still
/// answers for the interval it covers: whether that interval was lost, rather
/// than whether the newest loss the record now holds came after it.
#[derive(Clone, Copy, Debug)]
struct Cleared {
    /// The newest position whose interval the cleared record had lost; 0 when
    /// it had lost none.
    lost_through: u64,
    /// The last position the cleared record issued. Later positions belong to
    /// the boot this record holds now.
    through: u64,
}

/// One session's bounded record of what its source reported, oldest fact first.
///
/// A record is not `Clone`, and must not become one: a copy would carry the
/// issuer of the original over a stream that then diverges from it, so one
/// marker would name a position in either. A caller that needs a second record
/// makes one, and it numbers itself.
#[derive(Debug)]
pub struct History {
    /// The newest snapshot revision any accepted reading carried, added or
    /// deduplicated. It starts again with the boot it is read under.
    accepted_revision: u64,
    boot: Option<Box<str>>,
    /// What the boot before this one held when a restart cleared it.
    cleared: Option<Cleared>,
    events: VecDeque<Event>,
    /// The newest position whose interval was lost; 0 when none was.
    gap_through: u64,
    /// Which record this is, for the markers it issues. It never changes.
    issuer: Issuer,
    /// The newest position the stream used, fact or lost interval; 0 before
    /// the first.
    newest: u64,
}

impl Default for History {
    fn default() -> Self {
        Self::new()
    }
}

impl History {
    pub fn new() -> Self {
        Self {
            accepted_revision: 0,
            boot: None,
            cleared: None,
            events: VecDeque::new(),
            gap_through: 0,
            issuer: Issuer::next(),
            newest: 0,
        }
    }

    /// Records `observation`, and answers what that did to the record.
    ///
    /// A reading from a boot other than the one this record holds starts it
    /// again: the facts from the old boot belong to a daemon that is gone, and
    /// the interval between the two is marked lost. Within one boot, a reading
    /// the record has already counted past is refused, one that repeats the
    /// newest fact is not added again, and anything else is appended. Appending
    /// drops the oldest facts that no longer fit the ceilings, and each dropped
    /// fact marks its interval lost.
    ///
    /// The caller supplies the time it observed the reading; nothing here reads
    /// a clock, so the record is the same however slowly or quickly it is fed.
    pub fn record<I, R>(&mut self, observation: &Observation<I, R>) -> Recorded {
        let source = observation.source();
        let reading = *observation.reading();
        if source.boot_id().len() > MAX_BOOT_BYTES {
            return Recorded::Refused;
        }
        let restarted = self
            .boot
            .as_deref()
            .is_some_and(|boot| boot != source.boot_id());
        if restarted {
            self.clear();
            self.lose_interval();
        }
        if restarted || self.boot.is_none() {
            self.boot = Some(source.boot_id().into());
        } else if let Some(settled) = self.settle(source, reading) {
            return settled;
        }
        self.accepted_revision = source.revision();
        let dropped = self.append(source, reading, observation.observed_at_ms());
        if restarted || dropped {
            Recorded::AfterGap
        } else {
            Recorded::Appended
        }
    }

    /// The daemon boot this record holds, if it has kept a fact.
    pub fn boot_id(&self) -> Option<&str> {
        self.boot.as_deref()
    }

    /// Every kept fact, oldest first.
    pub fn events(&self) -> vec_deque::Iter<'_, Event> {
        self.events.iter()
    }

    /// The newest fact, which a caller shows as the latest observation it kept.
    pub fn latest(&self) -> Option<Event> {
        self.events.back().copied()
    }

    /// The position to keep once everything up to now has been shown. A record
    /// that has kept no fact has issued no position, so it answers with
    /// [`Marker::NONE`].
    pub fn latest_marker(&self) -> Marker {
        if self.newest == 0 {
            Marker::NONE
        } else {
            Marker::at(self.issuer, self.newest)
        }
    }

    /// Whether the interval after `from` through `through` was lost, where
    /// `through` is a position the record issued and a caller was shown.
    ///
    /// This is the question a mark of what was shown asks, so a loss after
    /// `through` is not part of it: that one belongs to the interval nobody has
    /// read yet, which [`Self::since`] states instead. A position the record no
    /// longer keeps was either dropped to stay within a ceiling, which is a loss
    /// inside the interval, or cleared by a restart, and then only what the
    /// cleared record had already lost at or before it lies inside. A record
    /// restarted more than once describes the segment its last restart cleared;
    /// a position older than that is answered from those same bounds.
    pub(crate) fn gap_within(&self, from: u64, through: u64) -> bool {
        if through <= from {
            return false;
        }
        if self
            .events
            .iter()
            .any(|event| event.marker.ordinal == through)
        {
            // A fact this record keeps is newer than every position it dropped,
            // so the newest loss it holds is the newest one at or before it.
            return self.gap_through > from;
        }
        match self.cleared {
            Some(cleared) if through <= cleared.through => {
                // The drop that took this position is inside the interval, and so
                // is a loss the cleared record held at or before it; the restart
                // that cleared the record lost the interval after it.
                through <= cleared.lost_through || cleared.lost_through > from
            }
            // Dropped for room under the boot this record holds: that drop is
            // this interval's loss, whatever the record lost after it.
            _ => true,
        }
    }

    /// The kept facts after `marker`, and whether that interval was lost.
    ///
    /// A marker this record did not issue names no place here: every fact it
    /// keeps is listed and the interval is stated lost, because another
    /// record's positions say nothing about this one's.
    pub fn since(&self, marker: Marker) -> Since<'_> {
        let Some(position) = self.position(marker) else {
            return Since {
                events: self.events.iter(),
                gap: true,
            };
        };
        let seen = self
            .events
            .iter()
            .take_while(|event| event.marker.ordinal <= position)
            .count();
        Since {
            events: self.events.range(seen..),
            gap: position < self.gap_through,
        }
    }

    /// Where `marker` sits in this record's stream, if it names a place here.
    /// [`Marker::NONE`] is every record's start; a position this record issued
    /// is its own.
    pub(crate) fn position(&self, marker: Marker) -> Option<u64> {
        marker.within(self.issuer)
    }

    /// Where `marker` sits against the facts this record has issued.
    ///
    /// A caller that reports a position — the newest fact a detail showed, or
    /// the boundary a command answered with — asks this before a mark moves
    /// anything: a position this record did not issue names no place here
    /// ([`Standing::Elsewhere`]), however alike two records look, and one beyond
    /// the newest fact this record issued is a fact it has not observed
    /// ([`Standing::Ahead`]).
    pub fn standing(&self, marker: Marker) -> Standing {
        match marker.within(self.issuer) {
            None => Standing::Elsewhere,
            Some(ordinal) if ordinal > self.newest => Standing::Ahead,
            Some(_) => Standing::Issued,
        }
    }

    /// Whether `revision` is older than the newest revision an accepted reading
    /// carried, so [`Self::record`] keeps a reading at it out.
    ///
    /// A poll that adds no fact still counts its own revision as reached, so
    /// this compares against what the record accepted rather than the revision
    /// its newest fact kept ([`Event::revision`]).
    pub(crate) fn is_stale_revision(&self, revision: u64) -> bool {
        revision < self.accepted_revision
    }

    /// The bytes this record keeps: one slot per fact and the boot id it kept.
    pub fn owned_bytes(&self) -> usize {
        self.boot.as_deref().map_or(0, str::len) + self.events.len() * size_of::<Event>()
    }

    /// Clears what the boot that is gone reported, keeping the last position it
    /// issued and the newest loss it held for the marks measured against them.
    fn clear(&mut self) {
        self.cleared = Some(Cleared {
            lost_through: self.gap_through,
            through: self.newest,
        });
        self.events.clear();
    }

    /// Checks a reading from the boot this record already holds against what the
    /// record has accepted, and answers what it did when it kept no fact.
    ///
    /// The snapshot revision a poll carries counts whether or not the poll adds
    /// a fact: a daemon that reported the same status at a newer revision has
    /// still reported past an older one, which stays refused.
    fn settle(&mut self, source: &Source, reading: Reading) -> Option<Recorded> {
        if self.is_stale_revision(source.revision()) {
            return Some(Recorded::Refused);
        }
        let newest = self.events.back()?;
        if newest.supersedes(source, reading) {
            return Some(Recorded::Refused);
        }
        if newest.repeats(source, reading) {
            self.accepted_revision = source.revision();
            return Some(Recorded::Repeated);
        }
        None
    }

    /// Appends one fact, dropping the oldest first so both ceilings hold, and
    /// answers whether it dropped any.
    fn append(&mut self, source: &Source, reading: Reading, observed_at_ms: u64) -> bool {
        let dropped = self.make_room();
        self.newest += 1;
        self.events.push_back(Event {
            marker: Marker::at(self.issuer, self.newest),
            observed_at_ms,
            reading,
            revision: source.revision(),
            sequence: source.sequence(),
        });
        dropped
    }

    /// Marks the interval before the next position lost, so a marker older than
    /// it reads a gap instead of a quiet stretch.
    fn lose_interval(&mut self) {
        self.newest += 1;
        self.gap_through = self.newest;
    }

    fn make_room(&mut self) -> bool {
        let mut dropped = false;
        while self.events.len() >= MAX_EVENTS
            || self.owned_bytes() + size_of::<Event>() > MAX_OWNED_BYTES
        {
            match self.events.pop_front() {
                Some(oldest) => {
                    self.gap_through = oldest.marker.ordinal;
                    dropped = true;
                }
                // A boot id the cap allows always leaves room for one fact, so
                // the deque is emptied only if that cap and the byte ceiling
                // ever disagree.
                None => break,
            }
        }
        dropped
    }
}
