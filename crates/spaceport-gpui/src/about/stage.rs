//! The stage the 1.0 layout shows above the transport: one still, in a box of
//! its own, clipped to that box.
//!
//! Slice 1 ships a picture, not a renderer. The still is the Dev Kit's own
//! capture of scene 01 · Outer Track in the Vector treatment at t = 2.000 s,
//! cropped to the 800 × 450 surface the renderer will paint, and embedded in the
//! binary: nothing here reads a file at run time, calls a daemon or fetches
//! anything. There is no clock and no frame job on this route, so nothing on the
//! stage moves and nothing asks the window to repaint.
//!
//! The box is 16:9 of the narrower of its width and the height the rest of the
//! document leaves it, so a compact window shrinks the picture rather than
//! pushing the words off the panel.

use super::document::{Room, reading_size};
use super::session::{Palette, Style};
use crate::SpaceportWindow;
use crate::fonts::StyledFont;
use crate::i18n::fl;
use crate::sidebar::label_text;
use gpui::{prelude::*, *};

/// The instant the still was captured at, in the scene's own seconds. A still
/// has no clock; this is where the renderer and the music will resume from.
pub(super) const AT: f64 = 2.;

/// The still's path in the app's one asset source, where GPUI decodes it off the
/// window thread and keeps the texture. The Dev Kit's capture of scene 01 in the
/// Vector treatment at t = 2.000 s, cropped to its 800 × 450 surface — the kit's
/// 451st row is the surface's own bottom rule.
///
/// Provenance: the Spaceport About Dev Kit, artifact
/// `spaceport-about-dev-kit-source`, path `docs/frames/outer-track-vector.png`
/// (800 × 451, scene 01 · Outer Track, Vector treatment, Full color, dark panel,
/// wordmark on, t = 2.000 s), cropped to its first 800 × 450 rows and checked
/// in as `assets/about/outer-track-vector-800x450.png`.
///
/// The kit's source SHA-256 is
/// `5c51e361953824dc73498d2cd3746b1357ee25f0ce082ead4c3283d61c59bd6f`; the
/// cropped asset's is
/// `12f7d0e078aabf2d8e0e2f3b746ed0e7690720a000aa0c822f5d3d8b6212e648`.
pub(super) const STILL: &str = spaceport_icons::ABOUT_STILL;

impl SpaceportWindow {
    /// The still, in its own clipped box, centred in the panel.
    pub(super) fn render_about_stage(&self, room: &Room, text: f32) -> Div {
        let stage = room.stage(self.about.expanded, text);
        div()
            .debug_selector(|| "about-stage".into())
            .relative()
            .flex_none()
            .w(stage.width)
            .h(stage.height)
            .overflow_hidden()
            .bg(rgb(self.theme.background))
            .child(
                // One element per open, named by the session's own token: a
                // decoded still, and the row it was drawn over, belong to the
                // session that asked for them.
                img(STILL)
                    .id(ElementId::Name(
                        format!("{}-{}", "about-still", self.about.token()).into(),
                    ))
                    .size_full()
                    .object_fit(ObjectFit::Contain)
                    .debug_selector(|| "about-still".into()),
            )
            .children(self.about.options.then(|| self.render_about_options()))
    }

    /// The display options, anchored over the artwork: the surface is a child of
    /// the stage's own box, so it can never reach the reading area, and it
    /// scrolls inside a short stage rather than growing past it.
    ///
    /// What it offers is what the still can say about itself — its scene, its
    /// instant, its palette and its treatment — with the palette and treatment
    /// drawn as the one in use rather than as a choice. The still is one fixed
    /// capture, so recolouring or redrawing it is exactly the kind of control
    /// slice 2 brings, and a control that cannot do what it says is not drawn as
    /// one.
    fn render_about_options(&self) -> Stateful<Div> {
        let text = reading_size(self.config.ui.size);
        let palette = Palette::ALL
            .into_iter()
            .map(|offered| mark(self.about.palette == offered, offered.name()))
            .collect::<Vec<_>>()
            .join("  ");
        let styles = Style::ALL
            .into_iter()
            .map(|offered| mark(self.about.style == offered, offered.name()))
            .collect::<Vec<_>>()
            .join("  ");
        div()
            .id("about-options")
            .debug_selector(|| "about-options".into())
            .absolute()
            .inset(px(0.))
            .overflow_y_scroll()
            .bg(rgb(self.theme.surface))
            .px(px(text * 0.6))
            .py(px(text * 0.4))
            .text_font(&self.config.terminal)
            .text_size(px(text))
            .line_height(px(super::document::reading_leading(text)))
            .text_color(rgb(self.theme.foreground))
            .child(label_text(&fl!(
                "about-options-still",
                slot = format!("{:02}", self.about.scene.slot()),
                scene = self.about.scene.name(),
                seconds = format!("{:.3}", AT)
            )))
            .child(label_text(&fl!("about-options-palette", palette = palette)))
            .child(label_text(&fl!("about-options-style", style = styles)))
            .child(label_text(&fl!(
                "about-options-lettering",
                lettering = if self.about.lettering {
                    fl!("about-options-lettering-on")
                } else {
                    fl!("about-options-lettering-off")
                }
            )))
    }
}

/// One offer of the display options, the one in use marked: the panel says what
/// the still is, and marks the choice rather than pretending to take one.
fn mark(chosen: bool, name: String) -> String {
    if chosen { format!("[{name}]") } else { name }
}
