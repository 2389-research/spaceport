//! Status bar: the page's rows are drawn by `spaceport-settings-window`; this
//! hands them the settings being edited and saves the preference they report.
// i18n: migrated
use super::{PageState, SettingsWindow};
use gpui::{Context, Div};

impl SettingsWindow {
    pub(in crate::settings_window) fn render_status_bar(
        &self,
        page: &PageState<'_>,
        cx: &mut Context<Self>,
    ) -> Div {
        let view = cx.entity().downgrade();
        spaceport_settings_window::pages::status_bar::status_bar(
            page.theme,
            page.config.status_bar,
            page.config.show_network_quality,
            move |edit, _, cx| {
                let _ = view.update(cx, |this, cx| this.save_preference(edit, cx));
            },
        )
    }
}

#[cfg(test)]
mod tests;
