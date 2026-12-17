//! General > Language: the picker's list is drawn by
//! `spaceport-settings-window`; this hands it the setting being edited, the
//! list this window has open, and the three reports that answer it.
// i18n: migrated
use super::{PageState, SettingsWindow, ui};
use crate::settings_window::inputs::DropdownField;
use gpui::Context;

/// The picker's choices in the order its list shows them, which a pick is
/// read back through.
pub(in crate::settings_window) use spaceport_settings_window::pages::language::language_choices;

impl SettingsWindow {
    pub(in crate::settings_window) fn language_row<'a>(
        &self,
        page: &PageState<'a>,
        cx: &mut Context<Self>,
    ) -> ui::Row<'a> {
        let view = cx.entity().downgrade();
        let (opener, picker, dismisser) = (view.clone(), view.clone(), view);
        spaceport_settings_window::pages::language::language(
            page.look,
            &page.config.language,
            !self.persistence.quitting() && !self.persistence.closing(),
            self.dropdown.as_ref(),
            move |options, selected, window, cx| {
                let _ = opener.update(cx, |this, cx| {
                    this.open_dropdown(DropdownField::Language, options, selected, window, cx)
                });
            },
            move |index, window, cx| {
                let _ = picker.update(cx, |this, cx| {
                    this.pick_dropdown(DropdownField::Language, index, cx);
                    window.focus(&this.focus, cx);
                });
            },
            move |window, cx| {
                let _ = dismisser.update(cx, |this, cx| this.close_dropdown(window, cx));
            },
        )
    }
}
