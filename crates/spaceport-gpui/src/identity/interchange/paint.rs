// ABOUTME: Interchange's painter: the station sign and its arrow, the six-stop route and its marker, the folded sign.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 21's painted plate (PRD §46), inside [`super`]'s constants: the
//! 28-unit station sign ahead of the host with `F`'s arrow in `C`'s housing and
//! the `C` 3 inner ring, the six-stop route below them with the marker
//! travelling it at 50 units a second, the ordinal by itself at the far end, and
//! the folded tab's sign alone at radius 13.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading) — the dye for the route and the
//! sign, [`arrow_ink`](super::arrow_ink) for the arrow and the inner ring, the
//! plate's own ground for the marker's opening — every polygon from [`super`]'s
//! functions and every size from the supermodule's geometry: this module chooses
//! none of them. The marker's place on the route is the only thing that reads a
//! clock, through [`super::marker`], which stands at the route's first stop
//! where the plate may not animate; the arrow, the housings and the folded tab
//! read no clock and no terminal activity.

use gpui::{
    AnyElement, Bounds, FontWeight, PathBuilder, Pixels, Window, canvas, div, point, prelude::*,
    px, rgb,
};
use spaceport_widgets::fonts::StyledFont;

use super::super::display::{Density, Metrics, Part, Role, Style};
use super::super::measure::{Placement, Rect};
use super::super::paint::{Ink, part_of};
use super::super::palette::Reading;
use super::{
    ARROW_REACH, ARROW_STROKE, ART_BAND, BORDER, Frame, Housing, MARKER_HOLE, MARKER_RADIUS,
    RING_RADIUS, RING_STROKE, ROUTE_STROKE, SIGN_CENTRE, SIGN_RADIUS, STOP_RADIUS, TAB_ARROW_REACH,
    TAB_ARROW_STROKE, TAB_CENTRE, TAB_RING_RADIUS, TAB_SIGN_RADIUS, TEXT_LEAD, TEXT_TRAIL, along,
    arrow_ink, circle, diamond, direction, housing, marker, placed_strokes, ring, route, square,
    stops,
};

/// Everything one plate's canvas paints, as plain data.
#[derive(Clone, Copy, Debug)]
struct Scene {
    /// `C`: which housing the sign draws and whether its inner ring is drawn.
    cut: u8,
    /// The plate's density: the expanded sign and route or the folded sign.
    density: Density,
    /// `F`: the arrow's direction and the route's detour height.
    form: u8,
    /// Where the marker stands in the sheet: the expanded plate's clock
    /// position, the route's first stop at rest, and never read in the folded
    /// tab.
    marker: (f32, f32),
}

/// The scene one plate draws from `ink`, or `None` where the workspace holds
/// every slot and there is no sign to draw (H-06).
fn scene(placement: &Placement, ink: &Ink<'_>) -> Option<Scene> {
    let display = &placement.display;
    let inputs = display.commit.art.inputs?;
    let density = display.density;
    let form = inputs.form;
    Some(Scene {
        cut: inputs.cut,
        density,
        form,
        marker: match density {
            Density::Expanded => marker(form, ink.animates),
            Density::Tab => along(form, 0.),
        },
    })
}

/// The sign's own geometry: where it stands, how large it is and the weight of
/// the arrow and the inner ring inside it.
#[derive(Clone, Copy, Debug)]
struct Sign {
    /// The sign's centre in the sheet's canvas.
    centre: (f32, f32),
    /// The sign's radius: half the box its housing fits.
    radius: f32,
    /// The arrow's reach either side of the centre.
    reach: f32,
    /// The arrow's stroke weight.
    stroke: f32,
    /// The `C` 3 inner ring's radius.
    ring: f32,
}

/// The expanded plate's 28-unit sign at (18, 54).
const SIGN: Sign = Sign {
    centre: SIGN_CENTRE,
    radius: SIGN_RADIUS,
    reach: ARROW_REACH,
    stroke: ARROW_STROKE,
    ring: RING_RADIUS,
};

/// The folded tab's sign at (13, 13), at radius 13 in its 26 px box.
const TAB_SIGN: Sign = Sign {
    centre: TAB_CENTRE,
    radius: TAB_SIGN_RADIUS,
    reach: TAB_ARROW_REACH,
    stroke: TAB_ARROW_STROKE,
    ring: TAB_RING_RADIUS,
};

/// The Interchange body inside `paint::badge`'s plate: the wayside canvas (or
/// the tab's 26 px sign box) and the words the sign's lead leaves.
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

