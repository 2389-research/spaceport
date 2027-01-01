// ABOUTME: Offer a Rex tab the two gestures it has: moving the tab to another
// ABOUTME: workspace on the device, and moving its workspace between windows.

use super::{
    Key, Monitor,
    spaces::{Space, Tab},
};
use crate::{SpaceportWindow, i18n::fl, menu::Page};
use gpui::{prelude::*, *};
use spaceport_menu::rows::{Detail, Row, list};
use std::sync::Arc;

/// One tab and the workspace it is in, as a move names it: the pane that was
/// clicked, every pane the tab holds, and the tab's own Rex window ID.
#[derive(Clone)]
pub(crate) struct Target {
    /// The pane the click landed on, which names the tab it belongs to. Read
    /// by the move alone, which runs on macOS and Linux.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(super) key: Key,
    /// Every pane of that tab, whose streams end with it. Read by the move
    /// alone.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(super) panes: Vec<Key>,
    /// The tab's Rex window ID, which a move names. Absent for a block Rex
    /// holds outside any window: that tab has nowhere to move to.
    pub(super) window: Option<Arc<str>>,
    /// The tab's own label, which the move's sentences name.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(super) label: String,
    /// The workspace the tab is in now, and its label.
    pub(super) space: Arc<str>,
    pub(super) space_label: String,
}

/// A Rex tab's own menu: the device and tab a right-click named, where its
/// keys stand in that menu, and the move the window is waiting on.
pub(crate) struct TabMenu {
    pub(super) device: Option<String>,
    pub(super) target: Target,
    /// The row the keys walk, on the menu or on the workspace picker.
    pub(super) selected: Option<usize>,
    /// The move this menu waits on, which keeps it from starting another. The
    /// answer names it, so a later menu is never answered by an earlier move.
    pub(super) moving: Option<u64>,
}

/// One row a Rex tab's menu offers, in the order the keys walk them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    /// Opens the picker of workspaces this tab can move to.
    TabToWorkspace,
    /// Opens the workspace this tab belongs to in a window of its own.
    WorkspaceToNewWindow,
    /// Gives that workspace back to the window it came from.
    WorkspaceToOriginalWindow,
    /// Opens the page listing what Rex expects to resume for each terminal of
    /// this tab's workspace.
    PaneDetails,
}

impl Action {
    /// The row's text. The move out names the command the Window menu and the
    /// palette run, so one gesture has one name; the move back names the
    /// window it goes to rather than a number, which windows do not have.
    fn label(self) -> String {
        match self {
            Self::TabToWorkspace => fl!("rex-tab-menu-move-to-workspace"),
            Self::WorkspaceToNewWindow => fl!("commands-move-workspace-to-new-window"),
            Self::WorkspaceToOriginalWindow => fl!("sidebar-rex-move-back"),
            Self::PaneDetails => fl!("rex-tab-menu-pane-details"),
        }
    }
}

/// One workspace a Rex tab can move to, as the picker lists it.
pub(super) struct Destination {
    pub(super) id: Arc<str>,
    pub(super) label: String,
    /// Whether this is the workspace the tab is in now. It stays listed so a
    /// person sees where they are, and takes no tab.
    pub(super) current: bool,
}

impl Destination {
    fn row(&self, index: usize) -> Row {
        Row {
            label: self.label.clone(),
            selector: format!("rex-tab-move-{index}"),
            label_selector: Some(format!("rex-tab-move-label-{index}")),
            detail: self.current.then(|| Detail {
                selector: format!("rex-tab-move-current-{index}"),
                text: fl!("rex-tab-menu-current"),
                max_width: None,
            }),
            mark: None,
            ..Row::default()
        }
    }
}

