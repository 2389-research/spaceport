// ABOUTME: Draws the open Briefing roster with the chosen row's detail.
// ABOUTME: Opens it for a chosen agent's stable key and leaves only for its pane.
//! The Briefing surface one window shows while a person reads the roster: one
//! endpoint's reading drawn as the rows they choose a session from, with each
//! row's observation age, the detail prepared for the chosen row, and the one
//! explicit step from that row to its existing terminal.
//!
//! It is opened from an agent row of the sidebar when the saved entry choice
//! asks for Briefing, and only while this build draws it
//! ([`BRIEFING_DRAWN`](crate::agent_entry::BRIEFING_DRAWN)). Opening it keeps
//! the session the person picked by its stable key
//! ([`Selection::of_pane`](crate::briefing::selection::Selection::of_pane)),
//! opens that session's visit and prepares its detail, replacing no view and
//! asking no daemon: the sidebar stays the agent list, so the roster is not
//! repeated as a second permanent list and the window gains no second home.
//! Escape or the close control returns to the terminal the surface covered, with
//! no focus request.
//!
//! Picking a roster row opens that exact session's visit and prepares its detail
//! and nothing else; it never opens its terminal, so a keyboard user can move
//! among rows without leaving Briefing. The Terminal control is the one separate
//! target: it resolves the selected key against the reading in hand
//! ([`Endpoint::briefing_open_selection`](crate::endpoint::Endpoint::briefing_open_selection)),
//! refuses a key the reading no longer names exactly once, and dispatches the
//! verified pane through the window's existing navigation
//! ([`SpaceportWindow::navigate_endpoint`](crate::SpaceportWindow::navigate_endpoint)).
//! The same target has one shortcut chord
//! ([`keys::OPEN_TERMINAL`](super::keys::OPEN_TERMINAL)): pressed on a focused
//! row it chooses that exact row and opens its pane, and pressed from the detail
//! or anywhere else in the surface it opens the chosen row's pane. A refused
//! open stays in Briefing and states why, as the Terminal control does.
//! The detail is the prepared catch-up of that row: what changed since the last
//! check and every stretch this client cannot account for, drawn by the roster
//! detail component without asking a daemon or marking anything.
//!
//! # Leaving for the terminal and coming back
//!
//! Opening the chosen row's terminal drops this surface for the terminal it
//! opens. What the person left is kept in the window's return record
//! ([`super::return_path`]): the chosen row by its stable key, the connection
//! generation it was read in, the list's reading position (the row at the top of
//! the scroll and the pixels past its start) and the pixels the detail had
//! scrolled. No text, cells or input are kept; the window holds no unsent
//! terminal input for a pane, and its Herdr 1 rows name no conversation, so no
//! draft is recorded. The next Briefing open reads the record once: a part the
//! live reading still keeps comes back by its stable key — a same-named
//! neighbour's row never substitutes for the session left — and another
//! connection generation, host or daemon boot resolves nothing, so the clicked
//! row seeds a fresh visit instead. Escape and the close control come back to
//! the terminal the surface covered without recording a visit.
//!
//! **Mark reviewed** is the one control that advances a review marker. It
//! acknowledges only the detail on display and marks what that detail showed
//! ([`VisitController::review`]), so a change that arrived after it stays unread
//! and no other row's marker moves. Opening, choosing, drawing, closing and
//! returning touch no marker; a mark made in one session is the record the next
//! detail of that session reads. Nothing here focuses a pane without the
//! explicit Terminal act, writes terminal input, replays a command or spawns a
//! process.

mod workspace;

use super::{
    keys,
    list::{Chosen, List},
    open::Refusal as OpenRefusal,
    return_path::{DesktopVisit, Reading, Returned, Spot},
    roster_detail::{
        Refusal as RowRefusal, RosterDetail, RosterDetailLook, RosterFrame, RowAction,
    },
    roster_list::refusal_text as selection_refusal_text,
    selection::{Key, Selection},
    visit::Refusal as VisitRefusal,
};
use crate::{
    NavigationTarget, SpaceportWindow,
    config::{FontConfig, Theme, corners},
    endpoint::{Endpoint, visit_controller::VisitController},
    fonts::StyledFont,
    i18n::fl,
};
use gpui::{prelude::*, *};
use spaceport_client::{briefing_review::Marked, session_key::ConnectionGeneration};

