//! Theme > Window backdrop: Solid, Translucent, or Picture, each with only its
//! own controls below. Settings and dialogs stay opaque whatever is chosen.
//!
//! The page draws the Backdrop row, a tile per mode, the picture's row and the
//! opacity ruler from the values it is handed, and reports what a control asks
//! the window to do through `on_report`: the window owns every save, the file
//! chooser, the edits a mode's tile stands for, and the opacity a drag or a
//! write is showing.

use crate::forms;
use crate::look::SettingsLook;
use crate::ui;
use gpui::{prelude::*, *};
use spaceport_i18n::{FluentValue, message};
use spaceport_settings::backdrop::{Backdrop, Material};
use spaceport_settings::catalog;
use spaceport_settings::corners;
use spaceport_widgets::direction::Logical;
use std::{cell::Cell, rc::Rc};

/// The messages the tiles, their hints and the rows under them name.
// keep-sorted start
const BLUR: &str = "settings-theme-backdrop-blur";
const CHANGE: &str = "settings-theme-backdrop-change";
const MICA: &str = "settings-theme-backdrop-mica";
const MICA_HINT: &str = "settings-theme-backdrop-mica-hint";
const OPACITY: &str = "settings-theme-backdrop-opacity";
const PERCENT: &str = "settings-theme-backdrop-percent";
const PICTURE: &str = "settings-theme-backdrop-picture";
const PICTURE_HINT: &str = "settings-theme-backdrop-picture-hint";
const REMOVE: &str = "settings-theme-backdrop-remove";
const SOLID: &str = "settings-theme-backdrop-solid";
const SOLID_HINT: &str = "settings-theme-backdrop-solid-hint";
const TRANSLUCENT: &str = "settings-theme-backdrop-translucent";
const TRANSLUCENT_HINT: &str = "settings-theme-backdrop-translucent-hint";
// keep-sorted end

/// Every id this module names, so a test can check each is a message.
#[cfg(test)]
pub(crate) const MESSAGE_IDS: &[&str] = &[
    // keep-sorted start
    BLUR,
    CHANGE,
    MICA,
    MICA_HINT,
    OPACITY,
    PERCENT,
    PICTURE,
    PICTURE_HINT,
    REMOVE,
    SOLID,
    SOLID_HINT,
    TRANSLUCENT,
    TRANSLUCENT_HINT,
    // keep-sorted end
];

/// The ruler's ends, in percent.
const MIN_PERCENT: i32 = 10;
const MAX_PERCENT: i32 = 100;
/// Ticks this many percent apart; the labeled marks also jump there.
const TICK: usize = 5;
/// The percent marks under the track, in the order they sit along it.
const MARKS: [i32; 5] = [10, 25, 50, 75, 100];
/// The knob's diameter and the track's height around it.
const KNOB: f32 = 16.;
const TRACK: f32 = 22.;
/// The track's id, whose bounds a press lands on.
const TRACK_ID: &str = "settings-backdrop-ruler";

/// What the window shows behind its background.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Solid,
    Translucent,
    Picture,
}

/// The three modes, in the order their tiles list them.
const MODES: [Mode; 3] = [Mode::Solid, Mode::Translucent, Mode::Picture];

impl Mode {
    /// The mode `backdrop` shows: a picture wins over the opacity it lay on
    /// before it was chosen.
    pub fn of(backdrop: &Backdrop) -> Self {
        match (&backdrop.image, backdrop.translucent()) {
            (Some(_), _) => Self::Picture,
            (None, true) => Self::Translucent,
            (None, false) => Self::Solid,
        }
    }

    /// The message naming this mode's tile.
    fn name(self) -> String {
        let id = match self {
            Self::Solid => SOLID,
            Self::Translucent => TRANSLUCENT,
            Self::Picture => PICTURE,
        };
        message(id, &[])
    }

    /// The message saying what this mode does, under the Backdrop row.
    fn description(self) -> String {
        let id = match self {
            Self::Solid => SOLID_HINT,
            Self::Translucent => TRANSLUCENT_HINT,
            Self::Picture => PICTURE_HINT,
        };
        message(id, &[])
    }

