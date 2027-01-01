//! What each row of the command table does: the window's side of a command
//! that needs no daemon request, and the request the rest fall through to.

use super::Refusal;
use super::SpaceportWindow;
use super::dispatch::Run;
use crate::{
    controls::{self, Command},
    i18n::{Localize, fl},
    log_window,
    menu::WorkspaceAction,
    navigation::NavigationTarget,
    open_additional_window,
};
use gpui::{Context, Window};

impl SpaceportWindow {
    /// The command a notice's toast names.
    pub(super) fn command_notification_target(
        &mut self,
        _command: Command,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        if let Some((endpoint, id)) = self.endpoints.iter().find_map(|e| {
            e.toasts
                .entries
                .iter()
                .find(|(_, n)| n.is_visible())
                .map(|(id, _)| (e, *id))
        }) {
            let source = endpoint.connection_ref();
            self.click_toast(&source, id, cx);
        }
        Run::Done
    }

    pub(super) fn command_logs(
        &mut self,
        _command: Command,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        log_window::open(cx);
        Run::Done
    }

    /// Inherit the selected endpoint, falling back to the first if the selection is stale.
    pub(crate) fn legacy_new_window_target(&self) -> Option<spaceport_client::ConnectTarget> {
        self.endpoints
            .get(self.selected_endpoint)
            .or_else(|| self.endpoints.first())
            .map(|endpoint| endpoint.connection.target.clone())
    }

    pub(super) fn command_new_window(
        &mut self,
        _command: Command,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        if let Some(key) = self.selected_core_group() {
            crate::app::open_additional_core_window(key.clone(), cx);
        } else if let Some(target) = self.legacy_new_window_target() {
            open_additional_window(target, cx);
        }
        Run::Done
    }

    /// A page has no panes, so either close closes its tab, as in a web
    /// browser; nothing runs in it that needs confirming. A group standing in
    /// for a tab closes that tab, and an empty group of a split closes, as an
    /// editor group does.
    pub(super) fn command_close(
        &mut self,
        command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        let Some(group) = self.active_group() else {
            self.open_close_confirmation(command, window, cx);
            return Run::Done;
        };
        match self.group_shown(group, cx) {
            crate::browser::Shown::Terminal => self.open_close_confirmation(command, window, cx),
            crate::browser::Shown::Page(_) | crate::browser::Shown::Elsewhere(_) => {
                self.close_group_tab(group, window, cx)
            }
            crate::browser::Shown::Empty => self.close_group(group, window, cx),
        }
        Run::Done
    }

    pub(super) fn command_step_tab(
        &mut self,
        command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        match self.step_tab(command, window, cx) {
            true => Run::Done,
            false => Run::FallsThrough,
        }
    }

    pub(super) fn command_reopen_closed_tab(
        &mut self,
        _command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        self.reopen_closed_tab(window, cx);
        Run::Done
    }

    pub(super) fn command_split_editor(
        &mut self,
        _command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        self.split_active_group(window, cx);
        Run::Done
    }

    pub(super) fn command_install_browser_skill(
        &mut self,
        _command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        self.install_browser_skill(window, cx);
        Run::Done
    }

    pub(super) fn command_palette(
        &mut self,
        command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        self.open_palette(
            if command == Command::WorkspacePicker {
                crate::palette::Filter::Navigation
            } else {
                crate::palette::Filter::All
            },
            window,
            cx,
        );
        Run::Done
    }

    pub(super) fn command_resume_palette(
        &mut self,
        _command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        self.resume_palette(window, cx);
        Run::Done
    }

    /// Herdr's own name prompt, which every kind of tab or workspace makes
    /// through. With Herdr 2 chosen for new terminals, a new tab on this
    /// computer is herdr-core's.
    pub(super) fn command_name_prompt(
        &mut self,
        command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        if command == Command::Tab && self.new_tabs_use_core() {
            self.new_core_terminal(window, cx);
            return Run::Done;
        }
        match self.open_name_prompt(command, window, cx) {
            true => Run::Done,
            false => Run::FallsThrough,
        }
    }

    pub(super) fn command_keybinds(
        &mut self,
        _command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        self.open_keybinds(window, cx);
        Run::Done
    }

