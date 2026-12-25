// ABOUTME: Offer the one gesture a Rex tab has: moving its workspace between windows.
// ABOUTME: List none of the strip's other rows, which change a layout Rex owns.

use crate::{SpaceportWindow, i18n::fl, menu::Page};
use gpui::{prelude::*, *};
use spaceport_menu::rows::{Row, list};

/// The one row a Rex tab's menu offers, which depends on how the window came
/// by the workspace it draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    /// Opens the workspace this tab belongs to in a window of its own.
    MoveToNewWindow,
    /// Gives that workspace back to the window it came from.
    MoveToOriginalWindow,
}

impl Action {
    /// The row's text. The move out names the command the Window menu and the
    /// palette run, so one gesture has one name; the move back names the
    /// window it goes to rather than a number, which windows do not have.
    fn label(self) -> String {
        match self {
            Self::MoveToNewWindow => fl!("commands-move-workspace-to-new-window"),
            Self::MoveToOriginalWindow => fl!("sidebar-rex-move-back"),
        }
    }
}

impl SpaceportWindow {
    /// Opens a Rex tab's menu at `anchor`, as a right-click on any tab of the
    /// workspace does: every one of them names that workspace, which is what
    /// the row moves.
    pub(crate) fn open_rex_tab_menu(
        &mut self,
        anchor: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.rex_visible(cx) || !self.open_menu(window, cx) {
            return;
        }
        self.menu.anchor = anchor;
        self.menu.page = Some(Page::RexTab);
    }

    /// The row this window's Rex tab menu offers: back to the window the
    /// workspace came from, or into a window of its own.
    pub(crate) fn rex_tab_action(&self, cx: &App) -> Action {
        match self.rex_moved_here(cx) {
            true => Action::MoveToOriginalWindow,
            false => Action::MoveToNewWindow,
        }
    }

    fn activate_rex_tab_menu(
        &mut self,
        action: Action,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.dismiss_menu(window, cx);
        match action {
            Action::MoveToNewWindow => self.move_rex_workspace_to_new_window(window, cx),
            Action::MoveToOriginalWindow => self.return_rex_workspace(window, cx),
        }
    }

    /// Escape closes the menu and Return runs its one row, which the pointer
    /// does too.
    pub(crate) fn rex_tab_menu_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = event.keystroke.key.as_str();
        if !matches!(key, "escape" | "enter") {
            return;
        }
        cx.stop_propagation();
        window.prevent_default();
        if key == "escape" {
            self.dismiss_menu(window, cx);
            return;
        }
        let action = self.rex_tab_action(cx);
        self.activate_rex_tab_menu(action, window, cx);
    }

    /// The menu's one row, and the note saying why nothing else is offered:
    /// the strip's other rows change Rex's layout, which this client has
    /// verified no request for.
    pub(crate) fn render_rex_tab_menu(&self, cx: &mut Context<Self>) -> Div {
        let action = self.rex_tab_action(cx);
        let rows = [Row {
            label: action.label(),
            selector: "rex-tab-menu-0".into(),
            label_selector: Some("rex-tab-menu-label-0".into()),
            ..Row::default()
        }];
        div()
            .flex()
            .flex_col()
            .children(list(
                &crate::menu::chrome::text(&self.config.ui),
                &self.theme,
                &rows,
                None,
                |_, row| {
                    row.on_click(cx.listener(move |this, _, window, cx| {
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
}