    /// The debug selector this mode's tile is found by.
    fn selector(self) -> &'static str {
        match self {
            Self::Solid => "settings-backdrop-solid",
            Self::Translucent => "settings-backdrop-translucent",
            Self::Picture => "settings-backdrop-picture",
        }
    }

    /// How solid this mode's miniature is drawn.
    fn alpha(self) -> f32 {
        match self {
            Self::Solid => 1.,
            Self::Translucent => 0.6,
            Self::Picture => 0.7,
        }
    }
}

/// What a control on the backdrop reports.
#[derive(Clone, Debug, PartialEq)]
pub enum Report {
    /// The blur switch was flipped.
    Blur(bool),
    /// A picture is asked for: the window opens its chooser.
    Choose,
    /// The picture was removed.
    Clear,
    /// The pointer moved the ruler here while the button was down: shown, not
    /// yet written.
    Hold(f32),
    /// The system backdrop a blurred window asks for.
    Material(Material),
    /// A tile was picked: the window switches to this mode.
    Mode(Mode),
    /// The ruler's button came up: the window writes what it holds.
    Release,
    /// The ruler was released here, or a mark was picked: the window writes it.
    Opacity(f32),
}

/// The values one render of the backdrop draws.
pub struct Values<'a> {
    /// The colour a picked tile's border, the ruler's knob and its bubble take.
    pub accent: Rgba,
    /// What shows behind the window, as the window has it saved.
    pub backdrop: &'a Backdrop,
    /// The opacity under the pointer while the button is down: shown, not yet
    /// written.
    pub held: Option<f32>,
    /// Whether this system has more than one blur to pick.
    pub offers_materials: bool,
    /// The chosen picture's file name, as its row shows it; empty without one.
    pub picture: String,
    /// The opacity being written, shown until the write finishes.
    pub showing: Option<f32>,
}

/// What a control reports, as the page's controls share it.
type OnReport = dyn Fn(Report, &mut Window, &mut App);

/// The window backdrop: the Backdrop row, a tile per mode, and the controls the
/// chosen mode has under them.
pub fn backdrop(
    look: SettingsLook<'_>,
    values: Values<'_>,
    on_report: impl Fn(Report, &mut Window, &mut App) + 'static,
) -> Div {
    let on_report: Rc<OnReport> = Rc::new(on_report);
    let drawn = Drawn {
        look,
        values: &values,
        on_report: &on_report,
    };
    div()
        .debug_selector(|| "settings-backdrop".into())
        .flex()
        .flex_col()
        .child(drawn.heading())
        .child(drawn.tiles().py(px(10.)))
        .child(drawn.details())
}

/// One render of the page's values, with the look it draws in and the report its controls
/// answer through.
struct Drawn<'a> {
    look: SettingsLook<'a>,
    values: &'a Values<'a>,
    on_report: &'a Rc<OnReport>,
}

impl<'a> Drawn<'a> {
    /// The mode in use.
    fn mode(&self) -> Mode {
        Mode::of(self.values.backdrop)
    }

