// ABOUTME: Keeps the visit a desktop person left for a terminal, for their return.
// ABOUTME: Restores the chosen row, its detail's offset and the list's reading position.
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
//! one position the client's record does not carry: where the desktop surface's
//! detail had scrolled.
//!
//! # What the desktop surface observes
//!
//! The surface draws the roster rows and the chosen row's detail in one scroll
//! column, so its reading position is one place. [`Reading::observe`] turns the
//! last frame's row bounds, detail bounds and viewport top into that place: the
//! roster row the viewport top was in and the whole pixels the list had
//! scrolled past that row's start, or the whole pixels the detail had scrolled
//! past its own start. [`Spot::offset_in`] puts that place back over the
//! restored frame's layout, by the row's live place rather than by the old
//! offset, so a list that moved while the person was away still shows the same
//! row at the same place.
//!
//! The record lives only in memory, so a restart loses it. It holds no terminal
//! cells and no text: the person's unsent text stays in the caller's own input
//! field, and the record names only the conversation it was written for. A
//! returned `draft` is a row the text may stay beside while its own conversation
//! is still there; it is never permission to send, because the input path
//! revalidates the live target immediately before anything leaves. The parts
//! are resolved one by one, so a kept selection never pulls a draft with it.
//! The desktop window keeps no unsent terminal input for a pane, and its Herdr 1
//! rows name no provider conversation, so this window records no draft at all.
//!
//! A return is answered once: the record is spent when it is read, so coming
//! back a second time cannot offer the same unsent text to a row that by then
//! shows something else. A later leave replaces the visit left before it,
//! because one terminal visit is open at a time. Nothing here substitutes a
//! part that did not resolve with a default of its own, and nothing here queues,
//! focuses, navigates or sends.

use super::{Unnamed, selection::Key};
use gpui::{Bounds, Pixels, Point, px};
use spaceport_client::{
    ConnectTarget,
    briefing_return::{ListAnchor, Restored, VisitReturn},
    session_key::{ConnectionGeneration, SessionKey},
};

/// The visit the desktop window leaves for one terminal. A Herdr 1 row names no
/// herdr-core terminal and no provider conversation, so both are [`Unnamed`].
pub(crate) type DesktopVisit = VisitReturn<ConnectTarget, Unnamed, Unnamed>;

/// The desktop window's return path: the visit it left for a terminal, read
/// back once when its person returns to Briefing.
pub(crate) type DesktopReturn = ReturnPath<ConnectTarget, Unnamed, Unnamed>;

/// The window's return from the visit it left for a terminal.
pub(crate) struct ReturnPath<H, T, C> {
    /// The visit waiting for its return. `None` until one is left, and again
    /// once it is read or spent.
    pending: Option<Pending<H, T, C>>,
}

impl<H, T, C> Default for ReturnPath<H, T, C> {
    /// A path with no visit waiting: Briefing is showing.
    fn default() -> Self {
        Self { pending: None }
    }
}

impl<H, T, C> ReturnPath<H, T, C> {
    /// Keeps `visit`, and the whole pixels its detail had scrolled past its
    /// start while the person was reading inside the detail, for the person's
    /// return. `None` leaves a person who was reading the roster rows or above
    /// them. A later leave replaces the one before it.
    pub(crate) fn leave(&mut self, visit: VisitReturn<H, T, C>, detail: Option<u32>) {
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
            detail: restored.selection.and(pending.detail),
            restored,
        })
    }
}

/// One visit waiting for its return, and where its detail was reading.
struct Pending<H, T, C> {
    /// Whole pixels the detail of the selected row had scrolled past its start,
    /// while the viewport top was inside the detail; `None` while the person
    /// was reading the roster rows or above them.
    detail: Option<u32>,
    visit: VisitReturn<H, T, C>,
}

/// What a return puts back, every row named by an index into the caller's own
/// list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Returned {
    /// The whole pixels the detail of the returned selection had scrolled past
    /// its start, set only while that selection comes back and the visit was
    /// left reading inside the detail (zero is the detail's own start). A
    /// caller clamps it to the detail's height.
    pub(crate) detail: Option<u32>,
    /// The client's resolution: the session, the selection, the list's reading
    /// position and the row the unsent text may stay beside, each set only
    /// where it still holds.
    pub(crate) restored: Restored,
}

