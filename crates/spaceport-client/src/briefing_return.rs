// ABOUTME: Keeps a left visit's selection, reading position and draft target in memory.
// ABOUTME: Restores each on its own row and refuses one whose session was replaced.
//! What a person had in a visit, kept for their return, and nothing more.
//!
//! Returning to Briefing should put someone back where they left: the row they
//! had selected, where the list was reading, and the conversation their unsent
//! text belonged to. All three are recorded by identity rather than by
//! position, because the list is ordered by what changed and is expected to
//! move while they are away. A row that has moved is still the row; a session
//! that was replaced is not.
//!
//! The record lives only in memory. It holds no terminal cells and no draft
//! text — the text stays in the caller's own input field — and it is never
//! written anywhere, so a restart loses it. Nothing here queues, replays,
//! focuses or sends, and restoring a part says only where the person was. In
//! particular a restored draft target is not permission to type or deliver the
//! text it belongs to: that decision stays with the caller's input path, which
//! revalidates the live target immediately before anything leaves. Each part is
//! kept apart from the others for the same reason — a kept selection can never
//! pull a draft with it.
//!
//! A draft target requires [`Match::Conversation`]. Selection and scroll position
//! can also return to an unchanged pane-only row. Each part must resolve to a
//! single live row, never the first of several conflicting readings. Another
//! host, a rebooted daemon, a conversation that moved to another pane, a new
//! conversation in the same pane, and another connection generation all leave
//! the part unset rather than carrying it to whatever row is nearest. A
//! conversation with no pane of its own comes back the same way when it is
//! unchanged; it simply has no terminal for the caller to open.
//!
//! These are the decisions the session-key journeys in
//! `docs/briefing-fixtures` (#722) record, read against the design in
//! `docs/briefing-design.md` (#698).

use crate::session_key::{ConnectionGeneration, Match, SessionKey};

/// A place in a list: one row, and the whole rows the list had scrolled past
/// that row's start.
///
/// The row is named by whatever identifies it: a recorded [`SessionKey`] when
/// the person leaves, or the index it was found at when their return resolves.
/// The offset travels with the row because an offset on its own says nothing
/// about where the person was reading; a caller clamps it to the row's own
/// height and drops it with the row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListAnchor<R> {
    row: R,
    offset: u32,
}

impl<R> ListAnchor<R> {
    pub fn new(row: R, offset: u32) -> Self {
        Self { row, offset }
    }

    pub fn row(&self) -> &R {
        &self.row
    }

    pub fn offset(&self) -> u32 {
        self.offset
    }
}

/// One visit a person left, kept so their return can restore it.
///
/// The caller builds it when the visit ends — an explicit leave or the visit
/// being evicted — from what it observed at that moment, and keeps it for as
/// long as its own leave lasts. Only the parts the caller actually observed are
/// set, so a visit that recorded nothing beyond the conversation restores
/// nothing beyond the conversation instead of guessing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VisitReturn<H, T, C> {
    anchor: Option<ListAnchor<SessionKey<H, T, C>>>,
    draft: Option<SessionKey<H, T, C>>,
    read: ConnectionGeneration,
    selection: Option<SessionKey<H, T, C>>,
    session: SessionKey<H, T, C>,
}

impl<H, T, C> VisitReturn<H, T, C> {
    /// A visit to `session`, recorded while `read` was the connection
    /// generation the caller was reading in.
    pub fn new(session: SessionKey<H, T, C>, read: ConnectionGeneration) -> Self {
        Self {
            anchor: None,
            draft: None,
            read,
            selection: None,
            session,
        }
    }

    /// The row the list had selected, named by the session it held.
    pub fn with_selection(mut self, row: SessionKey<H, T, C>) -> Self {
        self.selection = Some(row);
        self
    }

    /// Where the list was reading.
    pub fn with_anchor(mut self, anchor: ListAnchor<SessionKey<H, T, C>>) -> Self {
        self.anchor = Some(anchor);
        self
    }