    /// The session identity badge's four palette actions and its one hold, all
    /// of them this window's own state: none writes a preference (PRD §06).
    pub(super) fn command_identity(
        &mut self,
        command: Command,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        match command {
            Command::ToggleSessionIdentitySize => self.toggle_identity_size(cx),
            Command::HideSessionIdentity => self.hide_identity(cx),
            Command::ShowSessionIdentity => self.show_identity(cx),
            Command::RevealCoveredText => self.reveal_covered_text(cx),
            Command::PeekSessionIdentity => self.peek_identity(cx),
            _ => return Run::FallsThrough,
        }
        cx.notify();
        Run::Done
    }

    pub(super) fn command_sessions(
        &mut self,
        _command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        // The button's own position, so the shortcut opens the list where
        // clicking the button does.
        self.open_sessions(self.sessions_anchor.get(), window, cx);
        Run::Done
    }

    /// The ambient gallery beside the sidebar, where a pick keeps only
    /// `[sidebar] ambient`.
    pub(super) fn command_ambient_style(
        &mut self,
        _command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        self.open_ambient_picker(window, cx);
        Run::Done
    }

    /// Steps the sidebar's ambient style to the next one, keeping only
    /// `[sidebar] ambient`, without opening the gallery.
    pub(super) fn command_cycle_ambient_style(
        &mut self,
        _command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        self.cycle_ambient_style(window, cx);
        Run::Done
    }

    pub(super) fn command_themes(
        &mut self,
        _command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        // The theme command lands in the Settings window's Theme page, whose
        // search holds the keyboard it opens with; the menu picker's page is
        // not this command's answer any more.
        self.dismiss_menu(window, cx);
        crate::settings_window::open_theme(cx.entity().downgrade(), cx);
        Run::Done
    }

    pub(super) fn command_settings(
        &mut self,
        _command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        self.open_preferences(window, cx);
        Run::Done
    }

    pub(super) fn command_check_for_updates(
        &mut self,
        _command: Command,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        if let Err(error) = crate::updates::check(cx) {
            self.notices
                .show(crate::notice::Cause::Command, error.localize());
            cx.notify();
        }
        Run::Done
    }

    pub(super) fn command_about(
        &mut self,
        _command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        self.open_about(window, cx);
        Run::Done
    }

    pub(super) fn command_find(
        &mut self,
        _command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        // A terminal find bar whose field holds the keyboard keeps Find: the
        // keystroke returns to that field, even where a chat is drawn over the
        // pane the bar searches.
        if self
            .find
            .as_ref()
            .is_some_and(|bar| bar.focused(window, cx))
        {
            self.open_find(window, cx);
            return Run::Done;
        }
        // A chat view on screen searches its own conversation; everything else
        // keeps the terminal's scrollback find bar.
        if let Some(pane_id) = self.focused_chat_pane(window, cx) {
            self.open_chat_search(&pane_id, window, cx);
        } else {
            self.open_find(window, cx);
        }
        Run::Done
    }

    pub(super) fn command_find_step(
        &mut self,
        command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        if let Some(pane_id) = self.focused_chat_pane(window, cx)
            && self
                .chats
                .pane(&pane_id)
                .is_some_and(|pane| pane.search.is_open())
        {
            let toward = if command == Command::FindNext {
                crate::chat::ChatStep::Next
            } else {
                crate::chat::ChatStep::Previous
            };
            self.step_chat_search(&pane_id, toward, cx);
            return Run::Done;
        }
        let back = command == Command::FindPrevious;
        if self.find.is_some() {
            // The bar's next match is the next older one, as Enter.
            let step = if back {
                crate::find::Step::Newer
            } else {
                crate::find::Step::Older
            };
            self.find_step(step, cx);
        } else {
            self.open_find(window, cx);
        }
        Run::Done
    }

    pub(super) fn command_window(
        &mut self,
        command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        super::run_window_command(command, window, cx);
        Run::Done
    }

    pub(super) fn command_copy_mode(
        &mut self,
        _command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        self.enter_copy_mode(window, cx);
        Run::Done
    }

    pub(super) fn command_edit_scrollback(
        &mut self,
        _command: Command,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        if self.live.supports_edit_scrollback {
            return Run::FallsThrough;
        }
        let reason = fl!("window-notices-scrollback-needs-newer");
        self.show_flash(super::Flash::warning(reason.clone()), cx);
        Run::Refused(Refusal::Unsupported(reason))
    }

    pub(super) fn command_toggle_sidebar(
        &mut self,
        _command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        self.toggle_sidebar();
        self.finish_local_command(window, cx)
    }

    pub(super) fn command_focus_next_region(
        &mut self,
        _command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        self.cycle_region(true, window, cx);
        Run::Done
    }

    pub(super) fn command_focus_previous_region(
        &mut self,
        _command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        self.cycle_region(false, window, cx);
        Run::Done
    }

