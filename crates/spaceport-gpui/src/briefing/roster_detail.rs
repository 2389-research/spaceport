// ABOUTME: Draws one prepared Briefing roster beside the detail of the row chosen.
// ABOUTME: Binds every row it hands back to the endpoint that drew it and no other.
//! The roster and the detail of the row a person chose, drawn as one surface:
//! the rows one endpoint's reading holds, and the catch-up the visit opened from
//! one of them prepared, so a person reads a session without the two halves
//! disagreeing about which session is open.
//!
//! Both halves are prepared state — the [`List`] its endpoint prepares from its
//! reading, and the [`Detail`] the window's visit controller holds — so drawing
//! asks no daemon, opens no record, focuses, attaches to or writes no terminal,
//! sends input, answers no request and marks nothing reviewed. A frame names the
//! two owners it is drawn from, the endpoint and the window's visit, and this
//! component reads the rows and the person's choice from those owners rather
//! than from pieces a caller assembles: one endpoint's rows are never drawn
//! beside another endpoint's detail, and no detail is drawn beside a row the
//! reading stopped naming. A detail is drawn only for the reading the visit
//! prepared it from, so another endpoint instance, a connection start the
//! endpoint left and a newer revision are never shown as facts this frame's
//! reading states; replacing the detail with one the reading in hand deserves is
//! the window's own preparation ([`VisitController::refresh`]).
//!
//! # One row, one exact action
//!
//! A row hands a [`RowAction`]: the session that row named, the [`Attachment`]
//! the frame drew it on, and the identity of the endpoint instance whose reading
//! produced it. The action is typed, so a callback cannot hand back a bare index
//! or another window's selection, and it names where the row was drawn because a
//! click reaches the window after the frame it was drawn in. A person can click a
//! row while their endpoint retargets, starts another connection, or is removed
//! and added again under the same catalog id, and [`RowAction::apply`] refuses
//! such an action ([`Refusal::Stale`], [`Refusal::Elsewhere`]) instead of opening
//! a visit in a reading the person never saw, however alike the two readings'
//! rows look. The window asks for a fresh choice, which the next frame draws from
//! the reading it now holds.
//!
//! # What it never does
//!
//! Drawing acknowledges nothing. The detail on screen is the visit's prepared
//! detail, and a frame is neither a display nor a review: a person's mark stays
//! the explicit act it is, so drawing the same frame twice reads nothing and
//! marking twice is harmless. Nothing here chooses a row either — [`RowAction`]
//! carries it and the window applies it to the endpoint and the visit controller
//! it owns — and nothing here decides what a chosen session becomes.

use super::{
    detail::{self, DetailLook},
    history::Detail,
    list::{Chosen, List},
    roster_list::{RosterList, RosterLook},
    selection::{Key, Selection},
    visit,
};
use crate::{
    config::{FontConfig, Theme},
    endpoint::{Endpoint, visit_controller::VisitController},
};
use gpui::{prelude::*, *};
use spaceport_client::{ConnectTarget, briefing_roster::Attachment};
use std::{cell::RefCell, rc::Rc, sync::Arc};

/// One frame's Briefing state, named by the two owners it is drawn from.
///
/// A frame names its endpoint and its window's visit instead of carrying their
/// pieces, so the rows, the link and the attachment this frame draws all come
/// from one reading, and the row action it hands back names that reading's
/// endpoint instance. The detail arrives with the exact row it was prepared for,
/// because the visit holding the two is the owner the component asks. A caller
/// therefore cannot draw one endpoint's rows beside another's detail, nor hand a
/// row back naming a reading that did not draw it.
pub(crate) struct RosterFrame<'a> {
    /// The endpoint whose reading this frame draws: the rows, the attachment they
    /// were read on, and the instance identity every row action names.
    pub(crate) endpoint: &'a Endpoint,
    /// The window's own visit: the row the person chose and the detail prepared
    /// for it, which is the one owner that holds the two together.
    pub(crate) visit: &'a VisitController,
}

/// What the roster and its detail draw with: the app's theme and UI face, the
/// clock this frame words its ages at, and the pending question block drawn
/// inside the chosen row's detail when its chat waits on one.
pub(crate) struct RosterDetailLook<'a> {
    /// The caller's own time, for the rows' ages and the detail's. The list is
    /// prepared from this frame's reading at this time, so one frame words every
    /// age with one clock.
    pub(crate) now_ms: u64,
    pub(crate) theme: &'a Theme,
    pub(crate) ui: &'a FontConfig,
    /// The read-only question already built for the chosen row, or `None` while
    /// its chat waits on no question.
    pub(crate) question: Option<AnyElement>,
}

