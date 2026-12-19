//! The stage the 1.0 layout shows above the transport: one scene, in a box of
//! its own, clipped to that box.
//!
//! A frame is the handoff's ([`super::handoff`]): the view asks for a picture at
//! the size this box gives it, the drawing runs off the window's thread, and the
//! picture is painted here, clipped to the stage. Between one picture and the
//! next — and while a new scene's first frame is still being drawn — the stage
//! shows the ground the new look resolves, never the picture it replaced, so the
//! name under the artwork never identifies the scene it has left.
//!
//! The box is 16:9 of the narrower of its width and the height the rest of the
//! document leaves it, so a compact window shrinks the picture rather than
//! pushing the words off the panel. The surfaces the page opens over the artwork
//! — the display options and the scene menu — are children of this box, so they
//! can never reach the reading area.

use super::document::Room;
use super::session::{Palette, Style};
use crate::SpaceportWindow;
use crate::fonts::StyledFont;
use crate::i18n::fl;
use crate::sidebar::label_text;
use gpui::{prelude::*, *};

impl SpaceportWindow {
    /// The box the stage has in a window `viewport` big, which is the box a
    /// frame is drawn for: the one place the stage's size is measured, so the
    /// frame and the element it is painted into never disagree.
    pub(crate) fn about_stage_box(&self, viewport: Size<Pixels>) -> Size<Pixels> {
        let text = super::document::reading_size(self.config.ui.size);
        Room::of(viewport).stage(self.about.expanded, text)
    }

    /// The stage, centred in the panel, holding the frame the handoff draws and
    /// whichever surface the page has opened over it.
    pub(super) fn render_about_stage(&self, room: &Room, cx: &mut Context<Self>) -> Div {
        let text = super::document::reading_size(self.config.ui.size);
        let stage = room.stage(self.about.expanded, text);
        div()
            .debug_selector(|| "about-stage".into())
            .relative()
            .flex_none()
            .w(stage.width)
            .h(stage.height)
            .overflow_hidden()
            .bg(rgb(self.theme.background))
            .child(self.about_frame.clone())
            .children(self.about.options.then(|| self.render_about_options()))
            .children(self.about.picker.then(|| self.render_about_picker(cx)))
    }

    /// The display options, anchored over the artwork: the surface is a child of
    /// the stage's own box, so it can never reach the reading area, and it
    /// scrolls inside a short stage rather than growing past it.
    fn render_about_options(&self) -> Stateful<Div> {
        let text = super::document::reading_size(self.config.ui.size);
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
                "about-options-scene",
                slot = format!("{:02}", self.about.scene.slot()),
                scene = self.about.scene.name()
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

/// One offer of the display options, the one in use marked.
fn mark(chosen: bool, name: String) -> String {
    if chosen { format!("[{name}]") } else { name }
}
