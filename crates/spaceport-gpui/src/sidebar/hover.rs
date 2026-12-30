//! Resting the pointer on a row to open its menu, and leaving it to close it
//! again. The claims themselves are `spaceport-sidebar`'s; this reads and
//! settles them against the window's config, its pointer, and its menus. The
//! whole behavior is behind the `features.sidebar_hover_menu` config flag, off
//! by default: without it, only a right click opens a row's menu.

use super::{HOVER_MENU_DELAY, HOVER_MENU_SLOP, HoverMenu, HoverRest, HoverVoid};
use crate::SpaceportWindow;
use gpui::{Context, Pixels, Point, Window, px};
use std::time::Instant;

/// Whether the pointer has moved off `from` further than the slop a rest may
/// drift within.
fn drifted(from: Point<Pixels>, to: Point<Pixels>) -> bool {
    let drift = to - from;
    drift.x.abs() > px(HOVER_MENU_SLOP) || drift.y.abs() > px(HOVER_MENU_SLOP)
}

impl SpaceportWindow {
    pub(super) fn save_sidebar_width(&mut self) {
        self.sidebar_modified = true;
        self.save_chrome();
    }

    /// One file holds the whole chrome, so every save carries all fields.
    pub(crate) fn save_chrome(&self) {
        if let Some(preferences) = &self.sidebar_preferences {
            preferences.save(crate::preferences::Chrome {
                activity_panel: self.activity.chosen(),
                activity_last_opened: self.activity.last_opened().clone(),
                sidebar_width: self.sidebar_width,
                sidebar_split: self.sidebar_split,
                sidebar_ambient_lane: self.sidebar_ambient_lane,
                agent_sort: self.agent_sort_modified.then_some(self.agent_sort),
                device_order: self.device_order.clone(),
                // The file belongs to this window's own host; the folds of
                // the other devices it lists stay with the session.
                collapsed_repos: self
                    .endpoints
                    .first()
                    .map(|endpoint| endpoint.collapsed_repos.iter().cloned().collect())
                    .unwrap_or_default(),
            });
        }
    }

    /// Track the workspace row under the pointer. Entering a row starts its
    /// dwell; leaving the row it recorded abandons it.
    pub(crate) fn hover_workspace(&mut self, workspace: &str, hovered: bool, window: &Window) {
        if !hovered {
            let scroll = self.sidebar_scroll[0].offset();
            if let Some(hover) = self.hover.take() {
                if hover.workspace == workspace {
                    // A scroll moved the list while the row was claimed: the row
                    // that slid under the still pointer is not entered either,
                    // so the leave records the void the entry will read.
                    if hover.scroll != scroll {
                        self.hover_scrolled = Some(HoverVoid {
                            position: hover.position,
                            scroll,
                        });
                    }
                } else {
                    self.hover = Some(hover);
                }
            }
            return;
        }
        // A pointer carrying a row is not resting on the rows it passes.
        if self
            .workspace_drag
            .as_ref()
            .is_some_and(super::WorkspaceDrag::floating)
        {
            return;
        }
        let position = window.mouse_position();
        // A redraw can report the row the pointer already rests on as entered
        // again. Its dwell runs from the entry, so that report keeps the
        // claim rather than starting the wait over; only leaving the row
        // ends it, and with it a click's veto.
        if self
            .hover
            .as_ref()
            .is_some_and(|hover| hover.workspace == workspace)
        {
            return;
        }
        // Arriving at a row is the entry its dwell counts from. A row that a
        // scroll slid under a still pointer is not entered, and waits for the
        // pointer to move over it. Only an entry at the spot the pointer stood
        // still on is that row; one past the slop is the pointer's own arrival,
        // so the row it walks onto after a scroll counts from being entered.
        // A scroll that happened since the claim or the void was recorded moves
        // rows under a pointer that did not move: the row now under it was not
        // entered by the pointer, so the void records where the pointer stood
        // when the list moved (its claim's or void's own spot), not where an
        // entry reports it. A scroll does not hand a clicked row's veto back,
        // but the row it slid under still waits for a move like any other.
        let scroll = self.sidebar_scroll[0].offset();
        let scrolled = match &self.hover {
            Some(hover) => hover.scroll != scroll,
            None => self
                .hover_scrolled
                .as_ref()
                .is_some_and(|void| void.scroll != scroll),
        };
        if scrolled {
            let at = self
                .hover
                .as_ref()
                .map(|hover| hover.position)
                .or_else(|| self.hover_scrolled.as_ref().map(|void| void.position))
                .unwrap_or(position);
            self.hover_scrolled = Some(HoverVoid {
                position: at,
                scroll,
            });
        }
        let moved = self
            .hover_scrolled
            .take()
            .is_none_or(|void| drifted(void.position, position));
        self.hover = Some(HoverRest {
            workspace: workspace.to_owned(),
            position,
            scroll: self.sidebar_scroll[0].offset(),
            since: Instant::now(),
            moved,
            pressed: false,
        });
    }

