// ABOUTME: Implements Settings backdrop controls.
// ABOUTME: Connects native controls to Settings state and persistence.
//! Settings > Theme > Window backdrop: the edits a mode's tile stands for, the
//! file chooser a picture needs, and the saves. The tiles, the picture's row and
//! the opacity ruler are drawn by `spaceport-settings-window`; this window keeps
//! the opacity a drag or a write is showing and answers what they report.
// i18n: migrated
use super::*;
use crate::config::{
    Backdrop,
    backdrop::{Edit, IMAGE_OPACITY},
};
use crate::i18n::fl;
use gpui::{Context, PathPromptOptions};
use spaceport_settings_window::pages::backdrop::{Mode, Report, Values};

/// The opacity Translucent starts at from a solid window.
const TRANSLUCENT_OPACITY: f32 = 0.85;

/// The ruler's state between renders: the value under the pointer and the one
/// being written.
#[derive(Default)]
pub(in crate::settings_window) struct Ruler {
    /// The opacity under the pointer while the button is down, not yet saved.
    held: Option<f32>,
    /// The opacity being written, shown until the write finishes. It is kept
    /// apart from the config, so a failed write leaves the saved value shown
    /// and a click on the same value tries again.
    saving: Option<f32>,
}

impl Ruler {
    /// Forgets the value being written once no write runs, whether it succeeded
    /// or not; the reloaded config shows what was saved.
    pub(in crate::settings_window) fn settle(&mut self) {
        self.saving = None;
    }
}

/// The edits that switch `backdrop` to `mode`. Picture has none: it needs a
/// file, which the chooser supplies.
pub(super) fn edits(mode: Mode, backdrop: &Backdrop) -> Vec<Edit> {
    let image = backdrop.image.is_some().then_some(Edit::Image(None));
    match mode {
        Mode::Solid => image.into_iter().chain([Edit::Opacity(1.)]).collect(),
        Mode::Translucent => image
            .into_iter()
            .chain((!backdrop.translucent()).then_some(Edit::Opacity(TRANSLUCENT_OPACITY)))
            .collect(),
        Mode::Picture => Vec::new(),
    }
}

/// Whether this system has more than one blur to pick: DWM's acrylic and Mica,
/// from Windows 11 22H2.
fn offers_materials() -> bool {
    #[cfg(windows)]
    return crate::caption::windows::system_backdrops();
    #[cfg(not(windows))]
    false
}

impl SettingsWindow {
    /// What the backdrop draws: the saved backdrop, the picture's name, and the
    /// opacity a drag or a write is showing.
    pub(in crate::settings_window) fn backdrop_values(&self) -> Values<'_> {
        Values {
            accent: crate::menu::accent(&self.theme),
            backdrop: &self.config.backdrop,
            held: self.controls.ruler.held,
            offers_materials: offers_materials(),
            picture: self
                .config
                .backdrop
                .image
                .as_deref()
                .map(|image| {
                    image
                        .file_name()
                        .unwrap_or(image.as_os_str())
                        .to_string_lossy()
                        .into_owned()
                })
                .unwrap_or_default(),
            showing: self
                .controls
                .ruler
                .saving
                .filter(|_| self.persistence.saving()),
        }
    }

    /// Answers what one of the backdrop's controls reported.
    pub(in crate::settings_window) fn answer_backdrop(
        &mut self,
        report: Report,
        cx: &mut Context<Self>,
    ) {
        match report {
            Report::Blur(blur) => self.save_backdrop(vec![Edit::Blur(blur)], cx),
            Report::Choose => self.choose_backdrop_picture(cx),
            // Back to the translucent window it lay on.
            Report::Clear => self.save_backdrop(vec![Edit::Image(None)], cx),
            Report::Hold(opacity) => {
                if self.controls.ruler.held != Some(opacity) {
                    self.controls.ruler.held = Some(opacity);
                    cx.notify();
                }
            }
            Report::Material(material) => self.save_backdrop(vec![Edit::Material(material)], cx),
            Report::Mode(mode) => {
                if mode == Mode::Picture {
                    self.choose_backdrop_picture(cx);
                } else {
                    let edits = edits(mode, &self.config.backdrop);
                    self.save_backdrop(edits, cx);
                }
            }
            // The value the press held is the window's own, so a release that
            // lands before the next frame still answers from it.
            Report::Release => {
                if let Some(opacity) = self.controls.ruler.held.take() {
                    cx.notify();
                    self.set_opacity(opacity, cx);
                }
            }
            Report::Opacity(opacity) => {
                self.controls.ruler.held = None;
                cx.notify();
                self.set_opacity(opacity, cx);
            }
        }
    }

    /// Writes the opacity the ruler was released at, unless a write runs or it
    /// is already the saved one.
    fn set_opacity(&mut self, opacity: f32, cx: &mut Context<Self>) {
        if self.busy() || opacity == self.config.backdrop.opacity {
            return;
        }
        self.save_backdrop(vec![Edit::Opacity(opacity)], cx);
        // Shown at once rather than after the reload, which confirms it.
        self.controls.ruler.saving = self.persistence.saving().then_some(opacity);
    }

    fn save_backdrop(&mut self, edits: Vec<Edit>, cx: &mut Context<Self>) {
        if edits.is_empty() {
            return;
        }
        self.save_native(
            move || {
                edits
                    .into_iter()
                    .try_for_each(|edit| Config::save_backdrop(edit).map_err(crate::Error::from))
            },
            cx,
        );
    }

    fn choose_backdrop_picture(&mut self, cx: &mut Context<Self>) {
        let chosen = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(fl!("settings-theme-backdrop-choose").into()),
        });
        // An opaque background would hide the picture just chosen.
        let opaque = !self.config.backdrop.translucent();
        cx.spawn(async move |this, cx| {
            let path = match chosen.await {
                Ok(Ok(Some(paths))) => paths.into_iter().next(),
                Ok(Err(error)) => {
                    tracing::warn!(%error, "Could not open the picture chooser");
                    None
                }
                Ok(Ok(None)) | Err(_) => None,
            };
            let Some(path) = path else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.save_native(
                    move || {
                        // Refused here, the error shows in Settings rather
                        // than only in the log once the window tries it.
                        crate::backdrop::decode(&path)?;
                        Config::save_backdrop(Edit::Image(Some(path)))?;
                        if opaque {
                            Config::save_backdrop(Edit::Opacity(IMAGE_OPACITY))?;
                        }
                        Ok(())
                    },
                    cx,
                );
            });
        })
        .detach();
    }
}

#[cfg(test)]
impl Controls {
    pub(in crate::settings_window) fn ruler_held(&self) -> Option<f32> {
        self.ruler.held
    }

    pub(in crate::settings_window) fn set_ruler_saving(&mut self, opacity: f32) {
        self.ruler.saving = Some(opacity);
    }
}
