// ABOUTME: Keeps one bounded history and review marker per verified session.
// ABOUTME: Keeps what a person opens over what a longer roster merely lists.
//! What one connection has kept of the sessions its roster names, for the
//! detail a person opens and for the mark they make of what they read.
//!
//! The record itself belongs to the client: a [`History`] holds the bounded
//! facts a source reported, a [`Review`] holds the newest position a person
//! marked, and [`Catchup`] prepares what a detail shows from both. This module
//! decides only the three things the client cannot decide for it — which record
//! a reading joins, how many records one connection keeps and which of them a
//! new one turns out, and which position a mark may reach — and it reimplements
//! none of them.
//!
//! # Which record a reading joins
//!
//! A record is keyed by the session its row names ([`Session`]): the host, the
//! daemon boot and the pane, and nothing else. A title, a display name, a row's
//! position in the roster and whichever pane the daemon had focused are display
//! only, so none of them can join a reading to a record and a rename is the
//! same record. Two panes that carry the same name on two hosts, and one pane
//! id in two daemon boots, are different sessions and get different records.
//!
//! The [`Attachment`] bounds them all: the host, and the count of times its
//! connection has started. A reading from another host or another counted
//! connection start is another set of records, so the reading that arrives
//! clears the set in hand instead of joining it. A connection that has
//! published no reading yet keeps nothing either, so an endpoint that was
//! retargeted or reconnected never shows a fact or a marker of the connection
//! it left.
//!
//! # What keeps a record
//!
//! Two things reach this module, and only one of them is a person. A reading
//! ([`Records::observe`]) brings the facts a roster reports and says nothing
//! about which session the person has open. Opening a detail
//! ([`Records::open`]) is the person's own act, and it is what tells
//! [`MAX_SESSIONS`] which records matter: the record a person opened longest ago
//! makes room, and a record nobody ever opened goes before any they did. Reading
//! the roster again, however often and in whatever order it lists its rows,
//! moves no record a person read, so the session they keep coming back to keeps
//! its facts and its marker while the roster grows past the ceiling. A session
//! this connection keeps nothing of starts a record when its detail is opened,
//! so an opening is never lost to a roster that already filled the ceiling.
//!
//! # What bounds it
//!
//! [`MAX_SESSIONS`] records, and room is made before a record arrives, so the
//! ceiling holds at every step of a reading rather than only once it is done.
//! Repeating the same roster keeps the same records. Reordering the roster
//! can displace unopened records, but not a record a person opened. Each record is
//! bounded by the client's own ceilings, so one connection keeps at most this
//! many of them and nothing here needs a ceiling of its own per session. Every
//! way a record goes — cleared by a connection start, dropped for room, dropped
//! because a later roster no longer lists its session, or dropped for a daemon
//! boot that started again — leaves no fact and no marker behind, and the
//! client's own answer for a record it keeps nothing of is the one a detail then
//! states:
//! [`Unknown::NoRecord`](spaceport_client::briefing_catchup::Unknown::NoRecord),
//! never "nothing changed".
//!
//! # What a mark may reach
//!
//! Only the marker the detail that was opened actually showed
//! ([`Detail::shown`]). A change that arrives while the detail is open is
//! recorded and stays unread: marking what was shown stops at that fact, and
//! the catch-up prepares the rest as new. The newest fact a record holds is not
//! a place a mark starts from, and nothing here marks anything by itself.
//!
//! # What it never does
//!
//! Nothing here reads a clock: every time in a fact is the one its observation
//! carries, so the same readings give the same records however quickly or
//! slowly they arrive, and a clock that steps backwards moves no marker.
//! Nothing is persisted. Nothing here focuses, resizes, attaches to, reads or
//! writes a terminal, sends input, answers a request or clears a list: a record
//! is prepared state, and a person decides what to do next.
//!
//! A session key compares by equality only, so the records are a short list
//! searched by the key a row carries rather than a map: the host type need not
//! hash, and [`MAX_SESSIONS`] keeps the search small.