impl Monitor {
    /// What a right-click on `key` asks about: the workspace and tab it holds,
    /// or nothing when the roster no longer lists that pane.
    pub(super) fn tab_target(&self, key: &Key) -> Option<Target> {
        let space = self
            .observation
            .as_ref()?
            .spaces
            .iter()
            .find(|space| space.tabs.iter().any(|tab| tab.holds(key)))?;
        let tab = space.tabs.iter().find(|tab| tab.holds(key))?;
        Some(Self::target_of(space, tab, key))
    }

    /// The tab a command names by its workspace and Rex window IDs, or nothing
    /// when this device no longer lists it.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(super) fn move_target(&self, session_id: &str, window_id: &str) -> Option<Target> {
        let space = self
            .observation
            .as_ref()?
            .spaces
            .iter()
            .find(|space| space.id.as_ref() == session_id)?;
        let tab = space
            .tabs
            .iter()
            .find(|tab| tab.id.as_deref() == Some(window_id))?;
        let key = tab.key().clone();
        Some(Self::target_of(space, tab, &key))
    }

    fn target_of(space: &Space, tab: &Tab, key: &Key) -> Target {
        #[cfg(not(any(target_os = "macos", target_os = "linux")))]
        let _ = key;
        Target {
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            key: key.clone(),
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            panes: tab.panes.iter().map(|pane| pane.key.clone()).collect(),
            window: tab.id.clone(),
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            label: tab.label.clone(),
            space: space.id.clone(),
            space_label: space.label.clone(),
        }
    }

    /// The workspaces this device lists, in sidebar order, each saying whether
    /// it is the one the tab named is in now. A tab moves only between
    /// workspaces of its own device, so no other device's roster is read.
    pub(super) fn move_destinations(&self, space: &str) -> Vec<Destination> {
        self.observation
            .as_ref()
            .map(|observation| {
                observation
                    .spaces
                    .iter()
                    .map(|candidate| Destination {
                        current: candidate.id.as_ref() == space,
                        id: candidate.id.clone(),
                        label: candidate.label.clone(),
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Whether the workspace `id` holds one tab, so moving it leaves the
    /// workspace behind empty.
    pub(super) fn holds_one_tab(&self, id: &str) -> bool {
        self.observation.as_ref().is_some_and(|observation| {
            observation
                .spaces
                .iter()
                .any(|space| space.id.as_ref() == id && space.tabs.len() == 1)
        })
    }
}

impl SpaceportWindow {
    /// Opens a Rex tab's menu at `anchor`, as a right-click on a tab of the
    /// workspace does: the tab names both the pane it shows and itself.
    pub(crate) fn open_rex_tab_menu(
        &mut self,
        key: &Key,
        anchor: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((device, target)) = Monitor::try_current(cx).and_then(|monitor| {
            let target = monitor.tab_target(key)?;
            let device = monitor
                .device
                .as_ref()
                .map(|device| device.as_str().to_owned());
            Some((device, target))
        }) else {
            return;
        };
        if !self.rex_visible(cx) || !self.open_menu(window, cx) {
            return;
        }
        self.menu.anchor = anchor;
        self.menu.rex_tab = Some(TabMenu {
            device,
            target,
            selected: None,
            moving: None,
        });
        self.menu.page = Some(Page::RexTab);
    }

    /// The rows this window's Rex tab menu offers: the tab's own move first,
    /// then the move of the workspace it belongs to.
    pub(crate) fn rex_tab_actions(&self, cx: &App) -> Vec<Action> {
        let windowed = self
            .menu
            .rex_tab
            .as_ref()
            .is_some_and(|tab| tab.target.window.is_some());
        let mut actions = Vec::new();
        if windowed {
            actions.push(Action::TabToWorkspace);
        }
        actions.push(self.rex_tab_action(cx));
        actions.push(Action::PaneDetails);
        actions
    }

    /// The row that moves the workspace this tab belongs to: back to the
    /// window it came from, or into a window of its own.
    pub(crate) fn rex_tab_action(&self, cx: &App) -> Action {
        match self.rex_moved_here(cx) {
            true => Action::WorkspaceToOriginalWindow,
            false => Action::WorkspaceToNewWindow,
        }
    }

    fn activate_rex_tab_menu(
        &mut self,
        action: Action,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            // The picker replaces the rows in place, and keeps the tab it is
            // about: dismissing the menu first would drop it.
            Action::TabToWorkspace => self.open_rex_move_picker(window, cx),
            Action::WorkspaceToNewWindow => {
                self.dismiss_menu(window, cx);
                self.move_rex_workspace_to_new_window(window, cx);
            }
            Action::WorkspaceToOriginalWindow => {
                self.dismiss_menu(window, cx);
                self.return_rex_workspace(window, cx);
            }
            // The page replaces the rows in place, and keeps the workspace it
            // lists: dismissing the menu first would drop it.
            Action::PaneDetails => self.open_pane_details(window, cx),
        }
    }

    /// Shows the pane details of the workspace this tab belongs to. The page
    /// reads what the window already holds: it joins no session, takes no
    /// focus and asks Rex for no new size.
    fn open_pane_details(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((device, target)) = self
            .menu
            .rex_tab
            .as_ref()
            .map(|tab| (tab.device.clone(), tab.target.clone()))
        else {
            return;
        };
        let Some(monitor) = Monitor::find_mut(device.as_deref(), cx) else {
            self.dismiss_menu(window, cx);
            return;
        };
        monitor.resume_page = Some(target.space.clone());
        self.menu.pane_details = Some(crate::pane_menu::PaneDetails::new(
            target.space,
            target.space_label,
        ));
        self.menu.page = Some(Page::PaneDetails);
        cx.notify();
    }

    /// Shows the workspaces this tab can move to, with the keys on the first
    /// one that can take it.
    fn open_rex_move_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((device, space)) = self
            .menu
            .rex_tab
            .as_ref()
            .map(|tab| (tab.device.clone(), tab.target.space.clone()))
        else {
            return;
        };
        let Some(monitor) = Monitor::find(device.as_deref(), cx) else {
            self.dismiss_menu(window, cx);
            return;
        };
        let destinations = monitor.move_destinations(&space);
        let first = destinations
            .iter()
            .position(|destination| !destination.current);
        if let Some(tab) = &mut self.menu.rex_tab {
            tab.selected = first;
        }
        self.menu.page = Some(Page::RexMoveTab);
        cx.notify();
    }

    /// Escape closes the menu, the arrows walk its rows, and Return runs the
    /// row the keys are on: the menu's own gesture, or the move it picked.
    pub(crate) fn rex_tab_menu_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(page) = self
            .menu
            .page
            .filter(|page| matches!(page, Page::RexTab | Page::RexMoveTab))
        else {
            return;
        };
        let key = event.keystroke.key.as_str();
        if !matches!(key, "escape" | "enter" | "up" | "down") {
            return;
        }
        cx.stop_propagation();
        window.prevent_default();
        if key == "escape" {
            self.dismiss_menu(window, cx);
            return;
        }
        // A move that is out keeps the menu as it is: Rex has not answered yet.
        if self
            .menu
            .rex_tab
            .as_ref()
            .is_some_and(|tab| tab.moving.is_some())
        {
            return;
        }
        match page {
            Page::RexMoveTab => self.rex_move_picker_key(key, window, cx),
            _ => self.rex_tab_row_key(key, window, cx),
        }
    }

    fn rex_tab_row_key(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) {
        let actions = self.rex_tab_actions(cx);
        if key == "enter" {
            let index = self
                .menu
                .rex_tab
                .as_ref()
                .and_then(|tab| tab.selected)
                .unwrap_or(0);
            if let Some(action) = actions.get(index).copied() {
                self.activate_rex_tab_menu(action, window, cx);
            }
            return;
        }
        let selected = walked(actions.len(), self.selected_rex_row(), key);
        self.select_rex_row(selected);
        cx.notify();
    }

    fn rex_move_picker_key(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some((device, space)) = self
            .menu
            .rex_tab
            .as_ref()
            .map(|tab| (tab.device.clone(), tab.target.space.clone()))
        else {
            return;
        };
        let Some(monitor) = Monitor::find(device.as_deref(), cx) else {
            self.dismiss_menu(window, cx);
            return;
        };
        let destinations = monitor.move_destinations(&space);
        if key == "enter" {
            let Some(destination) = self
                .selected_rex_row()
                .and_then(|index| destinations.get(index))
                .filter(|destination| !destination.current)
            else {
                return;
            };
            let to = destination.id.clone();
            let Some(target) = self.menu.rex_tab.as_ref().map(|tab| tab.target.clone()) else {
                return;
            };
            dispatch_move(self, device.as_deref(), &target, &to, window, cx);
            return;
        }
        let selected = walked(destinations.len(), self.selected_rex_row(), key)
            .filter(|index| destinations.get(*index).is_some_and(|row| !row.current))
            .or_else(|| nearest_movable(&destinations, self.selected_rex_row(), key));
        self.select_rex_row(selected);
        cx.notify();
    }

    fn selected_rex_row(&self) -> Option<usize> {
        self.menu.rex_tab.as_ref().and_then(|tab| tab.selected)
    }

    fn select_rex_row(&mut self, selected: Option<usize>) {
        if let Some(tab) = &mut self.menu.rex_tab {
            tab.selected = selected;
        }
    }

    /// The menu's rows, the one the keys are on lit, and the note saying why
    /// nothing else is offered: the strip's other rows change Rex's layout,
    /// which this client has verified no request for.
    pub(crate) fn render_rex_tab_menu(&self, cx: &mut Context<Self>) -> Div {
        let actions = self.rex_tab_actions(cx);
        let rows: Vec<Row> = actions
            .iter()
            .enumerate()
            .map(|(index, action)| Row {
                label: action.label(),
                selector: format!("rex-tab-menu-{index}"),
                label_selector: Some(format!("rex-tab-menu-label-{index}")),
                ..Row::default()
            })
            .collect();
        let selected = self.selected_rex_row();
        div()
            .flex()
            .flex_col()
            .children(list(
                &crate::menu::chrome::text(&self.config.ui),
                &self.theme,
                &rows,
                selected,
                |index, row| {
                    let action = actions[index];
                    row.on_hover(cx.listener(move |this, hovered, _, cx| {
                        if *hovered && this.selected_rex_row() != Some(index) {
                            this.select_rex_row(Some(index));
                            cx.notify();
                        }
                    }))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.activate_rex_tab_menu(action, window, cx)
                    }))
                },
            ))
            .child(
                div()
                    .debug_selector(|| "rex-tab-menu-note".into())
                    .mt(px(3.))
                    .border_t_1()
                    .border_color(rgb(self.theme.active))
                    .px(px(8.))
                    .py(px(4.))
                    .text_color(rgb(self.theme.muted))
                    .child(fl!("sidebar-rex-tab-note")),
            )
    }

    /// The workspaces this tab can move to, with the one it is in now listed
    /// and disabled, and the in-flight line while Rex runs the move.
    pub(crate) fn render_rex_move_picker(&self, cx: &mut Context<Self>) -> Div {
        let Some(tab) = &self.menu.rex_tab else {
            return div();
        };
        if tab.moving.is_some() {
            return div().flex().flex_col().child(
                div()
                    .debug_selector(|| "rex-tab-move-pending".into())
                    .p(px(8.))
                    .text_color(rgb(self.theme.muted))
                    .child(fl!("tab-menu-moving")),
            );
        }
        let Some(monitor) = Monitor::find(tab.device.as_deref(), cx) else {
            return div();
        };
        let destinations = monitor.move_destinations(&tab.target.space);
        let current = tab.target.space.clone();
        let only_tab = monitor.holds_one_tab(&current);
        let selected = tab.selected;
        let source = tab.target.space_label.clone();
        // The warning names the row the keys are on, which is the move this
        // menu would make; the workspace the tab is in now is never named.
        let chosen = selected
            .and_then(|index| destinations.get(index))
            .filter(|row| !row.current)
            .or_else(|| destinations.iter().find(|row| !row.current));
        let warning = chosen.filter(|_| only_tab).map(|other| {
            fl!(
                "rex-tab-menu-only-tab",
                workspace = source.clone(),
                other = other.label.clone()
            )
        });
        let rows: Vec<Row> = destinations
            .iter()
            .enumerate()
            .map(|(index, destination)| destination.row(index))
            .collect();
        let mut body = div()
            .flex()
            .flex_col()
            .child(
                div()
                    .debug_selector(|| "rex-tab-move-heading".into())
                    .flex_none()
                    .px(px(8.))
                    .py(px(4.))
                    .text_color(rgb(self.theme.muted))
                    .child(fl!("menu-page-rex-move-tab")),
            )
            .children(list(
                &crate::menu::chrome::text(&self.config.ui),
                &self.theme,
                &rows,
                selected,
                |index, row| {
                    let movable = destinations
                        .get(index)
                        .is_some_and(|destination| !destination.current);
                    if !movable {
                        return row.cursor_default();
                    }
                    let to = destinations[index].id.clone();
                    row.on_hover(cx.listener(move |this, hovered, _, cx| {
                        if *hovered && this.selected_rex_row() != Some(index) {
                            this.select_rex_row(Some(index));
                            cx.notify();
                        }
                    }))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let move_info = this
                            .menu
                            .rex_tab
                            .as_ref()
                            .map(|tab| (tab.device.clone(), tab.target.clone()));
                        if let Some((device, target)) = move_info {
                            dispatch_move(this, device.as_deref(), &target, &to, window, cx);
                        }
                    }))
                },
            ));
        if let Some(warning) = warning {
            body = body.child(
                div()
                    .debug_selector(|| "rex-tab-move-warning".into())
                    .px(px(8.))
                    .py(px(4.))
                    .text_color(rgb(self.theme.muted))
                    .child(warning),
            );
        }
        body
    }
}

