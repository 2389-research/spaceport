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
use super::session::{Field, Ground, Palette, Style, TINT};
use super::transport::control_shell;
use crate::SpaceportWindow;
use crate::fonts::StyledFont;
use crate::i18n::fl;
use crate::sidebar::label_text;
use gpui::{prelude::*, *};

/// One control the display options offer: the stop of the page's keyboard it
/// holds, the words it draws, whether it is the one in use, and whether it
/// carries the tint's own swatch beside those words.
struct Offer {
    chosen: bool,
    field: Field,
    name: String,
    swatch: bool,
}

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
            .children(self.about.options.then(|| self.render_about_options(cx)))
            .children(self.about.picker.then(|| self.render_about_picker(cx)))
    }

    /// The display options, anchored over the artwork: the surface is a child of
    /// the stage's own box, so it can never reach the reading area, and it
    /// replaces the art on a short stage, scrolling inside it rather than growing
    /// past it.
    ///
    /// Every offer is a control that says what it will do: the palette, the
    /// treatment, the lettering and the panel the drawing is previewed on. The
    /// Tint carries the swatch of the colour its marks are drawn in, because a
    /// palette named Tint says nothing about what the reader would get.
    fn render_about_options(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let text = super::document::reading_size(self.config.ui.size);
        let mut panel = div()
            .id("about-options")
            .debug_selector(|| "about-options".into())
            .role(Role::Group)
            .aria_label(fl!("about-transport-options"))
            .absolute()
            .inset(px(0.))
            .flex()
            .flex_col()
            .items_start()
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
            )));
        let palette = Palette::ALL
            .into_iter()
            .map(|offered| Offer {
                chosen: self.about.palette == offered,
                field: match offered {
                    Palette::FullColor => Field::FullColor,
                    Palette::Mono => Field::Mono,
                    Palette::Tint => Field::Tint,
                },
                name: offered.name(),
                swatch: offered == Palette::Tint,
            })
            .collect();
        panel = panel.child(self.render_options_row(fl!("about-options-palette"), palette, cx));
        let styles = Style::ALL
            .into_iter()
            .map(|offered| Offer {
                chosen: self.about.style == offered,
                field: match offered {
                    Style::Vector => Field::Vector,
                    Style::Pixel => Field::Pixel,
                },
                name: offered.name(),
                swatch: false,
            })
            .collect();
        panel = panel.child(self.render_options_row(fl!("about-options-style"), styles, cx));
        panel = panel.child(self.render_options_row(
            fl!("about-options-lettering"),
            vec![Offer {
                chosen: self.about.lettering,
                field: Field::Lettering,
                name: if self.about.lettering {
                    fl!("about-options-lettering-hide")
                } else {
                    fl!("about-options-lettering-show")
                },
                swatch: false,
            }],
            cx,
        ));
        let panels = Ground::ALL
            .into_iter()
            .map(|offered| Offer {
                chosen: self.about.ground == offered,
                field: match offered {
                    Ground::Dark => Field::GroundDark,
                    Ground::Light => Field::GroundLight,
                },
                name: offered.name(),
                swatch: false,
            })
            .collect();
        panel.child(self.render_options_row(fl!("about-options-preview"), panels, cx))
    }

    /// One row of the options: the field's own name and the controls it offers
    /// beside it, wrapping rather than leaving the panel.
    fn render_options_row(&self, name: String, offers: Vec<Offer>, cx: &mut Context<Self>) -> Div {
        let text = super::document::reading_size(self.config.ui.size);
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(text * 0.4))
            .w_full()
            .child(div().flex_none().child(label_text(&name)))
            .children(
                offers
                    .into_iter()
                    .map(|offer| self.render_options_control(offer, cx))
                    .collect::<Vec<_>>(),
            )
    }

    /// One offer of the options, as a control that acts: the one in use says so
    /// with the panel's accent, and the stop the keyboard holds is ringed.
    fn render_options_control(&self, offer: Offer, cx: &mut Context<Self>) -> Stateful<Div> {
        let field = offer.field;
        let held = self.about.focused == field;
        let chosen = offer.chosen;
        control_shell(&self.theme, field.id(), offer.name.clone(), true)
            .flex()
            .flex_row()
            .items_center()
            .gap(px(4.))
            .aria_selected(chosen)
            .when(chosen, |shell| {
                shell
                    .border_1()
                    .border_color(crate::menu::accent(&self.theme))
                    .text_color(crate::menu::accent(&self.theme))
            })
            .when(held, |shell| {
                shell
                    .border_1()
                    .border_color(crate::menu::accent(&self.theme))
            })
            .child(div().flex_none().child(label_text(&offer.name)))
            .when(offer.swatch, |shell| shell.child(swatch()))
            .on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.take_option(field);
                cx.notify();
            }))
    }

    /// Takes one offer of the display options: what the stage draws and how.
    /// Anything else is not an offer, and nothing happens.
    pub(super) fn take_option(&mut self, option: Field) {
        match option {
            Field::FullColor => self.about.show_palette(Palette::FullColor),
            Field::Mono => self.about.show_palette(Palette::Mono),
            Field::Tint => self.about.show_palette(Palette::Tint),
            Field::Vector => self.about.draw_as(Style::Vector),
            Field::Pixel => self.about.draw_as(Style::Pixel),
            Field::Lettering => self.about.toggle_lettering(),
            Field::GroundDark => self.about.preview_on(Ground::Dark),
            Field::GroundLight => self.about.preview_on(Ground::Light),
            _ => {}
        }
    }
}

/// The tint's own colour, as the options show it beside the palette that draws
/// in it.
fn swatch() -> impl IntoElement {
    div()
        .debug_selector(|| "about-tint-swatch".into())
        .flex_none()
        .size(px(10.))
        .rounded(px(2.))
        .bg(rgb(TINT))
}
