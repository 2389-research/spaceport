// ABOUTME: Palace's painter: the stepped plate, the marquee frames, two five-bar fans, the chasing bulbs and the folded fan with its crossbands and outline.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 33's painted plate (D3.33, Atlas `volumeArt` `ix = 17`), inside
//! [`super`]'s constants: the stepped `.folio.t32` plate in its dark dyed ground
//! with a 1 px edge, the `1 + C` nested marquee frames, the two five-bar fans at
//! x = 46 and x = 344, the 29-bulb chase along y = 16 and y = 101, the centred
//! host above the `project   /   ordinal` line, and the folded tab's 28 × 28
//! mini fan, `C` dark crossbands and inset accent outline.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading) and [`super`]'s held volume-ink
//! helpers, every polygon, bar and bulb from [`super`]'s geometry, and every
//! size from the supermodule's constants: this module chooses none of them. Only
//! the bulbs read a clock, through [`super::step`], which stands at step zero
//! where the plate may not animate and on the folded tab, which reads no clock.

use gpui::{
    AnyElement, Bounds, FontWeight, PathBuilder, Pixels, Window, canvas, div, point, prelude::*,
    px, rgb,
};
use spaceport_settings::ColorMode;
use spaceport_widgets::fonts::StyledFont;

use super::super::display::{Density, Metrics, Role, Style};
use super::super::measure::{Placement, Rect};
use super::super::paint::{Ink, role_colour, selector};
use super::super::palette::Reading;
use super::{
    BORDER, BULB_COUNT, BULB_ROWS, Frame, MINI_BAR_COUNT, MINI_OUTLINE_WIDTH, SEPARATOR, V_PAD,
    bulb_centre, bulb_radius, circle_points, deep, fan_bars, hue, marquee_frame,
    marquee_frame_count, marquee_ink, marquee_width, mini_bands, mini_bar, mini_ink, mini_outline,
    plate_outline, step,
};

/// Everything one plate's canvas paints, as plain data.
#[derive(Clone, Copy, Debug)]
struct Scene {
    /// `C`: the marquee frame count `1 + C` and the folded tab's crossbands.
    cut: u8,
    /// `F`: the fans' bar heights, the chase's phase offset and the folded fan.
    form: u8,
    /// The chase's step: the expanded plate's clock, zero at rest and never read
    /// in the folded tab.
    step: u32,
}

/// The scene one plate draws from `ink`, or `None` where the workspace holds
/// every slot and there is no marquee to draw (H-06).
fn scene(placement: &Placement, ink: &Ink<'_>) -> Option<Scene> {
    let display = &placement.display;
    let inputs = display.commit.art.inputs?;
    let density = display.density;
    Some(Scene {
        cut: inputs.cut,
        form: inputs.form,
        step: step(ink.animates, density),
    })
}

/// The inks one plate paints with, decided once from the reading and the colour
/// mode.
#[derive(Clone, Copy, Debug)]
struct Inks {
    /// The folded tab's accent: the five bars and the inset outline.
    accent: u32,
    /// The plate's 1 px edge.
    edge: u32,
    /// The marquee's colour: the frames, the fan bars and the bulbs.
    marquee: u32,
    /// The plate's ground and the Atlas paper `P`: the fill and the folded
    /// crossbands.
    paper: u32,
}

impl Inks {
    /// The inks for `reading` in `mode` and `hue`.
    fn of(reading: Reading, mode: ColorMode, hue: u32) -> Self {
        Self {
            accent: mini_ink(reading, mode, hue),
            edge: reading.edge,
            marquee: marquee_ink(reading, mode, hue),
            paper: deep(reading),
        }
    }
}

/// The Palace body inside `paint::badge`'s plate: the stepped plate and its art
/// (or the tab's 26 px art box) and the words.
pub(crate) fn body(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    match placement.display.density {
        Density::Expanded => expanded(placement, metrics, reading, ink, plate),
        Density::Tab => tab(placement, metrics, reading, ink, plate),
    }
}

/// The measured rect in the plate's own pixels, as the handoff clips the plate
/// around the anchor.
fn plate_area(placement: &Placement, plate: Rect) -> Rect {
    let rect = placement.rect;
    Rect::new(
        rect.left - plate.left,
        rect.top - plate.top,
        rect.width(),
        rect.height(),
    )
}