/// The row `key` walks to from `selected` among `count` rows, wrapping at
/// either end as the window's other menus do.
/// Sends the move the picker names. The runtime that carries it runs on macOS
/// and Linux only, so a build without it never dispatches and never fails.
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn dispatch_move(
    this: &mut SpaceportWindow,
    device: Option<&str>,
    target: &Target,
    to: &Arc<str>,
    window: &mut Window,
    cx: &mut Context<SpaceportWindow>,
) {
    let _ = this.send_rex_move(device, target, to, window, cx);
}

/// Windows holds no Rex runtime, so the picker moves nothing there.
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn dispatch_move(
    _this: &mut SpaceportWindow,
    _device: Option<&str>,
    _target: &Target,
    _to: &Arc<str>,
    _window: &mut Window,
    _cx: &mut Context<SpaceportWindow>,
) {
}

fn walked(count: usize, selected: Option<usize>, key: &str) -> Option<usize> {
    if count == 0 {
        return None;
    }
    Some(match (selected, key) {
        (None, "up") => count - 1,
        (None, _) => 0,
        (Some(index), "up") => (index + count - 1) % count,
        (Some(index), _) => (index + 1) % count,
    })
}

/// The nearest row past `selected` in the direction `key` walks that can take
/// the tab, so the keys never land on the workspace the tab is already in.
fn nearest_movable(
    destinations: &[Destination],
    selected: Option<usize>,
    key: &str,
) -> Option<usize> {
    let count = destinations.len();
    let forward = key != "up";
    (0..count)
        .filter_map(|step| {
            let index = match (selected, forward) {
                (Some(index), true) => (index + step + 1) % count,
                (Some(index), false) => (index + count - step - 1) % count,
                (None, true) => step,
                (None, false) => count - step - 1,
            };
            (!destinations[index].current).then_some(index)
        })
        .next()
}
