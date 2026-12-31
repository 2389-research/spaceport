// ABOUTME: Connects Session identity controls to the Settings draft.
// ABOUTME: Shows live previews and writes confirmed values to local overrides.
//! Session identity: the page's six controls and its preview are drawn by
//! `spaceport-settings-window`; this hands it the values the window's draft
//! holds, paints the focused pane's badge from them, and writes them when its
//! controls report a confirm.
// i18n: migrated
use super::{PageState, SettingsWindow};
use crate::identity::{
    display::{Density, Role, Style},
    measure::{self, Inputs, Placement},
    orrery,
    paint::{self, Ink},
};
use crate::search_input::SearchInput;
use crate::settings_window::inputs::TintEdit;
use crate::settings_window::persistence::Kind;
use crate::settings_window::ui::parse_hex_input;
use crate::window::identity::shaped;
use gpui::{prelude::*, *};
use spaceport_settings::session_identity_draft::{SessionIdentityChange, save};
use spaceport_settings::{SessionIdentity, Tint};
use spaceport_settings_window::pages::session_identity::{self, Preview, Report, Values};

impl SettingsWindow {
    pub(in crate::settings_window) fn render_session_identity(
        &self,
        window: &Window,
        page: &PageState<'_>,
        cx: &mut Context<Self>,
    ) -> Div {
        let view = cx.entity().downgrade();
        // The globes this render's previews draw, recorded as the page asks for
        // them: their rasters are built off the UI thread once this render
        // returns (MT-02), where the context to spawn and repaint is in hand.
        let globes: std::cell::RefCell<Vec<orrery::Sphere>> = std::cell::RefCell::default();
        // The focused pane's identity, read without allocating in the source
        // window's map, painted with the draft values in force at both sizes
        // and the look this window draws with.
        let preview = |identity: &SessionIdentity| -> Option<Preview> {
            let (expanded, tab) = self.preview_plates(window, identity)?;
            // The ink is the Settings window's own look — its theme and font
            // configuration, as the page around it — while the colour mode and
            // tint come from the draft: the preview shows what saving these
            // values would paint in this window's face.
            let ink = Ink {
                color_mode: identity.color_mode,
                mono: &self.config.terminal,
                project: &self.config.sidebar,
                text_size: self.config.ui.size,
                theme: &self.theme,
                opaque: false,
                tint: identity.tint,
                // The preview is the page the reader is looking at, never the
                // window's own corner: its plates are frozen (ID-05).
                animates: false,
            };
            for plate in [&expanded, &tab] {
                let reading = paint::reading(plate, &ink);
                if let Some(key) = orrery::sphere_key(plate, reading, plate.rect) {
                    globes.borrow_mut().push(key);
                }
            }
            Some(Preview {
                expanded: preview_badge(expanded, &ink, "identity-preview-expanded"),
                tab: preview_badge(tab, &ink, "identity-preview-tab"),
            })
        };
        let hex_input = || {
            self.tint_edit
                .as_ref()
                .map(|edit| (edit.input.clone().into_any_element(), edit.invalid))
        };
        let drawn = session_identity::session_identity(
            page.look,
            Values {
                committed: self.session_identity.committed(),
                failed: self.session_identity_asked.is_some(),
                identity: self.session_identity.shown(),
            },
            preview,
            hex_input,
            move |report, window, cx| {
                let _ = view.update(cx, |this, cx| {
                    this.answer_session_identity(report, window, cx)
                });
            },
        );
        // Each globe the preview drew is a raster: have it built.
        for key in globes.into_inner() {
            crate::window::identity::handoff::prepare_sphere(key, window, cx);
        }
        drawn
    }

    /// Answers what one of the page's controls reported.
    pub(in crate::settings_window) fn answer_session_identity(
        &mut self,
        report: Report,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match report {
            // An arrow, a hover or a control's own pick draws the values and
            // writes nothing.
            Report::Preview(change) => {
                self.session_identity.preview(change);
                cx.notify();
            }
            // The page draws the file's values again at once; a refusal leaves
            // the values asked for in `session_identity_asked`, which the page
            // reads as its retry.
            Report::Confirm => self.confirm_session_identity(cx),
            Report::Retry => {
                if let Some(wanted) = self.session_identity_asked {
                    self.write_session_identity(wanted, cx);
                }
            }
            // The custom tint's hex text opens the field that types it.
            Report::TypeTint => self.begin_tint_edit(window, cx),
        }
    }

    /// Confirms the previewed values: the page draws the file's values again
    /// at once, the asked values stay for a retry and the write runs off the
    /// UI thread.
    pub(in crate::settings_window) fn confirm_session_identity(&mut self, cx: &mut Context<Self>) {
        // A save already running would take the queue and return silently;
        // asking now would show a refusal that never was.
        if self.busy() || self.persistence.closing() {
            return;
        }
        let wanted = self.session_identity.shown();
        self.session_identity.revert();
        self.session_identity_asked = Some(wanted);
        self.write_session_identity(wanted, cx);
    }

    /// Opens the field that types a custom tint at the colour the page shows,
    /// committing or dropping whatever an earlier field held.
    pub(in crate::settings_window) fn begin_tint_edit(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.persistence.quitting() || self.persistence.closing() {
            return;
        }
        if !self.finish_tint_edit(true, cx) {
            self.finish_tint_edit(false, cx);
        }
        let current = match self.session_identity.shown().tint {
            Tint::Custom(color) => format!("{color:06x}"),
            Tint::Theme => String::new(),
        };
        let input = cx.new(SearchInput::new);
        input.update(cx, |input, cx| {
            input.set_text_selected(&current, cx);
            input.set_appearance(self.config.terminal.clone(), self.theme.clone(), cx);
        });
        let focus = input.read(cx).focus.clone();
        // Like Enter: an invalid colour keeps the field open and marked; only
        // Escape discards it.
        let blur = cx.on_blur(&focus, window, |this, _, cx| {
            this.finish_tint_edit(true, cx);
        });
        self.tint_edit = Some(TintEdit {
            input,
            invalid: false,
            _blur: blur,
        });
        window.focus(&focus, cx);
        cx.notify();
    }

