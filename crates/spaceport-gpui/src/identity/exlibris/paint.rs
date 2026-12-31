// ABOUTME: Ex Libris's painter: the double hairline frame, the 32-ellipse seal and the folded tab's cropped seal.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 11's painted plate (PRD §36), inside [`super`]'s constants: the
//! expanded bookplate's double hairline frame and seal — the 32 rotated
//! ellipses, `C`'s surround, the dyed disc and its ring, the rosette knocked
//! out in the plate's ground and the central hub — and the folded tab's
//! cropped seal with no frame.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading), every ellipse from
//! [`super::ellipses`], every surround from [`super::surround`], every rosette
//! from [`super::rosette`], and every size from the supermodule's constants:
//! this module chooses none of them. The engraving is still, so this module
//! reads no clock and asks for no frame of its own.

use gpui::{
    AnyElement, Bounds, FontWeight, PathBuilder, Pixels, Window, canvas, div, fill, point,
    prelude::*, px, rgb, rgba, size,
};
use spaceport_widgets::fonts::StyledFont;

use super::super::display::{Density, Metrics, Style};
use super::super::measure::{Placement, Rect};
use super::super::paint::Ink;
use super::super::palette::{Field, Reading};
use super::{
    BORDER, DISC_RADIUS, DISC_STROKE, ELLIPSE_STROKE, FRAME_INNER_INSET, FRAME_INNER_STROKE,
    FRAME_OUTER_INSET, FRAME_OUTER_STROKE, Frame, RING_RADIUS, RING_STROKE, SEAL_CENTRE,
    SURROUND_RADIUS, SURROUND_SQUARE, Surround, TAB_BOX, TAB_ELLIPSE_STROKE, TAB_RING_STROKE,
    TEXT_LEAD, TEXT_TRAIL, circle, eight_point, ellipse_points, ellipses, engraving, frame_rect,
    hub, rosette, surround, surround_ink,
};

/// Everything one plate's canvas paints, as plain data.
#[derive(Clone, Copy, Debug)]
struct Scene {
    /// `C`: the surround behind the dyed disc.
    cut: u8,
    /// The plate's density: the expanded bookplate or the folded tab.
    density: Density,
    /// `F`: the ray count, inner radius, hub and rotation.
    form: u8,
    /// Which field the plate stands on: book paper or the deep ground.
    field: Field,
}

/// The stroke weights one plate paints with, in logical pixels: the expanded
/// plate scales the sheet's units by its frame, and the folded tab thickens
/// its fine cuts to logical pixels (PRD §36).
#[derive(Clone, Copy, Debug)]
struct Strokes {
    /// The 32 ellipses' stroke.
    ellipse: f32,
    /// The dyed disc's contrasting rim.
    rim: f32,
    /// The ground ring inside the dyed disc.
    ring: f32,
}

/// The scene one plate draws from `ink`, or `None` where the workspace holds
/// every slot and there is no seal to draw (H-06).
fn scene(placement: &Placement, ink: &Ink<'_>) -> Option<Scene> {
    let display = &placement.display;
    let inputs = display.commit.art.inputs?;
    Some(Scene {
        cut: inputs.cut,
        density: display.density,
        form: inputs.form,
        // Ex Libris follows the interface's polarity: book paper in a light
        // theme, the deep ground in a dark one (Atlas `newInk`).
        field: Field::of(crate::caption::dark(ink.theme)),
    })
}

/// The Ex Libris body inside `paint::badge`'s plate: the seal's canvas (or
/// the tab's 26 px seal box) and the words the lead leaves.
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