/// The exact row a person clicked or used, and where the frame drew it.
#[derive(Debug)]
pub(crate) struct RowAction {
    /// The host and counted connection start the frame drew the row on.
    attachment: Attachment<ConnectTarget>,
    /// The endpoint instance whose reading the row came from. Its catalog id
    /// cannot say this: a removed entry's id is reused when it is added again,
    /// and the new instance may hold the same host and counted connection start.
    endpoint: Arc<()>,
    /// The session the row named, kept apart from the place it was drawn at.
    selection: Selection,
}

impl RowAction {
    fn new(attachment: Attachment<ConnectTarget>, endpoint: Arc<()>, selection: Selection) -> Self {
        Self {
            attachment,
            endpoint,
            selection,
        }
    }

    /// The exact session the row named, whatever the roster holds now.
    ///
    /// Only tests read a handed-back row's selection: the window applies the
    /// action whole (#758).
    #[cfg(test)]
    pub(crate) fn selection(&self) -> &Selection {
        &self.selection
    }

    /// Opens the visit of this action's exact row in `endpoint` and prepares its
    /// detail to draw, or refuses and opens no visit.
    ///
    /// The action names where its frame drew the row: the endpoint instance and
    /// the attachment. An action handed to another endpoint — another catalog
    /// entry, or one re-created under the same id, which is the one way its host
    /// and counted connection start can be the ones the frame drew — is
    /// [`Refusal::Elsewhere`], and one whose endpoint retargeted or started
    /// another connection is [`Refusal::Stale`]. Neither chooses, opens or
    /// prepares anything: the reading in hand is not the one the row was drawn
    /// from, so a refusal is a decision rather than a fault — the window states
    /// it and asks for a fresh choice instead of acting on a substitute.
    pub(crate) fn apply(
        self,
        endpoint: &mut Endpoint,
        controller: &mut VisitController,
    ) -> Result<Rc<Detail>, Refusal> {
        // The instance first: a re-created endpoint reuses the catalog id and may
        // hold the very host and counted connection start the frame drew, so the
        // attachment alone would accept its reading as this row's. Its records are
        // not the ones the row was read from, so no visit is opened onto them.
        if !Arc::ptr_eq(&self.endpoint, endpoint.briefing_identity()) {
            return Err(Refusal::Elsewhere);
        }
        if endpoint.briefing_attachment() != &self.attachment {
            return Err(Refusal::Stale);
        }
        controller
            .choose_row(endpoint, self.selection)
            .map_err(Refusal::Visit)
    }
}

/// Why a row action chose nothing.
///
/// A refusal is a decision, not a fault: a window says what changed and asks for
/// a fresh choice rather than acting on a substitute. Its words belong to the
/// window; this module names only the case.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// The endpoint in hand is not the instance the frame drew the row from:
    /// another catalog entry, or one removed and added again, which reuses the id
    /// and may hold the same host and counted connection start. Its records are
    /// not the ones the row was read from, so nothing is chosen and no visit is
    /// opened.
    Elsewhere,
    /// The endpoint reads another attachment than the one the frame drew the row
    /// on: it retargeted or counted another connection start before the click
    /// reached it. Nothing is chosen and no visit is opened.
    Stale,
    /// The endpoint refused the row's visit, for the reason the visit gives.
    /// The window's own pick is the one the controller recorded before it opened
    /// the visit, and it stands: no visit and no detail are prepared for it.
    Visit(visit::Refusal),
}

/// The detail's bounds in the window's pixels, as the last frame laid them
/// out, while a detail was drawn.
type DetailDrawn = Rc<RefCell<Option<Bounds<Pixels>>>>;

/// The roster list and the detail beside it, with the row identity the list
/// keeps between readings.
#[derive(Default)]
pub(crate) struct RosterDetail {
    /// The detail's bounds in the pixels of the frame that drew it, for a
    /// return to find where the detail itself was scrolled.
    detail_drawn: DetailDrawn,
    /// The row identity the list keeps between readings.
    roster_list: RosterList,
}

impl RosterDetail {
    /// Every roster row the last frame laid out: its session's key and its
    /// bounds in the window's pixels, in the order the list drew them.
    pub(crate) fn drawn_rows(&self) -> Vec<(Key, Bounds<Pixels>)> {
        self.roster_list.drawn()
    }