/// The wayfinding canvas inside the mask box, under the density's own selector:
/// `identity-interchange` on the expanded plate and `identity-interchange-tab`
/// on the folded tab, so a proof reads one canvas and never the other.
fn art(scene: Scene, metrics: Metrics, reading: Reading) -> AnyElement {
    let selector = match scene.density {
        Density::Expanded => "identity-interchange",
        Density::Tab => "identity-interchange-tab",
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

/// The expanded plate's words — the project above the host line, both standing
/// above the route's band, with the ordinal apart at the far end — or the
/// folded tab's line, in the column the sign box leaves.
fn words(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    let display = &placement.display;
    let rect = placement.rect;
    let (lead, trail, band) = match display.density {
        Density::Expanded => (TEXT_LEAD, TEXT_TRAIL, ART_BAND),
        Density::Tab => (
            metrics.inset + metrics.mark + metrics.mark_gap,
            metrics.inset,
            0.,
        ),
    };
    // PRD §46: "a separate ordinal at the far end". The measure step fits the
    // whole line into the room the lead and the trail leave, so the host and
    // the code at the lead and the ordinal at the far end never meet.
    let (near, far): (Vec<&Part>, Vec<&Part>) = match display.density {
        Density::Expanded => display
            .line
            .iter()
            .partition(|part| part.role != Role::Ordinal),
        Density::Tab => (display.line.iter().collect(), Vec::new()),
    };
    let line = |parts: &[&Part]| {
        div().flex().items_center().gap(px(metrics.gap)).children(
            parts
                .iter()
                .map(|part| part_of(part.role, &part.shaped(), reading, ink)),
        )
    };
    let column = match &display.project {
        Some(project) => div()
            .flex()
            .flex_col()
            .gap(px(metrics.gap))
            .child(project_line(project, reading, ink))
            .child(line(&near)),
        None => div().flex().child(line(&near)),
    };
    // The badge's 1 px border shifts absolute children inward; the atlas
    // measures the lead and the art box from the plate's outer edge, so the
    // column subtracts that pixel as the art canvas does. The route's band is
    // the bottom padding, so the words are centred above it.
    div()
        .absolute()
        .left(px(rect.left - plate.left - BORDER))
        .top(px(rect.top - plate.top - BORDER))
        .w(px(rect.width()))
        .h(px(rect.height()))
        .flex()
        .items_center()
        .justify_between()
        .pl(px(lead))
        .pr(px(trail))
        .pb(px(band))
        .child(column)
        .child(line(&far))
        .into_any_element()
}

/// The expanded plate's project line: the configured project face at
/// [`Style::Interchange`]'s scale, at the semibold weight the measure step
/// shapes it in, on a single line with its own 1.0 line height so a grown plate
/// keeps its words inside (AX-02).
fn project_line(project: &str, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let size = Style::Interchange.project_size(ink.text_size);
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

/// Strokes the open polyline `points` — already in the window's pixels — in
/// `colour` at `width`: the route, whose ends are the first and last stops, and
/// the arrow's strokes, whose heads are open.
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

/// A sheet polygon through `frame`, filled in `colour`.
fn fill_sheet(window: &mut Window, frame: &Frame, points: &[(f32, f32)], colour: u32) {
    let placed: Vec<(f32, f32)> = points.iter().map(|&(x, y)| frame.point(x, y)).collect();
    fill_points(window, &placed, colour);
}

/// A sheet polyline through `frame`, left open, stroked in `colour` at `width`.
fn stroke_sheet(
    window: &mut Window,
    frame: &Frame,
    points: &[(f32, f32)],
    colour: u32,
    width: f32,
) {
    let placed: Vec<(f32, f32)> = points.iter().map(|&(x, y)| frame.point(x, y)).collect();
    stroke_open(window, &placed, colour, width);
}

/// A circle about `centre` in the sheet's canvas, through `frame`, filled in
/// `colour`.
fn fill_disc(window: &mut Window, frame: &Frame, centre: (f32, f32), radius: f32, colour: u32) {
    fill_sheet(window, frame, &circle(centre, radius), colour);
}

/// A circle about `centre` in the sheet's canvas, through `frame`, stroked
/// closed in `colour` at `width`.
fn stroke_disc(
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

/// Paints the plate: the expanded sign and route or the folded tab's sign alone
/// (PRD §46).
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
            paint_expanded(window, Frame::expanded(plate), scene, reading);
        }
        Density::Tab => paint_tab(window, Frame::tab(metrics).at(ox, oy), scene, reading),
    }
}

/// The expanded plate: the six-stop route in the dye, its stops and the marker
/// that travels them, then the station sign ahead of the host (PRD §46).
fn paint_expanded(window: &mut Window, frame: Frame, scene: &Scene, reading: Reading) {
    stroke_sheet(
        window,
        &frame,
        &route(scene.form),
        reading.mark,
        ROUTE_STROKE * frame.ux,
    );
    for stop in stops(scene.form) {
        fill_disc(window, &frame, stop, STOP_RADIUS, reading.mark);
    }
    // The marker: a ring of the dye with the plate's ground inside it, so it
    // reads over the route and over a stop alike.
    fill_disc(window, &frame, scene.marker, MARKER_RADIUS, reading.mark);
    fill_disc(window, &frame, scene.marker, MARKER_HOLE, reading.ground);
    paint_sign(window, &frame, scene, SIGN, reading);
}

/// The folded tab's directional sign alone at radius 13: `C`'s housing, the
/// inner ring `C` = 3 preserves and `F`'s arrow, and no route and no clock (PRD
/// §46).
fn paint_tab(window: &mut Window, frame: Frame, scene: &Scene, reading: Reading) {
    paint_sign(window, &frame, scene, TAB_SIGN, reading);
}

/// One station sign: `C`'s housing in the dye, the `C` 3 inner ring and `F`'s
/// arrow in the ink contrast picks over that dye (PRD §46).
fn paint_sign(window: &mut Window, frame: &Frame, scene: &Scene, sign: Sign, reading: Reading) {
    let ink = arrow_ink(reading);
    match housing(scene.cut, sign.centre, sign.radius) {
        Housing::Disc { centre, radius } => fill_disc(window, frame, centre, radius, reading.mark),
        Housing::Square { centre, radius } => {
            fill_sheet(window, frame, &square(centre, radius), reading.mark);
        }
        Housing::Diamond { centre, radius } => {
            fill_sheet(window, frame, &diamond(centre, radius), reading.mark);
        }
    }
    if ring(scene.cut) {
        stroke_disc(
            window,
            frame,
            sign.centre,
            sign.ring,
            ink,
            RING_STROKE * frame.ux,
        );
    }
    for stroke in placed_strokes(direction(scene.form), sign.centre, sign.reach) {
        stroke_sheet(window, frame, &stroke, ink, sign.stroke * frame.ux);
    }
}
