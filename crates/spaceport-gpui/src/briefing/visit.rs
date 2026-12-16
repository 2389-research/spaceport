// ABOUTME: Opens one selected session's detail and marks only what was displayed.
// ABOUTME: Keeps a prepared detail apart from the one the person acknowledged.
//! One selected session's detail, open for as long as its person is reading it.
//!
//! The roster in hand is a list and a [`Selection`] is a row of it; this is what
//! a window opens from the two for the session the person picked. It decides
//! five things and nothing else:
//!
//! - **Opening is the person's own act** ([`Visit::open`]). It resolves the
//!   selection against the roster in hand, and only while the records in hand
//!   are that reading's, before anything is kept; then it calls
//!   [`Records::open`], so the session they asked about keeps its record even
//!   when the roster already fills the ceiling. A session no single row of the
//!   reading names keeps nothing.
//! - **Preparing only reads** ([`Visit::prepare`]). It re-resolves the same
//!   selection and prepares the detail with [`Records::detail`], which changes
//!   no record, marks nothing and moves no place the ceiling measures. It
//!   remembers the newest fact the detail shows ([`Detail::shown`]), and that
//!   is all: a detail prepared for a newer reading reaches no mark by itself.
//! - **Displaying is a separate acknowledgement** ([`Visit::display`]). Only a
//!   detail this visit prepared may be acknowledged, and only that changes what
//!   a review may mark. A detail carried in from another visit or record is
//!   refused, so a displayed fact never moves between visits.
//! - **Reviewing is explicit and reaches only what was displayed**
//!   ([`Visit::review`]). It marks the acknowledged fact, never the newest one
//!   the record holds when the person marks and never one merely prepared, so a
//!   change that arrived while they were reading stays unread.
//! - **Reporting a status only reads** ([`Visit::status`]). It asks
//!   [`status_of`](status::status_of) for this visit's session, and only from
//!   the reading the visit was opened in, so the status is the detail's own
//!   facts narrowed rather than a second reading of one snapshot. Asking keeps
//!   no record, displays nothing and marks nothing.
//!
//! # What binds the visit
//!
//! The attachment the roster was read in — its host and counted connection start
//! — the records kept from that attachment, and the session's key: the host, the
//! daemon boot and the pane. Both attachments and the key are compared with
//! exact equality before a detail is prepared or a mark is made, so the records
//! in hand are the ones the roster was read into and no session is resolved
//! against another connection's rows. A roster read in another connection, one
//! that no longer names the selected session, or records kept from another
//! connection than the roster's answers a [`Refusal`] and marks nothing: a
//! marker made in one connection, host, daemon boot or selection is never
//! applied to another. Either refusal also forgets the fact this visit
//! displayed, because it was shown against a reading that no longer stands; the
//! person opens the detail again.
//!
//! The endpoint that opened the visit is part of that binding too. Two endpoints
//! keep separate records even when they read one host and counted connection
//! start, so only the endpoint that opened a visit prepares, displays, marks and
//! reports it. A visit offered to another endpoint is refused unchanged
//! ([`Refusal::Elsewhere`]): it is still the visit of the endpoint that opened
//! it, and nothing of what it prepared or displayed is forgotten.
//!
//! # What it never does
//!
//! Nothing here reads a clock: a fact keeps the time its observation carried,
//! and a status is asked at the time its caller supplies. Nothing here asks a
//! daemon, draws, focuses, navigates, attaches to or writes a terminal, sends
//! input, answers a request or persists anything. Opening, preparing, displaying,
//! marking and reporting are all local: a mark records what a person read, and it
//! is not an approval of anything that leaves this process.

use super::{
    Roster,
    history::{Detail, Records},
    selection::{self, Row, Selection},
    status,
};
use spaceport_client::{
    ConnectTarget, briefing_attention::Failure, briefing_history::Marker, briefing_review::Marked,
    briefing_roster::Attachment, briefing_status::Status,
};
use std::rc::{Rc, Weak};
use std::sync::Arc;

