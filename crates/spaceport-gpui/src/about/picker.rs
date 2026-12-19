//! The numbered scene menu: the ten scenes of [`catalog`] in display order, the
//! one on the stage marked, each row a choice of what the stage draws.
//!
//! The menu is the transport's picker opened over the artwork, so it is a child
//! of the stage's own box: it can never reach the reading area, and a short
//! stage scrolls it rather than growing it. Opening it dismisses the display
//! options and the other way round, because two surfaces over one picture is one
//! too many.
//!
//! The order is the catalog's own, which is what Left and Right walk and what
//! 1–9 and 0 name, so the menu never disagrees with the arrows about where a
//! scene sits.

use super::SpaceportWindow;
use super::catalog::Scene;
use super::document::reading_size;
use crate::fonts::StyledFont;
use crate::i18n::fl;
use crate::sidebar::label_text;
use gpui::{prelude::*, *};

/// The debug selector one scene's row draws, by its picker number: a name each,
/// so a test can find a row without building one.
const ROW: [&str; 10] = [
    "about-scene-01",
    "about-scene-02",
    "about-scene-03",
    "about-scene-04",
    "about-scene-05",
    "about-scene-06",
    "about-scene-07",
    "about-scene-08",
    "about-scene-09",
    "about-scene-10",
];

/// The selector the row for `scene` draws.
pub(super) fn row_selector(scene: Scene) -> &'static str {
    ROW[scene.slot() as usize - 1]
}

/// A scene as the transport names it: its slot, its name and the tempo of its
/// score. This is what a control announces whatever it has room to draw.
pub(super) fn label(scene: Scene) -> String {
    fl!(
        "about-transport-scene",
        slot = format!("{:02}", scene.slot()),
        total = format!("{:02}", Scene::ALL.len()),
        scene = scene.name(),
        bpm = tempo(scene)
    )
}

/// The same without the tempo: the first thing a narrow row drops.
pub(super) fn short_label(scene: Scene) -> String {
    fl!(
        "about-transport-scene-short",
        slot = format!("{:02}", scene.slot()),
        total = format!("{:02}", Scene::ALL.len()),
        scene = scene.name()
    )
}

/// The slot alone: what the picker draws where even the scene's name does not
/// fit, while the name it announces is still [`label`].
pub(super) fn slot_label(scene: Scene) -> String {
    fl!(
        "about-transport-slot",
        slot = format!("{:02}", scene.slot()),
        total = format!("{:02}", Scene::ALL.len())
    )
}

/// A scene's tempo, in the words the menu and the transport say it in.
pub(super) fn tempo(scene: Scene) -> String {
    fl!("about-tempo", bpm = format!("{:.0}", scene.bpm()))
}

impl SpaceportWindow {
    /// The scene menu, anchored over the artwork in the stage's own box: one row
    /// a scene, in display order, the one on the stage marked.
    pub(super) fn render_about_picker(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let text = reading_size(self.config.ui.size);
        let on_stage = self.about.scene;
        let mut menu = div()
            .id("about-picker-menu")
            .debug_selector(|| "about-picker-menu".into())
            .role(Role::ListBox)
            .aria_label(fl!("about-picker"))
            .absolute()
            .inset(px(0.))
            .overflow_y_scroll()
            .bg(rgb(self.theme.surface))
            .px(px(text * 0.6))
            .py(px(text * 0.4))
            .text_font(&self.config.terminal)
            .text_size(px(text))
            .line_height(px(super::document::reading_leading(text)))
            .text_color(rgb(self.theme.foreground));
        for scene in Scene::ALL {
            let chosen = scene == on_stage;
            // The scene the stage draws says so with its ground and the accent,
            // as every list the app draws marks the one in use.
            let row = div()
                .id(ElementId::Name(row_selector(scene).into()))
                .debug_selector(move || row_selector(scene).into())
                .role(Role::ListBoxOption)
                .aria_label(label(scene))
                .aria_selected(chosen)
                .flex()
                .items_center()
                .justify_between()
                .gap(px(text * 0.6))
                .px(px(4.))
                .rounded(px(3.))
                .cursor_pointer()
                .hover(|row| row.bg(rgb(self.theme.active)))
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.about.select(scene);
                    this.about.picker = false;
                    cx.notify();
                }))
                .child(label_text(&short_label(scene)))
                .child(div().flex_none().child(label_text(&tempo(scene))));
            menu = menu.child(if chosen {
                row.bg(rgb(self.theme.background))
                    .text_color(crate::menu::accent(&self.theme))
            } else {
                row
            });
        }
        menu
    }
}