/// What the last laid-out frame drew: every roster row's key and bounds, and
/// the detail's bounds while one was drawn.
#[cfg(test)]
type DrawnFrame = (Vec<(Key, Bounds<Pixels>)>, Option<Bounds<Pixels>>);

/// The Briefing surface one window has open: the endpoint whose roster it
/// draws, the one visit and selection its controller owns, and the list identity
/// its rows keep.
pub(crate) struct BriefingSurface {
    workspace: Option<workspace::Scope>,
    /// The catalog ID of the endpoint whose reading this surface draws.
    endpoint: String,
    /// The scroll position of the roster and detail column, kept so a leave
    /// can observe the reading position and a return can put it back.
    scroll: ScrollHandle,
    /// Where a return that came back with a reading position puts the scroll,
    /// once the frame that drew the returned row has laid its rows out.
    restored: Option<Spot>,
    /// Whether the frame that drew the restored row has been laid out, so the
    /// next frame has the bounds the restored position settles over.
    restored_drawn: bool,
    /// The one selection owner: the visit opened for the chosen row and the
    /// detail prepared from the reading in hand. `None` until the visit opens,
    /// and the pick stays here even when the reading stops naming its row.
    visit: VisitController,
    /// The combined roster and detail surface, with the row identity the list
    /// keeps between frames.
    roster: RosterDetail,
    /// What holds the keyboard while Briefing covers the terminal, so the
    /// window's own keys reach this surface and not the hidden pane.
    focus: FocusHandle,
    /// What the last act of this surface states beside its rows: a refused
    /// Terminal, a refused row, a refused review or what a review did.
    notice: Option<Notice>,
    /// The clock a test draws ages at, so no row reads the wall clock.
    #[cfg(test)]
    clock_ms: Option<u64>,
}

/// What the open surface states beside the chosen row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Notice {
    /// The verified open refused the selected row for the reason it gives.
    Refused(OpenRefusal),
    /// The window could not ask its host to focus the pane now, as while a
    /// dialog owns the window or the host could not be selected.
    Blocked,
    /// A row action this window applied was refused, so it chose nothing.
    Row(RowRefusal),
    /// The explicit review was refused, so no marker moved: no detail is on
    /// display to mark, or the reading no longer names the chosen row.
    Review(VisitRefusal),
    /// The explicit review returned what it did to the selected session's mark.
    Reviewed(Marked),
    /// The visit was opened in a connection the endpoint has since left, so its
    /// detail is not drawn as this reading's answer.
    ConnectionChanged,
    /// The visit was opened in an endpoint instance the catalog has replaced,
    /// so its detail is not drawn beside this instance's rows.
    DeviceReplaced,
}

impl BriefingSurface {
    fn root(
        &self,
        endpoint: &Endpoint,
        theme: &Theme,
        ui: &FontConfig,
        cx: &mut Context<SpaceportWindow>,
    ) -> Stateful<Div> {
        div()
            .id("briefing-surface")
            .debug_selector(|| "briefing-surface".into())
            .track_focus(&self.focus)
            .role(Role::Group)
            .aria_label(fl!("briefing-surface-label", host = endpoint.label.clone()))
            .on_key_down(cx.listener(SpaceportWindow::briefing_surface_key))
            .size_full()
            .flex()
            .flex_col()
            .min_h_0()
            .min_w_0()
            .bg(rgb(theme.background))
            .text_font(ui)
            .text_size(px(ui.size))
            .text_color(rgb(theme.foreground))
    }

    /// The surface for `endpoint`, holding no selection until one is chosen.
    fn new(endpoint: String, focus: FocusHandle) -> Self {
        Self {
            endpoint,
            workspace: None,
            scroll: ScrollHandle::new(),
            restored: None,
            restored_drawn: false,
            visit: VisitController::default(),
            roster: RosterDetail::default(),
            focus,
            notice: None,
            #[cfg(test)]
            clock_ms: None,
        }
    }

    /// The time this surface words its rows' ages at.
    fn now_ms(&self) -> u64 {
        #[cfg(test)]
        if let Some(ms) = self.clock_ms {
            return ms;
        }
        spaceport_client::agent_idle::now_ms()
    }

