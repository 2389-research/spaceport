// ABOUTME: Confetti's painter (Atlas volumeArt ix = 3): the rail, dots, cropped disc, lines, tilted label, zigzag, motif, backings and tab.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 19's painted plate (PRD §44, Atlas `volumeArt` `ix = 3`), inside
//! [`super`]'s constants: the field fill (the Full-colour parity literal or the
//! paper `P`), the 70-unit yellow rail of dots, the cropped companion disc, the
//! six slanted lines, the tilted label slabs, the open yellow zigzag, `C`'s
//! backing and `F`'s motif bouncing about y = 39, and the folded tab's
//! `confetti(14, 14, 11)` on the 28-unit mini canvas.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading) and the Atlas `volumeInk` helpers
//! in [`super`], every polygon from [`super`]'s geometry and every size from
//! the supermodule's constants: this module chooses none of them. The expanded
//! motif is the only thing that reads a clock, through [`super::scene_bounce`],
//! which stands at the midpoint y = 39 where the plate may not animate; the
//! folded tab reads no clock.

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
    BORDER, Cut, DISC_RADIUS, DOT_RADIUS, DOTS, Form, Frame, LINE_PITCH, LINE_STROKE,
    LINE_THICKNESS, PAIR_STROKE, PLATE_HEIGHT, PLATE_WIDTH, RAIL_WIDTH, SQUARE_TILT,
    TEXT_COLUMN_WIDTH, TEXT_LEAD, TRIANGLE_STROKE, ZIGZAG_WIDTH, accent, backing_disc,
    backing_lines, backing_square, burst_points, circle, companion, cropped_disc, cut_of, dot,
    field, form_of, hue, ink, label_band, label_face_centre, label_muted, label_slabs, label_text,
    motif_centre, motif_radius, needs_rim, paired, rim_ink, rim_outline, rim_width, ring_width,
    scene_bounce, slanted_lines, square_inner, square_outer, square_points, third, triangle,
    zigzag,
};

/// Everything one plate's canvas paints, as plain data.
#[derive(Clone, Copy, Debug)]
struct Scene {
    /// The motif's bounce offset down the plate in sheet units: the expanded
    /// plate's clock, zero at the midpoint y = 39 and never read in the folded
    /// tab.
    bounce: f32,
    /// `C`: the backing shape.
    cut: u8,
    /// The plate's density: the expanded plate or the folded tab.
    density: Density,
    /// `F`: the motif.
    form: u8,
}

/// The final inks one plate paints, from the Atlas `volumeInk` blends, and
/// the colour mode and hue that produced them.
#[derive(Clone, Copy)]
struct Pigments {
    accent: u32,
    companion: u32,
    hue: u32,
    ink: u32,
    mode: ColorMode,
    paper: u32,
    third: u32,
}

/// `C = 2`'s three line bars, the clip for a rim painted only across them.
type Bars = [[(f32, f32); 4]; 3];

/// A motif's paper rim: its ink and, for `C = 2`, the bars it is clipped to.
type Rim = (u32, Option<Bars>);

/// One motif's painted geometry at its density: its bobbing centre, radius,
/// paper rim and rim width.
#[derive(Clone, Copy)]
struct Motif {
    /// The motif's centre, including the expanded plate's bounce.
    centre: (f32, f32),
    /// The motif's radius.
    radius: f32,
    /// The paper rim when the Atlas pair merges.
    rim: Option<Rim>,
    /// The rim's width in sheet units.
    rim_width: f32,
}

/// The scene one plate draws from `ink`, or `None` where the workspace holds
/// every slot and there is no motif to draw (H-06).
fn scene(placement: &Placement, ink: &Ink<'_>) -> Option<Scene> {
    let display = &placement.display;
    let inputs = display.commit.art.inputs?;
    let density = display.density;
    Some(Scene {
        bounce: scene_bounce(density, ink.animates),
        cut: inputs.cut,
        density,
        form: inputs.form,
    })
}

/// The Confetti body inside `paint::badge`'s plate: the art canvas (or the
/// tab's 26 px art box) and the words the lead leaves.
pub(crate) fn body(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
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
    let box_ = match scene(placement, ink) {
        Some(scene) => box_.child(art(scene, metrics, reading, ink)),
        None => box_,
    };
    div()
        .child(box_)
        .child(words(placement, metrics, reading, ink, plate))
        .into_any_element()
}

