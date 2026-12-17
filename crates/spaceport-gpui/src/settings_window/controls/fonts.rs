//! Compact per-role controls and a root-level, transient family chooser.
// i18n: migrated
use super::*;
use crate::config::FontConfig;
use spaceport_settings_window::look::SettingsLook;
use spaceport_settings_window::pages::fonts::picker;

/// Where a probed element was painted is `spaceport-settings-window`'s, so the
/// number field its kit draws is probed the same way as these controls.
#[cfg(all(feature = "integration-test", target_os = "macos"))]
impl SettingsWindow {
    pub(in crate::settings_window) fn native_font_bounds(
        &self,
        id: &str,
        cx: &App,
    ) -> Option<Bounds<Pixels>> {
        spaceport_settings_window::native::bounds(cx, id)
    }

    pub(in crate::settings_window) fn native_font_search(
        &self,
        cx: &App,
    ) -> (FocusHandle, String, usize, usize, bool) {
        let input = self.controls.search.read(cx);
        (
            input.focus.clone(),
            input.text().to_owned(),
            self.controls.filtered.len(),
            self.controls.names.len(),
            self.controls.discovering,
        )
    }

    pub(in crate::settings_window) fn native_font_selection(
        &self,
    ) -> (Option<FontTarget>, FontFace, FontConfig) {
        (
            self.controls.picker,
            self.controls.active_face,
            self.control_specimen_font(),
        )
    }

    pub(in crate::settings_window) fn native_font_editor(
        &self,
        cx: &App,
    ) -> Option<(FocusHandle, String)> {
        let input = self.number_edit.as_ref()?.input.read(cx);
        Some((input.focus.clone(), input.text().to_owned()))
    }

    pub(in crate::settings_window) fn native_font_sizes_idle(&self) -> bool {
        self.controls.pending_sizes.is_empty() && self.controls.saving_sizes.is_empty()
    }
}

#[cfg(test)]
type FamilyWriter = dyn Fn(FontTarget, Option<String>) -> crate::Result<()> + Send + Sync;

#[cfg(test)]
#[derive(Clone)]
pub(super) struct FamilyIo {
    write: std::sync::Arc<FamilyWriter>,
    load: std::sync::Arc<dyn Fn() -> crate::Result<super::super::Loaded> + Send + Sync>,
}

pub(in crate::settings_window) fn face_font(config: &Config, face: FontFace) -> &FontConfig {
    match face {
        FontFace::Terminal => &config.terminal,
        FontFace::Sidebar => &config.sidebar,
        FontFace::Tabs => &config.tabs,
        FontFace::Ui => &config.ui,
    }
}

/// How a family is shown: its name, which is data, except the platform's
/// interface font.
pub(in crate::settings_window) use spaceport_settings_window::pages::fonts::family_label;

/// The faces the Fonts page lists and the message naming each, which only the
/// tests here and in the window read.
#[cfg(test)]
pub(in crate::settings_window) use spaceport_settings_window::pages::fonts::FACES;

/// The message titling a face, its Settings row's.
#[cfg(test)]
pub(in crate::settings_window) use spaceport_settings::fields::face_message;

impl SettingsWindow {
    pub(in crate::settings_window) fn open_control_font_picker(
        &mut self,
        target: FontTarget,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.finish_number_edit(true, cx) {
            self.finish_number_edit(false, cx);
        }
        if let FontTarget::Face(face) = target {
            self.controls.active_face = face;
        }
        self.controls.picker = Some(target);
        self.controls.search.update(cx, |input, cx| input.clear(cx));
        self.controls.filtered = filter_fonts(&self.controls.names, &self.controls.aliases, "");
        self.controls.selected = 0;
        self.controls.scroll.scroll_to_item(0, ScrollStrategy::Top);
        window.focus(&self.controls.search.read(cx).focus.clone(), cx);
        cx.notify();
    }

    pub(in crate::settings_window) fn dismiss_control_font_picker(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.controls.picker.take().is_some() {
            window.focus(&self.focus, cx);
            cx.notify();
        }
    }

