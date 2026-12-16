// ABOUTME: Keeps the Briefing row a person chose and the visit opened from it.
// ABOUTME: Acknowledges the exact prepared detail before an explicit review marks.
//! One window's Briefing visit: the exact row a person picked, the visit opened
//! for it on one endpoint, and the detail prepared from that reading for the
//! person to read.
//!
//! The roster list hands a [`Selection`] — a session's stable key, never a place
//! in the list — to the window that owns the action, and this is what holds it.
//! One person has one open visit at a time, so a later row action replaces the
//! visit before it rather than leaving two details for one window to choose
//! between. A row action the endpoint refuses opens no visit and replaces
//! nothing, so a click on a row a later reading dropped leaves the visit the
//! person is reading, and the selection that opened it, in hand.
//!
//! # The three acts, kept apart
//!
//! - **Choosing a row** ([`VisitController::choose_row`]) is the person's own
//!   act: it opens the visit for exactly the selected key in the endpoint in
//!   hand and prepares the detail to draw. Preparing reads only, so choosing a
//!   row and drawing its detail leave every fact unread.
//! - **Acknowledging display** ([`VisitController::display`]) states that the
//!   exact detail this controller prepared is the one on display. A detail this
//!   controller did not prepare last — another visit's, another row's, or one a
//!   later choice replaced — is refused, and no mark moves.
//! - **Reviewing** ([`VisitController::review`]) is the only act that marks, and
//!   it marks only what the acknowledged detail showed. It is never reached by
//!   choosing a row, preparing a detail, drawing the list or acknowledging a
//!   display.
//!
//! # The reading a detail speaks for
//!
//! The detail [`VisitController::choose_row`] prepares is one reading's answer
//! about the session, and every fact it shows belongs to that reading. A detail
//! is drawn ([`VisitController::detail`]) only while all three of its owners
//! still stand: the endpoint instance that opened the visit, the attachment it
//! was opened in, and the revision of the reading it was prepared from. Another
//! endpoint's rows, a connection start the endpoint left and a newer reading are
//! another answer about the session, so a detail prepared before them is not
//! drawn beside them as what the daemon says now.
//!
//! [`VisitController::refresh`] prepares that newer detail from the reading in
//! hand. It is not one of the three acts above: it opens no visit, keeps the row
//! the person picked, displays nothing and marks nothing, so a window may prepare
//! a newer reading without making the person's acts automatic.
//!
//! # What it refuses
//!
//! The selection is kept even when the endpoint's current reading no longer
//! names it, so [`VisitController::list`] states why no row is the person's
//! instead of moving the choice to a row that still exists. No visit is opened
//! for such a selection ([`Refusal::Unresolved`]), and a visit whose reading
//! stopped naming its session marks nothing.
//!
//! The visit belongs to the endpoint that opened it. Offering it to another
//! endpoint — another catalog entry, or one recreated under the same id — is
//! refused unchanged ([`Refusal::Elsewhere`]) rather than displayed or marked
//! with another endpoint's records. An endpoint that retargeted or restarted has
//! another reading and another set of records, so the visit it opened before
//! marks nothing there ([`Refusal::Detached`]).
//!
//! # What it never does
//!
//! Nothing here reads a clock: [`VisitController::list`] takes the time its
//! caller draws at. Nothing here draws, focuses, attaches to or writes a
//! terminal, asks a daemon, sends input, answers a request or persists anything.
//! The controller is window state, and a mark it makes records what its person
//! read rather than approving anything that leaves this process.

use super::Endpoint;
use crate::briefing::{
    history::Detail,
    list::List,
    selection::Selection,
    visit::{Refusal, Visit},
};
use spaceport_client::briefing_review::Marked;
use std::rc::Rc;

/// The detail one row's visit last prepared, with the reading it speaks for.
struct Prepared {
    /// The prepared detail, which is what a caller draws and what
    /// [`VisitController::display`] must be handed exactly.
    detail: Rc<Detail>,
    /// The revision of the reading it was prepared from. A newer reading is a
    /// newer answer about the session, so this detail is drawn only while the
    /// endpoint still holds this revision.
    revision: u64,
}