/// The seal's canvas inside the mask box, under `identity-exlibris`.
fn art(scene: Scene, metrics: Metrics, reading: Reading) -> AnyElement {
    div()
        .debug_selector(|| "identity-exlibris".into())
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

/// The expanded plate's words — the project above the host line, in the
/// column the lead and frame leave — or the folded tab's line, in the column
/// the seal box leaves.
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
    div()
        .absolute()
        .left(px(rect.left - plate.left))
        .top(px(rect.top - plate.top))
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
/// [`Style::ExLibris`]'s scale, at the semibold weight the measure step shapes
/// it in, so the fitted room and the painted words agree (PRD §36).
fn project_line(project: &str, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    div()
        .debug_selector(|| "identity-project".into())
        .flex_none()
        .text_size(px(Style::ExLibris.project_size(ink.text_size)))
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

/// Fills `points` — already in the window's pixels — with `colour`.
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

/// Strokes `points` — already in the window's pixels — in `colour` at `width`.
fn stroke_path(window: &mut Window, points: &[(f32, f32)], colour: u32, width: f32) {
    if points.len() < 2 {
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

/// Fills a sheet-space polygon through `frame`.
fn fill_sheet(window: &mut Window, frame: &Frame, points: &[(f32, f32)], colour: u32) {
    let placed: Vec<(f32, f32)> = points.iter().map(|&(x, y)| frame.point(x, y)).collect();
    fill_path(window, &placed, colour);
}

/// Strokes a sheet-space polygon through `frame` at `width`.
fn stroke_sheet(
    window: &mut Window,
    frame: &Frame,
    points: &[(f32, f32)],
    colour: u32,
    width: f32,
) {
    let placed: Vec<(f32, f32)> = points.iter().map(|&(x, y)| frame.point(x, y)).collect();
    stroke_path(window, &placed, colour, width);
}

/// Strokes `rect`'s four edges in the window's pixels at `width`: one of the
/// double hairline frame's two strokes.
fn stroke_rect(window: &mut Window, rect: Rect, colour: u32, width: f32) {
    let corners = [
        (rect.left, rect.top),
        (rect.right, rect.top),
        (rect.right, rect.bottom),
        (rect.left, rect.bottom),
    ];
    stroke_path(window, &corners, colour, width);
}

/// Paints the plate: the expanded double frame and seal, or the folded tab's
/// cropped seal with no frame (PRD §36).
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
        Density::Tab => paint_tab(
            window,
            Frame::tab(metrics).at(ox, oy),
            scene,
            reading,
            metrics,
        ),
    }
}

/// The expanded bookplate: the double hairline frame around the plate's edges
/// and the seal at its sheet centre.
fn paint_expanded(window: &mut Window, plate: Rect, frame: Frame, scene: &Scene, reading: Reading) {
    let ink = engraving(reading, scene.field);
    let outer = frame_rect(plate, FRAME_OUTER_INSET);
    let inner = frame_rect(plate, FRAME_INNER_INSET);
    stroke_rect(window, outer, ink, FRAME_OUTER_STROKE * frame.ux);
    stroke_rect(window, inner, ink, FRAME_INNER_STROKE * frame.ux);
    let strokes = Strokes {
        ellipse: ELLIPSE_STROKE * frame.ux,
        rim: DISC_STROKE * frame.ux,
        ring: RING_STROKE * frame.ux,
    };
    paint_seal(window, &frame, scene, reading, strokes);
}

/// The folded tab's cropped seal: no frame, the sheet's seal at the Atlas's
/// 0.3× scale and (−10, −11) shift, and the thickened fine cuts (PRD §36).
fn paint_tab(window: &mut Window, frame: Frame, scene: &Scene, reading: Reading, metrics: Metrics) {
    let zoom = metrics.mark / TAB_BOX;
    let strokes = Strokes {
        ellipse: TAB_ELLIPSE_STROKE * zoom,
        rim: TAB_RING_STROKE * zoom,
        ring: TAB_RING_STROKE * zoom,
    };
    paint_seal(window, &frame, scene, reading, strokes);
}

/// The seal over `frame`: 32 rotated ellipses, `C`'s surround, the dyed disc
/// and its rim, the ground ring, the rosette knocked out in the ground and the
/// hub (Atlas `device()` block, `k === 10`).
fn paint_seal(
    window: &mut Window,
    frame: &Frame,
    scene: &Scene,
    reading: Reading,
    strokes: Strokes,
) {
    let ink = engraving(reading, scene.field);
    let contrasting = surround_ink(reading, scene.field);
    for ellipse in ellipses(scene.form) {
        let points = ellipse_points(&ellipse, SEAL_CENTRE);
        stroke_sheet(window, frame, &points, ink, strokes.ellipse);
    }
    match surround(scene.cut) {
        Surround::Open => {}
        Surround::Circle => {
            let disc = circle(SEAL_CENTRE, SURROUND_RADIUS);
            fill_sheet(window, frame, &disc, contrasting);
        }
        Surround::Square => {
            let (x, y, width, height) = SURROUND_SQUARE;
            let (left, top) = frame.point(x, y);
            quad(
                window,
                left,
                top,
                width * frame.ux,
                height * frame.uy,
                with_alpha(contrasting, 0xff),
            );
        }
        Surround::EightPoint => {
            let star = eight_point();
            fill_sheet(window, frame, &star, contrasting);
        }
    }
    let disc = circle(SEAL_CENTRE, DISC_RADIUS);
    fill_sheet(window, frame, &disc, ink);
    stroke_sheet(window, frame, &disc, contrasting, strokes.rim);
    let ring = circle(SEAL_CENTRE, RING_RADIUS);
    stroke_sheet(window, frame, &ring, reading.ground, strokes.ring);
    let cut = rosette(scene.form, scene.density);
    fill_sheet(window, frame, &cut, reading.ground);
    let dot = circle(SEAL_CENTRE, hub(scene.form, scene.density));
    fill_sheet(window, frame, &dot, ink);
}