/// Where the desktop surface was reading, in its own whole pixels.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Reading {
    /// The roster row the top of the scroll viewport was in, and the whole
    /// pixels the list had scrolled past that row's start; `None` while the top
    /// is above the first row or the reading is inside the detail.
    row: Option<RowReading>,
    /// Whole pixels the detail had scrolled past its start, while the viewport
    /// top is inside the detail (zero is the detail's own start); `None` while
    /// the top is above the rows or reading the rows.
    detail: Option<u32>,
}

/// The roster row a scroll viewport's top was in.
#[derive(Clone, Debug, PartialEq, Eq)]
struct RowReading {
    /// The session the row names.
    key: Key,
    /// Whole pixels the list had scrolled past the row's start.
    past: u32,
}

impl Reading {
    /// The place the open surface was reading: `viewport_top` is the top of its
    /// scroll viewport, `rows` every roster row's key and window bounds as the
    /// last frame laid them out, and `detail` the detail's window bounds while
    /// one is drawn.
    pub(crate) fn observe(
        viewport_top: Pixels,
        rows: &[(Key, Bounds<Pixels>)],
        detail: Option<Bounds<Pixels>>,
    ) -> Self {
        if let Some(detail) = detail
            && viewport_top >= detail.top()
        {
            return Self {
                detail: Some(whole(viewport_top - detail.top()).min(whole(detail.size.height))),
                row: None,
            };
        }
        // A viewport top above the first row is the list at its start, which
        // names no row: the page's own top is where the return puts it back.
        let Some((key, bounds)) = rows
            .iter()
            .rev()
            .find(|(_, bounds)| bounds.top() <= viewport_top)
        else {
            return Self::default();
        };
        Self {
            detail: None,
            row: Some(RowReading {
                key: key.clone(),
                past: whole(viewport_top - bounds.top()).min(whole(bounds.size.height)),
            }),
        }
    }

    /// Whole pixels the detail had scrolled past its start, for the leave, or
    /// `None` while the person was reading the roster rows or above them.
    pub(crate) fn detail(&self) -> Option<u32> {
        self.detail
    }

    /// The visit record of `session` left in `generation` with this reading as
    /// its list anchor. No draft is named: the desktop window keeps no unsent
    /// terminal input and its rows name no provider conversation.
    pub(crate) fn visit(&self, session: Key, generation: ConnectionGeneration) -> DesktopVisit {
        let mut visit = DesktopVisit::new(session.clone(), generation).with_selection(session);
        if let Some(row) = &self.row {
            visit = visit.with_anchor(ListAnchor::new(row.key.clone(), row.past));
        }
        visit
    }
}

/// Where a returned visit puts the desktop surface's reading back, named by the
/// identity it was left at rather than by an offset.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Spot {
    /// The roster row `key`, with the viewport top `past` whole pixels past its
    /// start.
    Row { key: Key, past: u32 },
    /// The detail, with the viewport top `past` whole pixels past its start;
    /// zero is the detail's own start.
    Detail { past: u32 },
}

impl Spot {
    /// The scroll offset that puts this spot back over the bounds a frame laid
    /// out, or `None` when what it names is not among them.
    ///
    /// `offset` is the surface's scroll offset when those bounds were laid out,
    /// `viewport` its scroll viewport's own bounds, and `max` the furthest it
    /// may scroll. The place is kept relative to the viewport's top rather than
    /// by the old offset, so a list that moved while the person was away shows
    /// the same row at the same place.
    pub(crate) fn offset_in(
        &self,
        offset: Point<Pixels>,
        viewport: Bounds<Pixels>,
        rows: &[(Key, Bounds<Pixels>)],
        detail: Option<Bounds<Pixels>>,
        max: Point<Pixels>,
    ) -> Option<Point<Pixels>> {
        let (bounds, past) = match self {
            Self::Row { key, past } => (rows.iter().find(|(each, _)| each == key)?.1, *past),
            Self::Detail { past } => (detail?, *past),
        };
        let wanted = offset.y + (viewport.top() - px(past as f32) - bounds.top());
        Some(Point {
            x: offset.x,
            y: wanted.clamp(-max.y, px(0.)),
        })
    }
}

/// Whole pixels of an offset or height: never negative and rounded to the
/// nearest pixel, so a recorded place is one whole number.
fn whole(pixels: Pixels) -> u32 {
    f32::from(pixels).max(0.).round() as u32
}

#[cfg(test)]
mod tests;