    /// The detail's bounds in the window's pixels as the last frame laid them
    /// out, or `None` while no detail was drawn.
    pub(crate) fn detail_bounds(&self) -> Option<Bounds<Pixels>> {
        *self.detail_drawn.borrow()
    }

    /// Draws `frame`: the rows of its endpoint's reading, and the detail of the
    /// row its visit chose.
    ///
    /// `on_row` receives the exact row a person clicked or pressed Enter or
    /// Space on, as a [`RowAction`] naming the endpoint instance and the
    /// attachment this frame drew it on; the window applies it to the endpoint
    /// and the visit controller it owns, and states a [`Refusal`] as the fresh
    /// choice it asks for. `on_terminal` receives the same action for the
    /// shortcut that opens that row's terminal. `name` is the caller's own word
    /// for a session, from facts this component does not hold.
    pub(crate) fn render<H: 'static>(
        &mut self,
        frame: &RosterFrame<'_>,
        look: RosterDetailLook<'_>,
        name: impl Fn(&Key) -> String + Clone,
        on_row: impl Fn(&mut H, RowAction, &mut Window, &mut Context<H>) + Clone + 'static,
        on_terminal: impl Fn(&mut H, RowAction, &mut Window, &mut Context<H>) + Clone + 'static,
        cx: &mut Context<H>,
    ) -> impl IntoElement {
        let RosterDetailLook {
            now_ms,
            theme,
            ui,
            question,
        } = look;
        // The rows and the attachment they were read on come from one endpoint
        // here, so the action handed back names the reading the row was drawn in
        // rather than one a caller named.
        let list = frame
            .endpoint
            .briefing_list(frame.visit.selection(), now_ms);
        let rows = self.roster_list.render(
            &list,
            &RosterLook { theme, ui },
            name.clone(),
            {
                let attachment = frame.endpoint.briefing_attachment().clone();
                let endpoint = Arc::clone(frame.endpoint.briefing_identity());
                move |host, selection, window, cx| {
                    on_row(
                        host,
                        RowAction::new(attachment.clone(), Arc::clone(&endpoint), selection),
                        window,
                        cx,
                    );
                }
            },
            {
                let attachment = frame.endpoint.briefing_attachment().clone();
                let endpoint = Arc::clone(frame.endpoint.briefing_identity());
                move |host, selection, window, cx| {
                    on_terminal(
                        host,
                        RowAction::new(attachment.clone(), Arc::clone(&endpoint), selection),
                        window,
                        cx,
                    );
                }
            },
            cx,
        );
        // The detail and the exact row it was prepared for, taken together from
        // the one owner that holds them, and only while that visit still stands
        // for this frame's endpoint and reading.
        let chosen_row = frame
            .visit
            .detail(frame.endpoint)
            .zip(frame.visit.selection());
        // The detail of the last frame is gone with it unless this frame draws
        // one, so a return never reads a stale frame's bounds.
        *self.detail_drawn.borrow_mut() = None;
        let detail_drawn = Rc::clone(&self.detail_drawn);
        let mut section = div()
            .on_children_prepainted(move |bounds, _, _| {
                *detail_drawn.borrow_mut() = bounds.get(1).copied();
            })
            .id("briefing-roster-detail")
            .debug_selector(|| "briefing-roster-detail".into())
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(rows);
        // The detail is drawn only while the visit that prepared it still stands
        // for this frame: the endpoint instance that opened it, the attachment it
        // was opened in, and the reading revision it was prepared from. A visit
        // keeps its detail after the endpoint reconnects, after it is removed and
        // added again under the same id, and after a newer reading arrives, and
        // that detail is not drawn here — the window prepares the one the reading
        // in hand deserves (`VisitController::refresh`) — so no catch-up is shown
        // as what the daemon says now beside rows that say something else. A
        // frame whose reading no longer names the row draws no detail either: the
        // list states why no row is the person's instead, so no catch-up is
        // shown against a roster that no longer holds its row. A frame with no
        // reading draws no detail either, because the reading is what says
        // whether its facts are current or retained.
        if let List::Read { chosen, link, .. } = &list
            && matches!(chosen, Chosen::Row)
            && let Some((prepared, selection)) = chosen_row
        {
            let detail_look = DetailLook {
                link: *link,
                theme,
                ui,
            };
            section = section.child(detail::render(
                prepared,
                &detail_look,
                &name(selection.key()),
                now_ms,
                question,
            ));
        }
        section
    }
}
