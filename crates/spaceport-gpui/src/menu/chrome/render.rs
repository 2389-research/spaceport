//! Drawing the popup layer: what the chrome asks of this window for one call,
//! and the handlers and page bodies it hands back to be laid in the window.

use super::super::appear::{self, Kept};
use super::super::devices::rail;
use super::{Item, Page, metrics, text};
use crate::SpaceportWindow;
use crate::actions;
use crate::i18n::fl;
use gpui::{prelude::*, *};
use spaceport_menu::chrome::{self, Hosts, Layer};
use spaceport_menu::page_title;
use spaceport_menu::rows::{self, Row, Sub};

/// How far past its panel a popover counts as covering, for the Windows
/// pages that hide under it.
#[cfg(any(windows, test, feature = "integration-test"))]
const COVER_MARGIN: f32 = 8.;

impl SpaceportWindow {
    /// Draws `page`: the open menu, or with `leaving` the one that just
    /// closed, still showing that much of itself as it goes.
    pub(in crate::menu) fn render_menu_layer(
        &self,
        page: Page,
        leaving: Option<f32>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let hosts = self.menu_hosts(page, leaving, window);
        let layer = chrome::layer(&hosts, page);
        let panel = chrome::panel(&hosts, page, &layer);
        // A menu the pointer opened follows the pointer's own report of
        // whether it is over the popup, which occlusion and snapping make
        // impossible to infer from the anchor alone.
        let panel = panel.when(self.hover_menu.is_some(), |panel| {
            panel.on_hover(cx.listener(|this, hovered: &bool, _, _| {
                if let Some(open) = &mut this.hover_menu {
                    open.inside = *hovered;
                }
            }))
        });
        let panel = self.menu_page_body(page, &layer, panel, window, cx);
        #[cfg(any(windows, test, feature = "integration-test"))]
        let panel = self.menu_panel_cover(&layer, panel);
        let panel = self.menu_panel_shield(&layer, panel);
        let placed = chrome::placement(&hosts, page, &layer, panel);
        // On its way out it takes no clicks: what they would act on has
        // already closed, and it is the last thing it paints.
        if layer.leaving.is_some() {
            return chrome::leaving(&layer, placed);
        }
        // The close confirmation's warning is the dialog's description, so a
        // screen reader reads it when the dialog takes focus.
        let description = if page == Page::ConfirmClose {
            self.menu
                .close
                .as_ref()
                .and_then(|close| self.close_warning(close, cx))
        } else {
            None
        };
        chrome::overlay(
            &hosts,
            &layer,
            page_title::role(page),
            page_title::name(page),
            placed,
        )
        .when_some(description, |overlay, warning| {
            overlay.aria_description(warning)
        })
        .track_focus(&self.menu.focus)
        .on_action(
            cx.listener(|this, _: &actions::Cut, window, cx| this.menu_edit("x", window, cx)),
        )
        .on_action(
            cx.listener(|this, _: &actions::Copy, window, cx| this.menu_edit("c", window, cx)),
        )
        .on_action(
            cx.listener(|this, _: &actions::Paste, window, cx| this.menu_edit("v", window, cx)),
        )
        .on_action(
            cx.listener(|this, _: &actions::SelectAll, window, cx| this.menu_edit("a", window, cx)),
        )
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, window, cx| {
                cx.stop_propagation();
                this.dismiss_menu(window, cx);
            }),
        )
        .on_scroll(|_, _, cx| cx.stop_propagation())
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(|this, _, window, cx| {
                if this.menu.opening_right_click {
                    cx.stop_propagation();
                    return;
                }
                // Only workspace rows may retarget this gesture. The overlay
                // still occludes ordinary terminal and chrome handlers.
                if this.menu.page != Some(Page::Workspace) {
                    cx.stop_propagation();
                }
                this.dismiss_menu(window, cx);
            }),
        )
        .on_key_down(cx.listener(Self::menu_key_down))
    }

    /// What the popup chrome may read of this window for one call.
    fn menu_hosts(&self, page: Page, leaving: Option<f32>, window: &Window) -> Hosts<'_, Kept> {
        let now = crate::motion::now();
        let viewport = window.viewport_size();
        Hosts {
            add_device: rail::Source::of(page).is_some(),
            anchor: self.menu.anchor,
            appear: &self.menu.appear.state,
            backdrop: appear::backdrop(self.theme.background, self.menu.appear.state.backdrop(now)),
            host_forwards: self.host_menu_lists_forwards(),
            leaving,
            metrics: metrics(viewport),
            now,
            palette_previews: self.palette_previews(viewport),
            popover: (page == Page::Workspace).then(|| {
                self.workspace_popover_width(window, (viewport.width - px(24.)).max(px(0.)))
            }),
            session_modal: self.menu.session_modal(page),
            text: text(&self.config.ui),
            theme: &self.theme,
        }
    }

    /// The page the menu is on, under the panel's own padding.
    #[allow(
        clippy::cognitive_complexity,
        clippy::too_many_lines,
        reason = "2026-11-27 baseline: complexity 31, 109 lines"
    )]
    fn menu_page_body(
        &self,
        page: Page,
        layer: &Layer,
        panel: Stateful<Div>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let mut panel = panel;
        if page == Page::Menu {
            return self.menu_item_list(panel, cx);
        }
        if page == Page::Devices {
            panel = panel.child(self.render_devices_page(cx));
        } else if page == Page::AddDevice {
            panel = panel.child(self.render_add_device(layer.compact_rail, cx));
        } else if page == Page::AddWsl {
            panel = panel.child(self.render_add_wsl(layer.compact_rail, cx));
        } else if page == Page::RemoveWsl {
            panel = panel.child(self.render_remove_wsl(cx));
        } else if page == Page::Workspace {
            panel = panel.child(self.render_workspace_popover(cx));
        } else if let Page::Dialog(action) = page {
            panel = panel.child(self.render_workspace_dialog(action, cx));
        } else if matches!(page, Page::CoreMenu | Page::MoveCorePane | Page::RenameCore) {
            panel = panel.child(self.render_core_menu(cx));
        } else if page == Page::CoreWorkspaceActions {
            panel = panel.child(self.render_core_workspace_actions(cx));
        } else if matches!(
            page,
            Page::CoreWorkspaceCreate | Page::CoreWorkspaceDelete | Page::CoreWorkspaceRename
        ) {
            panel = panel.child(self.render_core_workspace_dialog(cx));
        } else if matches!(
            page,
            Page::Host
                | Page::RenameDevice
                | Page::ForwardPort
                | Page::DeviceTags
                | Page::DeviceTheme
                | Page::RemoveDevice
        ) {
            panel = panel.child(self.render_host_menu(cx));
        } else if page == Page::MoveTab {
            panel = self.render_tab_move_picker(panel, cx);
        } else if page == Page::RexTab {
            // A Rex tab's menu is Rex's own; the runtime it draws runs on
            // macOS and Linux alone.
            #[cfg(any(target_os = "macos", target_os = "linux", test))]
            {
                panel = panel.child(self.render_rex_tab_menu(cx));
            }
        } else if page == Page::RexMoveTab {
            #[cfg(any(target_os = "macos", target_os = "linux", test))]
            {
                panel = panel.child(self.render_rex_move_picker(cx));
            }
        } else if matches!(page, Page::Tab | Page::RenameTab) {
            panel = panel.child(self.render_tab_menu(cx));
        } else if page == Page::TabPanes {
            panel = panel.child(self.render_tab_panes(window, cx));
        } else if page == Page::Group {
            panel = self.render_group_menu(panel, cx);
        } else if page == Page::MovePane {
            panel = self.render_pane_move_picker(panel, cx);
        } else if page == Page::PaneDetails {
            // Pane details words Rex's resume report; Rex runs on macOS and
            // Linux alone.
            #[cfg(any(target_os = "macos", target_os = "linux", test))]
            {
                panel = panel.child(self.render_pane_details(cx));
            }
        } else if matches!(page, Page::PaneProcesses | Page::KillProcesses) {
            panel = panel.child(self.render_processes(cx));
        } else if matches!(page, Page::Pane | Page::RenamePane) {
            panel = panel.child(self.render_pane_menu(cx));
        } else if page == Page::Keybinds {
            panel = panel.child(self.render_keybinds(cx));
        } else if page == Page::AmbientStyle {
            panel = panel.child(self.render_ambient_picker(layer.viewport, cx));
        } else if page == Page::Palette {
            panel = panel.child(self.render_palette(layer.viewport, cx));
        } else if page == Page::ConfirmClose {
            panel = panel.child(self.render_close_confirmation(cx));
        } else if page == Page::About {
            panel = panel.child(self.render_about(layer.viewport, cx));
        } else if page == Page::AgentSkill {
            panel = panel.child(self.render_agent_skill_offer(cx));
        } else if page == Page::VersionMismatch {
            panel = panel.child(self.render_version_mismatch(cx));
        } else if page == Page::OpenLink {
            panel = panel.child(self.render_open_link(cx));
        } else {
            // Exhaustive, so a new page fails to compile here until it is
            // drawn: by a branch above, or by an arm of its own.
            match page {
                Page::Update => panel = panel.child(self.render_release_notes(cx)),
                // `render_menu` draws the application menu before this layer.
                Page::Application => {}
                // Drawn by the branches above.
                Page::About
                | Page::AddDevice
                | Page::AddWsl
                | Page::AgentSkill
                | Page::AmbientStyle
                | Page::ConfirmClose
                | Page::CoreMenu
                | Page::CoreWorkspaceActions
                | Page::CoreWorkspaceCreate
                | Page::CoreWorkspaceDelete
                | Page::CoreWorkspaceRename
                | Page::Devices
                | Page::DeviceTags
                | Page::DeviceTheme
                | Page::Dialog(_)
                | Page::ForwardPort
                | Page::Group
                | Page::Host
                | Page::Keybinds
                | Page::KillProcesses
                | Page::Menu
                | Page::MoveCorePane
                | Page::MovePane
                | Page::MoveTab
                | Page::OpenLink
                | Page::Palette
                | Page::Pane
                | Page::PaneDetails
                | Page::PaneProcesses
                | Page::RemoveDevice
                | Page::RemoveWsl
                | Page::RenameCore
                | Page::RenameDevice
                | Page::RenamePane
                | Page::RenameTab
                | Page::RexMoveTab
                | Page::RexTab
                | Page::Tab
                | Page::TabPanes
                | Page::VersionMismatch
                | Page::Workspace => {}
            }
        }
        panel
    }

    /// The app menu's rows, grouped under their headings. A row that names a
    /// catalog command shows the command's own name under its label and its
    /// shortcut caps beside it; a row with no command says so and carries the
    /// reason as its description. A command row the Rex route refuses while a
    /// Rex workspace is shown carries that refusal in its description too.
    fn menu_item_list(&self, panel: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        let text = text(&self.config.ui);
        // Whether a Rex workspace is visible to refuse a row's command, asked
        // once for the whole list.
        let rex = self.rex_visible(cx);
        let mut children: Vec<AnyElement> = Vec::new();
        let mut index = 0usize;
        for section in self.menu_sections() {
            children.push(
                rows::heading(&text, &self.theme, section.id, &section.heading).into_any_element(),
            );
            for item in section.items {
                let row = self.menu_row(item, rex);
                let drawn = rows::line(&text, &self.theme, &row, self.menu.selected == Some(index));
                let row_index = index;
                index += 1;
                children.push(
                    drawn
                        .on_hover(cx.listener(move |this, hovered, _, cx| {
                            if *hovered {
                                this.menu.selected = Some(row_index);
                            } else if this.menu.selected == Some(row_index) {
                                this.menu.selected = None;
                            }
                            cx.notify();
                        }))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            cx.stop_propagation();
                            this.activate_menu(item, window, cx);
                        }))
                        .into_any_element(),
                );
            }
        }
        panel
            .track_scroll(&self.menu.footer_scroll)
            .children(children)
    }

    /// One footer menu row as `rows` paints it: the label, the command name
    /// (or the exception's line) under it, the shortcut caps, and the words a
    /// reader hears.
    fn menu_row(&self, item: Item, rex: bool) -> Row {
        let (sub_text, accent, why) = match item.command_name() {
            Some(name) => (name.to_owned(), false, None),
            None => (fl!("menu-chrome-no-command"), true, item.why()),
        };
        let shortcut = item
            .command()
            .map(|command| self.keymap().primary(command).to_owned())
            .filter(|keys| !keys.is_empty());
        let spoken = why
            .clone()
            .or_else(|| match (item.command_name(), &shortcut) {
                (Some(name), Some(keys)) => {
                    let keys: Vec<String> =
                        spaceport_menu::keybinds::render::keycaps(keys).collect();
                    Some(format!("{name} — {}", keys.join(" ")))
                }
                (Some(name), None) => Some(name.to_owned()),
                _ => None,
            });
        // A row whose command this window refuses while a Rex workspace is
        // shown says so: the row then does nothing, exactly as its shortcut
        // does, which never reaches the Herdr host behind a Rex workspace.
        // `crate::rex` is only built where a Rex surface can be drawn.
        #[cfg(any(target_os = "macos", target_os = "linux", test))]
        let spoken = spoken.map(|spoken| {
            let refused = item.command().is_some_and(|command| {
                rex && crate::rex::route(command)
                    == crate::rex::Route::Refused(crate::rex::Refusal::Elsewhere)
            });
            if refused {
                format!("{spoken} — {}", fl!("menu-chrome-rex-refused"))
            } else {
                spoken
            }
        });
        #[cfg(not(any(target_os = "macos", target_os = "linux", test)))]
        let _ = rex;
        Row {
            label: item.label(),
            selector: format!("menu-{}", item.selector()),
            sub: Some(Sub {
                selector: format!("menu-{}-id", item.selector()),
                text: sub_text,
                accent,
            }),
            shortcut,
            description: spoken,
            focus_ring: true,
            ..Row::default()
        }
    }

    /// What the menu covers, for the Windows pages that hide under it: a
    /// dimmed dialog covers the window, a popover its panel. Tests and native
    /// checks read it to find the menu.
    #[cfg(any(windows, test, feature = "integration-test"))]
    fn menu_panel_cover(&self, layer: &Layer, panel: Stateful<Div>) -> Stateful<Div> {
        let cover = self.menu.cover.clone();
        if layer.dims {
            cover.set(crate::menu::state::Cover::All);
        }
        // A menu on its way out no longer covers anything.
        panel.when(!layer.dims && layer.leaving.is_none(), |panel| {
            panel.child(
                canvas(
                    // Laid out inside the panel's border; the margin takes
                    // in the border and the start of its shadow.
                    move |bounds, _, _| {
                        cover.set(crate::menu::state::Cover::Panel(
                            bounds.dilate(px(COVER_MARGIN)),
                        ))
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            )
        })
    }

    /// A menu on its way out takes no clicks, so it asks for none.
    fn menu_panel_shield(&self, layer: &Layer, panel: Stateful<Div>) -> Stateful<Div> {
        // On its way out it takes no clicks: what they would act on has
        // already closed.
        panel.when(layer.leaving.is_some(), |panel| {
            panel.child(
                div()
                    .id("menu-leaving-shield")
                    .debug_selector(|| "menu-leaving-shield".into())
                    .absolute()
                    .inset_0()
                    .occlude(),
            )
        })
    }
}