    /// Prepares the visit's detail from the reading `endpoint` holds now and
    /// acknowledges the detail this frame draws as the one on display.
    ///
    /// A newer reading prepares its own detail without opening the visit again
    /// or marking anything; a refused preparation states why the detail of the
    /// reading before is no longer drawn.
    fn show_detail(&mut self, endpoint: &Endpoint) {
        let selected = self.visit.selection().is_some();
        if selected && self.visit.detail(endpoint).is_none() {
            match self.visit.refresh(endpoint) {
                Ok(()) => {}
                Err(VisitRefusal::Detached) => self.notice = Some(Notice::ConnectionChanged),
                Err(VisitRefusal::Elsewhere) => self.notice = Some(Notice::DeviceReplaced),
                Err(_) => {}
            }
        }
        // The detail this frame draws is the one acknowledged as on display, so
        // an explicit review reaches only what the person saw. Acknowledging is
        // not marking: the review stays the person's own act.
        if let Some(detail) = self.visit.detail(endpoint).cloned() {
            let _ = self.visit.display(endpoint, &detail);
        }
    }

    /// The visit this surface's person leaves for its terminal and, while they
    /// were reading inside the detail, the whole pixels it had scrolled past
    /// its start; `None` while no row is chosen.
    ///
    /// The reading position comes from the last frame this surface laid out:
    /// its rows, its detail and its scroll viewport. A surface no frame has laid
    /// out yet records the chosen row alone, so a return still puts the row
    /// back.
    fn leaving(&self, generation: ConnectionGeneration) -> Option<(DesktopVisit, Option<u32>)> {
        let selection = self.visit.selection()?;
        let reading = Reading::observe(
            self.scroll.bounds().top(),
            &self.roster.drawn_rows(),
            self.roster.detail_bounds(),
        );
        Some((
            reading.visit(selection.key().clone(), generation),
            reading.detail(),
        ))
    }

    /// Puts the reading position a return came back with into the scroll, once
    /// the frame that drew the returned row has laid its rows out.
    ///
    /// The frame that restores a row has no bounds of its own yet, so this
    /// waits one frame for it and asks for that frame. The next frame settles
    /// over the bounds the restored frame laid out and spends the spot; a place
    /// the restored frame did not lay out is dropped rather than guessed at.
    fn settle_restored(&mut self, cx: &mut Context<SpaceportWindow>) {
        if self.restored.is_none() {
            return;
        }
        if !self.restored_drawn {
            self.restored_drawn = true;
            cx.notify();
            return;
        }
        if let Some(spot) = self.restored.take()
            && let Some(offset) = spot.offset_in(
                self.scroll.offset(),
                self.scroll.bounds(),
                &self.roster.drawn_rows(),
                self.roster.detail_bounds(),
                self.scroll.max_offset(),
            )
        {
            self.scroll.set_offset(offset);
        }
    }

    /// The scroll position of the open surface, for a test to move the reading
    /// position a return restores.
    #[cfg(test)]
    pub(crate) fn scroll_for_test(&self) -> ScrollHandle {
        self.scroll.clone()
    }

    /// The rows and the detail the last frame laid out, for a test to read the
    /// reading position a return restores.
    #[cfg(test)]
    pub(crate) fn drawn_for_test(&self) -> DrawnFrame {
        (self.roster.drawn_rows(), self.roster.detail_bounds())
    }
}

/// The row and reading position a returned visit puts back, or `None` while its
/// chosen row did not come back.
///
/// `returned` is the return path's answer and `live` the reading's rows in
/// order; the row is an index into `live`. A detail offset the visit was left
/// with says the person was reading inside the detail (zero is the detail's own
/// start), so it comes back instead of the list anchor; a leave that recorded
/// no detail offset puts the list anchor back.
fn restored_reading(returned: Option<&Returned>, live: &[Key]) -> Option<(usize, Option<Spot>)> {
    let returned = returned?;
    let row = returned.restored.selection?;
    if let Some(past) = returned.detail {
        return Some((row, Some(Spot::Detail { past })));
    }
    let anchor = returned.restored.anchor.and_then(|anchor| {
        Some(Spot::Row {
            key: live.get(*anchor.row())?.clone(),
            past: anchor.offset(),
        })
    });
    Some((row, anchor))
}

impl SpaceportWindow {
    /// Opens the Briefing surface for the agent Herdr pane `pane` of `endpoint`,
    /// selecting that session by its stable key and opening its visit when this
    /// endpoint's reading names it.
    ///
    /// Opening is a read: the endpoint is neither focused nor reconnected, no
    /// snapshot is taken, no terminal input is written and no navigation is
    /// queued. A pane the reading does not name exactly once leaves the surface
    /// with no selection, so the roster states what the reading holds instead of
    /// choosing a substitute row.
    pub(crate) fn open_briefing(
        &mut self,
        endpoint: &str,
        pane: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // A dialog owns the window's attention, so no surface opens under it.
        if self.menu.page.is_some() {
            return;
        }
        let focus = self.prepare_briefing(endpoint, pane, cx);
        // The surface takes the keyboard from every chrome region, so its own
        // keys move among its rows and close it instead of the sidebar's.
        self.chrome_region = None;
        if let Some(focus) = focus {
            window.focus(&focus, cx);
        }
        cx.notify();
    }

