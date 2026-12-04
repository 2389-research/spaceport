//! Fonts: the page's rows and family buttons are drawn by
//! `spaceport-settings-window`; this hands it each face's family and size, the
//! specimen it resolves in that face, and answers the picker and size its
//! controls report.
// i18n: migrated
use super::{PageState, SettingsWindow, ui};
use crate::{
    font_picker::FontTarget,
    settings_window::controls::{face_font, family_label},
};
use gpui::{Context, Div, IntoElement, Window};
use spaceport_settings_window::pages::fonts::{self, Report};

impl SettingsWindow {
    pub(in crate::settings_window) fn render_fonts(
        &self,
        page: &PageState<'_>,
        cx: &mut Context<Self>,
    ) -> Div {
        #[cfg(all(feature = "integration-test", target_os = "macos"))]
        self.reset_native_font_bounds(cx);
        let values = fonts::Values {
            active: self.active_font_face(),
            faces: fonts::FACES.map(|(face, _)| fonts::Face {
                family: family_label(&face_font(page.config, face).family),
                size: self.control_face_size(face),
            }),
        };
        let specimen = fonts::specimen(
            page.theme,
            fonts::Specimen {
                face: self.active_font_face(),
                font: self.control_specimen_font(),
            },
        )
        .into_any_element();
        let view = cx.entity().downgrade();
        fonts::fonts(
            page.theme,
            values,
            specimen,
            |field| ui::editing(self.number_edit_for(field)),
            move |report, window, cx| {
                let _ = view.update(cx, |this, cx| this.answer_fonts(report, window, cx));
            },
        )
    }

    /// Answers what one of the Fonts page's controls reported.
    fn answer_fonts(&mut self, report: Report, window: &mut Window, cx: &mut Context<Self>) {
        match report {
            Report::Family(target) => {
                let target = target.map_or(FontTarget::All, FontTarget::Face);
                self.open_control_font_picker(target, window, cx);
            }
            Report::Size(field, change) => self.commit_number(field, change, cx),
            Report::TypeSize(field, value) => self.begin_number_edit(field, value, window, cx),
        }
    }
}
