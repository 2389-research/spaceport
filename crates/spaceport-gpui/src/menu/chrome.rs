// ABOUTME: Opens and paints popup pages with shared window geometry.
// ABOUTME: Keeps popup input and focus isolated from terminal panes.
//! The popup shell's window half: opening and dismissing it, keeping its input
//! isolated from the panes beneath, and what the page bodies and handlers it
//! draws are. The geometry and the paint are `spaceport_menu::chrome`'s; this
//! is what only the window knows.
//!
//! A footer-menu row that names a catalog command closes the panel and runs
//! that command through the window's own dispatcher, exactly as its shortcut
//! does. So the row and the key agree in a window showing a Rex workspace: the
//! two rows whose command the Rex route refuses (`Detach` and `Reconnect`,
//! `Route::Refused(Refusal::Elsewhere)`) do nothing there, and the row says so
//! in its accessible description. Hiding those rows in that window is a
//! follow-up (`#1876`), not this shell's behaviour.

// i18n: migrated
mod keys;
mod render;

use super::Page;
use crate::SpaceportWindow;
use crate::controls::{COMMANDS, Command};
use crate::i18n::fl;
use crate::{config::FontConfig, fonts::StyledFont};
use gpui::{prelude::*, *};
use spaceport_menu::chrome::{Metrics, Text};

