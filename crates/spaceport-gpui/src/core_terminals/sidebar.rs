// ABOUTME: Renders active Core terminal rows from prepared app state.
// ABOUTME: Keeps Core panes out of the sidebar while the feature is disabled.
//! The sidebar's Herdr 2 rows: every pane of the focused workspace's
//! herdr-core tabs, and the shell standing in for Herdr 1, under the agents,
//! with the status dot its agent reports.
//! Clicking a row shows its tab and gives that pane the keyboard. Mirrors are
//! left out: the terminal they watch is listed where it types.

use super::panes::{CorePane, PaneOwner};
use crate::{
    SpaceportWindow,
    browser::{Scope, Store, TabId},
    direction::Logical,
    fonts::StyledFont,
    i18n::fl,
    listening_ports::{Listed, Place},
    sidebar::{label_text, status_indicator},
};
use gpui::{prelude::*, *};
use spaceport_backend::TerminalId;
use std::collections::HashSet;

impl SpaceportWindow {
    /// The Herdr 2 rows, or nothing when the workspace has no herdr-core pane.
    pub(crate) fn core_sidebar_rows(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let panes = self.core_sidebar_panes(cx)?;
        let theme = &self.theme;
        let font = &self.config.sidebar;
        let indicators = self.core_indicators(cx);
        let hover = theme.active;
        // A ports line starts under its row's label: past the row's margin,
        // its padding, the status mark and the gap after it.
        let label_inset = 4. + 12. + indicators.width(font) + 8.;
        let small = (font.size * 0.85).round();
        let rows = panes.into_iter().map(|(owner, terminal)| {
            let (title, status) = self.core_pane_label(owner, &terminal, cx);
            let id = match owner {
                PaneOwner::Tab(tab) => {
                    SharedString::from(format!("core-sidebar-{}-{terminal}", u64::from(tab)))
                }
                PaneOwner::Shell => SharedString::from(format!("core-sidebar-shell-{terminal}")),
            };
            let clicked = terminal.clone();
            // The ID beside a title, unless the title already is the ID.
            let address = (title != terminal.as_str()).then(|| terminal.to_string());
            // The ports its own programs listen on, on a line under the row as
            // a Herdr workspace lists its panes'.
            let ports = self.core_terminal_ports(&terminal).map(|listed| {
                let selector = format!("core-ports-{terminal}");
                div()
                    .debug_selector(move || selector.clone())
                    .flex_none()
                    .w_full()
                    .min_w_0()
                    .overflow_hidden()
                    .ps(px(label_inset))
                    .pe(px(16.))
                    .text_size(px(small))
                    .child(crate::listening_ports::chips(
                        listed,
                        Place::terminal(&terminal),
                        &self.port_forwards,
                        theme,
                        small,
                        cx,
                    ))
            });
            let row = div()
                .id(id.clone())
                .debug_selector(move || id.to_string())
                .px_3()
                .py_1()
                .mx_1()
                .flex()
                .items_center()
                .gap_2()
                .rounded(px(crate::config::corners::CONTROL))
                .child(
                    status_indicator(
                        status,
                        font,
                        indicators,
                        crate::sidebar::paint::PAINTERS,
                        crate::direction::is_rtl(),
                    )
                    .flex_none(),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_color(rgb(theme.foreground))
                        .child(label_text(&title)),
                )
                .children(address.map(|address| {
                    div()
                        .flex_none()
                        .text_color(rgb(theme.muted))
                        .child(label_text(&address))
                }));
            // The shell is no tab: its row names the agent it runs, and a
            // click would have no tab to show.
            let line = match owner {
                PaneOwner::Tab(tab) => row
                    .cursor_pointer()
                    .hover(move |row| row.bg(rgb(hover)))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.show_core_pane(tab, &clicked, window, cx);
                    })),
                PaneOwner::Shell => row,
            };
            div().flex().flex_col().child(line).children(ports)
        });
        Some(
            div()
                .flex()
                .flex_col()
                .pt_2()
                .text_font(font)
                .text_size(px(font.size))
                .child(
                    div()
                        .px_3()
                        .pb_1()
                        .text_color(rgb(theme.muted))
                        .child(label_text(&fl!("core-terminals-sidebar"))),
                )
                .children(rows)
                .into_any_element(),
        )
    }

    /// The panes the Herdr 2 rows list, with the owner a row's click needs:
    /// the focused workspace's herdr-core panes this window drives, and the
    /// shell standing in for Herdr 1, which belongs to no workspace and is
    /// listed wherever the window shows it.
    pub(super) fn core_sidebar_panes(&self, cx: &App) -> Option<Vec<(PaneOwner, TerminalId)>> {
        if !self.core_enabled() {
            return None;
        }
        let (scope, workspace) = self.active_browser_key(cx)?;
        let store = cx.try_global::<Store>()?;
        let panes: Vec<(PaneOwner, TerminalId)> =
            workspace_rows(self.core_terminals.panes(cx), &scope, &workspace, store)
                .map(|pane| (pane.owner, pane.terminal.clone()))
                .collect();
        (!panes.is_empty()).then_some(panes)
    }

    /// The ports `terminal`'s own programs listen on, when the setting shows
    /// ports at all; None while it listens on none.
    fn core_terminal_ports(&self, terminal: &TerminalId) -> Option<Listed<'_>> {
        self.config
            .show_listening_ports
            .then(|| self.listening_ports.local_terminal(terminal))
            .flatten()
    }

    /// Shows `tab` with `terminal` as its pane in use, unzoomed if another
    /// pane filled it, and gives that pane the keyboard.
    pub(crate) fn show_core_pane(
        &mut self,
        tab: TabId,
        terminal: &TerminalId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(shown) = self.core_terminals.tabs.get_mut(&tab) {
            if shown.zoom.is_open() && shown.zoomed.as_ref() != Some(terminal) {
                shown.set_zoom(None);
            }
            shown.active = terminal.clone();
        }
        self.show_browser_tab(tab, window, cx);
        cx.notify();
    }
}

/// The rows among `panes` for `scope`'s `workspace`: the panes this window
/// drives, and the shell that belongs to no workspace. A mirror only watches
/// the terminal listed where it types.
pub(crate) fn workspace_rows<'a>(
    panes: impl Iterator<Item = CorePane<'a>> + 'a,
    scope: &Scope,
    workspace: &str,
    store: &'a Store,
) -> impl Iterator<Item = CorePane<'a>> + 'a {
    let tabs: HashSet<TabId> = store
        .in_workspace(scope, workspace)
        .map(|tab| tab.id)
        .collect();
    panes.filter(move |pane| {
        pane.drives
            && match pane.owner {
                PaneOwner::Tab(tab) => tabs.contains(&tab),
                PaneOwner::Shell => true,
            }
    })
}
