// ABOUTME: Confetti's painter: the dot rail, the tilted paper label, the motifs, the four backings, the zigzag and the cropped disc.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 19's painted plate (PRD §44), inside [`super`]'s constants: the
//! 70-unit left rail of dots, `C`'s backing (plain ground, a contrasting square,
//! three lines or a dark disc), `F`'s motif bobbing about y = 39 with a stock
//! rim when the motif and backing merge, the slightly tilted paper label over
//! the decorative field, the far end's zigzag and cropped second-ink disc, and
//! the folded tab's 11-unit motif on the same backing with the dots, zigzag and
//! disc left out.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading) and [`super`]'s ink helpers,
//! every polygon from [`super`]'s geometry and every size from the
//! supermodule's constants: this module chooses none of them. The motif's bounce
//! is the only thing that reads a clock, through [`super::bounce`], which stands
//! at the midpoint y = 39 where the plate may not animate; the folded tab reads
//! no clock.

use gpui::{
    AnyElement, Bounds, FontWeight, PathBuilder, Pixels, Window, canvas, div, point, prelude::*,
    px, rgb,
};
use spaceport_widgets::fonts::StyledFont;

use super::super::display::{Density, Metrics, Style};
use super::super::measure::{Placement, Rect};
use super::super::paint::Ink;
use super::super::palette::Reading;
use super::{
    BORDER, Cut, DOT_RADIUS, DOTS, Form, Frame, LABEL_STROKE, LINE_PITCH, LINE_THICKNESS,
    SQUARE_TILT, TAB_LINE_PITCH, TAB_LINE_THICKNESS, TEXT_LEAD, TEXT_TRAIL, ZIGZAG_WIDTH,
    backing_disc, backing_half, backing_ink, backing_lines, backing_square, burst_counter,
    burst_points, circle, clip_to_rect, column_height, cropped_disc, cut_of, dot, form_of,
    label_muted, label_quad, label_text, merges, motif_centre, motif_radius, paired, rim_ink,
    rim_outline, rim_width, ringed, scene_bounce, second, square_counter, square_inner,
    square_outer, square_points, triangle, triangle_counter, zigzag,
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
/// tab's 26 px motif box) and the words the lead leaves.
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
        Some(scene) => box_.child(art(scene, metrics, reading, ink.text_size)),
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
fn art(scene: Scene, metrics: Metrics, reading: Reading, text_size: f32) -> AnyElement {
    let selector = match scene.density {
        Density::Expanded => "identity-confetti",
        Density::Tab => "identity-confetti-tab",
    };
    div()
        .debug_selector(move || selector.into())
        .absolute()
        .size_full()
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    paint(bounds, window, &scene, metrics, reading, text_size)
                },
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The expanded plate's words — the project above the host line, vertically
/// centered in the plate — or the folded tab's line, in the column the motif box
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
    // The expanded words stand on the paper label, so they take the inks held
    // to the text floor over the label's stock; the folded tab draws its words
    // on the plate's ground.
    let words_reading = match display.density {
        Density::Expanded => Reading {
            text: label_text(reading),
            muted: label_muted(reading),
            ..reading
        },
        Density::Tab => reading,
    };
    let line =
        div()
            .flex()
            .items_center()
            .gap(px(metrics.gap))
            .children(display.line.iter().map(|part| {
                super::super::paint::part_of(part.role, &part.shaped(), words_reading, ink)
            }));
    let column = match &display.project {
        Some(project) => div()
            .flex()
            .flex_col()
            .gap(px(metrics.gap))
            .child(project_line(project, words_reading, ink))
            .child(line),
        None => div().flex().child(line),
    };
    let (lead, trail) = match display.density {
        Density::Expanded => (TEXT_LEAD, TEXT_TRAIL),
        Density::Tab => (
            metrics.inset + metrics.mark + metrics.mark_gap,
            metrics.inset,
        ),
    };
    // The badge's 1 px border shifts absolute children inward; the lead and the
    // art box are measured from the plate's outer edge, so the column subtracts
    // that pixel as the art canvas does.
    div()
        .absolute()
        .left(px(rect.left - plate.left - BORDER))
        .top(px(rect.top - plate.top - BORDER))
        .w(px(rect.width()))
        .h(px(rect.height()))
        .flex()
        .items_center()
        .pl(px(lead))
        .pr(px(trail))
        .child(column)
        .into_any_element()
}