impl SpaceportWindow {
    pub(crate) fn open_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        // Replacing an open proposal form with another page cancels the
        // proposal instead of stranding its request until the wait runs out.
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        self.cancel_proposal(cx);
        self.shift_taps.cancel();
        // A gallery left open by an earlier page gives back the style it
        // previewed, as closing it would.
        self.cancel_ambient_preview(cx);
        // A page that was About gives its picture and its job back, as
        // dismissing it does: another page is opened without one.
        if self.menu.page == Some(Page::About) {
            self.close_about_frame(window, cx);
        }
        self.menu.reset();
        self.tab_cards.close();
        self.apply_shared_theme(cx);
        self.menu.endpoint_target = (
            self.selection_epoch,
            self.endpoints[self.selected_endpoint].generation,
        );
        self.menu.page = Some(Page::Menu);
        self.discard_composition(cx);
        // A preset is read from its own file and resolved against the saved
        // devices, so the picker reads them again every time it opens.
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        self.refresh_rex_presets(cx);
        window.focus(&self.menu.focus, cx);
        cx.notify();
        true
    }

    pub(crate) fn dismiss_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // A gallery closed here puts back the style it opened on and writes
        // nothing; a pick took the gallery first, so it keeps its own style.
        self.cancel_ambient_preview(cx);
        // A closed pane details page stops naming the workspace the resume
        // read covers; the read follows the windows again.
        #[cfg(any(target_os = "macos", target_os = "linux", test))]
        if crate::rex::Monitor::try_current(cx).is_some_and(|monitor| monitor.resume_page.is_some())
        {
            crate::rex::Monitor::current_mut(cx).resume_page = None;
        }
        // A proposed device whose Add Device dialog closes unanswered is
        // cancelled: the request that proposed it is told so and the catalog
        // stays as it was.
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        self.cancel_proposal(cx);
        // Whatever the pointer was resting on, this dismissal ends that intent.
        self.hover = None;
        self.hover_menu = None;
        self.dismiss_release_notes();
        // Closing the offer without an answer is a "not now": it asks once.
        if self.menu.page == Some(Page::AgentSkill)
            && crate::agent_skill::AgentSkill::choice(cx).is_none()
        {
            crate::agent_skill::AgentSkill::choose(crate::agent_skill::Choice::Declined, cx);
        }
        // A herdr-core menu gives the keyboard back to what held it, as a
        // menu bar's does, rather than to the window, whose keys no pane takes.
        let return_focus = self
            .menu
            .application
            .as_ref()
            .and_then(|menu| menu.return_focus.clone())
            .or_else(|| self.core_menu_return_focus(cx))
            .or_else(|| self.core_close_return_focus(window, cx));
        // The About box's stage gives its picture and its job back.
        if self.menu.page == Some(Page::About) {
            self.close_about_frame(window, cx);
        }
        // A page that animates out keeps what it reads from the reset.
        if let Some(page) = self.menu.page.filter(|page| super::appear::leaves(*page)) {
            let kept = super::appear::Kept::take(&mut self.menu);
            self.menu.appear.state.keep(page, kept);
        }
        self.menu.reset();
        self.tab_cards.close();
        self.apply_shared_theme(cx);
        window.focus(return_focus.as_ref().unwrap_or(&self.focus), cx);
        cx.notify();
    }

    pub(crate) fn restore_menu_focus(&self, window: &mut Window, cx: &mut App) {
        if self.menu.page.is_none() && self.menu.focus.is_focused(window) {
            window.focus(&self.focus, cx);
        }
    }

    pub(crate) fn menu_target_current(&self) -> bool {
        self.menu.endpoint_target
            == (
                self.selection_epoch,
                self.endpoints[self.selected_endpoint].generation,
            )
    }

    /// Asks the selected daemon to reread its config file.
    pub(crate) fn reload_daemon_config(&mut self) {
        let error = self.endpoints[self.selected_endpoint]
            .reload_config()
            .err()
            .map(|error| {
                fl!(
                    "menu-chrome-reload-config-failed",
                    error = error.to_string()
                )
            });
        match error {
            Some(error) => self
                .notices
                .show(crate::notice::Cause::Configuration, error),
            None => self.notices.clear(),
        }
    }

    pub(super) fn menu_sections(&self) -> Vec<MenuSection> {
        let mut application = vec![
            Item::Settings,
            Item::Shortcuts,
            Item::Themes,
            Item::IncreaseFontSize,
            Item::DecreaseFontSize,
            Item::ResetFontSize,
            Item::CommandPalette,
            Item::About,
        ];
        application.push(
            if self.endpoints[self.selected_endpoint]
                .connection
                .handle
                .is_some()
            {
                Item::Detach
            } else {
                Item::Reconnect
            },
        );
        let mut exceptions = vec![Item::ReloadGuiConfig];
        if self.live.status.is_connected() {
            exceptions.push(Item::ReloadDaemonConfig);
        }
        exceptions.extend(self.release_notes_item());
        vec![
            MenuSection {
                id: "navigation",
                heading: fl!("menu-chrome-section-navigation"),
                items: vec![Item::Workspaces],
            },
            MenuSection {
                id: "application",
                heading: fl!("menu-chrome-section-application"),
                items: application,
            },
            MenuSection {
                id: "no-command",
                heading: fl!("menu-chrome-section-no-command"),
                items: exceptions,
            },
        ]
    }

    /// Every row the footer menu offers, in the order it draws them.
    pub(super) fn menu_items(&self) -> Vec<Item> {
        self.menu_sections()
            .into_iter()
            .flat_map(|section| section.items)
            .collect()
    }

    /// Where the row at `index` sits among the panel's children, which the
    /// panel's scroll handle addresses by index: each group's heading is a
    /// child of its own before the rows it lists.
    pub(super) fn menu_child(&self, index: usize) -> usize {
        let mut rows = 0;
        for (groups, section) in self.menu_sections().iter().enumerate() {
            rows += section.items.len();
            if index < rows {
                return index + groups + 1;
            }
        }
        index
    }

    /// Runs the row `item` names. A row that names a catalog command closes the
    /// panel and runs it through the window's own dispatcher, which refuses
    /// while a menu page holds the window, as a key press does. The three rows
    /// with no command act here.
    pub(super) fn activate_menu(
        &mut self,
        item: Item,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(command) = item.command() {
            self.dismiss_menu(window, cx);
            self.command(command, window, cx);
            return;
        }
        match item {
            Item::UpdateReady | Item::WhatsNew => self.menu.page = Some(Page::Update),
            Item::ReloadGuiConfig => self.reload_gui_config(window, cx),
            Item::ReloadDaemonConfig => {
                self.reload_daemon_config();
                self.dismiss_menu(window, cx);
            }
            _ => {}
        }
        cx.notify();
    }

    pub(crate) fn render_menu(&self, window: &Window, cx: &mut Context<Self>) -> Stateful<Div> {
        if self.menu.page == Some(Page::Application) {
            return self.render_application_menu(window, cx);
        }
        if self.menu.page == Some(Page::Devices) && self.menu.session_edit.is_some() {
            let theme = &self.theme;
            let font = &self.config.ui;
            let picker = self
                .anchor_footer_panel(
                    div()
                        .id("session-picker-underlay")
                        .debug_selector(|| "session-picker-underlay".into()),
                    window.viewport_size(),
                    Page::Devices,
                    px(0.),
                )
                .overflow_y_scroll()
                .p(px(6.))
                .rounded(px(crate::config::corners::PANEL))
                .border_1()
                .border_color(rgb(theme.active))
                .bg(rgb(theme.surface))
                .text_color(rgb(theme.foreground))
                .text_font(font)
                .text_size(px(font.size))
                .line_height(px(font.line_height()))
                .child(self.render_devices(cx));
            // The picker remains visible in its original position beneath the
            // modal's dimmed, input-occluding layer. Only that top layer owns focus.
            return div()
                .id("session-menu-stack")
                .absolute()
                .inset_0()
                .child(picker)
                .child(self.render_menu_layer(
                    self.menu.page.unwrap_or(Page::Menu),
                    None,
                    window,
                    cx,
                ));
        }
        self.render_menu_layer(self.menu.page.unwrap_or(Page::Menu), None, window, cx)
    }

    /// Places a footer menu beside its anchor, `lift` short of it while it
    /// slides into place.
    fn anchor_footer_panel(
        &self,
        panel: Stateful<Div>,
        viewport: Size<Pixels>,
        page: Page,
        lift: Pixels,
    ) -> Stateful<Div> {
        spaceport_menu::chrome::anchor_footer_panel(
            panel,
            page,
            self.menu.anchor,
            viewport,
            crate::titlebar::HEIGHT,
            lift,
        )
    }

    /// Whether the open menu is a dialog that dims the window behind it,
    /// rather than a popover beside what opened it.
    pub(crate) fn menu_dims(&self) -> bool {
        let Some(page) = self.menu.page else {
            return false;
        };
        spaceport_menu::chrome::dims(page, self.menu.session_modal(page))
    }
}

