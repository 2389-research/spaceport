// ABOUTME: Phase Portrait's painter: the scope, the graticule, the curve and its moving point.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 25's painted plate (PRD §50), inside [`super`]'s constants: the
//! 119 × 94 scope at (8, 7), the ten-by-eight graticule and its crossed axes,
//! the 401-point phase curve drawn as a glow and a trace, the moving head with
//! its fading tail, the project name and the host line — and the folded tab's
//! 121-point mini curve with no grid and no moving point.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading) and [`super`]'s volume-ink
//! functions, every size from the supermodule's constants, and every form from
//! [`super`]'s geometry: this module chooses none of them. Only the moving
//! point reads a clock, through [`super::phase`], which stands at phase zero
//! where the plate may not animate and on the folded tab.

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
    AXIS_ALPHA, AXIS_STROKE, BORDER, CURVE_STROKE, GLOW_ALPHA, GLOW_STROKE, GRATICULE_COLUMNS,
    GRATICULE_ROWS, GRID_ALPHA, GRID_STROKE, HEAD_RADIUS, HOST_LEAD, SCOPE, SCOPE_ALPHA,
    TAB_STROKE, TAIL_RADIUS, TEXT_LEAD, TEXT_TRAIL, TRAIL, axis_horizontal, axis_vertical, curve,
    dye_ink, grid_column, grid_row, hue, light, phase, tab_curve, trail_point,
};

/// How many points a disc is sampled into, as Flyback and Primary sample
/// theirs.
const CIRCLE_SAMPLES: usize = 64;

/// Everything one plate's canvas paints, as plain data.
#[derive(Clone, Copy, Debug)]
struct Scene {
    /// `C`: the amplitudes and phase.
    cut: u8,
    /// The plate's density: the expanded scope or the folded tab's curve.
    density: Density,
    /// `F`: the frequency pair.
    form: u8,
    /// The moving point's phase in radians: the expanded plate's clock, at
    /// phase zero where it may not animate and never read in the folded tab.
    phase: f32,
}

/// The inks one plate paints with, decided once from the reading and the
/// colour mode.
#[derive(Clone, Copy, Debug)]
struct Strokes {
    /// The study's ink `F` (the Atlas `light` ink on the dark stock): the
    /// scope box, the graticule, the axes and the moving head.
    node: u32,
    /// The dyed accent `A`: the curve, its glow and the moving tail.
    dye: u32,
}

impl Strokes {
    /// The strokes `reading` paints in `ink`'s colour mode.
    fn of(reading: Reading, ink: &Ink<'_>) -> Self {
        let mode = ink.color_mode;
        let hue = hue(ink.tint, ink.theme);
        Self {
            node: light(reading, mode, hue),
            dye: dye_ink(reading, mode, hue),
        }
    }
}

/// The scene one plate draws from `ink`, or `None` where the workspace holds
/// every slot and there is no scope to draw (H-06).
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

/// The Phase Portrait body inside `paint::badge`'s plate: the scope's canvas
/// (or the tab's 26 px art box) and the words the text lead leaves.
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
    let strokes = Strokes::of(reading, ink);
    let box_ = div()
        .debug_selector(|| "identity-mark".into())
        .absolute()
        .left(px(mask.left))
        .top(px(mask.top))
        .w(px(mask.width()))
        .h(px(mask.height()))
        .overflow_hidden();
    let box_ = match scene(placement, ink) {
        Some(scene) => box_.child(art(scene, metrics, strokes)),
        None => box_,
    };
    div()
        .child(box_)
        .child(words(placement, metrics, reading, ink, plate))
        .into_any_element()
}

