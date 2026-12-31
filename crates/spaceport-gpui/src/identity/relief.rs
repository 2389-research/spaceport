// ABOUTME: Relief's art (PRD §33): a 400 × 116 plate with a nested-contour map in its right side.
// ABOUTME: Data and plain geometry: the contour rings, the cut scales, the fade and the ring, without a window.

//! Treatment 08, Relief (PRD §33): a 400 × 116 px plate on a dark ground with
//! a topographic map in the right 175 units of its 380 × 108 canvas, centred on
//! (292, 55) and faded in from the plate's middle (the Atlas `.t7` mask:
//! transparent at 54% of the width, opaque at 66%).
//!
//! The map is 21 nested contours, the dyed intermediate lines blended a third
//! of the way toward the second ink at 80% and every fifth in the second ink
//! itself, with a survey bore at (292, 55), a ring that pulses around it and
//! eighteen ridge ticks along the map's foot. The session hash picks the
//! contours: `F` sets their lobes (2 + F) through the periodic radial
//! perturbation, `C` sets the x and y scales about the summit
//! (`(1,1) (0.56,1) (1,0.56) (0.82,0.82)`) and fills the summit only for C = 3.
//! `D` seeds nothing here: the sheet's construction reads only F, C and the
//! clock.
//!
//! The folded tab keeps three contours (radii 14, 30 and 46 in map units,
//! multiplied by `1 + 0.24 cos((F + 2)θ)`), the same cut scale and the same
//! summit fill, in the sheet's own 26 px mini canvas.
//!
//! The ring pulses at 1.6 rad/s around the fixed summit; the ridges never
//! change phase. A plate that may not animate (ID-05, MT-02) stands at the
//! ring's phase zero. The plate is dark like Orrery and Sprite: its ground is
//! the dye mixed 74% into black (the Atlas `newInk` for k = 7), never the
//! theme's pale field.

use std::sync::OnceLock;
use std::time::Instant;

use gpui::{
    AnyElement, Bounds, FontWeight, PathBuilder, Pixels, Window, canvas, div, point, prelude::*,
    px, rgb, rgba,
};
use spaceport_widgets::fonts::StyledFont;

use super::display::{Density, Metrics, Style};
use super::measure::{Placement, Rect};
use super::paint::Ink;
use super::palette::{self, Reading};

/// The treatment ID Relief draws (PRD §33).
pub(crate) const TREATMENT: u8 = 8;

/// The size the project line is shaped at, against the body's `text_size`: the
/// sheet draws it at 8.1% of the 400 px plate (32.4 px) against a 15 px host,
/// 2.16 times the body (PRD §33).
pub(crate) const PROJECT_SCALE: f32 = 2.16;

/// The inset between the expanded plate's leading edge and the text: the
/// Atlas `.more .main { left: 5% }` on the 400 px plate (PRD §33).
pub(crate) const TEXT_LEAD: f32 = 20.;

/// The room the expanded plate keeps clear of the text at its trailing edge:
/// Callsign's 12 px (PRD §33).
pub(crate) const TEXT_TRAIL: f32 = 12.;

/// The padding the expanded plate keeps above and below its two lines.
pub(crate) const V_PAD: f32 = 12.;

/// The plate's 1 px border, which insets the art canvas and the words.
pub(crate) const BORDER: f32 = 1.;

/// Relief's expanded plate: 400 × 116, 3 px corners, a 10 px line gap and no
/// mark beside the text, because the contour map is the plate's own canvas
/// (PRD §33).
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: 3.,
    corners_left: 3.,
    corners_right: 3.,
    gap: 10.,
    height: 116.,
    inset: TEXT_LEAD,
    mark: 0.,
    mark_gap: 0.,
    narrowest: 400.,
    width: 400.,
    widest: 400.,
};