    /// Opens the Briefing surface for the agent Herdr pane `pane` of `endpoint`
    /// without moving the keyboard, and answers the focus handle it draws with.
    fn prepare_briefing(
        &mut self,
        endpoint: &str,
        pane: &str,
        cx: &mut Context<Self>,
    ) -> Option<FocusHandle> {
        let Self {
            briefing_return,
            briefing_surface,
            endpoints,
            ..
        } = self;
        let index = endpoints.iter().position(|each| each.id == endpoint)?;
        let reuse = briefing_surface
            .as_ref()
            .is_some_and(|surface| surface.workspace.is_none() && surface.endpoint == endpoint);
        if !reuse {
            *briefing_surface = Some(BriefingSurface::new(endpoint.to_owned(), cx.focus_handle()));
        }
        let surface = briefing_surface.as_mut()?;
        surface.notice = None;
        // Opening for another row is a fresh visit: the prior visit, its
        // prepared detail and its display stand only for the row they were
        // opened on.
        surface.visit = VisitController::default();
        surface.restored = None;
        surface.restored_drawn = false;
        let clicked = endpoints[index].briefing_selection(pane);
        let live = endpoints[index].briefing_keys();
        // A visit left for a terminal comes back on the next Briefing open,
        // read by its stable key against the live reading; a part the reading
        // no longer keeps is withheld, and the clicked row seeds the visit
        // instead. The record is spent by the read.
        let returned =
            briefing_return.restore(&live, endpoints[index].briefing_attachment().generation());
        if let Some((row, spot)) = restored_reading(returned.as_ref(), &live) {
            let selection = Selection::new(live[row].clone());
            // A row this window cannot open keeps its notice and takes no
            // reading position with it; the visit was not restored.
            if surface
                .visit
                .choose_row(&mut endpoints[index], selection)
                .is_ok()
            {
                surface.restored = spot;
            }
        } else if let Ok(selection) = clicked {
            let _ = surface.visit.choose_row(&mut endpoints[index], selection);
        }
        Some(surface.focus.clone())
    }

    /// Opens the Briefing surface for a native capture fixture, without moving
    /// the window's keyboard.
    #[cfg(all(feature = "integration-test", target_os = "macos"))]
    pub(crate) fn open_briefing_for_capture(
        &mut self,
        endpoint: &str,
        pane: &str,
        cx: &mut Context<Self>,
    ) {
        let _ = self.prepare_briefing(endpoint, pane, cx);
        self.chrome_region = None;
        cx.notify();
    }

    /// Applies the exact row the roster surface handed back to the endpoint and
    /// visit this window owns, stating a refusal instead of acting on a
    /// substitute, and answers whether the row is the visit's chosen one now.
    fn apply_briefing_row(&mut self, action: RowAction, cx: &mut Context<Self>) -> bool {
        let Self {
            briefing_surface,
            endpoints,
            ..
        } = self;
        let Some(surface) = briefing_surface.as_mut() else {
            return false;
        };
        let Some(index) = endpoints
            .iter()
            .position(|each| each.id == surface.endpoint)
        else {
            return false;
        };
        if surface
            .workspace
            .as_ref()
            .is_some_and(|s| !s.contains(&endpoints[index], action.selection().key()))
        {
            surface.notice = Some(Notice::Row(RowRefusal::Stale));
            cx.notify();
            return false;
        }
        let chosen = match action.apply(&mut endpoints[index], &mut surface.visit) {
            Ok(_) => {
                surface.notice = None;
                true
            }
            Err(why) => {
                surface.notice = Some(Notice::Row(why));
                false
            }
        };
        cx.notify();
        chosen
    }