    pub(super) fn command_toggle_status_bar(
        &mut self,
        _command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        self.status_bar_visible = !self.status_bar_visible;
        self.return_keyboard(window, cx);
        cx.notify();
        Run::Done
    }

    pub(super) fn command_toggle_zen(
        &mut self,
        _command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        self.toggle_zen(window, cx);
        Run::Done
    }

    pub(super) fn command_devices_overview(
        &mut self,
        _command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        self.open_devices_overview(window, cx);
        Run::Done
    }

    pub(super) fn command_new_core_terminal(
        &mut self,
        _command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        self.new_core_terminal(window, cx);
        Run::Done
    }

    pub(super) fn command_mirror_core_pane(
        &mut self,
        _command: Command,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        self.show_flash(
            super::Flash::warning(fl!("core-terminals-mirror-needs-pane")),
            cx,
        );
        Run::Done
    }

    pub(super) fn command_step_font_size(
        &mut self,
        command: Command,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        let step = if command == Command::IncreaseFontSize {
            crate::config::FONT_SIZE_STEP
        } else {
            -crate::config::FONT_SIZE_STEP
        };
        self.set_terminal_font_size(self.config.terminal.size + step, cx);
        Run::Done
    }

    pub(super) fn command_reset_font_size(
        &mut self,
        _command: Command,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        self.set_terminal_font_size(self.configured_terminal_size, cx);
        Run::Done
    }

    /// Older daemons do not advertise `pane.clear`. Say so rather than typing
    /// `clear` into the pane, which could reach a running program.
    pub(super) fn command_clear_pane(
        &mut self,
        _command: Command,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        if self.live.supports_pane_clear {
            return Run::FallsThrough;
        }
        let reason = fl!("window-notices-clear-needs-newer");
        self.notices
            .show(crate::notice::Cause::Command, reason.clone());
        cx.notify();
        Run::Refused(Refusal::Unsupported(reason))
    }

    pub(super) fn command_detach(
        &mut self,
        _command: Command,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        self.detach_endpoint(cx);
        cx.notify();
        Run::Done
    }

    pub(super) fn command_reconnect(
        &mut self,
        _command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        let Some(endpoint) = self.selected_endpoint() else {
            return Run::Refused(Refusal::NotConnected);
        };
        if !endpoint.enabled() {
            return Run::Refused(Refusal::HostDisabled);
        }
        self.reconnect(cx);
        self.finish_local_command(window, cx)
    }

    pub(super) fn command_quit(
        &mut self,
        _command: Command,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        crate::chat::draft_store::Store::request_quit(cx);
        Run::Done
    }

    pub(super) fn command_rename_tab(
        &mut self,
        _command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        self.rename_focused_tab(window, cx);
        Run::Done
    }

    pub(super) fn command_show_tab_panes(
        &mut self,
        _command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        self.show_tab_panes(window, cx);
        Run::Done
    }

    pub(super) fn command_rename_pane(
        &mut self,
        _command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        self.rename_focused_pane(window, cx);
        Run::Done
    }

    pub(super) fn command_move_pane(
        &mut self,
        _command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        self.move_focused_pane(window, cx);
        Run::Done
    }

    pub(super) fn command_rename_workspace(
        &mut self,
        _command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        self.open_focused_workspace_dialog(WorkspaceAction::Rename, window, cx);
        Run::Done
    }

    /// A row already at either end stays where it is: the command then asks
    /// the daemon for nothing.
    pub(super) fn command_move_workspace(
        &mut self,
        command: Command,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        match self.move_selected_workspace(command) {
            Ok(_) => Run::Done,
            Err(refusal) => {
                // The window showed why the move was not sent.
                cx.notify();
                Run::Refused(refusal)
            }
        }
    }

    /// Moves the workspace this window draws into a window of its own, as the
    /// Rex tab's menu row does. The device keeps observing it either way.
    pub(super) fn command_move_workspace_to_new_window(
        &mut self,
        _command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        #[cfg(any(target_os = "macos", target_os = "linux", test))]
        self.move_rex_workspace_to_new_window(window, cx);
        #[cfg(not(any(target_os = "macos", target_os = "linux", test)))]
        let _ = (window, cx);
        Run::Done
    }

    pub(super) fn command_reload_config(
        &mut self,
        _command: Command,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        self.reload_daemon_config();
        self.load_gui_config(cx);
        cx.notify();
        Run::Done
    }