/// The art canvas inside the mask box, under the density's own selector:
/// `identity-confetti` on the expanded plate and `identity-confetti-tab` on the
/// folded tab, so a proof reads one canvas and never the other.
fn art(scene: Scene, metrics: Metrics, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let selector = match scene.density {
        Density::Expanded => "identity-confetti",
        Density::Tab => "identity-confetti-tab",
    };
    let mode = ink.color_mode;
    let tint = hue(ink.tint, ink.theme.primary());
    div()
        .debug_selector(move || selector.into())
        .absolute()
        .size_full()
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    paint(bounds, window, &scene, metrics, reading, mode, tint)
                },
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The expanded plate's words — the project above the host line, centred on
/// the label's paper face — or the folded tab's line in the column the art box
/// leaves.
fn words(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    let display = &placement.display;
    let rect = placement.rect;
    // The expanded words stand on the label's paper face, so they take the
    // inks held to the text floor over that face's stock; the folded tab draws
    // its words on the plate's ground.
    let words_reading = match display.density {
        Density::Expanded => Reading {
            text: label_text(reading),
            muted: label_muted(reading),
            ..reading
        },
        Density::Tab => reading,
    };
    let word_line = |parts| line_of(parts, metrics.gap, words_reading, ink);
    let column = match &display.project {
        Some(project) => div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(metrics.gap))
            .child(project_line(project, words_reading, ink))
            .child(word_line(&display.line)),
        None => div().flex().child(word_line(&display.line)),
    };
    // The badge's 1 px border shifts absolute children inward; the plate's
    // own geometry is measured from its outer edge, so the origin subtracts
    // that pixel as the art canvas does.
    let origin = div()
        .absolute()
        .left(px(rect.left - plate.left - BORDER))
        .top(px(rect.top - plate.top - BORDER))
        .w(px(rect.width()))
        .h(px(rect.height()));
    match display.density {
        Density::Expanded => {
            let frame = Frame::expanded(plate);
            let centre = label_face_centre();
            let band = label_band(plate.height());
            let top = centre.1 * frame.uy - band / 2.;
            origin
                .child(
                    div()
                        .absolute()
                        .left(px(TEXT_LEAD * frame.ux))
                        .top(px(top))
                        .w(px(TEXT_COLUMN_WIDTH * frame.ux))
                        .h(px(band))
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .child(column),
                )
                .into_any_element()
        }
        Density::Tab => origin
            .flex()
            .items_center()
            .pl(px(metrics.inset + metrics.mark + metrics.mark_gap))
            .pr(px(metrics.inset))
            .child(column)
            .into_any_element(),
    }
}

/// One line of the display list, in the face and size each part states.
fn line_of(
    parts: &[super::super::display::Part],
    gap: f32,
    reading: Reading,
    ink: &Ink<'_>,
) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(px(gap))
        .children(
            parts
                .iter()
                .map(|part| detail_part(part.role, &part.shaped(), reading, ink)),
        )
        .into_any_element()
}

/// One part of the expanded host line at the body's own size and 1.0 line
/// height, in the colour its role states and the face the model shapes it in.
fn detail_part(role: Role, content: &str, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let size = ink.text_size;
    div()
        .debug_selector(move || selector(role).into())
        .flex_none()
        .text_size(px(size))
        .line_height(px(size))
        .text_font(ink.mono)
        .font_weight(crate::config::font_for(ink.mono).weight)
        .text_color(rgb(role_colour(role, reading)))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(content))
        .into_any_element()
}