/// The expanded plate's project line: the configured project face at
/// [`Style::Confetti`]'s scale, at the semibold weight the measure step shapes
/// it in, on a single line so a grown plate keeps its words inside (AX-02).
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

/// Strokes `points` — already in the window's pixels — in `colour` at `width`,
/// closed back to the start.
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
/// `colour` at `width`: the zigzag is never closed back to its start.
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

/// Paints the plate: the expanded plate or the folded tab's motif (PRD §44).
fn paint(
    bounds: Bounds<Pixels>,
    window: &mut Window,
    scene: &Scene,
    metrics: Metrics,
    reading: Reading,
    text_size: f32,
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
            paint_expanded(window, plate, scene, reading, text_size);
        }
        Density::Tab => paint_tab(window, Frame::tab(metrics).at(ox, oy), scene, reading),
    }
}

/// `C`'s backing geometry at one density: the centre, the half-extent and the
/// three lines' pitch and thickness.
#[derive(Clone, Copy)]
struct Backing {
    /// The backing's centre on the field.
    centre: (f32, f32),
    /// The disc's radius and the square's and lines' half-extent.
    half: f32,
    /// The three lines' pitch.
    pitch: f32,
    /// The three lines' thickness.
    thickness: f32,
}

/// `F`'s motif geometry at one density: the centre, the radius, the rim's ink
/// when the motif and backing merge, and the rim's width.
#[derive(Clone, Copy)]
struct Motif {
    /// The motif's centre (the expanded plate's bobbing y).
    centre: (f32, f32),
    /// The motif's radius.
    radius: f32,
    /// The rim ink, when a rim is drawn.
    rim: Option<u32>,
    /// The rim's width.
    rim_width: f32,
    /// `C` 2's three bars, when the rim is clipped to the backing's own shape
    /// so it never paints over the field.
    rim_clip: Option<[[(f32, f32); 4]; 3]>,
}

/// Paints `C`'s backing shape in `ink` on the field, if `C` draws one.
fn paint_backing(window: &mut Window, frame: &Frame, cut: u8, geometry: Backing, ink: u32) {
    match cut_of(cut) {
        Cut::PlainGround => {}
        Cut::ContrastingSquare => fill_sheet(
            window,
            frame,
            &backing_square(geometry.centre, geometry.half),
            ink,
        ),
        Cut::ThreeLines => {
            for line in backing_lines(
                geometry.centre,
                geometry.half,
                geometry.pitch,
                geometry.thickness,
            ) {
                fill_sheet(window, frame, &line, ink);
            }
        }
        Cut::DarkDisc => fill_sheet(
            window,
            frame,
            &backing_disc(geometry.centre, geometry.half),
            ink,
        ),
    }
}

/// Paints `form`'s motif in the session dye, its counters in the paper stock,
/// with an optional stock rim about the motif's own silhouette when the motif
/// and `C`'s backing would merge.
fn paint_motif(window: &mut Window, frame: &Frame, form: u8, geometry: Motif, reading: Reading) {
    let ink = reading.mark;
    let counter = reading.stock;
    let centre = geometry.centre;
    let radius = geometry.radius;
    if let Some(rim_ink) = geometry.rim {
        for outline in rim_outline(form, centre, radius, geometry.rim_width) {
            match &geometry.rim_clip {
                Some(bars) => {
                    for bar in bars {
                        fill_sheet(window, frame, &clip_to_rect(&outline, bar), rim_ink);
                    }
                }
                None => fill_sheet(window, frame, &outline, rim_ink),
            }
        }
    }
    match form_of(form) {
        Form::RingedCircle => {
            let (outer, ring, inner) = ringed(radius);
            fill_disc(window, frame, centre, outer, ink);
            fill_disc(window, frame, centre, ring, counter);
            fill_disc(window, frame, centre, inner, ink);
        }
        Form::SixPointBurst => {
            fill_sheet(window, frame, &burst_points(centre, radius), ink);
            fill_disc(window, frame, centre, burst_counter(radius), counter);
        }
        Form::NestedTiltedSquares => {
            fill_sheet(
                window,
                frame,
                &square_points(centre, square_outer(radius), SQUARE_TILT),
                ink,
            );
            fill_sheet(
                window,
                frame,
                &square_points(centre, square_counter(radius), SQUARE_TILT),
                counter,
            );
            fill_sheet(
                window,
                frame,
                &square_points(centre, square_inner(radius), -SQUARE_TILT),
                ink,
            );
        }
        Form::OutlinedTriangle => {
            fill_sheet(window, frame, &triangle(centre, radius), ink);
            fill_sheet(
                window,
                frame,
                &triangle(centre, triangle_counter(radius)),
                counter,
            );
        }
        Form::PairedDots => {
            for (dot_centre, dot) in paired(centre, radius) {
                fill_disc(window, frame, dot_centre, dot, ink);
            }
        }
    }
}

