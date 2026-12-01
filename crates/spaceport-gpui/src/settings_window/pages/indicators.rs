//! Indicators: the page's rail and cards are drawn by
//! `spaceport-settings-window`; this hands it the rail and the set in use, the
//! status marks each card previews, and saves what its controls report.
// i18n: migrated
use super::{PageState, SettingsWindow};
use crate::{
    config::preferences::Preference,
    sidebar::{Indicators, paint, status_indicator},
};
use gpui::{Context, Div, IntoElement, WindowAppearance};
use spaceport_settings::status_icons::PREVIEW;
use spaceport_settings_window::pages::indicators::{self, Report};

impl SettingsWindow {
    pub(in crate::settings_window) fn render_indicators(
        &self,
        page: &PageState<'_>,
        cx: &mut Context<Self>,
    ) -> Div {
        let light = matches!(
            cx.window_appearance(),
            WindowAppearance::Light | WindowAppearance::VibrantLight
        );
        let indicators = Indicators::new(
            page.shared,
            page.config.status_icons,
            page.config.edge_rail,
            light,
            page.theme,
        );
        let font = &page.config.sidebar;
        let right_to_left = crate::direction::is_rtl();
        let view = cx.entity().downgrade();
        indicators::indicators(
            page.theme,
            indicators::Values {
                edge_rail: page.config.edge_rail,
                icons: page.config.status_icons,
            },
            move |set| {
                let preview = indicators.with_icons(set);
                PREVIEW.map(|(status, _)| {
                    status_indicator(status, font, preview, paint::PAINTERS, right_to_left)
                        .into_any_element()
                })
            },
            move |report, _, cx| {
                let _ = view.update(cx, |this, cx| this.answer_indicators(report, cx));
            },
        )
    }

    /// Answers what one of the Indicators page's controls reported.
    fn answer_indicators(&mut self, report: Report, cx: &mut Context<Self>) {
        match report {
            Report::EdgeRail(on) => self.save_preference(Preference::EdgeRail(on), cx),
            Report::Set(set) => self.choose_status_icons(set, cx),
        }
    }
}