    pub(super) fn command_equalize_splits(
        &mut self,
        _command: Command,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        self.equalize_splits(cx);
        Run::Done
    }

    pub(super) fn command_resize_mode(
        &mut self,
        _command: Command,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        self.prefix_armed = false;
        self.resize_mode = true;
        cx.notify();
        Run::Done
    }

    pub(super) fn command_last_pane(
        &mut self,
        _command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        // Herdr's check: the pane must still exist and not be focused.
        if let Some(snapshot) = &self.live.snapshot
            && let Some(pane) = self.live.previous_pane.clone().filter(|pane| {
                snapshot.focused_pane_id.as_ref() != Some(pane)
                    && snapshot.panes.iter().any(|p| p.pane_id == *pane)
            })
        {
            self.navigate(NavigationTarget::Pane(&pane), cx);
        }
        window.focus(&self.focus, cx);
        Run::Done
    }

    pub(super) fn command_travel(
        &mut self,
        command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        let step = match command {
            Command::Back => super::Step::Back,
            _ => super::Step::Forward,
        };
        self.travel(step, window, cx);
        if self.activity_section().is_none() {
            window.focus(&self.focus, cx);
        }
        Run::Done
    }

    pub(super) fn command_step_sidebar(
        &mut self,
        command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        self.step_sidebar(command, window, cx);
        window.focus(&self.focus, cx);
        Run::Done
    }

    /// A browser tab moves without the daemon, so before its check; a daemon
    /// too old to move tabs says so, and the request is all that is left.
    pub(super) fn command_move_tab(
        &mut self,
        command: Command,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Run {
        if self.move_page_tab(command, cx) {
            return Run::Done;
        }
        if self.live.supports_tab_move {
            return Run::FallsThrough;
        }
        let reason = fl!("window-notices-move-tabs-needs-newer");
        self.notices
            .show(crate::notice::Cause::Command, reason.clone());
        cx.notify();
        Run::Refused(Refusal::Unsupported(reason))
    }

    fn command_surface(&self) -> Result<(), Refusal> {
        if self.live.activation.fenced() {
            return Err(Refusal::Fenced);
        }
        if !self
            .selected_endpoint()
            .is_some_and(crate::endpoint::Endpoint::surface_requested)
        {
            return Err(Refusal::NotConnected);
        }
        Ok(())
    }

    /// The command already ran locally. Only returning the keyboard depends
    /// on whether the terminal can take it.
    fn finish_local_command(&self, window: &mut Window, cx: &mut Context<Self>) -> Run {
        if !self.rex_visible(cx) && self.command_surface().is_ok() {
            self.return_keyboard(window, cx);
            cx.notify();
        }
        Run::Done
    }

    /// Only commands that still need a daemon request reach this point.
    pub(super) fn request_daemon_command(
        &mut self,
        command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), Refusal> {
        self.command_surface()?;
        let Some((method, params)) = self
            .live
            .snapshot
            .as_deref()
            .and_then(|snapshot| controls::request(command, snapshot))
        else {
            self.return_keyboard(window, cx);
            cx.notify();
            return Err(if self.live.snapshot.is_some() {
                Refusal::NoTarget
            } else {
                Refusal::NotConnected
            });
        };
        if self
            .selected_endpoint()
            .is_none_or(|endpoint| endpoint.connection.handle.is_none())
        {
            return Err(Refusal::NotConnected);
        }
        let queued = self.request_focus_change(method.as_str(), None, |handle, boot| {
            handle.request(boot, method, params)
        });
        self.discard_composition(cx);
        // The daemon's answer moves the keyboard to the pane it focused.
        window.focus(&self.focus, cx);
        cx.notify();
        queued.then_some(()).ok_or(Refusal::QueueFailed)
    }

    /// Gives the keyboard back to Herdr 1's terminal after a command that
    /// left it alone, unless a herdr-core pane holds it: nothing draws the
    /// window's own handle over a Herdr 2 tab, so moving the keyboard there
    /// left no drawn element focused and every shortcut and menu command read
    /// as unavailable until a Herdr 1 tab was clicked. A chat is drawn beside
    /// its pane's terminal view rather than inside it, so a composer over a
    /// herdr-core pane holds the keyboard without the pane's own handles
    /// knowing of it, and counts here as the pane does.
    fn return_keyboard(&self, window: &mut Window, cx: &mut Context<Self>) {
        if !(self.core_terminals.focused(window, cx)
            || self.focused_core_chat(window, cx).is_some())
        {
            window.focus(&self.focus, cx);
        }
    }
}