/// The expanded plate: the dot rail, `C`'s backing, `F`'s bobbing motif with its
/// rim, the far end's zigzag and cropped second-ink disc, and the slightly
/// tilted paper label above the field.
fn paint_expanded(
    window: &mut Window,
    plate: Rect,
    scene: &Scene,
    reading: Reading,
    text_size: f32,
) {
    let frame = Frame::expanded(plate);
    let centre = motif_centre(scene.density);
    // The 70-unit left rail filled with dots.
    for index in 0..DOTS {
        fill_disc(window, &frame, dot(index), DOT_RADIUS, reading.mark);
    }
    // `C`'s backing stands on the rest line y = 39 and does not bounce.
    let backing = Backing {
        centre,
        half: backing_half(scene.density),
        pitch: LINE_PITCH,
        thickness: LINE_THICKNESS,
    };
    if let Some(ink) = backing_ink(scene.cut, reading) {
        paint_backing(window, &frame, scene.cut, backing, ink);
    }
    // `F`'s motif bounces about y = 39; a rim keeps its outline when the motif
    // and `C`'s backing merge.
    let rim = if merges(scene.cut, reading) {
        backing_ink(scene.cut, reading).map(|ink| rim_ink(reading, ink))
    } else {
        None
    };
    let rim_clip = if rim.is_some() && cut_of(scene.cut) == Cut::ThreeLines {
        Some(backing_lines(
            centre,
            backing.half,
            backing.pitch,
            backing.thickness,
        ))
    } else {
        None
    };
    let motif = Motif {
        centre: (centre.0, centre.1 + scene.bounce),
        radius: motif_radius(scene.density),
        rim,
        rim_width: rim_width(scene.density),
        rim_clip,
    };
    paint_motif(window, &frame, scene.form, motif, reading);
    // The far end: the zigzag in the dye and the cropped second-ink disc.
    stroke_sheet_open(
        window,
        &frame,
        &zigzag(),
        reading.mark,
        ZIGZAG_WIDTH * frame.ux,
    );
    fill_sheet(window, &frame, &cropped_disc(), second(reading));
    // The slightly tilted paper label over the decorative field, filled in the
    // paper stock with a hairline of the session dye. Its height follows the
    // word column so both lines stay inside it at 200% text (AX-02).
    let label = label_quad(plate.height(), column_height(text_size));
    fill_sheet(window, &frame, &label, reading.stock);
    stroke_sheet(
        window,
        &frame,
        &label,
        reading.mark,
        LABEL_STROKE * frame.ux,
    );
}

/// The folded tab: `C`'s backing and the motif at radius 11 on the same field,
/// leaving out the dot field, the zigzag and the cropped disc (PRD §44).
fn paint_tab(window: &mut Window, frame: Frame, scene: &Scene, reading: Reading) {
    let centre = motif_centre(scene.density);
    let backing = Backing {
        centre,
        half: backing_half(scene.density),
        pitch: TAB_LINE_PITCH,
        thickness: TAB_LINE_THICKNESS,
    };
    if let Some(ink) = backing_ink(scene.cut, reading) {
        paint_backing(window, &frame, scene.cut, backing, ink);
    }
    let rim = if merges(scene.cut, reading) {
        backing_ink(scene.cut, reading).map(|ink| rim_ink(reading, ink))
    } else {
        None
    };
    let rim_clip = if rim.is_some() && cut_of(scene.cut) == Cut::ThreeLines {
        Some(backing_lines(
            centre,
            backing.half,
            backing.pitch,
            backing.thickness,
        ))
    } else {
        None
    };
    let motif = Motif {
        centre,
        radius: motif_radius(scene.density),
        rim,
        rim_width: rim_width(scene.density),
        rim_clip,
    };
    paint_motif(window, &frame, scene.form, motif, reading);
}
