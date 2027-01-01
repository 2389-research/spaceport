// ABOUTME: Breakwater's painter: the dyed sun, six paper-arc crests, the sliding foreground sea and the folded sun with sine lines.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 27's painted plate (PRD §52, Atlas `volumeArt` `ix = 11`), inside
//! [`super`]'s constants: the dyed sun at `(263 + 22F, 34 + 4F)`, the six
//! crests at `(252 + 26i, 102 − 26 sin(.72i + .83C))` with four paper arcs
//! each, the two sliding foreground rows of twelve 27-unit waves (the upper in
//! the deep ink and the lower in the companion ink), and the folded tab's mini
//! sun and `1 + C` sine lines.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading) and [`super`]'s held volume-ink
//! helpers, every polygon from [`super`]'s geometry and every size from the
//! supermodule's constants: this module chooses none of them. Only the
//! foreground sea reads a clock, through [`super::phase`], which stands at
//! phase zero where the plate may not animate and on the folded tab.

use gpui::{
    AnyElement, Bounds, FontWeight, PathBuilder, Pixels, Window, canvas, div, point, prelude::*,
    px, rgb,
};
use spaceport_widgets::fonts::StyledFont;

use super::super::display::{Density, Metrics, Style};
use super::super::measure::{Placement, Rect};
use super::super::paint::{Ink, part_of};
use super::super::palette::Reading;
use super::{
    ARC_STROKE, BORDER, CREST_RADIUS, HOST_LEAD, SEA_RADIUS, SEA_ROWS, TAB_LINE_STROKE, TEXT_LEAD,
    TEXT_TRAIL, arc_points, arc_radii, circle_points, crests, deep_ink, hue, phase, sea_ink,
    sea_row, sun_centre, sun_ink, sun_radius, tab_lines, tab_sun_centre, tab_sun_radius,
};

/// Everything one plate's canvas paints, as plain data.
#[derive(Clone, Copy, Debug)]
struct Scene {
    /// `C`: which crest height function and how many folded lines.
    cut: u8,
    /// The plate's density: the expanded woodblock or the folded tab.
    density: Density,
    /// `F`: the sun's centre and radius and the folded sun.
    form: u8,
    /// The foreground sea's phase in radians: the expanded plate's clock,
    /// zero where it may not animate and never read in the folded tab.
    phase: f32,
}

/// The inks one plate paints with, decided once from the reading and the
/// colour mode.
#[derive(Clone, Copy, Debug)]
struct Strokes {
    /// The deep ink `D`: the six crests, the upper foreground row and the
    /// folded tab's sine lines.
    deep: u32,
    /// The companion ink `B`: the lower foreground row.
    sea: u32,
    /// The dyed sun `A`.
    sun: u32,
}

impl Strokes {
    /// The inks for `reading` in `ink`'s colour mode and tint.
    fn of(reading: Reading, ink: &Ink<'_>) -> Self {
        let mode = ink.color_mode;
        let hue = hue(ink.tint, ink.theme);
        Self {
            deep: deep_ink(reading, mode, hue),
            sea: sea_ink(reading, mode, hue),
            sun: sun_ink(reading, mode, hue),
        }
    }
}

/// The scene one plate draws from `ink`, or `None` where the workspace holds
/// every slot and there is no study to draw (H-06).
fn scene(placement: &Placement, ink: &Ink<'_>) -> Option<Scene> {
    let display = &placement.display;
    let inputs = display.commit.art.inputs?;
    let density = display.density;
    Some(Scene {
        cut: inputs.cut,
        density,
        form: inputs.form,
        phase: phase(ink.animates, density),
    })
}

/// The Breakwater body inside `paint::badge`'s plate: the woodblock canvas (or
/// the tab's 26 px art box) and the words the text column leaves.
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