use super::{Held as Shown, Roster, Unnamed};
use spaceport_client::{
    ConnectTarget,
    briefing_attention::Failure,
    briefing_catchup::Catchup,
    briefing_history::{History, Marker, Standing},
    briefing_observation::Observation,
    briefing_review::{Marked, Review},
    briefing_roster::Attachment,
    session_key::SessionKey,
};

/// One agent session's stable identity, as a roster row names it: the host, the
/// daemon boot and the pane. A Herdr 1 snapshot names no conversation, so none
/// enters here, and no title, display name or focused pane does either.
pub(crate) type Session = SessionKey<ConnectTarget, Unnamed, Unnamed>;

/// How many sessions one connection keeps a record of. The record a person
/// opened longest ago makes room for a new one, and a record nobody opened goes
/// before any they did, so a session a person keeps returning to keeps its facts
/// and its marker while one they never open does not hold a place. Two records
/// nobody opened are ranked by their positions in the latest roster.
pub(crate) const MAX_SESSIONS: usize = 64;

/// One session's record: the facts its readings added, the marker of what its
/// person read, and the two places that decide whether it keeps them.
#[derive(Debug)]
struct Held {
    history: History,
    /// The row this session was last listed at, and `None` for a record a person
    /// opened that no reading has named since. It tells two records nobody
    /// opened apart, so the row nearest the top of a roster makes room first,
    /// and the order a roster lists a session at never moves a record a person
    /// read.
    listed: Option<usize>,
    /// The place the person last opened this record in, and `0` for a record
    /// nobody has opened. The ceiling measures this before anything else, so a
    /// poll of the roster never costs a session a person reads.
    read: u64,
    review: Review,
    /// The session this record belongs to, as the row that made it named it.
    session: Session,
}

impl Held {
    /// The record of `session`, holding nothing yet.
    fn new(session: Session) -> Self {
        let history = History::new();
        Self {
            history,
            listed: None,
            read: 0,
            review: Review::new(),
            session,
        }
    }
}

/// The bounded records one connection keeps, one for each session its roster
/// named.
#[derive(Debug, Default)]
pub(crate) struct Records {
    /// The host and connection generation every record here was read under;
    /// `None` before the first reading.
    attachment: Option<Attachment<ConnectTarget>>,
    held: Vec<Held>,
    /// Counts the records a person opened or marked, so "the one they read
    /// longest ago" is answered without a clock.
    opened: u64,
}

impl Records {
    /// Follows the roster in hand: records every row it lists that has a place
    /// here, drops the records of the sessions it does not, and clears the rest
    /// when the reading came from another host or another counted connection
    /// start.
    ///
    /// `None` is a connection that has published no reading yet, so it has no
    /// records: an endpoint that was retargeted or reconnected keeps no fact
    /// and no marker of the connection it no longer holds.
    pub(crate) fn observe(&mut self, roster: Option<&Shown>) {
        let Some(roster) = roster else {
            return self.clear();
        };
        if self.attachment.as_ref() != Some(roster.attachment()) {
            self.clear();
            self.attachment = Some(roster.attachment().clone());
        }
        let rows = roster.rows();
        // A record this reading does not list belongs to a session the roster no
        // longer names, and has nothing left to be shown against. They go before
        // the reading takes any room, so a record no reading names never outranks
        // one this reading named.
        self.held
            .retain(|held| rows.iter().any(|row| row.session() == &held.session));
        // A session already kept takes this reading's fact and the row it was
        // listed at. Nothing is added here, so the ceiling cannot be passed.
        for (index, row) in rows.iter().enumerate() {
            if let Some(held) = self.held_of_mut(row.session()) {
                held.listed = Some(index);
                held.history.record(row);
            }
        }
        // At capacity a new row can replace only an unopened record
        // listed earlier in this same reading.
        for (index, row) in rows.iter().enumerate() {
            if self.held.iter().any(|held| held.session == *row.session()) {
                continue;
            }
            if self.held.len() >= MAX_SESSIONS && !self.turns_out_a_record(index) {
                continue;
            }
            self.make_room();
            let mut held = Held::new(row.session().clone());
            held.listed = Some(index);
            held.history.record(row);
            self.held.push(held);
        }
    }