/// Relief's folded tab: 32 px tall, the app's 6 px control radius, with the
/// sheet's 23 px map box leading the initials, host, ordinal and code.
pub(crate) const TAB: Metrics = Metrics {
    corners_bottom_right: 6.,
    corners_left: 6.,
    corners_right: 6.,
    gap: 7.,
    height: 32.,
    inset: 8.,
    mark: 23.,
    mark_gap: 7.,
    narrowest: 112.,
    width: 148.,
    widest: 240.,
};

/// The sheet's canvas, which `device()` draws in: 380 × 108, stretched over
/// the 400 × 116 plate (PRD §33).
pub(crate) const CANVAS_WIDTH: f32 = 380.;
pub(crate) const CANVAS_HEIGHT: f32 = 108.;
/// The plate the sheet canvas lands on (PRD §33).
pub(crate) const PLATE_WIDTH: f32 = 400.;
pub(crate) const PLATE_HEIGHT: f32 = 116.;

/// The map's summit in the sheet's canvas and the map's own box: the right
/// 175 units of the canvas (PRD §33).
pub(crate) const SUMMIT: (f32, f32) = (292., 55.);
pub(crate) const MAP_LEFT: f32 = CANVAS_WIDTH * FADE_FROM;
/// The Atlas mask fades the map in from 54% of the plate's width to 66%.
pub(crate) const FADE_FROM: f32 = 0.54;
pub(crate) const FADE_TO: f32 = 0.66;
/// How many opacity steps the fade is quantised into: one band of alpha per
/// span of the fade's width.
pub(crate) const FADE_BANDS: usize = 8;

/// How many nested contours the map draws and how many points each samples.
pub(crate) const CONTOURS: usize = 21;
pub(crate) const CONTOUR_SAMPLES: usize = 116;
/// The contour radii: `6 + j × 4.95 + (0.6 + j × 0.32) × (2 sin((2 + F)z + 0.074 j) + cos(5z + F) + 0.7 sin(2z + 0.18 j))`
/// with the y axis squashed to 78% (PRD §33).
pub(crate) const CONTOUR_BASE: f32 = 6.;
pub(crate) const CONTOUR_STEP: f32 = 4.95;
pub(crate) const CONTOUR_GAIN: f32 = 0.6;
pub(crate) const CONTOUR_GAIN_STEP: f32 = 0.32;
pub(crate) const CONTOUR_LOBES: f32 = 2.;
pub(crate) const CONTOUR_PHASE: f32 = 0.074;
pub(crate) const CONTOUR_SQUASH: f32 = 0.78;
/// Every fifth contour is drawn in the second ink, wider and solid; the rest
/// blend a third of the way toward it at 80% (PRD §33: "dyed intermediate
/// contours and a brighter fifth line").
pub(crate) const CONTOUR_EVERY: usize = 5;
pub(crate) const CONTOUR_BLEND: f32 = 0.4;
pub(crate) const CONTOUR_ALPHA: u8 = 0xcc;
pub(crate) const CONTOUR_WIDE: f32 = 1.4;
pub(crate) const CONTOUR_FINE: f32 = 0.7;

/// `C` sets the x and y scales about the summit, and C = 3 fills a 31-unit
/// summit disk (PRD §33).
pub(crate) const SCALES: [(f32, f32); 4] = [(1., 1.), (0.56, 1.), (1., 0.56), (0.82, 0.82)];
pub(crate) const SUMMIT_FILL: f32 = 31.;

/// The survey bore at the summit and the ring that pulses around it: radius
/// `10 + 6 sin(1.6 t)` (PRD §33).
pub(crate) const BORE: f32 = 3.;
pub(crate) const RING_BASE: f32 = 10.;
pub(crate) const RING_SWING: f32 = 6.;
pub(crate) const RING_RATE: f32 = 1.6;
/// How many points a circle is sampled into, in the sheet's canvas.
const CIRCLE_SAMPLES: usize = 40;