/// One selected session's detail, bound to the reading it was opened in.
#[allow(
    dead_code,
    reason = "2026-12-16: no view opens, displays, marks or reports a detail yet (#752, #758, #825)"
)]
pub(crate) struct Visit {
    /// The host and counted connection start the detail was opened in. Every
    /// record this visit may show was read in it.
    attachment: Attachment<ConnectTarget>,
    /// The newest fact a detail of this visit was displayed with, which a review
    /// may mark. `None` before the first acknowledgement and again once the
    /// reading in hand no longer shows the session.
    displayed: Option<Marker>,
    /// The endpoint whose roster this visit was opened from and whose records it
    /// marks. Two endpoints keep separate records even when they read one host
    /// and counted connection start, so no endpoint prepares, displays or marks
    /// another endpoint's visit.
    endpoint: Arc<()>,
    /// Identity of the latest preparation, even when two visits share a marker.
    prepared: Option<Weak<Detail>>,
    /// The session the person picked, kept apart from the row it was drawn in.
    selection: Selection,
}

#[allow(
    dead_code,
    reason = "2026-12-16: no view opens, displays, marks or reports a detail yet (#752, #758, #825)"
)]
impl Visit {
    /// Opens the detail of the session `selection` names in `roster`, keeping
    /// its record through `records` and binding the visit to that reading and to
    /// the endpoint `endpoint` that read it.
    ///
    /// The reading in hand is what the selection is resolved against, so a
    /// session no single row of it names is refused rather than kept, and a
    /// delayed click on a vanished row cannot take a record from a session the
    /// roster still lists. The records in hand must be the reading's own, so a
    /// visit is never opened onto the record a previous connection kept of the
    /// same host, daemon boot and pane.
    pub(crate) fn open(
        roster: &Roster,
        records: &mut Records,
        selection: &Selection,
        endpoint: &Arc<()>,
    ) -> Result<Self, Refusal> {
        // A roster that holds no reading names no session, so there is nothing
        // to open: the selection is what says so, because nothing has been said
        // about this connection yet.
        let Some(attachment) = roster_attachment(roster) else {
            return Err(Refusal::Unresolved(selection::Refusal::Unavailable));
        };
        // The records in hand are kept per attachment, so a visit is opened only
        // in the connection they were kept in: the same pane id after a restart
        // is another session, and its record is the fresh one the next reading
        // starts rather than the one the link left behind.
        if !records.follows(roster) {
            return Err(Refusal::Detached);
        }
        let row = selection.resolve(roster).map_err(Refusal::Unresolved)?;
        // The one call that keeps the session the person asked about, so a
        // roster that already fills the ceiling cannot turn their detail away.
        records.open(roster, row.session());
        Ok(Self {
            attachment: attachment.clone(),
            displayed: None,
            endpoint: Arc::clone(endpoint),
            prepared: None,
            selection: selection.clone(),
        })
    }

    /// Prepares the detail to show for this visit's session and remembers the
    /// newest fact it shows, so [`Self::display`] can acknowledge it.
    ///
    /// `records` is read by reference: preparing a detail keeps no record, marks
    /// nothing reviewed and moves no place, so preparing however often is not a
    /// visit's second act. What a review reaches is untouched — a detail for a
    /// newer reading advances no mark until the person's window displays it.
    pub(crate) fn prepare(
        &mut self,
        roster: &Roster,
        records: &Records,
    ) -> Result<Rc<Detail>, Refusal> {
        // A Herdr 1 snapshot reports no failure of its own, and it carries no
        // conversation or request, so this detail has none to state.
        let detail = Rc::new(records.detail(self.bound(roster, records)?, Failure::Unreported));
        self.prepared = Some(Rc::downgrade(&detail));
        Ok(detail)
    }