/// The expanded plate's project line: the configured project face at
/// [`Style::Confetti`]'s `31 / 16` scale, semibold, one line high so the fitted
/// room and the painted words agree (AX-02).
fn project_line(project: &str, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let size = Style::Confetti.project_size(ink.text_size);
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

/// `points` cut to the axis-aligned rectangle `rect` (four corners clockwise
/// from the upper left): Sutherland–Hodgman, so `C = 2`'s rim is painted only
/// across its three bars. A polygon that misses the rectangle answers empty.
fn clip_to_rect(points: &[(f32, f32)], rect: &[(f32, f32); 4]) -> Vec<(f32, f32)> {
    let (left, top) = (rect[0].0, rect[0].1);
    let (right, bottom) = (rect[2].0, rect[2].1);
    let clipped = clip_half_plane(points, true, left, true);
    let clipped = clip_half_plane(&clipped, true, right, false);
    let clipped = clip_half_plane(&clipped, false, top, true);
    clip_half_plane(&clipped, false, bottom, false)
}

/// `points` kept on the `keep_greater` side of the vertical (`x_axis`) or
/// horizontal line at `bound`, with the edge crossings interpolated.
fn clip_half_plane(
    points: &[(f32, f32)],
    x_axis: bool,
    bound: f32,
    keep_greater: bool,
) -> Vec<(f32, f32)> {
    if points.is_empty() {
        return Vec::new();
    }
    let coord = |p: (f32, f32)| if x_axis { p.0 } else { p.1 };
    let inside = |p: (f32, f32)| {
        let value = coord(p);
        if keep_greater {
            value >= bound
        } else {
            value <= bound
        }
    };
    let mut out = Vec::with_capacity(points.len() + 2);
    for index in 0..points.len() {
        let p = points[index];
        let q = points[(index + 1) % points.len()];
        let (p_in, q_in) = (inside(p), inside(q));
        if p_in {
            out.push(p);
        }
        if p_in != q_in {
            let (p_value, q_value) = (coord(p), coord(q));
            let t = if (q_value - p_value).abs() < f32::EPSILON {
                0.
            } else {
                (bound - p_value) / (q_value - p_value)
            };
            out.push((p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t));
        }
    }
    out
}

/// Fills `points` — already in the window's pixels — with `colour`.
fn fill_points(window: &mut Window, points: &[(f32, f32)], colour: u32) {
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

/// Strokes closed `points` — already in the window's pixels — in `colour` at
/// `width`.
fn stroke_points(window: &mut Window, points: &[(f32, f32)], colour: u32, width: f32) {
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
    builder.close();
    if let Ok(path) = builder.build() {
        window.paint_path(path, rgb(colour));
    }
}

/// Strokes an open polyline `points` — already in the window's pixels — in
/// `colour` at `width`.
fn stroke_open(window: &mut Window, points: &[(f32, f32)], colour: u32, width: f32) {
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

/// A sheet polygon through `frame`, filled in `colour`.
fn fill_sheet(window: &mut Window, frame: &Frame, points: &[(f32, f32)], colour: u32) {
    let placed: Vec<(f32, f32)> = points.iter().map(|&(x, y)| frame.point(x, y)).collect();
    fill_points(window, &placed, colour);
}

/// A sheet polygon through `frame`, stroked closed in `colour` at `width`.
fn stroke_sheet(
    window: &mut Window,
    frame: &Frame,
    points: &[(f32, f32)],
    colour: u32,
    width: f32,
) {
    let placed: Vec<(f32, f32)> = points.iter().map(|&(x, y)| frame.point(x, y)).collect();
    stroke_points(window, &placed, colour, width);
}

/// An open sheet polyline through `frame`, stroked in `colour` at `width`.
fn stroke_sheet_open(
    window: &mut Window,
    frame: &Frame,
    points: &[(f32, f32)],
    colour: u32,
    width: f32,
) {
    let placed: Vec<(f32, f32)> = points.iter().map(|&(x, y)| frame.point(x, y)).collect();
    stroke_open(window, &placed, colour, width);
}

/// Fills a disc of `radius` about `centre` in the sheet's canvas, in `colour`.
fn fill_disc(window: &mut Window, frame: &Frame, centre: (f32, f32), radius: f32, colour: u32) {
    fill_sheet(window, frame, &circle(centre, radius), colour);
}

/// Strokes a disc's outline of `radius` about `centre` in `colour` at `width`.
fn ring_disc(
    window: &mut Window,
    frame: &Frame,
    centre: (f32, f32),
    radius: f32,
    colour: u32,
    width: f32,
) {
    stroke_sheet(window, frame, &circle(centre, radius), colour, width);
}

/// Fills the expanded field rectangle `(0, 0, W, H)` in `colour`.
fn fill_field(window: &mut Window, frame: &Frame, colour: u32) {
    let field = [
        (0., 0.),
        (PLATE_WIDTH, 0.),
        (PLATE_WIDTH, PLATE_HEIGHT),
        (0., PLATE_HEIGHT),
    ];
    fill_sheet(window, frame, &field, colour);
}

/// The pigments one plate paints from `reading`, `mode` and `hue`.
fn pigments(reading: Reading, mode: ColorMode, hue: u32) -> Pigments {
    Pigments {
        accent: accent(reading, mode, hue),
        companion: companion(reading, mode, hue),
        hue,
        ink: ink(reading, mode, hue),
        mode,
        paper: reading.stock,
        third: third(reading, mode, hue),
    }
}

/// `C`'s backing ink from the plate's already-mixed pigments.
fn backing_pigment(cut: u8, pigments: &Pigments) -> Option<u32> {
    match cut_of(cut) {
        Cut::PlainGround => None,
        Cut::ContrastingSquare => Some(pigments.companion),
        Cut::ThreeLines | Cut::DarkDisc => Some(pigments.ink),
    }
}

/// Paints `C`'s backing shape in `pigments` at `centre` and `radius`.
fn paint_backing(
    window: &mut Window,
    frame: &Frame,
    cut: u8,
    centre: (f32, f32),
    radius: f32,
    pigments: &Pigments,
) {
    match cut_of(cut) {
        Cut::PlainGround => {}
        Cut::ContrastingSquare => fill_sheet(
            window,
            frame,
            &backing_square(centre, radius),
            pigments.companion,
        ),
        Cut::ThreeLines => {
            for line in backing_lines(centre, radius, radius * LINE_PITCH, LINE_THICKNESS) {
                fill_sheet(window, frame, &line, pigments.ink);
            }
        }
        Cut::DarkDisc => fill_sheet(
            window,
            frame,
            &backing_disc(centre, radius * DISC_RADIUS),
            pigments.ink,
        ),
    }
}

/// Paints `form`'s motif in `pigments`, its paper rim first when the Atlas pair
/// merges and is clipped to `C = 2`'s bars where the bars are the backing.
fn paint_motif(window: &mut Window, frame: &Frame, form: u8, pigments: &Pigments, motif: Motif) {
    let (centre, radius) = (motif.centre, motif.radius);
    if let Some((colour, bars)) = motif.rim {
        for outline in rim_outline(form, centre, radius, motif.rim_width) {
            match &bars {
                Some(bars) => {
                    for bar in bars {
                        fill_sheet(window, frame, &clip_to_rect(&outline, bar), colour);
                    }
                }
                None => fill_sheet(window, frame, &outline, colour),
            }
        }
    }
    let stroke = frame.ux;
    match form_of(form) {
        Form::RingedCircle => {
            fill_disc(window, frame, centre, radius, pigments.accent);
            ring_disc(
                window,
                frame,
                centre,
                radius,
                pigments.ink,
                ring_width(radius) * stroke,
            );
        }
        Form::SixPointBurst => {
            fill_sheet(window, frame, &burst_points(centre, radius), pigments.ink);
        }
        Form::NestedTiltedSquares => {
            fill_sheet(
                window,
                frame,
                &square_points(centre, square_outer(radius), SQUARE_TILT),
                pigments.ink,
            );
            fill_sheet(
                window,
                frame,
                &square_points(centre, square_inner(radius), SQUARE_TILT),
                pigments.third,
            );
        }
        Form::OutlinedTriangle => {
            fill_sheet(window, frame, &triangle(centre, radius), pigments.accent);
            stroke_sheet(
                window,
                frame,
                &triangle(centre, radius),
                pigments.ink,
                TRIANGLE_STROKE * stroke,
            );
        }
        Form::PairedDots => {
            for (dot_centre, dot) in paired(centre, radius) {
                fill_disc(window, frame, dot_centre, dot, pigments.accent);
                ring_disc(
                    window,
                    frame,
                    dot_centre,
                    dot,
                    pigments.ink,
                    PAIR_STROKE * stroke,
                );
            }
        }
    }
}

/// The rim `(colour, bars)` for `form` and `cut` when the Atlas pair merges.
fn paint_rim(
    form: u8,
    cut: u8,
    centre: (f32, f32),
    radius: f32,
    reading: Reading,
    pigments: &Pigments,
) -> Option<Rim> {
    if !needs_rim(form, cut, reading, pigments.mode, pigments.hue) {
        return None;
    }
    let backing = backing_pigment(cut, pigments)?;
    let colour = rim_ink(reading, pigments.ink, backing);
    let bars = match cut_of(cut) {
        Cut::ThreeLines => Some(backing_lines(
            centre,
            radius,
            radius * LINE_PITCH,
            LINE_THICKNESS,
        )),
        _ => None,
    };
    Some((colour, bars))
}

/// Paints one confetti's backing, paper rim and form at the scene's bobbing
/// centre.
fn paint_confetti_motif(
    window: &mut Window,
    frame: &Frame,
    scene: &Scene,
    reading: Reading,
    pigments: &Pigments,
) {
    let base = motif_centre(scene.density);
    let centre = (base.0, base.1 + scene.bounce);
    let radius = motif_radius(scene.density);
    paint_backing(window, frame, scene.cut, centre, radius, pigments);
    let rim = paint_rim(scene.form, scene.cut, centre, radius, reading, pigments);
    paint_motif(
        window,
        frame,
        scene.form,
        pigments,
        Motif {
            centre,
            radius,
            rim,
            rim_width: rim_width(scene.density),
        },
    );
}

/// Paints the plate: the expanded plate or the folded tab's motif.
fn paint(
    bounds: Bounds<Pixels>,
    window: &mut Window,
    scene: &Scene,
    metrics: Metrics,
    reading: Reading,
    mode: ColorMode,
    tint: u32,
) {
    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    match scene.density {
        Density::Expanded => {
            let plate = Rect::new(
                ox - BORDER,
                oy - BORDER,
                width + 2. * BORDER,
                height + 2. * BORDER,
            );
            paint_expanded(window, plate, scene, reading, mode, tint);
        }
        Density::Tab => paint_tab(
            window,
            Frame::tab(metrics).at(ox, oy),
            scene,
            reading,
            mode,
            tint,
        ),
    }
}

/// The expanded plate: field, rail, dots, cropped disc, slanted lines, tilted
/// label slabs, zigzag and the animated motif (Atlas `ix === 3`).
fn paint_expanded(
    window: &mut Window,
    plate: Rect,
    scene: &Scene,
    reading: Reading,
    mode: ColorMode,
    tint: u32,
) {
    let frame = Frame::expanded(plate);
    let colours = pigments(reading, mode, tint);
    // The field: the Full-colour parity literal or the paper P in Mono/Tinted.
    fill_field(window, &frame, field(scene.form, colours.paper, mode));
    // The 70-unit yellow rail.
    let rail = [
        (0., 0.),
        (RAIL_WIDTH, 0.),
        (RAIL_WIDTH, PLATE_HEIGHT),
        (0., PLATE_HEIGHT),
    ];
    fill_sheet(window, &frame, &rail, colours.third);
    // The 77 ink dots.
    for index in 0..DOTS {
        fill_disc(window, &frame, dot(index), DOT_RADIUS, colours.ink);
    }
    // The cropped companion disc.
    fill_sheet(window, &frame, &cropped_disc(), colours.companion);
    // The six slanted ink lines.
    for (from, to) in slanted_lines() {
        stroke_sheet_open(
            window,
            &frame,
            &[from, to],
            colours.ink,
            LINE_STROKE * frame.ux,
        );
    }
    // The tilted label: two ink slabs then the paper face.
    let slabs = label_slabs();
    fill_sheet(window, &frame, &slabs[0], colours.ink);
    fill_sheet(window, &frame, &slabs[1], colours.ink);
    fill_sheet(window, &frame, &slabs[2], colours.paper);
    // The open yellow zigzag.
    stroke_sheet_open(
        window,
        &frame,
        &zigzag(),
        colours.third,
        ZIGZAG_WIDTH * frame.ux,
    );
    // The motif: backing first, then the form, at the bobbing centre.
    paint_confetti_motif(window, &frame, scene, reading, &colours);
}

/// The folded tab: `confetti(14, 14, 11)` on the 28-unit mini canvas, leaving
/// out the rail, dots, cropped disc, lines, label and zigzag.
fn paint_tab(
    window: &mut Window,
    frame: Frame,
    scene: &Scene,
    reading: Reading,
    mode: ColorMode,
    tint: u32,
) {
    let colours = pigments(reading, mode, tint);
    paint_confetti_motif(window, &frame, scene, reading, &colours);
}