/// The ridge ticks along the map's foot: 18 ticks from x = 211 on a 9-unit
/// pitch, four units tall and six every fourth (PRD §33).
pub(crate) const TICKS: usize = 18;
pub(crate) const TICK_START: f32 = 211.;
pub(crate) const TICK_PITCH: f32 = 9.;
pub(crate) const TICK_Y: f32 = 100.;
pub(crate) const TICK_SHORT: f32 = 3.;
pub(crate) const TICK_TALL: f32 = 6.;
pub(crate) const TICK_EVERY: usize = 4;

/// The folded tab's map: three contours of radii 14, 30 and 46, multiplied by
/// `1 + 0.24 cos((F + 2)θ)`, drawn in the sheet's mini canvas (scale 0.22 and
/// its origin shift) with a 6-unit stroke (PRD §33).
pub(crate) const MINI_RADII: [f32; 3] = [14., 30., 46.];
pub(crate) const MINI_SWING: f32 = 0.24;
pub(crate) const MINI_UNIT: f32 = 0.22;
pub(crate) const MINI_SHIFT: (f32, f32) = (-230., 3.);
pub(crate) const MINI_STROKE: f32 = 6.;
pub(crate) const MINI_SAMPLES: usize = 65;
/// The Atlas draws the tab's map in a 23 × 22 box.
pub(crate) const TAB_BOX: f32 = 23.;
pub(crate) const TAB_BOX_HEIGHT: f32 = 22.;

/// How many lobes `F` sets: 2 + F (PRD §33; "F sets 2+F lobes").
pub(crate) fn lobes(form: u8) -> f32 {
    CONTOUR_LOBES + f32::from(form)
}

/// The charge index `F` draws: zero outside the sheet's five forms.
pub(crate) fn clamped_form(form: u8) -> u8 {
    if form < 5 { form } else { 0 }
}

/// The cut index `C` draws: zero outside the sheet's four cuts.
pub(crate) fn clamped_cut(cut: u8) -> u8 {
    if cut < 4 { cut } else { 0 }
}

/// The x and y scale `C` applies about the summit.
pub(crate) fn scale(cut: u8) -> (f32, f32) {
    SCALES[usize::from(clamped_cut(cut))]
}

/// Whether `C` fills the summit.
pub(crate) fn filled(cut: u8) -> bool {
    clamped_cut(cut) == 3
}

/// The radius of contour `index` at angle `angle`, before the cut scale (PRD
/// §33).
pub(crate) fn radius(form: u8, index: usize, angle: f32) -> f32 {
    let j = index as f32;
    let f = f32::from(clamped_form(form));
    let ring = CONTOUR_BASE + j * CONTOUR_STEP;
    let gain = CONTOUR_GAIN + j * CONTOUR_GAIN_STEP;
    let wave = (lobes(clamped_form(form)) * angle + j * CONTOUR_PHASE).sin() * 2.
        + (5. * angle + f).cos()
        + 0.7 * (2. * angle + j * 0.18).sin();
    ring + gain * wave
}

/// `points` scaled about the summit by the cut's x and y scales.
pub(crate) fn scaled(points: Vec<(f32, f32)>, cut: u8) -> Vec<(f32, f32)> {
    let (sx, sy) = scale(cut);
    points
        .into_iter()
        .map(|(x, y)| {
            (
                SUMMIT.0 + (x - SUMMIT.0) * sx,
                SUMMIT.1 + (y - SUMMIT.1) * sy,
            )
        })
        .collect()
}

/// One of the map's contours as a closed polyline in the sheet's canvas, cut
/// to the cut's scale: [`CONTOUR_SAMPLES`] points about the summit (PRD §33).
pub(crate) fn contour(form: u8, cut: u8, index: usize) -> Vec<(f32, f32)> {
    let points = (0..CONTOUR_SAMPLES)
        .map(|step| {
            let turn = std::f32::consts::TAU * step as f32 / (CONTOUR_SAMPLES - 1) as f32;
            let r = radius(form, index, turn);
            (
                SUMMIT.0 + r * turn.cos(),
                SUMMIT.1 + r * CONTOUR_SQUASH * turn.sin(),
            )
        })
        .collect();
    scaled(points, cut)
}