    /// Acknowledges that `detail`, the one this visit last prepared, is the
    /// detail on display, so a review may reach the fact it shows.
    ///
    /// A detail this visit did not prepare last — one from another visit, or one
    /// a newer preparation replaced — is refused and changes nothing. What a
    /// person read moves only for the detail their window just prepared and saw.
    pub(crate) fn display(&mut self, detail: &Rc<Detail>) -> Result<(), Refusal> {
        if !self
            .prepared
            .as_ref()
            .is_some_and(|pending| pending.ptr_eq(&Rc::downgrade(detail)))
        {
            return Err(Refusal::Unprepared);
        }
        self.displayed = Some(detail.shown());
        Ok(())
    }

    /// Marks everything up to the newest fact the acknowledged detail showed
    /// reviewed, and answers what that did to the record.
    ///
    /// A visit bound to another reading, a session the reading in hand no longer
    /// names, and records kept from another connection mark nothing; so does a
    /// visit with no display standing — one that has acknowledged none yet, or
    /// one whose reading stopped showing the session. The marker this reaches is
    /// the one [`Self::display`] acknowledged, never the newest fact `records`
    /// holds now and never one only prepared.
    pub(crate) fn review(
        &mut self,
        roster: &Roster,
        records: &mut Records,
    ) -> Result<Marked, Refusal> {
        // The binding first: a visit whose reading changed marks nothing at all.
        self.bound(roster, records)?;
        let Some(shown) = self.displayed else {
            return Err(Refusal::Undisplayed);
        };
        Ok(records.mark_reviewed(self.selection.key(), shown))
    }

    /// Reports the status of this visit's session, as `enabled`'s Briefing
    /// entry and the reading in hand report it, asked at `now_ms` on the
    /// caller's own clock.
    ///
    /// The answer is [`status_of`](status::status_of)'s, narrowed from the
    /// catch-up the detail shows, so a window drawing this visit and a caller
    /// asking about it cannot disagree about one session. The binding above
    /// holds for it as it does for the other steps: a roster read in another
    /// connection reports nothing here ([`status::Refusal::Detached`]), however
    /// indistinguishable its rows are from the ones this visit was opened on,
    /// and neither does a record of that other connection. Briefing off answers
    /// first, so a list this installation is not using is never examined for a
    /// visit.
    ///
    /// `records` is read by reference: asking keeps no record, displays no
    /// detail and moves no mark, so a status is never a visit's second act.
    pub(crate) fn status(
        &self,
        roster: &Roster,
        records: &Records,
        enabled: bool,
        now_ms: u64,
    ) -> Result<Status, status::Refusal> {
        if !enabled {
            return Err(status::Refusal::Disabled);
        }
        // The reading in hand must be this visit's own before anything about
        // its session is reported: the visit is over with the connection it was
        // opened in, so a refresh never answers for it.
        if !self.opened_in(roster) {
            return Err(status::Refusal::Detached);
        }
        status::status_of(enabled, roster, &self.selection, records, now_ms)
    }

    /// Whether `endpoint` opened this visit, and so is the one endpoint that may
    /// prepare, display, mark and report it.
    ///
    /// Two endpoints read one host and counted connection start as alike as
    /// their rows, and keep separate records of it, so the attachment alone does
    /// not say which of them a detail or a mark belongs to.
    pub(crate) fn opened_on(&self, endpoint: &Arc<()>) -> bool {
        Arc::ptr_eq(&self.endpoint, endpoint)
    }