/// One group of the footer menu: the heading it draws and the rows under it.
pub(super) struct MenuSection {
    /// The heading's own stable name, which its element id is built from.
    pub id: &'static str,
    /// The heading above the rows, as the app words it.
    pub heading: String,
    /// The rows in draw order.
    pub items: Vec<Item>,
}

/// The font the popup chrome is set in.
pub(crate) fn text(ui: &FontConfig) -> Text {
    Text {
        font: crate::config::font_for(ui),
        line_height: ui.line_height(),
        size: ui.size,
    }
}

/// The window's own measurements the popup chrome lays out against.
pub(crate) fn metrics(viewport: Size<Pixels>) -> Metrics {
    Metrics {
        chrome: crate::titlebar::HEIGHT,
        viewport,
    }
}

/// Declares the footer menu's rows once: each [`Item`] with the English key
/// its `menu-{key}` debug selector is built from. The keys stay English
/// whatever language the labels are shown in.
macro_rules! items {
    ($($variant:ident => $selector:literal,)*) => {
        /// A row of the in-window app menu ([`Page::Menu`]).
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub(super) enum Item {
            $($variant,)*
        }

        impl Item {
            /// Every row, whether or not the window offers it now.
            #[cfg(test)]
            pub(super) const ALL: &[Self] = &[$(Self::$variant,)*];

            /// The row's element id and the tail of its debug selector.
            pub(super) fn selector(self) -> &'static str {
                match self {
                    $(Self::$variant => $selector,)*
                }
            }
        }
    };
}