/// Every contour of the map, in draw order: 21 polylines in the sheet's
/// canvas, each cut to the cut's scale (PRD §33).
pub(crate) fn contours(form: u8, cut: u8) -> Vec<Vec<(f32, f32)>> {
    (0..CONTOURS)
        .map(|index| contour(form, cut, index))
        .collect()
}

/// The folded tab's three contours: radii 14, 30 and 46 multiplied by
/// `1 + 0.24 cos((F + 2)θ)` and cut to the cut's scale. The Atlas's mini loop
/// draws them round — no 0.78 y squash, which only the expanded map has
/// (PRD §33: "Match the summit fill and aspect" — the aspect is the cut's).
pub(crate) fn mini_contours(form: u8, cut: u8) -> Vec<Vec<(f32, f32)>> {
    MINI_RADII
        .iter()
        .map(|&ring| {
            let points = (0..MINI_SAMPLES)
                .map(|step| {
                    let turn = std::f32::consts::TAU * step as f32 / (MINI_SAMPLES - 1) as f32;
                    let r = ring * (1. + MINI_SWING * (lobes(clamped_form(form)) * turn).cos());
                    (SUMMIT.0 + r * turn.cos(), SUMMIT.1 + r * turn.sin())
                })
                .collect();
            scaled(points, cut)
        })
        .collect()
}

/// The summit disk as a polygon when `C` fills it, in the sheet's canvas,
/// under the cut's own scale (the Atlas draws it inside the cut transform, so
/// C = 3 fills 31 × 0.82 = 25.42 units).
pub(crate) fn summit_fill(cut: u8) -> Option<Vec<(f32, f32)>> {
    filled(cut).then(|| scaled(circle(SUMMIT.0, SUMMIT.1, SUMMIT_FILL), cut))
}

/// A filled or stroked circle of `radius` around `(cx, cy)` as a polygon.
fn circle(cx: f32, cy: f32, radius: f32) -> Vec<(f32, f32)> {
    (0..CIRCLE_SAMPLES)
        .map(|step| {
            let turn = std::f32::consts::TAU * step as f32 / CIRCLE_SAMPLES as f32;
            (cx + radius * turn.cos(), cy + radius * turn.sin())
        })
        .collect()
}

/// The survey bore at the summit (PRD §33).
pub(crate) fn bore() -> Vec<(f32, f32)> {
    circle(SUMMIT.0, SUMMIT.1, BORE)
}

/// The pulsing ring around the summit at `phase` (PRD §33).
pub(crate) fn ring(phase: f32) -> Vec<(f32, f32)> {
    circle(SUMMIT.0, SUMMIT.1, RING_BASE + RING_SWING * phase.sin())
}

/// The ridge ticks along the map's foot: `(x, width, height)` for each of
/// [`TICKS`] ticks (PRD §33).
pub(crate) fn ticks() -> [(f32, f32, f32); TICKS] {
    std::array::from_fn(|index| {
        let height = if index.is_multiple_of(TICK_EVERY) {
            TICK_TALL
        } else {
            TICK_SHORT
        };
        (TICK_START + index as f32 * TICK_PITCH, 1., height)
    })
}

/// How opaque the map is at `x` in the sheet's canvas: the Atlas mask fades
/// it in from 54% to 66% of the plate's width, quantised to [`FADE_BANDS`]
/// steps so a stroke carries one alpha (PRD §33).
pub(crate) fn fade(x: f32) -> f32 {
    let from = MAP_LEFT;
    let to = CANVAS_WIDTH * FADE_TO;
    if x <= from {
        return 0.;
    }
    if x >= to {
        return 1.;
    }
    (((x - from) / (to - from)) * FADE_BANDS as f32).ceil() / FADE_BANDS as f32
}