/// The scope's canvas inside the mask box, under the density's own selector:
/// `identity-phaseportrait` on the expanded plate and
/// `identity-phaseportrait-tab` on the folded tab, so a proof reads one canvas
/// and never the other.
fn art(scene: Scene, metrics: Metrics, strokes: Strokes) -> AnyElement {
    let selector = match scene.density {
        Density::Expanded => "identity-phaseportrait",
        Density::Tab => "identity-phaseportrait-tab",
    };
    div()
        .debug_selector(move || selector.into())
        .absolute()
        .size_full()
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| paint(bounds, window, &scene, metrics, strokes),
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The expanded plate's words — the project above the host line — or the
/// folded tab's line, in the column the scope box leaves.
fn words(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    let display = &placement.display;
    let rect = placement.rect;
    // The Atlas places the host line one unit in from the text lead
    // (`mono(detail, 145, 80, 17, …)` beside the project's 144); the folded
    // tab's line starts at its own inset.
    let host_lead = match display.density {
        Density::Expanded => HOST_LEAD,
        Density::Tab => 0.,
    };
    let line = div()
        .flex()
        .items_center()
        .gap(px(metrics.gap))
        .ml(px(host_lead))
        .children(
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
/// [`Style::PhasePortrait`]'s scale, at the semibold weight the measure step
/// shapes it in, on the single line the Atlas
/// `mono(name, 144, 50, 30, F, 208)` column states so a grown plate keeps its
/// words inside (AX-02).
fn project_line(project: &str, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let size = Style::PhasePortrait.project_size(ink.text_size);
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

/// `colour` as the `rrggbbaa` value [`rgba`] paints at `alpha` out of 255, so
/// an Atlas alpha suffix (`F+'0b'`, `A+'39'`) is built deliberately rather
/// than mistaken for an opaque palette colour.
pub(crate) fn with_alpha(colour: u32, alpha: u32) -> u32 {
    (colour << 8) | (alpha & 0xff)
}

/// One rectangle at `(x, y)` in the window's pixels, `width` by `height`, in
/// `colour` at `alpha` out of 255, painted as one quad.
fn quad_alpha(
    window: &mut Window,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    colour: u32,
    alpha: u32,
) {
    if width <= 0. || height <= 0. {
        return;
    }
    window.paint_quad(fill(
        Bounds::new(point(px(x), px(y)), size(px(width), px(height))),
        rgba(with_alpha(colour, alpha)),
    ));
}

/// Fills `points` — already in the window's pixels — in `colour`, opaque.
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

/// Strokes `points` — already in the window's pixels — closed back to the
/// start, in `colour` at `width`, opaque.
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
    builder.close();
    if let Ok(path) = builder.build() {
        window.paint_path(path, rgb(colour));
    }
}

/// Strokes `points` — already in the window's pixels — closed back to the
/// start, in `colour` at `alpha` out of 255 and `width`, for the Atlas's
/// alpha-suffixed grid lines and glow.
fn stroke_path_alpha(
    window: &mut Window,
    points: &[(f32, f32)],
    colour: u32,
    alpha: u32,
    width: f32,
) {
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
        window.paint_path(path, rgba(with_alpha(colour, alpha)));
    }
}

/// A sheet polygon through `frame`, filled opaque in `colour`.
fn fill_sheet(window: &mut Window, frame: &super::Frame, points: &[(f32, f32)], colour: u32) {
    let placed: Vec<(f32, f32)> = points.iter().map(|&(x, y)| frame.point(x, y)).collect();
    fill_path(window, &placed, colour);
}

/// A sheet line or curve through `frame`, stroked closed opaque in `colour` at
/// `width`.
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

/// A sheet line or curve through `frame`, stroked closed in `colour` at
/// `alpha` out of 255 and `width`.
fn stroke_sheet_alpha(
    window: &mut Window,
    frame: &super::Frame,
    points: &[(f32, f32)],
    colour: u32,
    alpha: u32,
    width: f32,
) {
    let placed: Vec<(f32, f32)> = points.iter().map(|&(x, y)| frame.point(x, y)).collect();
    stroke_path_alpha(window, &placed, colour, alpha, width);
}

/// A circle about `centre` in the sheet's canvas, sampled [`CIRCLE_SAMPLES`]
/// times from angle zero.
fn circle(centre: (f32, f32), radius: f32) -> Vec<(f32, f32)> {
    (0..CIRCLE_SAMPLES)
        .map(|sample| {
            let turn = std::f32::consts::TAU * sample as f32 / CIRCLE_SAMPLES as f32;
            (
                centre.0 + radius * turn.cos(),
                centre.1 + radius * turn.sin(),
            )
        })
        .collect()
}

/// Fills a disc of `radius` about `centre` in the sheet's canvas, in `colour`
/// opaque.
fn fill_disc(
    window: &mut Window,
    frame: &super::Frame,
    centre: (f32, f32),
    radius: f32,
    colour: u32,
) {
    fill_sheet(window, frame, &circle(centre, radius), colour);
}

/// Paints the plate: the expanded scope or the folded tab's curve (PRD §50).
fn paint(
    bounds: Bounds<Pixels>,
    window: &mut Window,
    scene: &Scene,
    metrics: Metrics,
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
            paint_expanded(window, super::Frame::expanded(plate), scene, strokes);
        }
        Density::Tab => paint_tab(
            window,
            super::Frame::tab(metrics).at(ox, oy),
            scene,
            strokes,
        ),
    }
}