    /// Whether these are the records `roster`'s reading was kept in.
    ///
    /// A reading from another host or another counted connection start is
    /// another set of records, so the same host, daemon boot and pane named
    /// again after a restart is a different session with a record of its own.
    /// [`Self::observe`] clears the set in hand instead of joining it, and this
    /// is what tells a caller that has not observed the reading yet apart from
    /// one whose records are the reading's: nothing is shown, opened or marked
    /// from a record of a connection the reading does not belong to.
    ///
    /// A set nothing has been observed into keeps nothing of any reading, so it
    /// follows every roster and states the session's gap as its own.
    pub(crate) fn follows(&self, roster: &Roster) -> bool {
        let Some(kept) = self.attachment.as_ref() else {
            return true;
        };
        roster.held().is_some_and(|held| held.attachment() == kept)
    }

    /// Keeps `session`'s record, and the place a person opening its detail gives
    /// it: this is the one reading of a session that says the person is looking
    /// at it, and it is what [`MAX_SESSIONS`] measures.
    ///
    /// A session this connection keeps nothing of starts a record here, holding
    /// no fact until the next reading names it, so a person who opens a detail
    /// while the roster already fills the ceiling is not left without the record
    /// they asked for. [`Self::observe`] never calls this, so polling the roster
    /// moves no record's place.
    ///
    /// A call made against a reading these records do not follow
    /// ([`Self::follows`]) keeps nothing and moves no place: another host or
    /// another counted connection start is another set of records.
    pub(crate) fn open(&mut self, roster: &Roster, session: &Session) {
        // A delayed click on a vanished row must not evict a live record.
        let Some(current) = roster.held() else { return };
        if self.attachment.as_ref() != Some(current.attachment())
            || !current.rows().iter().any(|row| row.session() == session)
        {
            return;
        }
        let read = self.next_read();
        if let Some(held) = self.held_of_mut(session) {
            held.read = read;
            return;
        }
        let mut held = Held::new(session.clone());
        held.read = read;
        // Room first, so the ceiling holds at every step and the record just
        // opened is never the one dropped for it.
        self.make_room();
        self.held.push(held);
    }

    /// The detail to show for `row`, with the newest fact it shows.
    ///
    /// This prepares the detail and changes nothing, so drawing one however
    /// often keeps no record and moves none: [`Self::open`] is the person's own
    /// act and the only call that keeps the session they asked about.
    ///
    /// A mark starts from [`Detail::shown`] and never from the newest fact the
    /// record holds when the person marks: a change that arrived after this
    /// detail was prepared is not one they read.
    ///
    /// `failure` is the fact the source that owns the session's turn reported
    /// about it. A Herdr 1 snapshot reports none, so a caller reading one passes
    /// [`Failure::Unreported`].
    pub(crate) fn detail<R>(&self, row: &Observation<Session, R>, failure: Failure) -> Detail {
        let empty;
        let held = match self.held_of(row.session()) {
            Some(held) => held,
            // A session this connection kept nothing of has no facts and no
            // marker, and the client's answers for an empty record say so
            // rather than this module inventing a second word for it.
            None => {
                empty = Held::new(row.session().clone());
                &empty
            }
        };
        Detail {
            catchup: Catchup::of(row, &held.history, &held.review, failure),
            shown: held.history.latest_marker(),
        }
    }

    /// Marks everything up to `through` reviewed for `session`, where `through`
    /// is a place in the record this connection kept for it.
    ///
    /// This is what a caller outside the window asks for, because it holds a
    /// boundary rather than the detail it came from. The boundary is checked
    /// against the record before anything moves, so one another connection,
    /// window or process issued is refused rather than read into this record
    /// ([`Standing::Elsewhere`]), and so is one ahead of every fact this record
    /// observed ([`Standing::Ahead`]): a fact nobody has seen is not a place a
    /// mark may reach. A session this connection kept nothing of holds only the
    /// start every record shares.
    pub(crate) fn mark_through(
        &mut self,
        session: &Session,
        through: Marker,
    ) -> Result<Marked, Standing> {
        match self
            .held_of(session)
            .map(|held| held.history.standing(through))
        {
            Some(Standing::Issued) => match self.mark_reviewed(session, through) {
                // The record placed this position, so a marker it refuses is
                // this record's own numbering read past its stream: no place
                // here, exactly as a boundary from another record is.
                Marked::Refused => Err(Standing::Elsewhere),
                marked => Ok(marked),
            },
            Some(standing) => Err(standing),
            // No record here holds this session, so the only place it has is
            // the start every record shares: marking through that reads
            // nothing, and any other boundary names no place at all.
            None if through == Marker::NONE => Ok(self.mark_reviewed(session, through)),
            None => Err(Standing::Elsewhere),
        }
    }

