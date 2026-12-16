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

/// The Briefing row one window's person selected, and the visit opened for it.
#[derive(Default)]
pub(crate) struct VisitController {
    /// The detail the chosen row last prepared, which is what a caller draws and
    /// what [`Self::display`] must be handed exactly. `None` until a choice opens
    /// a visit, and again once the reading that visit was opened in no longer
    /// stands.
    prepared: Option<Rc<Detail>>,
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
        self.prepared = Some(Rc::clone(&detail));
        self.selection = Some(selection);
        self.visit = Some(visit);
        Ok(detail)
    }

    /// The detail [`Self::choose_row`] last prepared, for its caller to draw, or
    /// `None` when no visit is open.
    pub(crate) fn detail(&self) -> Option<&Rc<Detail>> {
        self.prepared.as_ref()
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