/// The Briefing row one window's person selected, and the visit opened for it.
#[derive(Default)]
pub(crate) struct VisitController {
    /// The detail the chosen row last prepared, with the revision it speaks for,
    /// which is what a caller draws and what [`Self::display`] must be handed
    /// exactly. `None` until a visit opens and again once the reading that visit
    /// was opened in no longer stands.
    prepared: Option<Prepared>,
    /// The exact row the person picked, kept even while the endpoint's reading
    /// no longer names it, so the list says why no row is theirs instead of
    /// choosing a neighbour. `None` before the first pick.
    selection: Option<Selection>,
    /// The visit opened for `selection` on one endpoint. `None` before the first
    /// pick and once the reading it was opened in no longer stands.
    visit: Option<Visit>,
}

impl VisitController {
    /// Opens the visit of the exact row `selection` names in the reading this
    /// endpoint holds, and prepares its detail to draw.
    ///
    /// The row action hands a [`Selection`], which names one session's stable
    /// key rather than a place in the list, so a reading replaced whole opens no
    /// other session's detail. A choice that opens its visit replaces the visit
    /// before it; a choice the endpoint refuses opens nothing and leaves the
    /// visit in hand, and the selection that opened it, as they were, so a click
    /// on a row a later reading dropped never takes away a detail a person is
    /// reading.
    ///
    /// Preparing reads only: nothing is displayed, so nothing is read. A review
    /// that follows without [`Self::display`] marks nothing.
    ///
    /// The detail it answers speaks for the reading this endpoint holds now, and
    /// [`Self::detail`] draws it only while that is still the reading in hand;
    /// [`Self::refresh`] prepares the one a newer reading deserves.
    pub(crate) fn choose_row(
        &mut self,
        endpoint: &mut Endpoint,
        selection: Selection,
    ) -> Result<Rc<Detail>, Refusal> {
        // The choice opens its visit before it replaces anything: a refusal is a
        // decision about the row that was picked, not about the visit the person
        // already has open, so a delayed click on a row the reading dropped
        // cannot take that visit's detail away.
        let mut visit = match endpoint.open_visit(&selection) {
            Ok(visit) => visit,
            Err(why) => {
                // The one refusal that ends the visit in hand is a reading the
                // records no longer follow, which ends it wherever else it is
                // displayed or marked.
                if matches!(why, Refusal::Detached) {
                    self.prepared = None;
                    self.visit = None;
                }
                return Err(why);
            }
        };
        let detail = endpoint.prepare_visit(&mut visit)?;
        // Only the choice that opened and prepared its visit replaces the one
        // before it, and the selection moves with the visit it opened.
        self.prepared = prepared_at(endpoint, Rc::clone(&detail));
        self.selection = Some(selection);
        self.visit = Some(visit);
        Ok(detail)
    }

    /// The detail this controller prepared for the reading `endpoint` holds now,
    /// for its caller to draw, or `None` when no detail speaks for that reading.
    ///
    /// A detail speaks for one endpoint instance, one attachment and one reading
    /// revision, and it is drawn only while all three are this endpoint's own.
    /// Another endpoint's rows, a connection start the endpoint left or a newer
    /// reading is another answer about the session, so the detail prepared before
    /// it is not drawn beside them: [`Self::refresh`] prepares the one the
    /// reading in hand deserves. Drawing asks nothing of the endpoint, prepares
    /// nothing and neither displays nor marks anything, so a frame is never the
    /// person's act.
    pub(crate) fn detail(&self, endpoint: &Endpoint) -> Option<&Rc<Detail>> {
        let prepared = self.prepared.as_ref()?;
        let visit = self.visit.as_ref()?;
        if !endpoint.briefing_visit_stands(visit)
            || endpoint.briefing_revision() != Some(prepared.revision)
        {
            return None;
        }
        Some(&prepared.detail)
    }