    fn commit_control_family(
        &mut self,
        target: FontTarget,
        family: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Rendered callbacks own their target, never a later row's mutable selection.
        if self.busy() || self.controls.picker != Some(target) {
            return;
        }
        self.dismiss_control_font_picker(window, cx);
        #[cfg(test)]
        if let Some(io) = self.controls.family_io.clone() {
            self.save_with(
                move || (io.write)(target, family),
                move || (io.load)(),
                false,
                cx,
            );
            return;
        }
        self.save_native(
            move || {
                match target {
                    FontTarget::All => Config::save_all_font_families(family.as_deref()),
                    FontTarget::Face(face) => Config::save_font_family(face, family.as_deref()),
                }
                .map_err(crate::Error::from)
            },
            cx,
        );
    }

    fn control_font_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(target) = self.controls.picker else {
            return;
        };
        let key = event.keystroke.key.as_str();
        if !matches!(key, "up" | "down" | "enter" | "escape") {
            return;
        }
        cx.stop_propagation();
        if self.controls.search.read(cx).is_composing() {
            return;
        }
        window.prevent_default();
        match key {
            "escape" => self.dismiss_control_font_picker(window, cx),
            "enter" => {
                if let Some(index) = self.controls.filtered.get(self.controls.selected) {
                    self.commit_control_family(
                        target,
                        Some(self.controls.names[*index].clone()),
                        window,
                        cx,
                    );
                }
            }
            _ => {
                self.controls.selected = if key == "up" {
                    self.controls.selected.saturating_sub(1)
                } else {
                    (self.controls.selected + 1).min(self.controls.filtered.len().saturating_sub(1))
                };
                self.controls
                    .scroll
                    .scroll_to_item(self.controls.selected, ScrollStrategy::Top);
                cx.notify();
            }
        }
    }

    pub(in crate::settings_window) fn control_specimen_font(&self) -> FontConfig {
        let face = self.controls.active_face;
        let mut font = face_font(&self.config, face).clone();
        font.size = self.controls.size(face, &self.config);
        font
    }

    /// The size shown for a face: a queued or saving edit wins over the file.
    pub(in crate::settings_window) fn control_face_size(&self, face: FontFace) -> f32 {
        self.controls.size(face, &self.config)
    }

    pub(in crate::settings_window) fn active_font_face(&self) -> FontFace {
        self.controls.active_face
    }

    /// Forgets last frame's painted bounds so the native checks read fresh ones.
    #[cfg(all(feature = "integration-test", target_os = "macos"))]
    pub(in crate::settings_window) fn reset_native_font_bounds(&self, cx: &mut Context<Self>) {
        spaceport_settings_window::native::clear(cx);
    }

    /// The family picker over the window, drawn by
    /// `spaceport-settings-window` from the families this window filtered.
    pub(in crate::settings_window) fn render_control_font_picker(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        if self.section != Section::Fonts {
            return None;
        }
        let target = self.controls.picker?;
        let view = cx.entity().downgrade();
        Some(
            picker::picker(
                SettingsLook::new(&self.theme, self.config.ui.size),
                picker::Values {
                    families: self
                        .controls
                        .filtered
                        .iter()
                        .map(|index| self.controls.names[*index].clone())
                        .collect(),
                    installed: self.controls.names.len(),
                    selected: self.controls.selected,
                    discovering: self.controls.discovering,
                    target: target.face(),
                    viewport_height: f32::from(window.viewport_size().height),
                },
                picker::Supplied {
                    search: self.controls.search.clone().into_any_element(),
                    scroll: &self.controls.scroll,
                },
                move |report, window, cx| {
                    let _ = view.update(cx, |this, cx| this.answer_font_picker(report, window, cx));
                },
            )
            .on_key_down(cx.listener(Self::control_font_key)),
        )
    }

    /// Answers what the family picker reported.
    fn answer_font_picker(
        &mut self,
        report: picker::Report,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match report {
            picker::Report::Dismiss => self.dismiss_control_font_picker(window, cx),
            picker::Report::Pick { target, family } => self.commit_control_family(
                target.map_or(FontTarget::All, FontTarget::Face),
                family,
                window,
                cx,
            ),
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;