/// The expanded plate: its own stepped plate and edge, the marquee canvas and
/// the centred words.
fn expanded(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    let area = plate_area(placement, plate);
    let scene = scene(placement, ink);
    let hue = hue(ink.tint, ink.theme);
    let inks = Inks::of(reading, ink.color_mode, hue);
    let mut layers: Vec<AnyElement> = Vec::with_capacity(3);
    layers.push(plate_layer(area, inks));
    if let Some(scene) = scene {
        layers.push(art_layer(area, scene, inks));
    }
    layers.push(expanded_words(placement, metrics, reading, ink, area));
    div().children(layers).into_any_element()
}

/// The plate itself: its stepped `.folio.t32` outline filled with the stock and
/// stroked once in its edge.
fn plate_layer(area: Rect, inks: Inks) -> AnyElement {
    div()
        .debug_selector(|| "identity-palace-plate".into())
        .absolute()
        .left(px(area.left))
        .top(px(area.top))
        .w(px(area.width()))
        .h(px(area.height()))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| paint_plate(bounds, window, inks),
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The expanded plate's marquee canvas: the frames, the two fans and the
/// chasing bulbs.
fn art_layer(area: Rect, scene: Scene, inks: Inks) -> AnyElement {
    div()
        .debug_selector(|| "identity-palace".into())
        .absolute()
        .left(px(area.left))
        .top(px(area.top))
        .w(px(area.width()))
        .h(px(area.height()))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| paint_art(bounds, window, &scene, inks),
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The expanded plate's words: the oversized host centred above the
/// `project   /   ordinal` line, the column centred in the plate's `V_PAD`
/// margin so a grown plate keeps every word inside (AX-02).
fn expanded_words(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    area: Rect,
) -> AnyElement {
    let display = &placement.display;
    let mut lines: Vec<AnyElement> = Vec::with_capacity(2);
    if let Some(host) = display.line.iter().find(|part| part.role == Role::Host) {
        lines.push(host_line(host, reading, ink));
    }
    let mut lower: Vec<AnyElement> = Vec::with_capacity(3);
    let ordinal = display.line.iter().find(|part| part.role == Role::Ordinal);
    if let Some(project) = &display.project {
        lower.push(project_line(project, reading, ink));
    }
    if display.project.is_some() && ordinal.is_some() {
        lower.push(separator_line(reading, ink));
    }
    if let Some(ordinal) = ordinal {
        lower.push(ordinal_line(ordinal, reading, ink));
    }
    if !lower.is_empty() {
        lines.push(
            div()
                .flex()
                .items_center()
                .children(lower)
                .into_any_element(),
        );
    }
    let height = (area.height() - 2. * V_PAD).max(0.);
    div()
        .absolute()
        .left(px(area.left))
        .top(px(area.top))
        .w(px(area.width()))
        .h(px(area.height()))
        .child(
            div()
                .absolute()
                .left(px(0.))
                .top(px(V_PAD))
                .w(px(area.width()))
                .h(px(height))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(metrics.gap))
                .children(lines),
        )
        .into_any_element()
}

/// The expanded plate's oversized host, centred on x = 195 and fitted to the
/// Atlas 254 px maximum width (AX-02).
fn host_line(part: &super::super::display::Part, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let size = super::host_size(ink.text_size);
    let content = part.shaped();
    div()
        .debug_selector(|| selector(Role::Host).into())
        .flex_none()
        .text_size(px(size))
        .line_height(px(size))
        .text_font(ink.mono)
        .font_weight(crate::config::font_for(ink.mono).weight)
        .text_color(rgb(role_colour(Role::Host, reading)))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(&content))
        .into_any_element()
}

/// The expanded plate's project word on the lower line, in the configured
/// project face at the body's own size and semibold weight, one line high so
/// the fitted room and the painted words agree (AX-02).
fn project_line(project: &str, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let size = Style::Palace.project_size(ink.text_size);
    div()
        .debug_selector(|| "identity-project".into())
        .flex_none()
        .text_size(px(size))
        .line_height(px(size))
        .text_font(ink.project)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(reading.text))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(project))
        .into_any_element()
}