    /// Acknowledges that `detail`, the one this controller prepared, is the
    /// detail on display, so an explicit review may reach the fact it shows.
    ///
    /// A detail this controller did not prepare last — another visit's, another
    /// row's, or one a later choice replaced — is refused and changes nothing.
    /// Acknowledging a display marks nothing by itself: only [`Self::review`]
    /// marks, and only what this acknowledgement showed.
    ///
    /// The endpoint must be the one that opened the visit; another endpoint's
    /// reading and records are not this visit's, however alike their rows
    /// ([`Refusal::Elsewhere`]).
    pub(crate) fn display(
        &mut self,
        endpoint: &Endpoint,
        detail: &Rc<Detail>,
    ) -> Result<(), Refusal> {
        let Some(visit) = self.visit.as_mut() else {
            // No visit prepared a detail, so what the caller holds is not one
            // this controller could have displayed.
            return Err(Refusal::Unprepared);
        };
        endpoint.display_visit(visit, detail)
    }

    /// This endpoint's Briefing list, drawn for the selection this controller
    /// owns, with each age taken at `now_ms` on the caller's own clock.
    ///
    /// The reading is the endpoint's; the selection is the one row the person
    /// picked, so a reading that no longer names it states why no row is theirs
    /// rather than choosing a neighbour. Drawing keeps no record and marks
    /// nothing.
    pub(crate) fn list(&self, endpoint: &Endpoint, now_ms: u64) -> List {
        endpoint.briefing_list(self.selection.as_ref(), now_ms)
    }

    /// Prepares this visit's detail again from the reading `endpoint` holds now,
    /// so a newer reading replaces the detail a window draws without opening the
    /// visit again or marking anything.
    ///
    /// The visit stays the one this endpoint opened: the row the person picked
    /// stands, and choosing, acknowledging a display and reviewing remain their
    /// own acts. Preparing again keeps no record, displays nothing and marks
    /// nothing, so a window that refreshes on every newer reading reads nothing
    /// on the person's behalf. A visit the reading or the records in hand no
    /// longer serve prepares nothing ([`Refusal::Detached`],
    /// [`Refusal::Unresolved`]) and keeps no detail to draw, while the pick
    /// stands so the list states why no row is the person's. A controller with no
    /// visit open has nothing to prepare again and answers no refusal.
    pub(crate) fn refresh(&mut self, endpoint: &Endpoint) -> Result<(), Refusal> {
        let Some(visit) = self.visit.as_mut() else {
            return Ok(());
        };
        let prepared = match endpoint.prepare_visit(visit) {
            Ok(detail) => prepared_at(endpoint, detail),
            Err(why) => {
                // A visit the reading no longer serves has forgotten what it
                // prepared, so nothing of it is left here to draw either.
                if matches!(why, Refusal::Detached | Refusal::Unresolved(_)) {
                    self.prepared = None;
                }
                return Err(why);
            }
        };
        self.prepared = prepared;
        Ok(())
    }

    /// Marks what the acknowledged detail showed reviewed in this endpoint's
    /// records, and answers what that did to the record.
    ///
    /// This is the only act that marks: choosing a row, preparing its detail,
    /// drawing the list and acknowledging a display never reach it. A visit with
    /// no display standing — none was acknowledged, or the reading in hand no
    /// longer names the session — marks nothing ([`Refusal::Undisplayed`],
    /// [`Refusal::Unresolved`]), and the endpoint must be the one that opened
    /// the visit ([`Refusal::Elsewhere`]).
    pub(crate) fn review(&mut self, endpoint: &mut Endpoint) -> Result<Marked, Refusal> {
        let Some(visit) = self.visit.as_mut() else {
            // No visit displayed anything, so there is nothing an explicit mark
            // could have read.
            return Err(Refusal::Undisplayed);
        };
        let result = endpoint.review_visit(visit);
        if matches!(result, Err(Refusal::Detached | Refusal::Unresolved(_))) {
            self.prepared = None;
        }
        result
    }

    /// The exact row the person picked, whatever the endpoint's current reading
    /// names, or `None` before the first pick.
    pub(crate) fn selection(&self) -> Option<&Selection> {
        self.selection.as_ref()
    }
}

/// `detail` with the revision of the reading `endpoint` holds now, which is the
/// reading it was prepared from.
///
/// Preparing a detail reads the roster in hand, so a detail stands only beside a
/// reading: this answers `None` only for the state that preparing refuses.
fn prepared_at(endpoint: &Endpoint, detail: Rc<Detail>) -> Option<Prepared> {
    let revision = endpoint.briefing_revision()?;
    Some(Prepared { detail, revision })
}
