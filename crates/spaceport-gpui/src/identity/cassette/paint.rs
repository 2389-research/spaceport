// ABOUTME: Cassette's painter: the paper label stripes, recessed windows, two reels, nine lamps and the folded reel.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 15's painted plate (PRD §40), inside [`super`]'s constants: the
//! dark window strip and recessed windows, the paper label's two dyed stripes,
//! the two reels at (268, 53) and (337, 53) with `F`'s teeth turning at 0.88
//! rad/s and `C`'s hub, rim and upright centre bar, nine lamps along the
//! window's foot and the folded tab's single reel at rest.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading), every disc from [`super`]'s
//! circles and every size from the supermodule's geometry: this module chooses
//! none of them. The expanded plate's teeth are the only thing that reads a
//! clock, through [`super::phase`], which stands at phase zero where the plate
//! may not animate.

use gpui::{
    AnyElement, Bounds, FontWeight, PathBuilder, Pixels, Window, canvas, div, fill, point,
    prelude::*, px, rgb, rgba, size,
};
use spaceport_widgets::fonts::StyledFont;

use super::super::display::{Density, Metrics, Style};
use super::super::measure::{Placement, Rect};
use super::super::paint::Ink;
use super::super::palette::Reading;
use super::{
    BLACK, BORDER, Frame, HUB_HOLE, HUB_RIM, HUB_RIM_STROKE, LAMPS, REEL_FACE, REEL_OUTER,
    REEL_RIM, REINFORCED_RIM, REINFORCED_RIM_STROKE, TAB_CENTRE, TAB_FACE, TAB_OUTER, TAB_RIM,
    TAB_RIM_STROKE, TEXT_LEAD, TEXT_TRAIL, TOOTH_RADIUS, circle, clamped_cut, deep, hub_bar,
    hub_radius, inner_window, lamp, lamp_ink, light, phase, recess, reel_centre, reel_face,
    reinforced, stripe_dye, stripe_second, tab_bar, tab_hub_radius, tab_tooth_centres,
    tab_tooth_radius, tooth_centres, tooth_radius, window_strip,
};

/// Everything one plate's canvas paints, as plain data.
#[derive(Clone, Copy, Debug)]
struct Scene {
    /// `C`: the hub radius, the reinforced rim and the centre bar.
    cut: u8,
    /// The plate's density: the expanded pair of reels or the folded tab's one.
    density: Density,
    /// `F`: the tooth count and the reinforced rim.
    form: u8,
    /// The teeth's angle in radians: the expanded plate's clock, zero at rest
    /// and never read in the folded tab.
    phase: f32,
}

/// The scene one plate draws from `ink`, or `None` where the workspace holds
/// every slot and there is no reel to draw (H-06).
fn scene(placement: &Placement, ink: &Ink<'_>) -> Option<Scene> {
    let display = &placement.display;
    let inputs = display.commit.art.inputs?;
    let density = display.density;
    Some(Scene {
        cut: inputs.cut,
        density,
        form: inputs.form,
        phase: match density {
            Density::Expanded => phase(ink.animates),
            Density::Tab => 0.,
        },
    })
}

/// The Cassette body inside `paint::badge`'s plate: the reels' canvas (or the
/// tab's 26 px reel box) and the words the lead leaves.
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
        Some(scene) => box_.child(art(scene, metrics, reading)),
        None => box_,
    };
    div()
        .child(box_)
        .child(words(placement, metrics, reading, ink, plate))
        .into_any_element()
}

