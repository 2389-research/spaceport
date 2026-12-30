// ABOUTME: Routes keyboard input within the active popup page.
// ABOUTME: Keeps navigation and submission separate from terminal input.
//! Keyboard input while a menu page holds focus: the Edit menu's shortcuts
//! and the overlay's key handler, which routes each key to the page that owns
//! it and leaves text editing and composition to the native input handler.

use crate::{SpaceportWindow, menu::Page};
use gpui::*;

impl SpaceportWindow {
    /// An Edit menu item while a menu page holds focus. Only the targets the
    /// overlay's key handler gives these shortcuts to are reached: a dialog's
    /// text draft. Search fields
    /// take the action themselves before it bubbles here. Handlers that act
    /// without stopping propagation are never called, so a shortcut the
    /// overlay leaves unhandled cannot run twice through the menu bar.
    pub(super) fn menu_edit(&mut self, key: &str, _window: &mut Window, cx: &mut Context<Self>) {
        let event = spaceport_textfield::actions::edit_key(key);
        if let Some(input) = self.menu.input.as_mut()
            && input.key(&event.keystroke, cx)
        {
            cx.notify();
        }
    }

    #[allow(
        clippy::cognitive_complexity,
        clippy::too_many_lines,
        reason = "2026-11-27 baseline: complexity 44, 218 lines"
    )]
    pub(super) fn menu_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.shortcut_editor_key(event, window, cx) {
            return;
        }
        if let Some(input) = self.menu.input.as_mut() {
            if input.key(&event.keystroke, cx) {
                cx.stop_propagation();
                window.prevent_default();
                cx.notify();
                return;
            }
            // Let the platform deliver printable text and IME navigation/commit.
            if input.marked.is_some() || !matches!(event.keystroke.key.as_str(), "escape" | "enter")
            {
                return;
            }
        }
        // The gallery takes its keys on the popover itself, in the capture
        // phase, so the field it is typed into keeps the rest: a key that
        // reaches here never came from inside the popover, and the gallery
        // still answers it. Only the platform's text input comes through
        // untouched.
        if self.menu.page == Some(Page::AmbientStyle) {
            self.ambient_picker_key(event, window, cx);
            return;
        }
        if self.menu.page == Some(Page::DeviceTheme) {
            self.device_theme_key(event, window, cx);
            return;
        }
        if self.menu.page == Some(Page::DeviceTags) {
            self.device_tags_key(event, window, cx);
            return;
        }
        if matches!(
            self.menu.page,
            Some(Page::Host | Page::RenameDevice | Page::ForwardPort | Page::RemoveDevice)
        ) {
            self.host_menu_key(event, window, cx);
            return;
        }
        if matches!(
            self.menu.page,
            Some(Page::CoreMenu | Page::MoveCorePane | Page::RenameCore)
        ) {
            self.core_menu_key(event, window, cx);
            return;
        }
        #[cfg(any(target_os = "macos", target_os = "linux", test))]
        if matches!(self.menu.page, Some(Page::RexTab | Page::RexMoveTab)) {
            self.rex_tab_menu_key(event, window, cx);
            return;
        }
        if matches!(
            self.menu.page,
            Some(Page::Tab | Page::RenameTab | Page::MoveTab)
        ) {
            self.tab_menu_key(event, window, cx);
            return;
        }
        if self.menu.page == Some(Page::TabPanes) {
            self.tab_panes_key(event, window, cx);
            return;
        }
        if self.menu.page == Some(Page::Group) {
            self.group_menu_key(event, window, cx);
            return;
        }
        #[cfg(any(target_os = "macos", target_os = "linux", test))]
        if self.menu.page == Some(Page::PaneDetails) {
            self.pane_details_key(event, window, cx);
            return;
        }
        if matches!(
            self.menu.page,
            Some(Page::PaneProcesses | Page::KillProcesses)
        ) {
            self.processes_page_key(event, window, cx);
            return;
        }
        if matches!(
            self.menu.page,
            Some(Page::Pane | Page::RenamePane | Page::MovePane)
        ) {
            self.pane_menu_key(event, window, cx);
            return;
        }
        if self
            .menu
            .page
            .and_then(crate::menu::devices::rail::Source::of)
            .is_some()
            && self.add_device_rail_key(event, window, cx)
        {
            cx.stop_propagation();
            window.prevent_default();
            return;
        }
        if self.menu.page == Some(Page::AddWsl) {
            self.add_wsl_key(event, window, cx);
            return;
        }
        if self.menu.page == Some(Page::RemoveWsl) {
            self.remove_wsl_key(event, window, cx);
            return;
        }
        if self.menu.page == Some(Page::Devices) && self.menu.session_edit.is_some() {
            self.sessions_key(event, window, cx);
            return;
        }
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        if self.menu.page == Some(Page::Devices) && self.menu.rex_device.is_some() {
            self.rex_device_key(event, window, cx);
            return;
        }
        if matches!(self.menu.page, Some(Page::Devices | Page::AddDevice)) {
            self.devices_key(event, window, cx);
            return;
        }
        if self.menu.page == Some(Page::Palette) {
            self.palette_key(event, window, cx);
            return;
        }
        if self.menu.page == Some(Page::ConfirmClose) {
            self.close_confirmation_key(event, window, cx);
            return;
        }
        if self.menu.page == Some(Page::Keybinds)
            && (self
                .menu
                .keybinds_search
                .as_ref()
                .is_some_and(|search| search.read(cx).is_composing())
                || !matches!(
                    event.keystroke.key.as_str(),
                    "escape" | "up" | "down" | "pageup" | "pagedown"
                ))
        {
            // Printable input and IME commands must reach the native text handler.
            return;
        }
        // The About box owns its own keys: Tab walks its stops, Enter takes one,
        // the arrows and 1–9/0 choose a scene, V, H and Space are the drawing's
        // presentation, F expands the stage and Escape unwinds the page before
        // it closes. A key it does not spend is the chrome's, as before.
        if self.about_key(event, window, cx) {
            return;
        }
        cx.stop_propagation();
        window.prevent_default();
        match event.keystroke.key.as_str() {
            "escape" => self.dismiss_menu(window, cx),
            // Destructive Core document consent requires a fresh press.
            "enter"
                if event.is_held
                    && (self.menu.page == Some(Page::CoreWorkspaceDelete)
                        || self.core_workspace_delete_selected()) => {}
            "enter" if matches!(self.menu.page, Some(Page::Dialog(_))) => {
                self.submit_workspace_dialog(window, cx)
            }
            "up" | "down" if self.menu.page == Some(Page::CoreWorkspaceActions) => {
                self.cycle_core_workspace_action(event.keystroke.key == "down", cx)
            }
            "enter" if self.menu.page == Some(Page::CoreWorkspaceActions) => {
                self.activate_selected_core_workspace_action(window, cx)
            }
            "enter"
                if matches!(
                    self.menu.page,
                    Some(
                        Page::CoreWorkspaceCreate
                            | Page::CoreWorkspaceDelete
                            | Page::CoreWorkspaceRename
                    )
                ) =>
            {
                self.submit_core_workspace_dialog(cx)
            }
            // The tiles read row by row, so left and right walk the same
            // order as up and down.
            "up" | "down" | "left" | "right" if self.menu.page == Some(Page::Workspace) => {
                let actions = self.workspace_menu_actions();
                let selected = self
                    .menu
                    .workspace_selected
                    .and_then(|selected| actions.iter().position(|action| *action == selected));
                let back = matches!(event.keystroke.key.as_str(), "up" | "left");
                if !actions.is_empty() {
                    let index = match (selected, back) {
                        (None, true) => actions.len() - 1,
                        (None, false) => 0,
                        (Some(index), true) => (index + actions.len() - 1) % actions.len(),
                        (Some(index), false) => (index + 1) % actions.len(),
                    };
                    self.menu.workspace_selected = Some(actions[index]);
                }
                cx.notify();
            }
            "up" | "down" if self.menu.page == Some(Page::Menu) => {
                let count = self.menu_items().len();
                if count > 0 {
                    self.menu.selected =
                        Some(match (self.menu.selected, event.keystroke.key.as_str()) {
                            (None, "up") => count - 1,
                            (None, _) => 0,
                            (Some(index), "up") => (index + count - 1) % count,
                            (Some(index), _) => (index + 1) % count,
                        });
                    if let Some(selected) = self.menu.selected {
                        self.menu
                            .footer_scroll
                            .scroll_to_item(self.menu_child(selected));
                    }
                }
                cx.notify();
            }
            "enter" if self.menu.page == Some(Page::Workspace) => {
                if let Some(action) = self
                    .menu
                    .workspace_selected
                    .filter(|action| self.workspace_menu_actions().contains(action))
                {
                    self.activate_workspace_menu(action, window, cx);
                }
            }
            "up" | "down" | "pageup" | "pagedown" if self.menu.page == Some(Page::Keybinds) => {
                let scroll = &self.menu.keybinds_scroll;
                let key = event.keystroke.key.as_str();
                let distance = if key.starts_with("page") {
                    scroll.bounds().size.height * 0.8
                } else {
                    px(self.config.ui.line_height() * 3.)
                };
                let direction = if key.ends_with("up") { 1. } else { -1. };
                scroll.set_offset(scroll.offset() + point(px(0.), distance * direction));
                cx.notify();
            }
            "enter" if self.menu.page == Some(Page::AgentSkill) => {
                self.install_browser_skill(window, cx);
            }
            "enter" if self.menu.page == Some(Page::OpenLink) => {
                self.answer_open_link(window, cx);
            }
            "enter" if self.menu.page == Some(Page::VersionMismatch) => {
                self.act_on_version_mismatch(window, cx);
            }
            // The 1.0 route's About page spends its own Enter on whichever stop
            // it holds. This arm is the legacy overlay's: it draws none of those
            // stops, so Enter closes the box in one step, as it always did.
            "enter" if self.menu.page == Some(Page::About) => {
                self.dismiss_menu(window, cx);
            }
            "enter" if self.menu.page == Some(Page::Menu) => {
                let items = self.menu_items();
                if let Some(item) = self
                    .menu
                    .selected
                    .and_then(|index| items.get(index).copied())
                {
                    self.activate_menu(item, window, cx);
                }
            }
            _ => {}
        }
    }
}