/// The ink of contour `index` over `reading` and the alpha it is drawn at: every
/// fifth contour in the second ink, solid; the rest the dye blended a third of
/// the way toward it at 80% (PRD §33). The second ink is the reading's own
/// [`contour`](Reading::contour), held to the graphic contrast floor.
pub(crate) fn contour_ink(index: usize, reading: Reading) -> (u32, u8) {
    if index.is_multiple_of(CONTOUR_EVERY) {
        (reading.contour, u8::MAX)
    } else {
        (
            palette::blend(reading.mark, reading.contour, CONTOUR_BLEND),
            CONTOUR_ALPHA,
        )
    }
}

/// When this process first drew a Relief plate: one clock across every window
/// and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The ring's phase `elapsed` seconds after the plate was first drawn:
/// [`RING_RATE`] radians a second, reduced to one turn in `f64` before the
/// cast (PRD §33).
pub(crate) fn phase_at(elapsed: f64) -> f32 {
    ((elapsed * f64::from(RING_RATE)) % std::f64::consts::TAU) as f32
}

/// The ring's phase now: frozen at zero where the plate may not animate
/// (ID-05, MT-02), and advancing [`RING_RATE`] radians a second otherwise.
pub(crate) fn phase(animates: bool) -> f32 {
    if !animates {
        return 0.;
    }
    let elapsed = crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64();
    phase_at(elapsed)
}

/// Where one plate's map stands, in the plate's own pixels: the canvas's
/// origin, and one sheet unit across and down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Frame {
    /// The canvas origin across the plate.
    pub(crate) x: f32,
    /// The canvas origin down the plate.
    pub(crate) y: f32,
    /// One sheet unit across, in logical pixels.
    pub(crate) ux: f32,
    /// One sheet unit down, in logical pixels.
    pub(crate) uy: f32,
}

impl Frame {
    /// The expanded plate's frame: the sheet's 380 × 108 canvas stretched over
    /// the 400 × 116 plate (PRD §33). A plate grown for larger text keeps that
    /// vertical scale, so the map does not stretch with it.
    pub(crate) fn expanded(area: Rect) -> Self {
        let ux = area.width() / CANVAS_WIDTH;
        Self {
            x: area.left,
            y: area.top,
            ux,
            uy: (area.width() * PLATE_HEIGHT / PLATE_WIDTH) / CANVAS_HEIGHT,
        }
    }

    /// The folded tab's frame: the sheet's 0.22 scale and its origin shift in
    /// the tab's 23 px map box (PRD §33).
    pub(crate) fn tab(metrics: Metrics) -> Self {
        let k = metrics.mark / TAB_BOX;
        let unit = MINI_UNIT * k;
        // The sheet scales the canvas and then shifts it, so the shift is in
        // scaled units too: one sheet point lands at unit × (p + shift).
        Self {
            x: MINI_SHIFT.0 * unit,
            y: MINI_SHIFT.1 * unit,
            ux: unit,
            uy: unit,
        }
    }

    /// This frame as the canvas at `(ox, oy)` draws it.
    pub(crate) fn at(self, ox: f32, oy: f32) -> Self {
        Self {
            x: self.x + ox,
            y: self.y + oy,
            ..self
        }
    }

    /// A point of the sheet's canvas in the window's pixels.
    pub(crate) fn point(&self, x: f32, y: f32) -> (f32, f32) {
        (self.x + x * self.ux, self.y + y * self.uy)
    }
}

/// The art canvas in the expanded plate: the whole plate inside its 1 px
/// border (PRD §33).
pub(crate) fn map_box(rect: Rect) -> Rect {
    Rect::new(
        rect.left + BORDER,
        rect.top + BORDER,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    )
}

/// The art box in the folded tab: the sheet's 23 px map box at the tab's
/// leading inset, on the physical left in every locale (PRD §33).
pub(crate) fn tab_map_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - TAB_BOX_HEIGHT) / 2.,
        metrics.mark,
        TAB_BOX_HEIGHT,
    )
}

