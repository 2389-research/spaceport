//! The pane menu's move destinations and picker rows: a new tab, a new
//! workspace, or another tab through the move picker. The picker flow, run on
//! a background worker and settled by `crate::pane_move`, lives in
//! `crate::menu::moves`.

use super::{Action, PaneMenu};
use crate::direction::Logical;
use crate::i18n::{Localize, fl};
use crate::menu::{Page, Target};
use crate::{
    SpaceportWindow,
    pane_move::{self, Choice, Destination},
};
use gpui::{prelude::*, *};

impl PaneMenu {
    /// The move picker's rows: a new tab here and a new workspace first, then
    /// every other place the pane can go.
    pub(crate) fn destinations(&self) -> Vec<Choice> {
        [
            Choice {
                destination: Destination::NewTab {
                    workspace_id: self.target.workspace.clone(),
                },
                workspace: None,
                place: fl!("pane-menu-new-tab"),
            },
            Choice {
                destination: Destination::NewWorkspace,
                workspace: None,
                place: fl!("pane-menu-new-workspace"),
            },
        ]
        .into_iter()
        .chain(self.choices.iter().cloned())
        .collect()
    }

    /// How many rows the current page lists.
    pub(crate) fn rows(&self, page: Option<Page>) -> usize {
        if page == Some(Page::MovePane) {
            self.destinations().len()
        } else {
            self.actions().len()
        }
    }
}

/// A picker row's text. A long workspace name gives way first, so the tab
/// that tells two rows of one workspace apart stays readable.
fn destination_label(index: usize, workspace: Option<String>, place: String) -> Div {
    // The label fills its row, so the tab's cap below is a share of the row:
    // sized to its text, a short workspace name would squeeze the tab.
    let row = div().row().flex_1().min_w(px(0.)).overflow_hidden();
    let place = div()
        .debug_selector(move || format!("pane-move-place-{index}"))
        .min_w(px(0.))
        .truncate()
        .child(place);
    let Some(workspace) = workspace else {
        return row.child(place);
    };
    row.child(
        div()
            .min_w(px(0.))
            .flex_shrink_1()
            .truncate()
            .child(workspace),
    )
    .child(div().flex_none().child(format!(
        "\u{a0}{}\u{a0}",
        crate::direction::glyph("\u{203a}")
    )))
    .child(place.flex_none().max_w(relative(0.6)))
}

impl SpaceportWindow {
    /// Opens the focused pane's move picker, as its menu's "Move to…" row
    /// would, at the pane's top-left corner.
    pub(crate) fn move_focused_pane(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_focused_pane_menu(window, cx);
        if self.menu.page == Some(Page::Pane) {
            if self.menu.pane.as_ref().is_some_and(|pane| !pane.movable) {
                // Say why this endpoint cannot move panes, e.g. a --dev session
                // rather than a custom socket.
                let error =
                    pane_move::refusal(&self.endpoints[self.selected_endpoint].connection.target)
                        .unwrap_or(pane_move::Error::UnsupportedHost);
                self.pane_error(error.localize(), cx);
                return;
            }
            self.activate_pane_menu(Action::MoveTo, window, cx);
        }
    }

    /// Fills the menu's `panel` with the picker. The shared flow draws the
    /// heading and rows; this owns the workspace-then-tab label.
    pub(crate) fn render_pane_move_picker(
        &self,
        panel: Stateful<Div>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        self.render_move_picker(
            Target::Pane,
            panel,
            |index, choice| {
                destination_label(index, choice.workspace.clone(), choice.place.clone())
            },
            cx,
        )
    }
}