    /// The conversation the person's unsent text belonged to. The text itself
    /// belongs to the caller; this names only where it was written.
    pub fn with_draft(mut self, conversation: SessionKey<H, T, C>) -> Self {
        self.draft = Some(conversation);
        self
    }

    /// The conversation the person was reading when they left.
    pub fn session(&self) -> &SessionKey<H, T, C> {
        &self.session
    }
}

impl<H, T, C> VisitReturn<H, T, C>
where
    H: PartialEq,
    T: PartialEq,
    C: PartialEq,
{
    /// What `live` still keeps of this visit, in `now`'s generation.
    ///
    /// `live` is the caller's current list: one reading per row, in the order
    /// it would show them. Ambiguous rows and replaced identities restore no
    /// selection, scroll position or draft. Restoring changes nothing, so asking twice
    /// answers the same, and a record made in one generation never passes as a
    /// reading of another.
    ///
    /// The caller uses those indices against its own rows: it selects
    /// `Restored::selection`, scrolls to `Restored::anchor`, keeps unsent text
    /// only where `Restored::draft` points, and opens a terminal only for
    /// `Restored::session`, where that row's live place still exists. None of
    /// that is delivery: this record holds no text and never sends any.
    pub fn restore(&self, live: &[SessionKey<H, T, C>], now: ConnectionGeneration) -> Restored {
        let (session, agreement) = self.agreement(&self.session, live, now);
        Restored {
            agreement,
            anchor: self.anchor.as_ref().and_then(|anchor| {
                let row = self.row_naming(anchor.row(), live, now)?;
                Some(ListAnchor::new(row, anchor.offset()))
            }),
            draft: self
                .draft
                .as_ref()
                .filter(|row| row.conversation().is_some())
                .and_then(|row| self.row_naming(row, live, now)),
            selection: self
                .selection
                .as_ref()
                .and_then(|row| self.row_naming(row, live, now)),
            session,
        }
    }

    /// Reject conflicting mappings even if one candidate matches exactly.
    fn agreement(
        &self,
        recorded: &SessionKey<H, T, C>,
        live: &[SessionKey<H, T, C>],
        now: ConnectionGeneration,
    ) -> (Option<usize>, Match) {
        let mut matches = live.iter().enumerate().filter_map(|(index, fresh)| {
            let agreement = recorded.revalidate(self.read, fresh, now);
            (agreement != Match::Stale).then_some((Some(index), agreement))
        });
        match (matches.next(), matches.next()) {
            (Some(found), None) => found,
            _ => (None, Match::Stale),
        }
    }

    /// The unique unchanged row, including one with no provider identity.
    fn row_naming(
        &self,
        recorded: &SessionKey<H, T, C>,
        live: &[SessionKey<H, T, C>],
        now: ConnectionGeneration,
    ) -> Option<usize> {
        let (index, _) = self.agreement(recorded, live, now);
        index.filter(|&i| &live[i] == recorded)
    }
}

/// What a fresh list keeps of a recorded visit.
///
/// Every index names a row of the list [`VisitReturn::restore`] was given, so
/// the caller's own order decides where a restored part sits. The parts are
/// resolved independently: one that was replaced stays unset even when another
/// survived, and a restored draft targets its own conversation rather than the
/// row the list has selected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Restored {
    /// How far the live reading still agrees with the recorded session.
    pub agreement: Match,
    /// Where the list was reading.
    pub anchor: Option<ListAnchor<usize>>,
    /// The row the unsent text belongs to. It is a target, not permission to
    /// send: no part of this record authorizes typing or delivery.
    pub draft: Option<usize>,
    /// The row to select.
    pub selection: Option<usize>,
    /// The row that is the recorded session again. With [`Match::Terminal`] it
    /// is only the recorded place, because its conversation was replaced; the
    /// caller may open that terminal and nothing more. A conversation with no
    /// pane has no place to open, whatever its agreement.
    pub session: Option<usize>,
}
