//! Theme > Window and Terminal padding: the page's rows are drawn by
//! `spaceport-settings-window`; this hands them the values being edited, the
//! field being typed into, and the reports that answer them.
// i18n: migrated
use super::{PageState, SettingsWindow, ui};
use crate::config::{Axis, Side, preferences::Preference};
use gpui::{Context, Div, IntoElement};

impl SettingsWindow {
    pub(in crate::settings_window) fn render_window_rows(
        &self,
        page: &PageState<'_>,
        cx: &mut Context<Self>,
    ) -> Div {
        let backdrop = self.render_backdrop_controls(cx).into_any_element();
        let view = cx.entity().downgrade();
        let (changer, opener) = (view.clone(), view);
        spaceport_settings_window::pages::window::window(
            page.theme,
            backdrop,
            page.config.terminal_padding,
            self.number_preview,
            |field| ui::editing(self.number_edit_for(field)),
            move |field, change, _, cx| {
                let _ = changer.update(cx, |this, cx| this.commit_number(field, change, cx));
            },
            move |field, value, window, cx| {
                let _ = opener.update(cx, |this, cx| {
                    this.begin_number_edit(field, value, window, cx)
                });
            },
        )
    }

    /// Saves one side; the other side of its axis is written along with it,
    /// since the file keeps them together.
    pub(in crate::settings_window) fn set_terminal_padding(
        &mut self,
        axis: Axis,
        side: Side,
        value: f32,
        cx: &mut Context<Self>,
    ) {
        let sides = self.config.terminal_padding.axis(axis);
        let moved = sides.stepped(side, value - sides.side(side));
        self.save_preference(Preference::TerminalPadding(axis, moved), cx);
    }
}