items! {
    Settings => "settings",
    Shortcuts => "shortcuts",
    Themes => "themes",
    IncreaseFontSize => "increase font size", // i18n: data
    DecreaseFontSize => "decrease font size", // i18n: data
    ResetFontSize => "reset font size", // i18n: data
    CommandPalette => "command palette", // i18n: data
    Workspaces => "workspaces",
    ReloadGuiConfig => "reload GUI config", // i18n: data
    About => "about",
    ReloadDaemonConfig => "reload daemon config", // i18n: data
    UpdateReady => "update ready", // i18n: data
    WhatsNew => "what's new", // i18n: data
    Detach => "detach",
    Reconnect => "reconnect",
}

impl Item {
    /// The catalog command this row runs, or `None` for a row that has no
    /// command to be.
    pub(super) fn command(self) -> Option<Command> {
        Some(match self {
            Self::Settings => Command::Settings,
            Self::Shortcuts => Command::Keybinds,
            Self::Themes => Command::Themes,
            Self::IncreaseFontSize => Command::IncreaseFontSize,
            Self::DecreaseFontSize => Command::DecreaseFontSize,
            Self::ResetFontSize => Command::ResetFontSize,
            Self::CommandPalette => Command::Palette,
            Self::Workspaces => Command::WorkspacePicker,
            Self::About => Command::About,
            Self::Detach => Command::Detach,
            Self::Reconnect => Command::Reconnect,
            Self::ReloadGuiConfig
            | Self::ReloadDaemonConfig
            | Self::UpdateReady
            | Self::WhatsNew => return None,
        })
    }

    /// The command's own name in the catalog (the `[keybindings]` key), which
    /// the row shows under its label; `None` for a row with no command.
    pub(super) fn command_name(self) -> Option<&'static str> {
        let command = self.command()?;
        COMMANDS
            .iter()
            .find(|info| info.command == command)
            .map(|info| info.name)
    }

    /// Why the row has no catalog command, for the second line's reader.
    pub(super) fn why(self) -> Option<String> {
        match self {
            Self::ReloadGuiConfig => Some(fl!("menu-chrome-why-reload-gui-config")),
            Self::ReloadDaemonConfig => Some(fl!("menu-chrome-why-reload-daemon-config")),
            Self::UpdateReady | Self::WhatsNew => Some(fl!("menu-chrome-why-release-notes")),
            _ => None,
        }
    }

    /// What the menu shows for the row.
    pub(super) fn label(self) -> String {
        match self {
            Self::Settings => fl!("menu-chrome-settings"),
            Self::Shortcuts => fl!("menu-chrome-shortcuts"),
            Self::Themes => fl!("menu-chrome-themes"),
            Self::IncreaseFontSize => fl!("menu-chrome-increase-font-size"),
            Self::DecreaseFontSize => fl!("menu-chrome-decrease-font-size"),
            Self::ResetFontSize => fl!("menu-chrome-reset-font-size"),
            Self::CommandPalette => fl!("menu-chrome-command-palette"),
            Self::Workspaces => fl!("menu-chrome-workspaces"),
            Self::ReloadGuiConfig => fl!("menu-chrome-reload-gui-config"),
            Self::About => fl!("menu-chrome-about"),
            Self::ReloadDaemonConfig => fl!("menu-chrome-reload-daemon-config"),
            Self::UpdateReady => fl!("menu-chrome-update-ready"),
            Self::WhatsNew => fl!("menu-chrome-whats-new"),
            Self::Detach => fl!("menu-chrome-detach"),
            Self::Reconnect => fl!("menu-chrome-reconnect"),
        }
    }
}