/// The woodblock canvas inside the mask box, under the density's own selector:
/// `identity-breakwater` on the expanded plate and `identity-breakwater-tab` on
/// the folded tab, so a proof reads one canvas and never the other.
fn art(scene: Scene, metrics: Metrics, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let selector = match scene.density {
        Density::Expanded => "identity-breakwater",
        Density::Tab => "identity-breakwater-tab",
    };
    let strokes = Strokes::of(reading, ink);
    div()
        .debug_selector(move || selector.into())
        .absolute()
        .size_full()
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    paint(bounds, window, &scene, metrics, reading, strokes)
                },
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The expanded plate's words — the project above the host line — or the
/// folded tab's line, in the column the art box leaves.
fn words(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    let display = &placement.display;
    let rect = placement.rect;
    let mut line = div().flex().items_center().gap(px(metrics.gap)).children(
        display
            .line
            .iter()
            .map(|part| part_of(part.role, &part.shaped(), reading, ink)),
    );
    if display.density == Density::Expanded {
        // The Atlas sets the host line two units in from the project's origin
        // (`mono(detail, 19, 70, 16)` beside `type(name, 17, …)`).
        line = line.ml(px(HOST_LEAD));
    }
    let column = match &display.project {
        Some(project) => div()
            .flex()
            .flex_col()
            .gap(px(metrics.gap))
            .child(project_line(project, reading, ink))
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
    // The badge's 1 px border shifts absolute children inward; the Atlas
    // measures the lead and the art box from the plate's outer edge, so the
    // column subtracts that pixel as the art canvas does.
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
/// [`Style::Breakwater`]'s scale, at the semibold weight the measure step
/// shapes it in, on the single line the Atlas
/// `type(name, 17, 45, 31, 'Ecz', D, 214)` column states so a grown plate
/// keeps its words inside (AX-02).
fn project_line(project: &str, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let size = Style::Breakwater.project_size(ink.text_size);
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

/// Fills `points` — already in the window's pixels — with `colour` opaque.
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
fn fill_disc(
    window: &mut Window,
    frame: &super::Frame,
    centre: (f32, f32),
    radius: f32,
    colour: u32,
) {
    let points: Vec<(f32, f32)> = circle_points(centre, radius)
        .into_iter()
        .map(|(x, y)| frame.point(x, y))
        .collect();
    fill_path(window, &points, colour);
}

/// The four paper arcs of one wave: the upper half-circles at [`arc_radii`],
/// stroked in the plate's paper at `width`.
fn carve_arcs(
    window: &mut Window,
    frame: &super::Frame,
    centre: (f32, f32),
    radius: f32,
    paper: u32,
    width: f32,
) {
    for arc in arc_radii(radius) {
        if arc <= 0. {
            continue;
        }
        let points: Vec<(f32, f32)> = arc_points(centre, arc)
            .into_iter()
            .map(|(x, y)| frame.point(x, y))
            .collect();
        stroke_path(window, &points, paper, width);
    }
}

/// One Atlas `wave`: the filled disc of `radius` about `centre` in `fill`, then
/// its four paper arcs in `paper`.
fn wave(
    window: &mut Window,
    frame: &super::Frame,
    centre: (f32, f32),
    radius: f32,
    fill: u32,
    paper: u32,
    arc_width: f32,
) {
    fill_disc(window, frame, centre, radius, fill);
    carve_arcs(window, frame, centre, radius, paper, arc_width);
}

/// A sheet polyline through `frame`, stroked open in `colour` at `width`.
fn stroke_sheet(
    window: &mut Window,
    frame: &super::Frame,
    points: &[(f32, f32)],
    colour: u32,
    width: f32,
) {
    let placed: Vec<(f32, f32)> = points.iter().map(|&(x, y)| frame.point(x, y)).collect();
    stroke_path(window, &placed, colour, width);
}

/// Paints the plate: the expanded woodblock or the folded tab's mini canvas
/// (PRD §52).
fn paint(
    bounds: Bounds<Pixels>,
    window: &mut Window,
    scene: &Scene,
    metrics: Metrics,
    reading: Reading,
    strokes: Strokes,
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
            paint_expanded(
                window,
                super::Frame::expanded(plate),
                scene,
                reading,
                strokes,
            );
        }
        Density::Tab => paint_tab(
            window,
            super::Frame::tab(metrics).at(ox, oy),
            scene,
            strokes,
        ),
    }
}

/// Paints the expanded woodblock in the Atlas's order: the sun, the six crests
/// and the two sliding foreground rows (Atlas `volumeArt`, `ix === 11`).
fn paint_expanded(
    window: &mut Window,
    frame: super::Frame,
    scene: &Scene,
    reading: Reading,
    strokes: Strokes,
) {
    let paper = reading.ground;
    let arc_width = ARC_STROKE * frame.u;
    fill_disc(
        window,
        &frame,
        sun_centre(scene.form),
        sun_radius(scene.form),
        strokes.sun,
    );
    for centre in crests(scene.cut) {
        wave(
            window,
            &frame,
            centre,
            CREST_RADIUS,
            strokes.deep,
            paper,
            arc_width,
        );
    }
    for row in 0..SEA_ROWS {
        let row = row as u8;
        let fill = if row == 0 { strokes.deep } else { strokes.sea };
        for centre in sea_row(row, scene.phase) {
            wave(window, &frame, centre, SEA_RADIUS, fill, paper, arc_width);
        }
    }
}

/// Paints the folded tab's 28-unit mini canvas: the sun and `1 + C` dark sine
/// lines (Atlas mini `ix === 11`).
fn paint_tab(window: &mut Window, frame: super::Frame, scene: &Scene, strokes: Strokes) {
    fill_disc(
        window,
        &frame,
        tab_sun_centre(scene.form),
        tab_sun_radius(scene.form),
        strokes.sun,
    );
    let width = TAB_LINE_STROKE * frame.u;
    for line in tab_lines(scene.form, scene.cut) {
        stroke_sheet(window, &frame, &line, strokes.deep, width);
    }
}