    /// Marks everything up to `shown` reviewed, where `shown` is the newest
    /// fact the detail that was open actually showed ([`Detail::shown`]).
    ///
    /// A position the record never issued — one from another record, however
    /// far that one counted — is refused, so a marker is never carried to a
    /// session, a host, a daemon boot or a connection it was not made in.
    pub(crate) fn mark_reviewed(&mut self, session: &Session, shown: Marker) -> Marked {
        let read = self.next_read();
        match self.held_of_mut(session) {
            Some(held) => {
                // A mark is the person acting on the record they opened.
                held.read = read;
                held.review.mark_reviewed(&held.history, shown)
            }
            None => {
                let mut empty = Held::new(session.clone());
                empty.review.mark_reviewed(&empty.history, shown)
            }
        }
    }

    /// The record `session` has here, if this connection kept one.
    fn held_of(&self, session: &Session) -> Option<&Held> {
        self.held.iter().find(|held| &held.session == session)
    }

    /// The record `session` has here, to change what it keeps.
    fn held_of_mut(&mut self, session: &Session) -> Option<&mut Held> {
        self.held.iter_mut().find(|held| &held.session == session)
    }

    /// The place the ceiling drops first: the record a person opened longest
    /// ago, and a record nobody opened before any they did, where the row
    /// nearest the top of the roster goes first. It is this holder's own count,
    /// never a clock.
    fn coldest(&self) -> Option<(u64, Option<usize>)> {
        self.held.iter().map(|held| (held.read, held.listed)).min()
    }

    /// Whether a record starting at row `index` of this reading outranks the
    /// coldest record the ceiling holds, and so takes its place rather than
    /// being left unkept.
    fn turns_out_a_record(&self, index: usize) -> bool {
        match self.coldest() {
            Some(coldest) => coldest < (0, Some(index)),
            None => false,
        }
    }

    /// Drops the coldest record so one more fits, which is what holds
    /// [`MAX_SESSIONS`] at every step of a reading rather than only once it is
    /// done.
    fn make_room(&mut self) {
        while self.held.len() >= MAX_SESSIONS {
            let Some(coldest) = self
                .held
                .iter()
                .enumerate()
                .min_by_key(|(_, held)| (held.read, held.listed))
                .map(|(index, _)| index)
            else {
                break;
            };
            self.held.remove(coldest);
        }
    }

    /// The place of the next person read: one step for each record opened or
    /// marked.
    fn next_read(&mut self) -> u64 {
        self.opened += 1;
        self.opened
    }

    /// Drops every record: another connection, or a connection that has
    /// published nothing, keeps nothing of what this one observed.
    fn clear(&mut self) {
        self.attachment = None;
        self.held.clear();
    }
}

/// One session's detail as this connection prepared it: the catch-up to show,
/// and the newest fact it shows.
#[derive(Debug)]
pub(crate) struct Detail {
    catchup: Catchup,
    shown: Marker,
}

impl Detail {
    /// What the detail shows: the label, the observed and last-seen times, the
    /// changes since the last mark and every interval this client cannot
    /// account for.
    pub(crate) fn catchup(&self) -> &Catchup {
        &self.catchup
    }

    /// The newest fact the detail showed, which a mark starts from. A change
    /// that arrives while the detail is open is not this position, so it stays
    /// unread instead of being read by a mark of what was on screen.
    pub(crate) fn shown(&self) -> Marker {
        self.shown
    }
}