/// The `"   /   "` between the project and the ordinal on the lower line,
/// shaped in the monospaced face the measure step reserves room for.
fn separator_line(reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let size = Style::Palace.project_size(ink.text_size);
    div()
        .flex_none()
        .text_size(px(size))
        .line_height(px(size))
        .text_font(ink.mono)
        .font_weight(crate::config::font_for(ink.mono).weight)
        .text_color(rgb(role_colour(Role::Ordinal, reading)))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(SEPARATOR))
        .into_any_element()
}

/// The ordinal on the lower line: the display's literal `#n` at the project
/// size in the monospaced face, never elided.
fn ordinal_line(part: &super::super::display::Part, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let role = part.role;
    let size = Style::Palace.project_size(ink.text_size);
    let content = part.shaped();
    div()
        .debug_selector(move || selector(role).into())
        .flex_none()
        .text_size(px(size))
        .line_height(px(size))
        .text_font(ink.mono)
        .font_weight(crate::config::font_for(ink.mono).weight)
        .text_color(rgb(role_colour(Role::Ordinal, reading)))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(&content))
        .into_any_element()
}

/// A rectangle on the sheet as four corners mapped through `frame`.
fn rect_points(frame: &Frame, x: f32, y: f32, width: f32, height: f32) -> Vec<(f32, f32)> {
    [
        (x, y),
        (x + width, y),
        (x + width, y + height),
        (x, y + height),
    ]
    .into_iter()
    .map(|(px_, py_)| frame.point(px_, py_))
    .collect()
}

/// The folded tab: the 26 px art box at the tab's leading inset, holding the
/// mini canvas's fan, crossbands and inset outline when the workspace holds a
/// slot, and the words in the column the box leaves.
fn tab(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    let rect = placement.rect;
    // The mask is the art box in the window's coordinates; the badge's 1 px
    // border shifts every child inward by that pixel, so the element subtracts
    // it to sit exactly on the box the measure step returned.
    let mask = Rect::new(
        placement.mask.left - plate.left - BORDER,
        placement.mask.top - plate.top - BORDER,
        placement.mask.width(),
        placement.mask.height(),
    );
    let box_ = div()
        .debug_selector(|| "identity-mark".into())
        .absolute()
        .left(px(mask.left))
        .top(px(mask.top))
        .w(px(mask.width()))
        .h(px(mask.height()))
        .overflow_hidden();
    let inks = Inks::of(reading, ink.color_mode, hue(ink.tint, ink.theme));
    let box_ = match scene(placement, ink) {
        Some(scene) => box_.child(
            div()
                .debug_selector(|| "identity-palace-tab".into())
                .absolute()
                .size_full()
                .child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, _, window, _| {
                            paint_tab(bounds, window, &scene, inks, metrics)
                        },
                    )
                    .absolute()
                    .size_full(),
                ),
        ),
        None => box_,
    };
    let line = div().flex().items_center().gap(px(metrics.gap)).children(
        placement
            .display
            .line
            .iter()
            .map(|part| super::super::paint::part_of(part.role, &part.shaped(), reading, ink)),
    );
    let lead = metrics.inset + metrics.mark + metrics.mark_gap;
    div()
        .child(box_)
        .child(
            div()
                .absolute()
                .left(px(rect.left - plate.left - BORDER))
                .top(px(rect.top - plate.top - BORDER))
                .w(px(rect.width()))
                .h(px(rect.height()))
                .flex()
                .items_center()
                .pl(px(lead))
                .pr(px(metrics.inset))
                .child(line),
        )
        .into_any_element()
}

/// Fills `points` — already in the window's pixels — with `colour` (opaque
/// sRGB).
fn fill_path(window: &mut Window, points: &[(f32, f32)], colour: u32) {
    if points.len() < 3 {
        return;
    }
    let mut builder = PathBuilder::fill();
    for (index, &(x, y)) in points.iter().enumerate() {
        let to = point(px(x), px(y));
        if index == 0 {
            builder.move_to(to);
        } else {
            builder.line_to(to);
        }
    }
    builder.close();
    if let Ok(path) = builder.build() {
        window.paint_path(path, rgb(colour));
    }
}