    /// Opens the exact terminal of the row `action` names, as the focused row's
    /// shortcut asks.
    ///
    /// The row is applied to this window's one selection owner first, so the
    /// same row the shortcut was pressed on is the one whose verified pane opens,
    /// and then the chosen row's open runs through the Terminal control's own
    /// path. A dialog holding the window, a row this endpoint refuses and an open
    /// the reading refuses all leave Briefing open with the existing wording and
    /// queue no focus request.
    fn open_briefing_row_terminal(
        &mut self,
        action: RowAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.menu.page.is_some() {
            if let Some(surface) = &mut self.briefing_surface {
                surface.notice = Some(Notice::Blocked);
            }
            cx.notify();
            return;
        }
        if !self.apply_briefing_row(action, cx) {
            return;
        }
        self.open_briefing_terminal(window, cx);
    }

    /// Marks what the detail on display showed reviewed for the chosen row, and
    /// states what that did to its record.
    ///
    /// Only the acknowledged detail of this one visit is marked through, so a
    /// fact that arrived after the frame was drawn stays unread and no other
    /// row's marker moves. A mark with no displayed detail marks nothing.
    pub(crate) fn review_briefing_row(&mut self, cx: &mut Context<Self>) {
        let Self {
            briefing_surface,
            endpoints,
            ..
        } = self;
        let Some(surface) = briefing_surface.as_mut() else {
            return;
        };
        let Some(index) = endpoints
            .iter()
            .position(|each| each.id == surface.endpoint)
        else {
            return;
        };
        let endpoint = &mut endpoints[index];
        if let Some(scope) = &surface.workspace
            && let Some(selection) = surface.visit.selection()
            && !scope.contains(endpoint, selection.key())
        {
            surface.notice = Some(Notice::Row(RowRefusal::Stale));
            cx.notify();
            return;
        }
        // The frame in hand displays one prepared detail; acknowledge exactly
        // that detail before reviewing, so a reading that arrived since the
        // frame was drawn leaves its new facts unread. When no detail of the
        // reading in hand stands, the review's own binding still decides: a
        // connection or selection that moved refuses, and an unacknowledged
        // visit states there is nothing on display.
        let outcome = match surface.visit.detail(endpoint).cloned() {
            Some(detail) => match surface.visit.display(endpoint, &detail) {
                Ok(()) => surface.visit.review(endpoint),
                Err(why) => Err(why),
            },
            None => surface.visit.review(endpoint),
        };
        match outcome {
            Ok(outcome) => {
                // Prepare the interval after the mark, so the frame the person
                // sees next states what is still unread rather than the facts
                // they just marked.
                let _ = surface.visit.refresh(endpoint);
                surface.notice = Some(Notice::Reviewed(outcome));
            }
            Err(why) => {
                surface.notice = Some(match why {
                    // The next frame's `show_detail` states a changed connection
                    // or replaced device as the detail's own removal, so the
                    // review keeps that same notice.
                    VisitRefusal::Detached => Notice::ConnectionChanged,
                    VisitRefusal::Elsewhere => Notice::DeviceReplaced,
                    why => Notice::Review(why),
                });
            }
        }
        cx.notify();
    }