/// Everything one plate's canvas paints, as plain data.
#[derive(Clone, Debug)]
struct Sketch {
    /// `C`: the cut and the summit fill.
    cut: u8,
    /// The plate's density: the expanded map or the tab's three contours.
    density: Density,
    /// `F`: the lobes.
    form: u8,
    /// The ring's phase in radians, frozen where the plate may not move.
    phase: f32,
}

/// The scene one plate draws from `ink`, or `None` where the workspace holds
/// every slot and there is no form or cut to draw (H-06).
fn sketch(placement: &Placement, ink: &Ink<'_>) -> Option<Sketch> {
    let display = &placement.display;
    let inputs = display.commit.art.inputs?;
    Some(Sketch {
        cut: inputs.cut,
        density: display.density,
        form: inputs.form,
        phase: phase(ink.animates),
    })
}

/// The Relief body inside `paint::badge`'s plate: the map's canvas covering the
/// plate (or the tab's 23 px box), and the words in the column the lead leaves.
pub(crate) fn body(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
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
    let box_ = match sketch(placement, ink) {
        Some(scene) => box_.child(map(scene, metrics, reading)),
        None => box_,
    };
    div()
        .child(box_)
        .child(words(placement, metrics, reading, ink, plate))
        .into_any_element()
}

/// The map's canvas inside the mask box, under `identity-relief`.
fn map(scene: Sketch, metrics: Metrics, reading: Reading) -> AnyElement {
    div()
        .debug_selector(|| "identity-relief".into())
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

/// The expanded plate's words or the folded tab's line, in the column the map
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
    let line = div().flex().items_center().gap(px(metrics.gap)).children(
        display
            .line
            .iter()
            .map(|part| super::paint::part_of(part.role, &part.shaped(), reading, ink)),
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
/// [`PROJECT_SCALE`] the body size, at the semibold weight the measure step
/// shapes it in, so the fitted room and the painted words agree (PRD §33).
fn project_line(project: &str, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    div()
        .debug_selector(|| "identity-project".into())
        .flex_none()
        .text_size(px(Style::Relief.project_size(ink.text_size)))
        .text_font(ink.project)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(reading.text))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(project))
        .into_any_element()
}

