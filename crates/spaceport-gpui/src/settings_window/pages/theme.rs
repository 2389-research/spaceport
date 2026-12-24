//! Theme: the page's rows are drawn by `spaceport-settings-window`; this hands
//! it the theme being drafted, the libraries the grid lists and the file
//! behind the saved theme, and answers what its controls report.
// i18n: migrated
use super::{PageState, SettingsWindow};
use crate::{
    config::{Config, FOLLOW_HERDR, ThemeName},
    contrast::{Contrast, luminance, system_high_contrast},
    settings_window::themes::{Choice, Scope},
};
use gpui::{prelude::*, *};
use spaceport_settings_window::pages::theme as page;

impl SettingsWindow {
    pub(in crate::settings_window) fn render_theme(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        // The grid records the columns it laid out with, so it draws before
        // the page borrows the values it shows.
        let results = self.render_theme_results(window, cx).into_any_element();
        let page_state = PageState::of(self, cx);
        let search = self.render_theme_search(cx).into_any_element();
        let window_rows = self.render_window_rows(&page_state, cx).into_any_element();
        let values = page::Values {
            drafted_theme: page_state.drafted_theme,
            editing_light: self.themes.editing_light,
            is_light: self.drafted_is_light(&page_state, cx),
            follows_herdr: [true, false]
                .into_iter()
                .all(|light| ThemeName::follows_herdr(&page_state.config.theme, light)),
            high_contrast: page_state.config.contrast.or_system() == Contrast::High,
            contrast_from_system: system_high_contrast(),
            sources: self.themes.sources,
            open_file: page::theme_file(self.edited_theme()),
        };
        let view = cx.entity().downgrade();
        page::theme(
            page_state.look,
            values,
            page::Supplied {
                search,
                results,
                window: window_rows,
            },
            move |report, window, cx| {
                let _ = view.update(cx, |this, cx| this.answer_theme(report, window, cx));
            },
        )
    }

    /// Answers what one of the Theme page's controls reported.
    fn answer_theme(&mut self, report: page::Report, window: &mut Window, cx: &mut Context<Self>) {
        match report {
            page::Report::Mode(mode) => {
                self.focus_theme_search(window, cx);
                match mode {
                    page::Mode::System => self.start_system_theme(cx),
                    page::Mode::Light => self.use_single_theme(true, cx),
                    page::Mode::Dark => self.use_single_theme(false, cx),
                }
            }
            page::Report::Side(light) => {
                self.focus_theme_search(window, cx);
                self.edit_theme_side(light, cx);
            }
            page::Report::Follow(following) => {
                let name = if following {
                    FOLLOW_HERDR.to_owned()
                } else {
                    // Turning following off keeps the theme the grid has chosen.
                    self.themes
                        .choice()
                        .filter(|choice| choice.scope == Scope::App)
                        .map_or_else(|| "Default".to_owned(), |choice| choice.name) // i18n: data
                };
                self.accept_theme_choice(
                    Choice {
                        scope: Scope::App,
                        name,
                    },
                    cx,
                );
            }
            page::Report::Contrast(contrast) => self.save_native(
                move || Config::save_contrast(contrast).map_err(crate::Error::from),
                cx,
            ),
            page::Report::Sources(sources) => {
                self.focus_theme_search(window, cx);
                self.set_theme_sources(sources.ghostty, sources.herdr, cx);
            }
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            page::Report::OpenFile(path) => super::open_path(false, path, cx),
        }
    }

    /// Returns the keys to the theme browser's search field after a pick, so
    /// typing keeps searching.
    pub(in crate::settings_window) fn focus_theme_search(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let focus = self.themes.search.read(cx).focus.clone();
        window.focus(&focus, cx);
    }

    /// Whether the theme in effect is light, read from the drafted choice
    /// when its colors are at hand.
    pub(in crate::settings_window) fn drafted_is_light(
        &self,
        page: &PageState<'_>,
        cx: &App,
    ) -> bool {
        let light = crate::app::light_appearance(cx);
        let background = self
            .prepared_app_theme(page.drafted_theme, light)
            .map_or(page.look.background, |theme| theme.background);
        luminance(background) > 0.4
    }
}
