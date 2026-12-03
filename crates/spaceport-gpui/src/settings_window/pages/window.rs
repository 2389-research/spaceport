//! Theme > Window and Terminal padding: the page's rows are drawn by
//! `spaceport-settings-window`; this hands them the values being edited, the
//! field being typed into, and the reports that answer them.
// i18n: migrated
use super::{PageState, SettingsWindow, ui};
use crate::config::{Axis, Side, preferences::Preference};
use gpui::{Context, Div, Window};
use spaceport_settings_window::pages::window as page;

impl SettingsWindow {
    pub(in crate::settings_window) fn render_window_rows(
        &self,
        page_state: &PageState<'_>,
        cx: &mut Context<Self>,
    ) -> Div {
        let view = cx.entity().downgrade();
        page::window(
            page_state.theme,
            self.backdrop_values(),
            page_state.config.terminal_padding,
            self.number_preview,
            |field| ui::editing(self.number_edit_for(field)),
            move |report, window, cx| {
                let _ = view.update(cx, |this, cx| this.answer_window(report, window, cx));
            },
        )
    }

    /// Answers what one of the Window page's controls reported: the backdrop's
    /// own, a padded side's change, or the click that opens its field.
    fn answer_window(&mut self, report: page::Report, window: &mut Window, cx: &mut Context<Self>) {
        match report {
            page::Report::Backdrop(report) => self.answer_backdrop(report, cx),
            page::Report::Change(field, change) => self.commit_number(field, change, cx),
            page::Report::Edit(field, value) => self.begin_number_edit(field, value, window, cx),
        }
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