/// Strokes the open polyline `points` — already in the window's pixels — in
/// `colour` at `width`.
fn stroke_path(window: &mut Window, points: &[(f32, f32)], colour: u32, width: f32) {
    if points.len() < 2 || width <= 0. {
        return;
    }
    let mut builder = PathBuilder::stroke(px(width));
    for (index, &(x, y)) in points.iter().enumerate() {
        let to = point(px(x), px(y));
        if index == 0 {
            builder.move_to(to);
        } else {
            builder.line_to(to);
        }
    }
    if let Ok(path) = builder.build() {
        window.paint_path(path, rgb(colour));
    }
}

/// A sheet disc about `centre` in the sheet's canvas, filled opaque in
/// `colour`.
fn fill_disc(window: &mut Window, frame: &Frame, centre: (f32, f32), radius: f32, colour: u32) {
    let points: Vec<(f32, f32)> = circle_points(centre, radius)
        .into_iter()
        .map(|(x, y)| frame.point(x, y))
        .collect();
    fill_path(window, &points, colour);
}

/// Paints the plate: its stepped `.folio.t32` outline filled with the stock and
/// stroked once in its edge, inset half a pixel so the 1 px edge lies inside
/// the plate.
fn paint_plate(bounds: Bounds<Pixels>, window: &mut Window, inks: Inks) {
    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let outline: Vec<(f32, f32)> = plate_outline(width, height)
        .into_iter()
        .map(|(x, y)| (ox + x, oy + y))
        .collect();
    fill_path(window, &outline, inks.paper);
    let inset = BORDER / 2.;
    let edge = plate_outline(width - 2. * inset, height - 2. * inset)
        .into_iter()
        .map(|(x, y)| (ox + inset + x, oy + inset + y))
        .collect::<Vec<_>>();
    stroke_path(window, &edge, inks.edge, BORDER);
}

/// Paints the expanded plate's art in the Atlas's painting order: the `1 + C`
/// marquee frames, the two five-bar fans and then the chasing bulbs.
fn paint_art(bounds: Bounds<Pixels>, window: &mut Window, scene: &Scene, inks: Inks) {
    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let frame = Frame::expanded(Rect::new(ox, oy, width, height));
    for n in 0..marquee_frame_count(scene.cut) {
        let points: Vec<(f32, f32)> = marquee_frame(n)
            .into_iter()
            .map(|(x, y)| frame.point(x, y))
            .collect();
        stroke_path(window, &points, inks.marquee, marquee_width(n) * frame.u);
    }
    for bar in fan_bars(scene.form) {
        let points: Vec<(f32, f32)> = bar.into_iter().map(|(x, y)| frame.point(x, y)).collect();
        fill_path(window, &points, inks.marquee);
    }
    for j in 0..BULB_COUNT {
        for row in 0..BULB_ROWS.len() {
            fill_disc(
                window,
                &frame,
                bulb_centre(j, row),
                bulb_radius(scene.step, scene.form, j),
                inks.marquee,
            );
        }
    }
}

/// Paints the folded tab's 28-unit mini canvas: the five fan bars in the held
/// accent, the `C` dark crossbands in the paper and the inset accent outline
/// drawn last (Atlas mini `ix === 17` and `.folio.mini.t32`).
fn paint_tab(
    bounds: Bounds<Pixels>,
    window: &mut Window,
    scene: &Scene,
    inks: Inks,
    metrics: Metrics,
) {
    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let frame = Frame::tab(metrics).at(ox, oy);
    for i in 0..MINI_BAR_COUNT {
        let (x, y, width, height) = mini_bar(scene.form, i);
        fill_path(
            window,
            &rect_points(&frame, x, y, width, height),
            inks.accent,
        );
    }
    for (x, y, width, height) in mini_bands(scene.cut) {
        fill_path(
            window,
            &rect_points(&frame, x, y, width, height),
            inks.paper,
        );
    }
    let outline: Vec<(f32, f32)> = mini_outline()
        .into_iter()
        .map(|(x, y)| frame.point(x, y))
        .collect();
    stroke_path(window, &outline, inks.accent, MINI_OUTLINE_WIDTH * frame.u);
}