    /// A press on a workspace row keeps its hover menu closed until the
    /// pointer leaves the row.
    pub(crate) fn press_hovered_workspace(&mut self, workspace: &str, position: Point<Pixels>) {
        // Clicking the row a scroll slid under is the pointer's own arrival at
        // it, so the void the scroll left behind has nothing left to hold: the
        // press vetoes the menu by itself, and a pointer that comes back to
        // that spot later is entering the row afresh.
        self.hover_scrolled = None;
        self.hover = Some(HoverRest {
            workspace: workspace.to_owned(),
            position,
            scroll: self.sidebar_scroll[0].offset(),
            since: Instant::now(),
            moved: false,
            pressed: true,
        });
    }

    /// Open the hovered row's menu once the pointer has settled on it. Called
    /// from the frame poll with that frame's time, so the dwell is testable
    /// without waiting for it.
    pub(crate) fn poll_hover_menu(
        &mut self,
        now: Instant,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let position = window.mouse_position();
        // The pointer's own move ends the void a scroll left behind. Only a
        // move does: a row the scroll slid under a still pointer is still
        // waiting for one.
        if self
            .hover_scrolled
            .as_ref()
            .is_some_and(|void| drifted(void.position, position))
        {
            self.hover_scrolled = None;
        }
        if self.close_hover_menu(position, window, cx) {
            return;
        }
        // A config reload can retire the feature under an armed pointer. An
        // already open menu still closes above, by its own rules.
        if !self.config.features.sidebar_hover_menu {
            self.hover = None;
            return;
        }
        let scroll = self.sidebar_scroll[0].offset();
        // Scrolling slides other rows under a still pointer, so the row it
        // entered can no longer speak for what it covers. Whatever it now
        // covers is not entered either: it waits for the pointer to move. That
        // holds whether the claim is armed, pressed or already gone — a scroll
        // with nothing armed still moves rows under the pointer — and the void
        // moves to this scroll's own offset so a later scroll is not read as
        // the same one. A scroll does not hand a clicked row's veto back, so a
        // pressed claim stays until the pointer leaves it.
        let scrolled = match &self.hover {
            Some(hover) => hover.scroll != scroll,
            None => self
                .hover_scrolled
                .as_ref()
                .is_some_and(|void| void.scroll != scroll),
        };
        if scrolled {
            if !self.hover.as_ref().is_some_and(|hover| hover.pressed) {
                self.hover = None;
            }
            self.hover_scrolled = Some(HoverVoid { position, scroll });
        }
        let Some(hover) = &mut self.hover else {
            return;
        };
        if hover.pressed {
            return;
        }
        // Drifting inside the row is not a rest: the dwell starts again from
        // where the pointer stopped.
        if drifted(hover.position, position) {
            hover.position = position;
            hover.since = now;
            hover.moved = true;
            return;
        }
        if !hover.moved || now.saturating_duration_since(hover.since) < HOVER_MENU_DELAY {
            return;
        }
        // One shot: the pointer must enter a row again before another menu opens,
        // so dismissing this one under a still pointer cannot reopen it.
        let Some(hover) = self.hover.take() else {
            return;
        };
        if !self.active || self.menu.page.is_some() || !self.live.status.is_connected() {
            return;
        }
        self.open_workspace_menu(&hover.workspace, position, window, cx);
        self.hover_menu = Some(HoverMenu {
            position,
            inside: false,
        });
    }

    /// Close a menu the pointer opened once the pointer leaves it. Reports
    /// whether it closed one.
    fn close_hover_menu(
        &mut self,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(open) = &self.hover_menu else {
            return false;
        };
        // Choosing an action leaves the pointer's claim behind: a dialog is
        // dismissed by its own buttons, never by moving the mouse away.
        if self.menu.page != Some(crate::menu::Page::Workspace) {
            self.hover_menu = None;
            return false;
        }
        if open.inside || !drifted(open.position, position) {
            return false;
        }
        // The row the pointer moved on to keeps its own dwell, so leaving one
        // menu for the next row still opens that row's menu.
        let resting = self.hover.take();
        self.dismiss_menu(window, cx);
        self.hover = resting;
        true
    }
}