/// The reels' canvas inside the mask box, under the density's own selector:
/// `identity-cassette` on the expanded plate and `identity-cassette-tab` on the
/// folded tab, so a proof reads one canvas and never the other.
fn art(scene: Scene, metrics: Metrics, reading: Reading) -> AnyElement {
    let selector = match scene.density {
        Density::Expanded => "identity-cassette",
        Density::Tab => "identity-cassette-tab",
    };
    div()
        .debug_selector(move || selector.into())
        .absolute()
        .size_full()
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| paint(bounds, window, &scene, metrics, reading),
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The expanded plate's words — the project above the host line, vertically
/// centered in the plate as the Atlas `.more:not(.mini) .main { top: 50% }`
/// does — or the folded tab's line, in the column the reel box leaves.
fn words(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    let display = &placement.display;
    let rect = placement.rect;
    let line = div().flex().items_center().gap(px(metrics.gap)).children(
        display
            .line
            .iter()
            .map(|part| super::super::paint::part_of(part.role, &part.shaped(), reading, ink)),
    );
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
    // The badge's 1 px border shifts absolute children inward; the atlas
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
/// [`Style::Cassette`]'s scale, at the semibold weight the measure step shapes
/// it in, on the single line the Atlas `.t14 .project` (`font: 700 7.4cqw/1
/// UI`) states so a grown plate keeps its words inside (AX-02).
fn project_line(project: &str, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let size = Style::Cassette.project_size(ink.text_size);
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

/// `colour` as the `rrggbbaa` value [`rgba`] paints at `alpha` out of 255.
fn with_alpha(colour: u32, alpha: u32) -> u32 {
    (colour << 8) | (alpha & 0xff)
}

/// One solid rectangle at `(x, y)` in the window's pixels, `width` by `height`,
/// in `colour` (`rrggbbaa`).
fn quad(window: &mut Window, x: f32, y: f32, width: f32, height: f32, colour: u32) {
    if width <= 0. || height <= 0. {
        return;
    }
    window.paint_quad(fill(
        Bounds::new(point(px(x), px(y)), size(px(width), px(height))),
        rgba(colour),
    ));
}

/// How many points one rounded corner is sampled into when the art canvas's
/// shape is built.
const CORNER_STEPS: usize = 12;

/// The art canvas's own shape in the window's pixels: the plate's rounded box
/// inset by its 1 px border, its corners reduced to the inner radius and
/// sampled [`CORNER_STEPS`] times each, clockwise from the upper left. GPUI
/// 0.3 clips a canvas's children to a rectangle, so the sheet's rectangles are
/// cut to this shape before they are painted, as Silk's ribbon is: the dark
/// window strip and the lower stripe would otherwise show square corners past
/// the plate's 10 px rounding.
fn plate_shape(plate: Rect, corners: f32) -> Vec<(f32, f32)> {
    let radius = (corners - BORDER).max(0.);
    let (left, top) = (plate.left + BORDER, plate.top + BORDER);
    let (right, bottom) = (plate.right - BORDER, plate.bottom - BORDER);
    let mut points = Vec::with_capacity(4 * (CORNER_STEPS + 1));
    let quarter = std::f32::consts::FRAC_PI_2;
    let half = std::f32::consts::PI;
    for (cx, cy, from, to) in [
        (left + radius, top + radius, half, half + quarter),
        (right - radius, top + radius, -quarter, 0.),
        (right - radius, bottom - radius, 0., quarter),
        (left + radius, bottom - radius, quarter, half),
    ] {
        for step in 0..=CORNER_STEPS {
            let angle = from + (to - from) * step as f32 / CORNER_STEPS as f32;
            points.push((cx + radius * angle.cos(), cy + radius * angle.sin()));
        }
    }
    points
}

/// Where the segment `p`–`q` crosses the infinite edge `a`–`b`.
fn crossing(p: (f32, f32), q: (f32, f32), a: (f32, f32), b: (f32, f32)) -> (f32, f32) {
    let d = (q.0 - p.0, q.1 - p.1);
    let e = (b.0 - a.0, b.1 - a.1);
    let denominator = d.0 * e.1 - d.1 * e.0;
    if denominator.abs() < f32::EPSILON {
        return q;
    }
    let t = ((a.0 - p.0) * e.1 - (a.1 - p.1) * e.0) / denominator;
    (p.0 + d.0 * t, p.1 + d.1 * t)
}

/// The part of the convex `subject` polygon inside the convex clockwise `clip`
/// polygon (Sutherland–Hodgman), in the window's pixels.
fn clip_convex(subject: &[(f32, f32)], clip: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let mut output: Vec<(f32, f32)> = subject.to_vec();
    for index in 0..clip.len() {
        if output.is_empty() {
            break;
        }
        let a = clip[index];
        let b = clip[(index + 1) % clip.len()];
        // Clockwise in screen coordinates (y down): the interior lies where
        // this cross product is positive.
        let inside = |p: (f32, f32)| (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0) >= -1e-4;
        let mut next: Vec<(f32, f32)> = Vec::with_capacity(output.len() + 2);
        for current in 0..output.len() {
            let point = output[current];
            let previous = output[(current + output.len() - 1) % output.len()];
            match (inside(point), inside(previous)) {
                (true, true) => next.push(point),
                (true, false) => {
                    next.push(crossing(previous, point, a, b));
                    next.push(point);
                }
                (false, true) => next.push(crossing(previous, point, a, b)),
                (false, false) => {}
            }
        }
        output = next;
    }
    output
}

/// A sheet rectangle through `frame`, cut to the plate's rounded `shape` and
/// painted in `colour`: an untouched rectangle is one solid quad (so a proof
/// reads it as a quad), and one the plate's rounding cuts — the dark window
/// strip, the lower stripe — is a path of the clipped polygon.
fn quad_sheet(
    window: &mut Window,
    frame: &Frame,
    shape: &[(f32, f32)],
    points: &[(f32, f32)],
    colour: u32,
) {
    if points.is_empty() {
        return;
    }
    let placed: Vec<(f32, f32)> = points.iter().map(|&(x, y)| frame.point(x, y)).collect();
    let clipped = clip_convex(&placed, shape);
    if clipped.len() == placed.len() {
        let (mut left, mut top) = (f32::INFINITY, f32::INFINITY);
        let (mut right, mut bottom) = (f32::NEG_INFINITY, f32::NEG_INFINITY);
        for &(x, y) in &placed {
            left = left.min(x);
            right = right.max(x);
            top = top.min(y);
            bottom = bottom.max(y);
        }
        quad(
            window,
            left,
            top,
            right - left,
            bottom - top,
            with_alpha(colour, 0xff),
        );
    } else if clipped.len() >= 3 {
        fill_points(window, &clipped, colour);
    }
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

/// Fills a disc of `radius` about `centre` in the sheet's canvas, in `colour`.
fn fill_circle(window: &mut Window, frame: &Frame, centre: (f32, f32), radius: f32, colour: u32) {
    let placed: Vec<(f32, f32)> = circle(centre, radius)
        .iter()
        .map(|&(x, y)| frame.point(x, y))
        .collect();
    fill_points(window, &placed, colour);
}

/// Strokes a disc of `radius` about `centre` in the sheet's canvas, in `colour`
/// at `width`.
fn stroke_circle(
    window: &mut Window,
    frame: &Frame,
    centre: (f32, f32),
    radius: f32,
    colour: u32,
    width: f32,
) {
    let placed: Vec<(f32, f32)> = circle(centre, radius)
        .iter()
        .map(|&(x, y)| frame.point(x, y))
        .collect();
    stroke_points(window, &placed, colour, width);
}

/// Paints the plate: the expanded pair of reels or the folded tab's one reel
/// (PRD §40).
fn paint(
    bounds: Bounds<Pixels>,
    window: &mut Window,
    scene: &Scene,
    metrics: Metrics,
    reading: Reading,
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
            paint_expanded(window, plate, Frame::expanded(plate), scene, reading);
        }
        Density::Tab => paint_tab(window, Frame::tab(metrics).at(ox, oy), scene, reading),
    }
}

/// The expanded plate: the window strip, the label stripes, the recess and its
/// inner window, the two reels and the nine lamps (Atlas `device()` block,
/// `k === 14`).
fn paint_expanded(window: &mut Window, plate: Rect, frame: Frame, scene: &Scene, reading: Reading) {
    let deep_ink = deep(reading);
    let light_ink = light(reading);
    // The art canvas's own rounded shape: the plate's corners less its 1 px
    // border, which cuts the strip and the lower stripe at the rounded corners.
    let shape = plate_shape(plate, super::EXPANDED.corners_right);
    // The window's dark strip on the right, the paper label's two stripes
    // along the lower left, and the recessed window's black frame and inner
    // window.
    quad_sheet(window, &frame, &shape, &window_strip(), deep_ink);
    quad_sheet(window, &frame, &shape, &stripe_dye(), reading.mark);
    quad_sheet(window, &frame, &shape, &stripe_second(), reading.contour);
    quad_sheet(window, &frame, &shape, &recess(), BLACK);
    quad_sheet(window, &frame, &shape, &inner_window(), deep_ink);
    // Two reels, identical in construction: the outer disc with its light rim,
    // the face, the hub hole, `F`'s teeth turned by the clock, the reinforced
    // rim, the hub, its rim and the upright centre bar.
    for index in 0..2 {
        let centre = reel_centre(index);
        fill_circle(window, &frame, centre, REEL_OUTER, deep_ink);
        stroke_circle(
            window,
            &frame,
            centre,
            REEL_OUTER,
            light_ink,
            REEL_RIM * frame.ux,
        );
        fill_circle(window, &frame, centre, REEL_FACE, reel_face(index, reading));
        fill_circle(window, &frame, centre, HUB_HOLE, reading.ground);
        for tooth in tooth_centres(centre, TOOTH_RADIUS, scene.form, scene.phase) {
            fill_circle(window, &frame, tooth, tooth_radius(scene.form), deep_ink);
        }
        if reinforced(scene.form) {
            stroke_circle(
                window,
                &frame,
                centre,
                REINFORCED_RIM,
                light_ink,
                REINFORCED_RIM_STROKE * frame.ux,
            );
        }
        fill_circle(window, &frame, centre, hub_radius(scene.cut), deep_ink);
        if clamped_cut(scene.cut) == 2 {
            stroke_circle(
                window,
                &frame,
                centre,
                HUB_RIM,
                light_ink,
                HUB_RIM_STROKE * frame.ux,
            );
        }
        if clamped_cut(scene.cut) == 3 {
            quad_sheet(window, &frame, &shape, &hub_bar(centre.0), deep_ink);
        }
    }
    // Nine lamps along the window's foot: the `F`-th in the dye, the rest lit.
    for index in 0..LAMPS {
        quad_sheet(
            window,
            &frame,
            &shape,
            &lamp(index),
            lamp_ink(index, scene.form, reading),
        );
    }
}

/// The folded tab's one reel at rest: the 12-unit outer disc in the deep ink,
/// the 10-unit light face, `F`'s teeth on a 7-unit radius, `C`'s hub, the rim
/// for `C` 2 and the upright bar for `C` 3 (Atlas mini `device()` block,
/// `k === 14`).
fn paint_tab(window: &mut Window, frame: Frame, scene: &Scene, reading: Reading) {
    let deep_ink = deep(reading);
    let light_ink = light(reading);
    // The tab's 26-unit art box is well inside the plate's 6 px corners, so
    // the box itself is its own shape, in the window's pixels.
    let tab_shape: Vec<(f32, f32)> = [
        (0., 0.),
        (super::TAB_BOX, 0.),
        (super::TAB_BOX, super::TAB_BOX),
        (0., super::TAB_BOX),
    ]
    .iter()
    .map(|&(x, y)| frame.point(x, y))
    .collect();
    let centre = (TAB_CENTRE, TAB_CENTRE);
    fill_circle(window, &frame, centre, TAB_OUTER, deep_ink);
    fill_circle(window, &frame, centre, TAB_FACE, light_ink);
    for tooth in tab_tooth_centres(scene.form) {
        fill_circle(
            window,
            &frame,
            tooth,
            tab_tooth_radius(scene.form),
            deep_ink,
        );
    }
    fill_circle(window, &frame, centre, tab_hub_radius(scene.cut), deep_ink);
    if clamped_cut(scene.cut) == 2 {
        stroke_circle(
            window,
            &frame,
            centre,
            TAB_RIM,
            deep_ink,
            TAB_RIM_STROKE * frame.ux,
        );
    }
    if clamped_cut(scene.cut) == 3 {
        quad_sheet(window, &frame, &tab_shape, &tab_bar(), deep_ink);
    }
}