/// Fills `points` — already in the window's pixels — with `colour`.
fn fill(window: &mut Window, points: &[(f32, f32)], colour: u32) {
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
fn stroke(window: &mut Window, points: &[(f32, f32)], colour: u32, width: f32) {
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

/// Strokes one polyline with the fade: each stretch between two of the map's
/// fade bands is its own path at that band's alpha, and nothing is drawn where
/// the fade is zero (PRD §33).
fn stroke_faded(
    window: &mut Window,
    points: &[(f32, f32)],
    colour: u32,
    width: f32,
    alpha: f32,
    fade_at: impl Fn(f32) -> f32,
) {
    let mut run: Vec<(f32, f32)> = Vec::new();
    let mut level = 0.;
    let flush = |window: &mut Window, run: &mut Vec<(f32, f32)>, level: f32| {
        if level > 0. && run.len() >= 2 {
            let a = (255. * (alpha * level)).round().clamp(0., 255.) as u8;
            if a > 0 {
                stroke_alpha(window, run, (colour << 8) | u32::from(a), width);
            }
        }
        run.clear();
    };
    for &(x, y) in points {
        let here = fade_at(x);
        if here != level {
            // The segment from the last point of the old band is part of the
            // new run too, so the polyline never breaks at a band boundary.
            let last = run.last().copied();
            flush(window, &mut run, level);
            if let Some(last) = last {
                run.push(last);
            }
            level = here;
        }
        run.push((x, y));
    }
    flush(window, &mut run, level);
}

/// Strokes `points` — already in the window's pixels — with a colour whose low
/// byte is its alpha.
fn stroke_alpha(window: &mut Window, points: &[(f32, f32)], colour: u32, width: f32) {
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
    if let Ok(path) = builder.build() {
        window.paint_path(path, rgba(colour));
    }
}

/// Paints the map: the summit fill (C = 3), the 21 contours with the fade,
/// the survey bore, the pulsing ring and the ridge ticks (PRD §33).
fn paint(
    bounds: Bounds<Pixels>,
    window: &mut Window,
    scene: &Sketch,
    metrics: Metrics,
    reading: Reading,
) {
    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let frame = frame_of_from(bounds, scene.density, metrics).at(ox, oy);
    let place = |points: &[(f32, f32)]| -> Vec<(f32, f32)> {
        points.iter().map(|&(x, y)| frame.point(x, y)).collect()
    };
    match scene.density {
        Density::Expanded => paint_expanded(window, frame, scene, reading, &place),
        Density::Tab => paint_tab(window, frame, scene, reading, &place),
    }
}

/// The frame from the canvas's own bounds (window pixels), so the art lands
/// where the mask box is.
fn frame_of_from(bounds: Bounds<Pixels>, density: Density, metrics: Metrics) -> Frame {
    let width = f32::from(bounds.size.width);
    match density {
        Density::Expanded => {
            // The mask is the plate inside its 1 px border, so the plate's own
            // frame starts one border outside the canvas.
            Frame::expanded(Rect::new(0., 0., width + 2. * BORDER, 0.)).at(-BORDER, -BORDER)
        }
        Density::Tab => Frame::tab(metrics),
    }
}

/// The expanded map: summit fill, contours, bore, ring and ticks.
fn paint_expanded(
    window: &mut Window,
    frame: Frame,
    scene: &Sketch,
    reading: Reading,
    place: &impl Fn(&[(f32, f32)]) -> Vec<(f32, f32)>,
) {
    if let Some(fill_points) = summit_fill(scene.cut) {
        fill(window, &place(&fill_points), reading.text);
    }
    let unit = frame.ux.max(frame.uy);
    for (index, points) in contours(scene.form, scene.cut).into_iter().enumerate() {
        let (colour, alpha) = contour_ink(index, reading);
        let width = if index.is_multiple_of(CONTOUR_EVERY) {
            CONTOUR_WIDE
        } else {
            CONTOUR_FINE
        } * unit;
        let drawn = place(&points);
        stroke_faded(
            window,
            &drawn,
            colour,
            width,
            f32::from(alpha) / 255.,
            |x| fade((x - frame.x) / frame.ux),
        );
    }
    fill(window, &place(&bore()), reading.text);
    stroke(window, &place(&ring(scene.phase)), reading.text, unit);
    // The Atlas mask is on the whole canvas, so the foot ticks fade in with
    // the rest of the map.
    for (x, width, height) in ticks() {
        let bar = [
            (x, TICK_Y),
            (x + width, TICK_Y),
            (x + width, TICK_Y + height),
            (x, TICK_Y + height),
        ];
        let level = fade(x + width / 2.);
        if level <= 0. {
            continue;
        }
        let alpha = (255. * level).round().clamp(0., 255.) as u8;
        fill_alpha(
            window,
            &place(&bar),
            (reading.contour << 8) | u32::from(alpha),
        );
    }
}

/// Fills `points` — already in the window's pixels — with a colour whose low
/// byte is its alpha.
fn fill_alpha(window: &mut Window, points: &[(f32, f32)], colour: u32) {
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
        window.paint_path(path, rgba(colour));
    }
}

/// The folded tab's map: the summit fill and three contours, in the sheet's
/// mini canvas (PRD §33).
fn paint_tab(
    window: &mut Window,
    frame: Frame,
    scene: &Sketch,
    reading: Reading,
    place: &impl Fn(&[(f32, f32)]) -> Vec<(f32, f32)>,
) {
    if let Some(fill_points) = summit_fill(scene.cut) {
        fill(window, &place(&fill_points), reading.text);
    }
    let width = MINI_STROKE * frame.ux;
    for points in mini_contours(scene.form, scene.cut) {
        stroke(window, &place(&points), reading.text, width);
    }
}