/// Paints the expanded scope: the scope box, the ten-by-eight graticule, the
/// crossed axes, the curve's glow and trace, and the moving head with its
/// fading tail (Atlas `volumeArt`, `ix === 9`).
fn paint_expanded(window: &mut Window, frame: super::Frame, scene: &Scene, strokes: Strokes) {
    // The scope box: `box(8, 7, 119, 94, F+'0b')`.
    let (sx, sy, sw, sh) = frame.rect(SCOPE.0, SCOPE.1, SCOPE.2, SCOPE.3);
    quad_alpha(window, sx, sy, sw, sh, strokes.node, SCOPE_ALPHA);
    // The ten-by-eight graticule in the ink at 56/255, 0.6 wide.
    for index in 0..GRATICULE_COLUMNS {
        stroke_sheet_alpha(
            window,
            &frame,
            &grid_column(index),
            strokes.node,
            GRID_ALPHA,
            GRID_STROKE * frame.u,
        );
    }
    for index in 0..GRATICULE_ROWS {
        stroke_sheet_alpha(
            window,
            &frame,
            &grid_row(index),
            strokes.node,
            GRID_ALPHA,
            GRID_STROKE * frame.u,
        );
    }
    // The crossed axes in the ink at 68/255, one unit wide.
    stroke_sheet_alpha(
        window,
        &frame,
        &axis_vertical(),
        strokes.node,
        AXIS_ALPHA,
        AXIS_STROKE * frame.u,
    );
    stroke_sheet_alpha(
        window,
        &frame,
        &axis_horizontal(),
        strokes.node,
        AXIS_ALPHA,
        AXIS_STROKE * frame.u,
    );
    // The curve: `poly(pts, null, A+'39', 4)` and `poly(pts, null, A, 1.35)`.
    let points = curve(scene.form, scene.cut);
    stroke_sheet_alpha(
        window,
        &frame,
        &points,
        strokes.dye,
        GLOW_ALPHA,
        GLOW_STROKE * frame.u,
    );
    stroke_sheet(window, &frame, &points, strokes.dye, CURVE_STROKE * frame.u);
    // The moving point: the head in the ink, its fading tail in the dyed
    // accent, both on the precomputed curve.
    for index in 0..TRAIL {
        let (x, y) = trail_point(scene.form, scene.cut, scene.phase, index);
        let (radius, colour) = if index == 0 {
            (HEAD_RADIUS, strokes.node)
        } else {
            (TAIL_RADIUS, strokes.dye)
        };
        fill_disc(window, &frame, (x, y), radius, colour);
    }
}

/// The folded tab's 121-point curve, stroked 1.65 wide in the dyed accent,
/// with no grid and no moving point (Atlas mini `case 9`).
fn paint_tab(window: &mut Window, frame: super::Frame, scene: &Scene, strokes: Strokes) {
    stroke_sheet(
        window,
        &frame,
        &tab_curve(scene.form, scene.cut),
        strokes.dye,
        TAB_STROKE * frame.u,
    );
}