    /// The catalogued row, its description saying what the mode in use does.
    fn heading(&self) -> ui::Row<'a> {
        ui::row(self.look, &catalog::THEME_BACKDROP).description(self.mode().description())
    }

    /// A tile per mode, sharing one row.
    fn tiles(&self) -> Div {
        div()
            .row()
            .flex_wrap()
            .gap(px(10.))
            .children(MODES.map(|mode| self.tile(mode)))
    }

    /// One mode as a tile: a miniature over what shows behind it, and its name.
    /// A tile that is not the mode in use is clicked to switch; Picture needs a
    /// file, which the window's chooser supplies.
    fn tile(&self, mode: Mode) -> Stateful<Div> {
        let look = self.look;
        let selected = self.mode() == mode;
        let selector = mode.selector();
        let tile = div()
            .id(selector)
            .debug_selector(move || selector.into())
            .flex_1()
            .min_w(px(132.))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(8.))
            .p(px(10.))
            .rounded(px(corners::CONTROL))
            .border_2()
            .border_color(if selected {
                self.values.accent
            } else {
                rgb(look.active)
            })
            .bg(rgb(look.background))
            .child(
                behind(look, mode)
                    .relative()
                    .w_full()
                    .h(px(76.))
                    .rounded(px(corners::SMALL))
                    .overflow_hidden()
                    .child(
                        div()
                            .absolute()
                            .size_full()
                            .row()
                            .items_center()
                            .justify_center()
                            .child(miniature(look, mode.alpha())),
                    ),
            )
            .child(mode.name());
        if selected {
            return tile;
        }
        let on_report = self.on_report.clone();
        tile.cursor_pointer()
            .on_click(move |_, window, cx| on_report(Report::Mode(mode), window, cx))
    }

    /// The controls the mode in use has, under its tiles.
    fn details(&self) -> Div {
        match self.mode() {
            Mode::Solid => div(),
            Mode::Translucent => self.translucent(),
            Mode::Picture => div()
                .flex()
                .flex_col()
                .child(self.picture_row())
                .child(self.ruler()),
        }
    }

    /// The opacity ruler, the blur switch, and on Windows 11 the material's.
    fn translucent(&self) -> Div {
        let look = self.look;
        let backdrop = self.values.backdrop;
        let blur = backdrop.blur;
        let details = div().flex().flex_col().child(self.ruler()).child(switch(
            look,
            "settings-backdrop-blur",
            message(BLUR, &[]),
            blur,
            Report::Blur(!blur),
            self.on_report,
        ));
        // Only Windows 11 has a second material to choose.
        if !(blur && self.values.offers_materials) {
            return details;
        }
        let mica = backdrop.material == Material::Mica;
        let material = if mica {
            Material::Acrylic
        } else {
            Material::Mica
        };
        details
            .child(switch(
                look,
                "settings-backdrop-mica",
                message(MICA, &[]),
                mica,
                Report::Material(material),
                self.on_report,
            ))
            .child(ui::note(look, message(MICA_HINT, &[])))
    }

    /// The chosen picture's name, with the links that change or remove it.
    fn picture_row(&self) -> Div {
        let look = self.look;
        div()
            .row()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .py(px(8.))
            .child(div().flex_none().child(message(PICTURE, &[])))
            .child(
                div()
                    .row()
                    .items_center()
                    .gap(px(10.))
                    .min_w_0()
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .child(self.values.picture.clone()),
                    )
                    .child(link(
                        "settings-backdrop-change",
                        message(CHANGE, &[]),
                        look.muted,
                        Report::Choose,
                        self.on_report,
                    ))
                    .child(link(
                        "settings-backdrop-remove",
                        message(REMOVE, &[]),
                        look.ink(look.palette[1]),
                        Report::Clear,
                        self.on_report,
                    )),
            )
    }

    /// The opacity the ruler shows: the pointer's while the button is down, the
    /// value being written while one is, else the saved one.
    fn opacity(&self) -> f32 {
        self.values
            .held
            .or(self.values.showing)
            .unwrap_or(self.values.backdrop.opacity)
    }

    /// The ruler: a percent bubble over the knob, the track, its ticks and the
    /// marks that jump to a percent.
    fn ruler(&self) -> Div {
        let look = self.look;
        let accent = self.values.accent;
        let opacity = self.opacity();
        let along = fraction(opacity);
        let percent = (opacity * 100.).round() as i32;
        div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .py(px(8.))
            .child(message(OPACITY, &[]))
            .child(
                div()
                    // Room for the knob and the end labels to overhang.
                    .px(px(KNOB / 2.))
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .relative()
                            .h(px(20.))
                            .child(self.bubble(accent, along, percent)),
                    )
                    .child(self.track(accent, along))
                    .child(div().relative().h(px(8.)).children(ticks(look)))
                    .child(div().relative().h(px(14.)).children(self.marks(percent))),
            )
    }

    /// The percent shown above the knob, on the accent.
    fn bubble(&self, accent: Rgba, along: f32, percent: i32) -> Div {
        let look = self.look;
        let args = &[("percent", FluentValue::from(i64::from(percent)))];
        div()
            .absolute()
            .top_0()
            .left(relative(along))
            .ml(px(-22.))
            .w(px(44.))
            .flex()
            .justify_center()
            .child(
                div()
                    .debug_selector(|| "settings-backdrop-opacity".into())
                    .px(px(6.))
                    .rounded(px(corners::SMALL))
                    .bg(accent)
                    .text_color(rgb(look.text_on(opaque(accent))))
                    .text_size(look.text(11.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(message(PERCENT, args)),
            )
    }

    /// The track the knob slides along: a press lands anywhere at once and a
    /// drag follows the pointer, both reported as the value held; the release
    /// reports it to be written.
    fn track(&self, accent: Rgba, along: f32) -> Stateful<Div> {
        let look = self.look;
        let bounds = Rc::new(Cell::new(Bounds::default()));
        let recorded = bounds.clone();
        let pressed = self.on_report.clone();
        let dragged = self.on_report.clone();
        let released = self.on_report.clone();
        div()
            .id(TRACK_ID)
            .debug_selector(|| TRACK_ID.into())
            .relative()
            .h(px(TRACK))
            .flex()
            .items_center()
            .cursor_pointer()
            .child(
                div()
                    .w_full()
                    .h(px(4.))
                    .rounded_full()
                    .bg(rgb(look.active))
                    .child(div().h_full().w(relative(along)).rounded_full().bg(accent)),
            )
            .child(
                div()
                    .debug_selector(|| "settings-backdrop-knob".into())
                    .absolute()
                    .top(px((TRACK - KNOB) / 2.))
                    .left(relative(along))
                    .ml(px(-KNOB / 2.))
                    .size(px(KNOB))
                    .rounded_full()
                    .bg(rgb(look.foreground))
                    .border_2()
                    .border_color(accent),
            )
            .child(
                canvas(move |bounds, _, _| recorded.set(bounds), |_, _, _, _| {})
                    .absolute()
                    .size_full(),
            )
            .on_mouse_down(
                MouseButton::Left,
                move |event: &MouseDownEvent, window, cx| {
                    hold(event.position.x, bounds.get(), &pressed, window, cx);
                },
            )
            .on_drag(Knob, |_, _, _, cx| cx.new(|_| Empty))
            .on_drag_move(move |event: &DragMoveEvent<Knob>, window, cx| {
                hold(event.event.position.x, event.bounds, &dragged, window, cx);
            })
            .on_mouse_up(MouseButton::Left, release(released.clone()))
            .on_mouse_up_out(MouseButton::Left, release(released))
    }

    /// A mark per labeled percent, jumping to it when clicked.
    fn marks(&self, percent: i32) -> Vec<Stateful<Div>> {
        let look = self.look;
        MARKS
            .into_iter()
            .map(|mark| {
                let color = if mark == percent {
                    look.foreground
                } else {
                    look.muted
                };
                let hover = look.foreground;
                let on_report = self.on_report.clone();
                div()
                    .id(("settings-backdrop-mark", mark as usize))
                    .debug_selector(move || format!("settings-backdrop-mark-{mark}"))
                    .absolute()
                    .top_0()
                    .left(relative(fraction(mark as f32 / 100.)))
                    .ml(px(-18.))
                    .w(px(36.))
                    .flex()
                    .justify_center()
                    .cursor_pointer()
                    .text_size(look.text(11.))
                    .text_color(rgb(color))
                    .hover(move |style| style.text_color(rgb(hover)))
                    .on_click(move |_, window, cx| {
                        on_report(Report::Opacity(mark as f32 / 100.), window, cx)
                    })
                    .child(mark.to_string())
            })
            .collect()
    }
}

/// What the ruler's track drags.
#[derive(Clone, Copy, Debug)]
struct Knob;

/// A thumbnail-size window: a title strip, a sidebar, and a few terminal
/// lines, its background at `alpha` over what is behind it.
fn miniature(look: SettingsLook<'_>, alpha: f32) -> Div {
    let fill = |color: u32| Hsla::from(rgb(color)).opacity(alpha);
    let line = |width: f32, color: u32| div().h(px(3.)).w(px(width)).rounded(px(1.)).bg(rgb(color));
    div()
        .w(px(112.))
        .h(px(60.))
        .flex()
        .flex_col()
        .rounded(px(corners::SMALL))
        .overflow_hidden()
        .border_1()
        .border_color(rgb(look.active))
        .child(div().h(px(8.)).flex_none().bg(fill(look.surface)))
        .child(
            div()
                .row()
                .flex_1()
                .child(div().w(px(28.)).h_full().bg(fill(look.surface)))
                .child(
                    div()
                        .flex_1()
                        .h_full()
                        .p(px(5.))
                        .flex()
                        .flex_col()
                        .gap(px(3.))
                        .bg(fill(look.background))
                        .child(line(36., look.palette[2]))
                        .child(line(52., look.foreground))
                        .child(line(28., look.foreground))
                        .child(line(44., look.palette[3])),
                ),
        )
}

/// A stand-in for what shows behind each mode's miniature.
fn behind(look: SettingsLook<'_>, mode: Mode) -> Div {
    match mode {
        Mode::Solid => div().bg(rgb(look.background)),
        // Stripes of the theme's hues read as "something behind".
        Mode::Translucent => div()
            .row()
            .children((1..=6).map(|hue| div().flex_1().h_full().bg(rgb(look.palette[hue])))),
        Mode::Picture => div().bg(linear_gradient(
            135.,
            linear_color_stop(rgb(look.palette[4]), 0.),
            linear_color_stop(rgb(look.palette[5]), 1.),
        )),
    }
}

/// A tick every [`TICK`] percent, the labeled marks' taller than the rest.
fn ticks(look: SettingsLook<'_>) -> Vec<Div> {
    (MIN_PERCENT..=MAX_PERCENT)
        .step_by(TICK)
        .map(|tick| {
            let major = MARKS.contains(&tick);
            div()
                .absolute()
                .top_0()
                .left(relative(fraction(tick as f32 / 100.)))
                .w(px(1.))
                .h(px(if major { 7. } else { 4. }))
                .bg(rgb(if major { look.muted } else { look.active }))
        })
        .collect()
}

/// Where `opacity` sits along the ruler, from 0 to 1.
fn fraction(opacity: f32) -> f32 {
    let percent = opacity * 100.;
    ((percent - MIN_PERCENT as f32) / (MAX_PERCENT - MIN_PERCENT) as f32).clamp(0., 1.)
}

/// The opacity at `fraction` along the ruler, on a whole percent.
fn opacity_at(fraction: f32) -> f32 {
    let span = (MAX_PERCENT - MIN_PERCENT) as f32;
    let percent = MIN_PERCENT + (fraction.clamp(0., 1.) * span).round() as i32;
    percent as f32 / 100.
}

/// The accent as the opaque colour `Theme::text_on` reads.
fn opaque(accent: Rgba) -> u32 {
    [accent.r, accent.g, accent.b]
        .into_iter()
        .fold(0, |color, channel| {
            (color << 8) | (channel * 255.).round() as u32
        })
}

/// Reports the opacity at `x` along `track` as the value the pointer holds.
fn hold(
    x: Pixels,
    track: Bounds<Pixels>,
    on_report: &Rc<OnReport>,
    window: &mut Window,
    cx: &mut App,
) {
    let width = f32::from(track.size.width).max(1.);
    let held = opacity_at(f32::from(x - track.left()) / width);
    on_report(Report::Hold(held), window, cx);
}

/// What a release does: the window writes the value it holds, so the
/// report carries none and a fast press-release still answers from the
/// one state the window kept.
fn release(on_report: Rc<OnReport>) -> impl Fn(&MouseUpEvent, &mut Window, &mut App) + 'static {
    move |_, window, cx| {
        on_report(Report::Release, window, cx);
    }
}

/// A labelled switch, reporting what flipping it asks for.
fn switch(
    look: SettingsLook<'_>,
    id: &'static str,
    label: String,
    checked: bool,
    report: Report,
    on_report: &Rc<OnReport>,
) -> Stateful<Div> {
    let on_report = on_report.clone();
    forms::control_switch(&look, id, label, checked, true)
        .on_click(move |_, window, cx| on_report(report.clone(), window, cx))
}

/// A link that reports what clicking it asks for.
fn link(
    id: &'static str,
    label: String,
    color: u32,
    report: Report,
    on_report: &Rc<OnReport>,
) -> Stateful<Div> {
    let on_report = on_report.clone();
    div()
        .id(id)
        .debug_selector(move || id.into())
        .flex_none()
        .cursor_pointer()
        .text_color(rgb(color))
        .child(label)
        .on_click(move |_, window, cx| on_report(report.clone(), window, cx))
}

#[cfg(test)]
mod tests;