    /// Closes the Briefing surface and returns the keyboard to the terminal it
    /// covered, without focusing or touching any pane.
    pub(crate) fn close_briefing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.briefing_surface.take().is_none() {
            return;
        }
        window.focus(&self.focus, cx);
        cx.notify();
    }

    /// Opens the exact terminal of the row the open Briefing surface holds
    /// selected, through the window's existing navigation.
    ///
    /// A key this endpoint's reading no longer names exactly once, a link that
    /// kept no snapshot to verify the place against, and any other refusal of
    /// the verified open leave the surface open with the refusal stated and
    /// queue no focus request.
    pub(crate) fn open_briefing_terminal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.menu.page.is_some() {
            if let Some(surface) = &mut self.briefing_surface {
                surface.notice = Some(Notice::Blocked);
            }
            cx.notify();
            return;
        }
        let Some(mut surface) = self.briefing_surface.take() else {
            return;
        };
        let Some(index) = self
            .endpoints
            .iter()
            .position(|each| each.id == surface.endpoint)
        else {
            // The endpoint that read the rows left the catalog, so the surface
            // cannot stand; redraw so no stale frame outlives it.
            cx.notify();
            return;
        };
        let Some(selection) = surface.visit.selection().cloned() else {
            self.briefing_surface = Some(surface);
            return;
        };
        if surface
            .workspace
            .as_ref()
            .is_some_and(|s| !s.can_open(self, index, selection.key()))
        {
            surface.notice = Some(Notice::Row(RowRefusal::Stale));
            self.briefing_surface = Some(surface);
            cx.notify();
            return;
        }
        match self.endpoints[index].briefing_open_selection(&selection) {
            Ok(pane) => {
                let endpoint = surface.endpoint.clone();
                // The visit the person leaves is kept for their return: the
                // chosen row by its stable key and the reading position this
                // surface last laid out, in the connection it was read in.
                let leaving =
                    surface.leaving(self.endpoints[index].briefing_attachment().generation());
                if self.navigate_endpoint(&endpoint, NavigationTarget::Pane(&pane), cx) {
                    if surface.workspace.is_some() {
                        self.park_briefing(surface, false);
                    } else if let Some((visit, detail)) = leaving {
                        self.briefing_return.leave(visit, detail);
                    }
                    window.focus(&self.focus, cx);
                    cx.notify();
                } else {
                    surface.notice = Some(Notice::Blocked);
                    self.briefing_surface = Some(surface);
                    cx.notify();
                }
            }
            Err(why) => {
                surface.notice = Some(Notice::Refused(why));
                self.briefing_surface = Some(surface);
                cx.notify();
            }
        }
    }

    /// The keys the open Briefing surface answers: Escape closes it, Tab moves
    /// between its controls, and the open-terminal chord opens the chosen row's
    /// existing terminal from the detail. The chord belongs to the surface only
    /// while a row is chosen: with no chosen row there is no pane to open, so
    /// the key falls through instead of being swallowed. Every other key is left
    /// to the window's own handlers, and the terminal it covers is not drawn to
    /// read them.
    fn briefing_surface_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if keys::opens_terminal(&event.keystroke) {
            let chosen = self
                .briefing_surface
                .as_ref()
                .is_some_and(|surface| surface.visit.selection().is_some());
            if !chosen {
                return;
            }
            if !event.is_held {
                self.open_briefing_terminal(window, cx);
            }
            cx.stop_propagation();
            window.prevent_default();
            return;
        }
        let modifiers = event.keystroke.modifiers;
        match (modifiers, event.keystroke.key.as_str()) {
            (plain, "escape") if plain == Modifiers::default() => {
                self.close_briefing(window, cx);
            }
            (plain, "tab") if plain == Modifiers::default() => {
                window.focus_next(cx);
            }
            (shift, "tab") if shift == Modifiers::shift() => {
                window.focus_prev(cx);
            }
            _ => return,
        }
        cx.stop_propagation();
        window.prevent_default();
    }

    /// Draws the open Briefing surface's ages at `now_ms` in tests, so no row
    /// reads the wall clock.
    #[cfg(test)]
    pub(crate) fn set_briefing_clock_for_test(&mut self, now_ms: u64) {
        if let Some(surface) = &mut self.briefing_surface {
            surface.clock_ms = Some(now_ms);
        }
    }

    /// Draws the open Briefing surface across the window's body, or `None` when
    /// no surface is open or its endpoint left the catalog.
    pub(crate) fn render_briefing_surface(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.briefing_surface.as_ref().is_some_and(|surface| {
            !self
                .endpoints
                .iter()
                .any(|each| each.id == surface.endpoint)
        }) {
            self.briefing_surface = None;
        }
        let Self {
            briefing_surface,
            endpoints,
            theme,
            config,
            ..
        } = self;
        let surface = briefing_surface.as_mut()?;
        let endpoint = endpoints.iter().find(|each| each.id == surface.endpoint)?;
        if surface.workspace.is_some() {
            return Some(surface.render_workspace(endpoint, theme, &config.ui, cx));
        }
        let now_ms = surface.now_ms();
        surface.show_detail(endpoint);
        surface.settle_restored(cx);
        let scroll = surface.scroll.clone();
        let list = surface.visit.list(endpoint, now_ms);
        let detail_shown = surface.visit.detail(endpoint).is_some();
        let chosen = chosen_name(&list, endpoint);
        let host = endpoint.label.clone();
        let notice = surface.notice;
        let look = RosterDetailLook {
            now_ms,
            theme: &*theme,
            ui: &config.ui,
        };
        let controls = briefing_controls(theme, &host, chosen.as_deref(), detail_shown, cx);
        let mut body = surface
            .root(endpoint, theme, &config.ui, cx)
            .child(briefing_header(theme, &config.ui, host, controls));
        if let Some(why) = notice {
            body = body.child(statement(
                theme,
                &config.ui,
                notice_text(why, chosen.as_deref()),
            ));
        }
        let frame = RosterFrame {
            endpoint,
            visit: &surface.visit,
        };
        let roster = surface.roster.render(
            &frame,
            &look,
            |key| endpoint.briefing_name(key),
            |host: &mut SpaceportWindow, action, _window, cx| {
                let _ = host.apply_briefing_row(action, cx);
            },
            |host: &mut SpaceportWindow, action, window, cx| {
                host.open_briefing_row_terminal(action, window, cx);
            },
            cx,
        );
        Some(
            body.child(
                div()
                    .id("briefing-roster-scroll")
                    .debug_selector(|| "briefing-roster-scroll".into())
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&scroll)
                    .px(px(8.))
                    .py(px(6.))
                    .child(roster),
            )
            .into_any_element(),
        )
    }
}

