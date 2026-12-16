// ABOUTME: Answers a Briefing visit's four calls on the endpoint that opened it.
// ABOUTME: Refuses a visit another endpoint opened, even on one connection.
//! One endpoint's Briefing visit: the detail a person opens, the detail their
//! window displays and the mark they make of what they read, answered against
//! the roster and records this endpoint actually holds.
//!
//! [`Visit`] decides what each of the four steps may do; this module decides
//! only which readings they are taken against — the roster this endpoint read,
//! the records kept from that same reading, and the endpoint's own identity,
//! which a visit is bound to when it opens. A caller therefore cannot pair one
//! endpoint's roster with another endpoint's records, and a visit opened on one
//! endpoint is refused by another ([`Refusal::Elsewhere`]) even when both read
//! one host and counted connection start: their records are separate, so the
//! marker one endpoint issued is no place in the other.
//!
//! Nothing here reads a clock, draws, focuses, asks a daemon, attaches to or
//! writes a terminal, sends input, answers a request or persists anything. The
//! four calls are local, and in the order a window makes them.

use super::Endpoint;
use crate::briefing::{
    history::Detail,
    selection::Selection,
    visit::{Refusal, Visit},
};
use spaceport_client::briefing_review::Marked;
use std::rc::Rc;

#[allow(
    dead_code,
    reason = "2026-12-16: no view opens, displays or marks a detail yet (#752, #758)"
)]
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

    /// `visit` while this endpoint opened it; another endpoint's visit is
    /// refused unchanged, because the records in hand here are not its own.
    fn opened_here(&self, visit: &Visit) -> Result<(), Refusal> {
        if visit.opened_on(&self.briefing_owner) {
            return Ok(());
        }
        Err(Refusal::Elsewhere)
    }
}
