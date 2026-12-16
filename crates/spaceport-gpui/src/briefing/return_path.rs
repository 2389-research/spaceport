// ABOUTME: Keeps the visit a desktop person left for a terminal, for their return.
// ABOUTME: Holds session keys, one generation and two scroll offsets, never text or cells.
//! What a desktop visit had when its person left it for a terminal, kept in
//! memory until they come back.
//!
//! Briefing shows one selected row, the list's reading position and a detail of
//! what changed for the session that row names. Opening that session's terminal
//! leaves all three behind, and the return should put them back where they
//! were. What still holds of a visit is the client's own decision
//! ([`VisitReturn::restore`]): another host, daemon boot or connection
//! generation, a session replaced in its pane, and two readings that conflict
//! each take every part away rather than carrying it to a neighbouring row.
//! This module keeps that record between the leave and the return, and adds the
//! one position the client's record does not carry: the whole rows the detail
//! itself had scrolled past.
//!
//! The record lives only in memory, so a restart loses it. It holds no terminal
//! cells and no text: the person's unsent text stays in the caller's own input
//! field, and the record names only the conversation it was written for. A
//! returned `draft` is a row the text may stay beside while its own conversation
//! is still there; it is never permission to send, because the input path
//! revalidates the live target immediately before anything leaves. The parts are
//! resolved one by one, so a kept selection never pulls a draft with it.
//!
//! A return is answered once: the record is spent when it is read, so coming
//! back a second time cannot offer the same unsent text to a row that by then
//! shows something else. A later leave replaces the visit left before it,
//! because one terminal visit is open at a time. Nothing here substitutes a
//! part that did not resolve with a default of its own, and nothing here
//! queues, focuses, navigates or sends.

use spaceport_client::{
    briefing_return::{Restored, VisitReturn},
    session_key::{ConnectionGeneration, SessionKey},
};

/// The window's return from the visit it left for a terminal.
pub(crate) struct ReturnPath<H, T, C> {
    /// The visit waiting for its return. `None` until one is left, and again
    /// once it is read.
    pending: Option<Pending<H, T, C>>,
}

impl<H, T, C> Default for ReturnPath<H, T, C> {
    /// A path with no visit waiting: Briefing is showing.
    fn default() -> Self {
        Self { pending: None }
    }
}

impl<H, T, C> ReturnPath<H, T, C> {
    /// Keeps `visit`, and the whole rows its detail had scrolled past, for the
    /// person's return. A later leave replaces the one before it.
    pub(crate) fn leave(&mut self, visit: VisitReturn<H, T, C>, detail: u32) {
        self.pending = Some(Pending { detail, visit });
    }
}

impl<H, T, C> ReturnPath<H, T, C>
where
    H: PartialEq,
    T: PartialEq,
    C: PartialEq,
{
    /// Puts back what `live` still keeps of the waiting visit, read in `now`'s
    /// connection generation, and spends the record. `None` when no visit was
    /// left, so a return never guesses one.
    ///
    /// `live` is the caller's current list: one reading per row, in the order
    /// it would show them. Every row in the answer is an index into it.
    ///
    /// The detail's offset is a place inside the selected row's own detail, so
    /// it comes back only with that row. When the row is gone the offset is
    /// unset rather than moved to whatever row is shown in its place.
    pub(crate) fn restore(
        &mut self,
        live: &[SessionKey<H, T, C>],
        now: ConnectionGeneration,
    ) -> Option<Returned> {
        let pending = self.pending.take()?;
        let restored = pending.visit.restore(live, now);
        Some(Returned {
            detail: restored.selection.map(|_| pending.detail),
            restored,
        })
    }
}

/// One visit waiting for its return, and where its detail was reading.
struct Pending<H, T, C> {
    /// Whole rows the detail of the selected row had scrolled past its start.
    detail: u32,
    visit: VisitReturn<H, T, C>,
}

/// What a return puts back, every row named by an index into the caller's own
/// list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Returned {
    /// The whole rows the detail of the returned selection had scrolled past,
    /// set only while that selection comes back. A caller clamps it to the
    /// row's own height.
    pub(crate) detail: Option<u32>,
    /// The client's resolution: the session, the selection, the list's reading
    /// position and the row the unsent text may stay beside, each set only
    /// where it still holds.
    pub(crate) restored: Restored,
}

#[cfg(test)]
mod tests;