/// The surface's title bar: what the surface is, the host it reads, and the
/// explicit controls for the chosen row.
fn briefing_header(theme: &Theme, ui: &FontConfig, host: String, controls: Div) -> Stateful<Div> {
    div()
        .id("briefing-surface-header")
        .flex()
        .items_center()
        .gap(px(8.))
        .px(px(16.))
        .py(px(10.))
        .border_b_1()
        .border_color(rgb(theme.active))
        .child(
            div()
                .text_size(px(ui.size + 3.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(fl!("briefing-surface-title")),
        )
        .child(div().text_color(rgb(theme.muted)).child(host))
        .child(div().flex_1())
        .child(controls)
}

/// The surface's explicit controls: Terminal for a chosen row, **Mark reviewed**
/// while its detail is on display, and the close control that returns to the
/// terminal.
fn briefing_controls(
    theme: &Theme,
    host: &str,
    chosen: Option<&str>,
    review: bool,
    cx: &mut Context<SpaceportWindow>,
) -> Div {
    let mut controls = div().flex().items_center().gap(px(8.));
    if let Some(name) = chosen {
        let named = if name.is_empty() {
            fl!("briefing-row-unnamed")
        } else {
            name.to_owned()
        };
        let ring = spaceport_widgets::focus::ring(theme);
        controls = controls.child(
            div()
                .id("briefing-terminal")
                .debug_selector(|| "briefing-terminal".into())
                .role(Role::Button)
                .aria_label(fl!(
                    "briefing-terminal-label",
                    name = named.clone(),
                    host = host
                ))
                .aria_keyshortcuts(keys::OPEN_TERMINAL)
                .tab_index(0)
                .focus_visible(move |style| style.shadow(ring.clone()))
                .flex()
                .items_center()
                .gap(px(6.))
                .px(px(10.))
                .py(px(5.))
                .rounded(px(corners::CONTROL))
                .bg(rgb(theme.primary_wash()))
                .cursor_pointer()
                .hover(|button| button.bg(rgb(theme.active)))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.open_briefing_terminal(window, cx);
                }))
                .child(fl!("briefing-terminal"))
                .child(
                    div()
                        .text_color(rgb(theme.muted))
                        .child(keys::OPEN_TERMINAL),
                ),
        );
        if review {
            let ring = spaceport_widgets::focus::ring(theme);
            controls = controls.child(
                div()
                    .id("briefing-mark-reviewed")
                    .debug_selector(|| "briefing-mark-reviewed".into())
                    .role(Role::Button)
                    .aria_label(fl!("briefing-review-label", name = named, host = host))
                    .tab_index(0)
                    .focus_visible(move |style| style.shadow(ring.clone()))
                    .flex()
                    .items_center()
                    .px(px(10.))
                    .py(px(5.))
                    .rounded(px(corners::CONTROL))
                    .bg(rgb(theme.primary_wash()))
                    .cursor_pointer()
                    .hover(|button| button.bg(rgb(theme.active)))
                    .on_click(cx.listener(|this, _, _window, cx| {
                        this.review_briefing_row(cx);
                    }))
                    .child(fl!("briefing-review")),
            );
        }
    }
    let ring = spaceport_widgets::focus::ring(theme);
    controls.child(
        div()
            .id("briefing-close")
            .debug_selector(|| "briefing-close".into())
            .role(Role::Button)
            .aria_label(fl!("briefing-surface-close"))
            .tab_index(0)
            .focus_visible(move |style| style.shadow(ring.clone()))
            .flex()
            .items_center()
            .px(px(10.))
            .py(px(5.))
            .rounded(px(corners::CONTROL))
            .bg(rgb(theme.active))
            .cursor_pointer()
            .hover(|button| button.bg(rgb(theme.muted)))
            .on_click(cx.listener(|this, _, window, cx| this.close_briefing(window, cx)))
            .child(fl!("briefing-surface-close")),
    )
}

