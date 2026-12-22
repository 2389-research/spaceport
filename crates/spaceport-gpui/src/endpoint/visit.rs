// ABOUTME: Answers a Briefing visit's five calls on the endpoint that opened it.
// ABOUTME: Refuses a visit another endpoint opened, even on one connection.
//! One endpoint's Briefing visit: the detail a person opens, the detail their
//! window displays, the mark they make of what they read and the status they can
//! ask about it, answered against the roster and records this endpoint actually
//! holds.
//!
//! [`Visit`] decides what each of the five may do; this module decides only
//! which readings they are taken against — the roster this endpoint read, the
//! records kept from that same reading, and the endpoint's own identity, which a
//! visit is bound to when it opens. A caller therefore cannot pair one endpoint's
//! roster with another endpoint's records, and a visit opened on one endpoint is
//! refused by another ([`Refusal::Elsewhere`]) even when both read one host and
//! counted connection start: their records are separate, so the marker one
//! endpoint issued is no place in the other.
//!
//! Nothing here reads a clock, draws, focuses, asks a daemon, attaches to or
//! writes a terminal, sends input, answers a request or persists anything. The
//! four steps are local, and in the order a window makes them; the status is the
//! same visit read again, whenever a caller asks.

use super::Endpoint;
use crate::briefing::{
    history::Detail,
    selection::Selection,
    visit::{Refusal, Visit},
};
use spaceport_client::briefing_review::Marked;
#[cfg(test)]
use spaceport_client::briefing_status::Status;
use std::rc::Rc;

impl Endpoint {
    /// Opens the detail of the session `selection` names in this endpoint's
    /// roster, keeping its record and binding the visit to this endpoint.
    pub(crate) fn open_visit(&mut self, selection: &Selection) -> Result<Visit, Refusal> {
        Visit::open(
            &self.briefing,
            &mut self.briefing_records,
            selection,
            &self.briefing_owner,
        )
    }

    /// Prepares the detail of `visit` from this endpoint's roster and records.
    pub(crate) fn prepare_visit(&self, visit: &mut Visit) -> Result<Rc<Detail>, Refusal> {
        self.opened_here(visit)?;
        visit.prepare(&self.briefing, &self.briefing_records)
    }

    /// Acknowledges `detail`, the one `visit` last prepared, as on display here.
    pub(crate) fn display_visit(
        &self,
        visit: &mut Visit,
        detail: &Rc<Detail>,
    ) -> Result<(), Refusal> {
        self.opened_here(visit)?;
        visit.display(detail)
    }

    /// Marks what `visit` displayed reviewed in this endpoint's records.
    pub(crate) fn review_visit(&mut self, visit: &mut Visit) -> Result<Marked, Refusal> {
        self.opened_here(visit)?;
        visit.review(&self.briefing, &mut self.briefing_records)
    }

    /// The status `visit` reports for its session, as this endpoint's Briefing
    /// reading reports it, asked at `now_ms` on the caller's own clock.
    ///
    /// `enabled` is the caller's reading of its own Briefing entry. This is the
    /// same visit the four calls above act on: another endpoint's visit reports
    /// nothing here, and neither does a reading other than the one the visit was
    /// opened in. Asking keeps no record, displays no detail and marks nothing.
    ///
    /// Only tests ask an endpoint for a visit's status: no window or command
    /// does yet (#825), so this compiles into the test build alone.
    #[cfg(test)]
    pub(crate) fn visit_status(
        &self,
        visit: &Visit,
        enabled: bool,
        now_ms: u64,
    ) -> Result<Status, Refusal> {
        self.opened_here(visit)?;
        visit
            .status(&self.briefing, &self.briefing_records, enabled, now_ms)
            .map_err(Refusal::Status)
    }

    /// Whether `visit` stands for the reading this endpoint holds now: this
    /// endpoint instance opened it, the roster in hand is the attachment it was
    /// opened in, and the selected row still stands in that roster.
    ///
    /// The instance comes first because two endpoints read one host and counted
    /// connection start as alike as their rows and keep separate records of it,
    /// so the attachment alone would accept another endpoint's visit. A visit of
    /// a replaced connection start, a roster holding no reading, or a boot whose
    /// equal revision names none of the visit's rows is over: no detail it
    /// prepared is drawn as what the reading in hand says.
    pub(crate) fn briefing_visit_stands(&self, visit: &Visit) -> bool {
        visit.opened_on(&self.briefing_owner) && visit.stands_in(&self.briefing)
    }

    /// `visit` while this endpoint opened it; another endpoint's visit is
    /// refused unchanged, because the records in hand here are not its own.
    fn opened_here(&self, visit: &Visit) -> Result<(), Refusal> {
        if visit.opened_on(&self.briefing_owner) {
            return Ok(());
        }
        Err(Refusal::Elsewhere)
    }
}