    /// Commits or abandons the typed tint colour. A colour that parses
    /// previews the draft and writes nothing; false means the text is not a
    /// colour (or is mid-composition) and the field stays open, marked.
    pub(in crate::settings_window) fn finish_tint_edit(
        &mut self,
        save: bool,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(edit) = &mut self.tint_edit else {
            return true;
        };
        let color = if save {
            if edit.input.read(cx).is_composing() {
                return false;
            }
            let Some(color) = parse_hex_input(edit.input.read(cx).text()) else {
                edit.invalid = true;
                cx.notify();
                return false;
            };
            Some(color)
        } else {
            None
        };
        self.tint_edit = None;
        if let Some(color) = color {
            self.session_identity
                .preview(SessionIdentityChange::Tint(Tint::Custom(color)));
        }
        cx.notify();
        true
    }

    /// Writes `wanted` over the file's values through the managed path, off the
    /// UI thread, and keeps it for a retry unless the write lands.
    pub(in crate::settings_window) fn write_session_identity(
        &mut self,
        wanted: SessionIdentity,
        cx: &mut Context<Self>,
    ) {
        // A save already running would take the queue and return silently; a
        // closing window has stopped taking writes.
        if self.busy() || self.persistence.closing() {
            return;
        }
        let committed = self.session_identity.committed();
        #[cfg(test)]
        if let Some(io) = self.session_identity_io.as_ref() {
            let write = io.write.clone();
            let load = io.load.clone();
            self.save_kind_with_snapshot(
                move || write(committed, wanted).map(|()| None),
                move || load(),
                None,
                Kind::SessionIdentity,
                cx,
            );
            return;
        }
        let load = self.loader(cx);
        self.save_kind_with_snapshot(
            move || {
                // The values live in the local overrides file: prepare_files
                // takes the config lock and answers that path, as every
                // preference write does.
                let path = spaceport_settings::Config::path().map_err(crate::Error::from)?;
                let (_lock, local) =
                    spaceport_settings::Config::prepare_files(&path).map_err(crate::Error::from)?;
                save(&local, &committed, &wanted)
                    .map(|()| None)
                    .map_err(crate::Error::from)
            },
            load,
            None,
            Kind::SessionIdentity,
            cx,
        );
    }
}

/// The page's preview plates, and whether this window can draw them: what the
/// render paints and the native capture fixture's ready check reads.
impl SettingsWindow {
    /// The two plates the page's preview draws for `identity`: both sizes must
    /// fit the focused pane's room, and a pane only the tab fits keeps the
    /// page's sample, as the line under the preview promises both sizes were
    /// drawn over the pane.
    fn preview_plates(
        &self,
        window: &Window,
        identity: &SessionIdentity,
    ) -> Option<(Placement, Placement)> {
        let source = self.source_window.identity.as_ref()?;
        let advance =
            |role: Role, text: &str, at: f32| shaped(window, &self.config, role, text, at);
        // The commit the draft treatment draws, and the corner band that
        // treatment protects: the saved treatment's band may be smaller, so
        // the reserved surfaces are filtered with the draft's own.
        let commit = source.commit.at_treatment(identity.treatment);
        let style = Style::of(identity.treatment);
        let mut plate = style.metrics(Density::Expanded);
        plate.height = measure::expanded_height(style, self.config.ui.size);
        let band = measure::corner_band(source.anchor_right, source.anchor_top, plate);
        let obstacles: Vec<measure::Rect> = source
            .reserved
            .iter()
            .copied()
            .filter(|obstacle| measure::overlaps(&band, obstacle))
            .collect();
        let inputs = Inputs {
            advance: &advance,
            obstacles: &obstacles,
            rtl: crate::direction::is_rtl(),
            start: Density::Expanded,
            text_size: self.config.ui.size,
            usable: source.usable,
        };
        let expanded = measure::fit(&commit, &inputs, Density::Expanded)?;
        let tab = measure::fit(&commit, &inputs, Density::Tab)?;
        Some((expanded, tab))
    }

    /// Whether the page's preview draws `identity` at both sizes over the
    /// focused pane rather than falling back to its sample. The native capture
    /// fixture asks this before it reports the page ready.
    #[cfg(feature = "integration-test")]
    pub(in crate::settings_window) fn preview_draws(
        &self,
        window: &Window,
        identity: &SessionIdentity,
    ) -> bool {
        self.preview_plates(window, identity).is_some()
    }
}

/// One size's badge in a box of the plate's own size, ready to sit in the
/// page's preview row: the painter hangs the plate at the placement's corner,
/// which the preview moves to the box's origin.
fn preview_badge(mut placement: Placement, ink: &Ink<'_>, selector: &'static str) -> AnyElement {
    let width = placement.rect.width();
    let height = placement.rect.height();
    let left = placement.rect.left;
    let top = placement.rect.top;
    placement.rect.left = 0.;
    placement.rect.right = width;
    placement.rect.top = 0.;
    placement.rect.bottom = height;
    placement.mask.left -= left;
    placement.mask.right -= left;
    placement.mask.top -= top;
    placement.mask.bottom -= top;
    div()
        .relative()
        .w(px(width))
        .h(px(height))
        .debug_selector(move || selector.into())
        .child(paint::badge(&placement, None, &[], ink))
        .into_any_element()
}