    /// The row of `roster` this visit is bound to, or why the visit is over.
    ///
    /// A visit is bound to one reading's attachment, one set of records and one
    /// session key. A roster read in another connection is another set of
    /// records, a roster that names no single row of the session is a reading
    /// that no longer shows it, and records kept from another connection hold
    /// nothing this visit may show. Each way the facts this visit prepared and
    /// displayed are forgotten rather than being marked from a reading they were
    /// never shown in.
    fn bound<'a>(&mut self, roster: &'a Roster, records: &Records) -> Result<&'a Row, Refusal> {
        if !self.opened_in(roster) || !records.follows(roster) {
            self.forget();
            return Err(Refusal::Detached);
        }
        match self.selection.resolve(roster) {
            Ok(row) => Ok(row),
            Err(why) => {
                self.forget();
                Err(Refusal::Unresolved(why))
            }
        }
    }

    /// Whether the reading in hand is the one this visit was opened in.
    ///
    /// A roster read on another host or in another counted connection start is
    /// another set of records, so it reports nothing about this visit even when
    /// its rows are indistinguishable from the ones it was opened on. A window
    /// asks this before drawing a detail, so a frame never shows what a reading
    /// the visit was not opened in says.
    pub(crate) fn opened_in(&self, roster: &Roster) -> bool {
        roster_attachment(roster) == Some(&self.attachment)
    }

    /// Whether this visit's selected row still stands in `roster`, as well as
    /// the attachment matching. A restarted daemon can repeat a reading revision
    /// while naming none of the rows of the boot this visit was opened in, so
    /// the revision alone cannot stand in for the reading's own rows.
    pub(crate) fn stands_in(&self, roster: &Roster) -> bool {
        self.opened_in(roster) && self.selection.resolve(roster).is_ok()
    }

    /// Forgets what this visit prepared and displayed, because the reading or
    /// the records in hand no longer stand for what they were read in.
    fn forget(&mut self) {
        self.displayed = None;
        self.prepared = None;
    }
}

/// The host and connection generation the roster in hand was read in, or `None`
/// before its first reading.
#[allow(
    dead_code,
    reason = "2026-12-16: no view opens, displays, marks or reports a detail yet (#752, #758, #825)"
)]
fn roster_attachment(roster: &Roster) -> Option<&Attachment<ConnectTarget>> {
    roster.held().map(|held| held.attachment())
}

/// Why a visit shows, displays, marks or reports nothing.
///
/// A refusal is a decision, not a fault: a caller says what changed and asks for
/// a fresh choice rather than showing or marking a substitute. Its words belong
/// to the caller, which localizes them; this module names only the case.
#[allow(
    dead_code,
    reason = "2026-12-16: no view opens, displays, marks or reports a detail yet (#752, #758, #825)"
)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// The reading in hand is not the one this visit was opened in: the roster
    /// was read on another host or in another counted connection start, holds no
    /// reading at all, or the records in hand were kept from another of those.
    /// The visit is over: the fact it prepared or displayed is forgotten rather
    /// than marked from a reading it was not shown in.
    Detached,
    /// The visit was opened on another endpoint, so the roster and records in
    /// hand here are not the ones it belongs to, however alike their host and
    /// counted connection start. Nothing is prepared, displayed or marked, and
    /// the visit is unchanged: it is still the visit of the endpoint that opened
    /// it.
    Elsewhere,
    /// No display of this visit stands, so an explicit review has nothing it
    /// could have read: no detail has been acknowledged yet, or the reading that
    /// showed one has stopped showing the session.
    Undisplayed,
    /// The detail offered for display is not the one this visit last prepared,
    /// so it is not the detail this visit's person is reading. Nothing is
    /// acknowledged and no mark moves.
    Unprepared,
    /// The status this visit reports was refused, for the reason the status
    /// gives: Briefing is off, the records in hand are another connection's, the
    /// reading names no single row of the session, or it counts a listing it
    /// could not attribute. Nothing is kept, displayed or marked.
    Status(status::Refusal),
    /// The selection resolves no single row of the reading in hand, for the
    /// reason the selection gives. Nothing is kept, shown or marked for a
    /// session the reading in hand does not name exactly once, and the fact this
    /// visit prepared or displayed before is forgotten with it.
    Unresolved(selection::Refusal),
}