/// The row name of the one chosen entry of `list`, or `None` while no row is
/// the person's.
fn chosen_name(list: &List, endpoint: &Endpoint) -> Option<String> {
    let List::Read {
        chosen: Chosen::Row,
        entries,
        ..
    } = list
    else {
        return None;
    };
    entries
        .iter()
        .find(|entry| entry.chosen())
        .map(|entry| endpoint.briefing_name(entry.key()))
}

/// Why the selected row opened no terminal, in the list's own words for each
/// case.
fn open_refusal_text(why: OpenRefusal) -> String {
    match why {
        OpenRefusal::Unread => fl!("briefing-open-unread"),
        OpenRefusal::Unlisted => fl!("briefing-open-unlisted"),
        OpenRefusal::Ambiguous => fl!("briefing-open-ambiguous"),
        OpenRefusal::Unverified => fl!("briefing-open-unverified"),
        OpenRefusal::Elsewhere => fl!("briefing-open-elsewhere"),
        OpenRefusal::Missing(_) => fl!("briefing-open-missing"),
        OpenRefusal::Context => fl!("briefing-open-context"),
    }
}

/// Why a handed-back row chose nothing, in the words of the decision it
/// answered.
fn row_refusal_text(why: RowRefusal) -> String {
    match why {
        RowRefusal::Elsewhere => fl!("briefing-choice-elsewhere"),
        RowRefusal::Stale => fl!("briefing-choice-stale"),
        RowRefusal::Visit(VisitRefusal::Unresolved(why)) => selection_refusal_text(why),
        // A row action only opens and prepares its visit, so the other visit
        // refusals (`Elsewhere`, `Undisplayed`, `Unprepared`, `Status`) never
        // answer a row; a changed connection's stale-choice wording is the
        // frame's own for a row that did not stand.
        RowRefusal::Visit(_) => fl!("briefing-choice-stale"),
    }
}

/// Why an explicit review moved no marker.
fn review_refusal_text(why: VisitRefusal) -> String {
    match why {
        VisitRefusal::Undisplayed => fl!("briefing-review-undisplayed"),
        VisitRefusal::Unresolved(why) => selection_refusal_text(why),
        // `review_briefing_row` states a detached connection or replaced device
        // as the detail's own removal, and a review acknowledges only the
        // prepared detail without asking a status: `Unprepared` and `Status`
        // never answer a review and reach no drawn frame.
        VisitRefusal::Detached | VisitRefusal::Elsewhere | VisitRefusal::Unprepared => {
            fl!("briefing-review-undisplayed")
        }
        #[cfg(test)]
        VisitRefusal::Status(_) => fl!("briefing-review-undisplayed"),
    }
}

/// What a review did to the selected session's marker, naming the agent as the
/// rows name it.
fn reviewed_text(outcome: Marked, chosen: Option<&str>) -> String {
    let named = chosen
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| fl!("briefing-row-unnamed"));
    match outcome {
        Marked::Advanced => fl!("briefing-review-done", name = named),
        Marked::AfterGap => fl!("briefing-review-after-gap", name = named),
        Marked::Unchanged => fl!("briefing-review-unchanged", name = named),
        // A position this record did not issue names no place in its stream, so
        // nothing was marked and the surface does not claim the interval was
        // already reviewed.
        Marked::Refused => fl!("briefing-review-refused", name = named),
    }
}

/// The sentence the surface states beside its rows for `why`.
fn notice_text(why: Notice, chosen: Option<&str>) -> String {
    match why {
        Notice::Blocked => fl!("briefing-open-blocked"),
        Notice::Refused(why) => open_refusal_text(why),
        Notice::Row(why) => row_refusal_text(why),
        Notice::Review(why) => review_refusal_text(why),
        Notice::Reviewed(outcome) => reviewed_text(outcome, chosen),
        Notice::ConnectionChanged => fl!("briefing-detail-detached"),
        Notice::DeviceReplaced => fl!("briefing-detail-elsewhere"),
    }
}

/// A sentence the surface states beside its rows.
fn statement(theme: &Theme, ui: &FontConfig, text: String) -> Stateful<Div> {
    div()
        .id("briefing-surface-notice")
        .debug_selector(|| "briefing-surface-notice".into())
        .role(Role::Label)
        .aria_label(text.clone())
        .px(px(16.))
        .py(px(6.))
        .text_size(px(ui.size - 1.))
        .text_color(rgb(theme.subtext()))
        .child(text)
}
