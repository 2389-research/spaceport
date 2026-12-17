// ABOUTME: Marks one session's reviewed interval for a caller outside its window.
// ABOUTME: Reaches only the boundary that caller observed, and refuses the rest.
//! What this window does with a mark a caller outside it asks for: it moves one
//! session's review marker through exactly the boundary that caller was shown,
//! or it says why it moved nothing.
//!
//! The target is a pane, resolved against the reading in hand
//! ([`Selection::of_pane`]) and refused for the reasons a status is refused for,
//! so a mark is about the session its reading lists for that pane and never about
//! whichever session holds that place in the list. The boundary is the newest
//! fact a status answer was read as of, which is the one place a mark may reach:
//! the newest fact the record holds is not, because a change that arrives while a
//! caller is reading is not one it read ([`Records::mark_through`]).
//!
//! # What it refuses
//!
//! A mark reads the same three things a status does before it reaches a record,
//! and is refused for the same reasons: Briefing off in this installation
//! ([`Refusal::Disabled`]), no reading for the connection in hand
//! ([`Refusal::Absent`]), and records kept from another connection
//! ([`Refusal::Detached`]). A pane the reading does not list
//! ([`Refusal::Stale`]) and one it lists twice ([`Refusal::Ambiguous`]) are
//! refused unchanged, because two readings of one session identify no single one
//! of them to mark.
//!
//! The refusals a mark adds are about the boundary itself:
//!
//! - [`Refusal::Unreadable`]: the text names no position this client writes, so
//!   nothing here is looked up for it.
//! - [`Refusal::Elsewhere`]: the boundary was issued by another record — another
//!   connection, another window, another app run — so no place in this record is
//!   that one. A pane id, a boot and a connection can all be named again, and a
//!   position counted in another record says nothing about this one.
//! - [`Refusal::Ahead`]: the boundary is later than every fact this window
//!   observed for the session, so it names a fact nobody has seen and there is
//!   nothing to read up to it.
//!
//! # What it never does
//!
//! Nothing here reads a clock: a mark is a position, never a moment, so a clock
//! that steps backwards neither reads a fact early nor expires a marker. Nothing
//! here sends, focuses, attaches to or writes a terminal, asks a daemon, answers
//! a request, closes or hides a row, or persists anything. Marking one interval
//! twice is harmless: the second call answers
//! [`Marked::Unchanged`](spaceport_client::briefing_review::Marked::Unchanged)
//! and moves nothing.

use super::{
    Roster,
    history::Records,
    selection::Selection,
    status::{self, Refusal as StatusRefusal},
};
use spaceport_client::{
    briefing_history::{Marker, Standing},
    briefing_review::Marked,
};
use std::str::FromStr;

/// Marks what the session listed for Herdr pane `pane` showed as of `through`,
/// the boundary a status answer carried, and answers what that did to its
/// marker.
///
/// `enabled` is the caller's reading of its own Briefing entry. `records` is
/// changed only once the reading, the pane and the boundary all stand, so a
/// refusal leaves every record and every marker as they were.
pub(crate) fn mark_of_pane(
    enabled: bool,
    roster: &Roster,
    pane: &str,
    through: &str,
    records: &mut Records,
) -> Result<Marked, Refusal> {
    let boundary = Marker::from_str(through).map_err(|()| Refusal::Unreadable)?;
    status::reported(enabled, roster, records)?;
    let selection = Selection::of_pane(roster, pane).map_err(StatusRefusal::of_selection)?;
    let row = selection
        .drawn(roster)
        .map_err(StatusRefusal::of_selection)?;
    records
        .mark_through(row.session(), boundary)
        .map_err(|standing| match standing {
            Standing::Ahead => Refusal::Ahead,
            // The record placed the boundary before the mark was asked for, so
            // what it could not place is the other record's numbering.
            _ => Refusal::Elsewhere,
        })
}

/// Why this window marked nothing for the session its caller asked about.
///
/// A refusal is a decision, not a fault: the caller asks for a fresh boundary
/// rather than having a nearby one read on its behalf. Its words belong to the
/// caller, which localizes them; this module names only the case.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// The boundary text names no position this client writes. Nothing was
    /// looked up for it.
    Unreadable,
    /// Another record issued the boundary, so no place in this window's record
    /// for the session is that one. The history it was read in is not the one a
    /// mark can reach, however alike the two sessions look.
    Elsewhere,
    /// The boundary is later than every fact this window observed for the
    /// session: a fact nobody has seen yet has nothing to read up to it.
    Ahead,
    /// A reading in hand answers nothing about the session, for the reasons a
    /// status reports none: Briefing off, no reading yet, records kept from
    /// another connection, a reading that does not list the pane, and one that
    /// lists it twice.
    Reading(StatusRefusal),
}

impl From<StatusRefusal> for Refusal {
    fn from(refusal: StatusRefusal) -> Self {
        Self::Reading(refusal)
    }
}
