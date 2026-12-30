// ABOUTME: Silk's art (PRD §30): the frosted plate, the ribbon of cubic curves and the folded tab's sine strokes.
// ABOUTME: Data and plain geometry: the sheet's tables, the sampled lines and the strokes, without a window.

//! Treatment 05, Silk (PRD §30): a 405 × 118 px frosted plate with 4 px left
//! and upper-right corners and a 65 px lower-right sweep, its 22 px lead ahead
//! of a serif project line over the host, and a ribbon of cubic curves clipped
//! to the plate. The ribbon enters from the right and runs under the title,
//! clipped by the plate's own rounded shape; the folded tab replaces the
//! spline with the same bundle count of sine strokes in a 22 px leading art
//! box, the tab's own corners 4/4/4/17.
//!
//! The session hash picks the rest: `F` tilts the ribbon (and its miniature),
//! `C` sets the bundle count, the phase spread and the stroke width, and the
//! dye `R` blends across the ribbon with the second ink. `D` seeds nothing
//! here: the §30 sheet's construction reads only `F`, `C`, the clock and the
//! session's dye, so two sessions differ by their accepted slot's `(F, C)` and
//! dye (PRD §30, QA-20).
//!
//! The ribbon drifts at 0.48 rad/s: `t * 0.48` offsets each sampled line by its
//! place in the bundle and the spread `C` gives. A plate that may not animate
//! (ID-05, MT-02) stands at t = 0, the sheet's phase-zero frame, where the
//! silhouette still tells a single bundle from six. The plate keeps the
//! polarity of the interface like Callsign — [`Field`](super::palette::Field)
//! comes from the theme, never forced deep — and paints its plate with the
//! [`Reading`] that material answers; the sheet's frosted base-to-wash gradient
//! takes VS-06's opaque substitute, as Callsign's plate does.
//!
//! The expanded ribbon follows the §30 prototype: 62 sampled lines, each two
//! cubics, drawn after `translate(50, 0) scale(0.88, 1)` and a turn about
//! `(330, 53)` by `F`'s full tilt; the last fifth of each bundle is left open
//! and the ribbon is clipped to the plate's rounded shape, the 65 px corner
//! included, because GPUI's own overflow clips only to the rectangle.
//! Nothing here chooses a colour, a size or a form; every constant is the §30
//! sheet's own, and the pure functions that read them are pinned by
//! `tests/silk.rs` without a window.

use std::sync::OnceLock;
use std::time::Instant;

use gpui::{
    AnyElement, Bounds, FontWeight, PathBuilder, Pixels, Window, canvas, div, point, prelude::*,
    px, rgb, rgba,
};
use spaceport_settings::contrast::ink_on_chrome;
use spaceport_widgets::fonts::StyledFont;

use super::display::{Density, Metrics, Style};
use super::measure::{Placement, Rect};
use super::paint::Ink;
use super::palette::{self, Reading};

/// The treatment ID Silk draws (PRD §30).
pub(crate) const TREATMENT: u8 = 5;

/// The size the project line is shaped at, against the body's `text_size`: the
/// sheet draws it at 37 px against its 15 px host, 2.47 times the body (PRD
/// §30), and the app keeps that ratio so it follows the reader's text scale.
pub(crate) const PROJECT_SCALE: f32 = 2.47;

/// The text lead the expanded plate gives the ribbon: 22 px ahead of the serif
/// project title (PRD §30).
pub(crate) const TEXT_LEAD: f32 = 22.;

/// The room the expanded plate keeps clear of the text at its trailing edge:
/// the sheet has no right padding beside the ribbon's clip, so the plate keeps
/// Callsign's 12 px (PRD §30).
pub(crate) const TEXT_TRAIL: f32 = 12.;

/// The padding the expanded plate keeps above and below its two lines: the
/// plate's inset is its 22 px text lead, so its vertical padding is the
/// anchor's own 12 px and a plate grows before its text reaches its edge
/// (AX-02).
pub(crate) const V_PAD: f32 = 12.;

/// The plate's 1 px border, which insets the art canvas and the words.
pub(crate) const BORDER: f32 = 1.;

/// Silk's expanded plate: 405 × 118, 4 px left and upper-right corners with a
/// 65 px lower-right corner, an 11 px line gap and no mark beside the text,
/// because the ribbon is the plate's own canvas (PRD §30). The width is fixed,
/// so the narrowest and widest plates are one.
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: 65.,
    corners_left: 4.,
    corners_right: 4.,
    gap: 11.,
    height: 118.,
    inset: TEXT_LEAD,
    mark: 0.,
    mark_gap: 0.,
    narrowest: 405.,
    width: 405.,
    widest: 405.,
};

/// Silk's folded tab: 32 px tall, corners 4/4/4/17, with the sheet's 22 px art
/// box leading the initials, host, ordinal and code (PRD §30).
pub(crate) const TAB: Metrics = Metrics {
    corners_bottom_right: 17.,
    corners_left: 4.,
    corners_right: 4.,
    gap: 4.,
    height: 32.,
    inset: 6.,
    mark: 22.,
    mark_gap: 8.,
    narrowest: 112.,
    width: 148.,
    widest: 240.,
};

/// The sheet's expanded canvas width, which the ribbon's frame maps one sheet
/// pixel to one pixel at (PRD §30).
pub(crate) const CANVAS_WIDTH: f32 = 405.;
/// The sheet's canvas height: the ribbon is the sheet's own 405 × 118 drawing,
/// so a plate grown for larger text still clips it at this height (PRD §30).
pub(crate) const CANVAS_HEIGHT: f32 = 118.;

/// The ribbon transform's own squeeze and shift, and the point the full tilt
/// turns it about (PRD §30).
const RIBBON_SHIFT: f32 = 50.;
const RIBBON_SQUEEZE: f32 = 0.88;
const PIVOT: (f32, f32) = (330., 53.);

/// `C` gives the bundle count (PRD §30).
pub(crate) const STRANDS: [u8; 4] = [4, 1, 2, 6];

/// `C` gives the phase spread in radians (PRD §30).
pub(crate) const SPREADS: [f32; 4] = [3.6, 0.7, 6., 10.];

/// `C` gives the sine strokes' width in the folded tab (PRD §30).
pub(crate) const WIDTHS: [f32; 4] = [2.6, 8., 5., 1.7];

/// `F` gives the expanded ribbon's tilt in radians (PRD §30).
pub(crate) const TILTS: [f32; 5] = [0., -0.41, 0.43, 0.87, -1.];

/// `F` gives the miniature's tilt in radians (PRD §30).
pub(crate) const MINI_TILTS: [f32; 5] = [0., -0.8, 0.8, 1.57, -0.35];

/// How many lines the expanded ribbon samples, and the share of each bundle
/// left open at its end (PRD §30).
pub(crate) const LINES: usize = 62;
pub(crate) const OPEN_TAIL: f32 = 0.8;

/// The expanded ribbon's line width in the sheet's pixels and its alpha (PRD
/// §30).
pub(crate) const RIBBON_STROKE: f32 = 1.07;
pub(crate) const RIBBON_ALPHA: f32 = 0.85;

/// Where the ribbon blends: the dye runs to the second ink over the first 55%
/// of the sampled lines, and the second ink on to the accent ink over the rest
/// (PRD §30).
pub(crate) const BLEND_MID: f32 = 0.55;

/// The ribbon's drift in radians a second (PRD §30).
pub(crate) const DRIFT: f32 = 0.48;

/// The folded tab's sine strokes: the 32-unit sheet box they are drawn in, its
/// centre, the span the bundles are spread over, and the sine's frequency,
/// form gain, height and strand phase (PRD §30).
pub(crate) const BOX: f32 = 32.;
const BOX_CENTRE: f32 = 16.;
const MINI_REACH: i32 = 18;
const MINI_SPAN: f32 = 22.;
const MINI_Y: f32 = 4.;
const MINI_FREQ: f32 = 0.13;
const MINI_FORM: f32 = 0.52;
const MINI_STRAND: f32 = 0.24;

/// How many segments each cubic is sampled into when the ribbon is clipped to
/// the plate's rounded shape, which GPUI's rectangular overflow cannot cut.
const CLIP_STEPS: usize = 48;

/// The bundle count `C` draws; the first entry outside the sheet's four cuts.
pub(crate) fn strands(cut: u8) -> u8 {
    STRANDS.get(usize::from(cut)).copied().unwrap_or(STRANDS[0])
}

/// The phase spread `C` draws in radians; the first entry outside the sheet's
/// four cuts.
pub(crate) fn spread(cut: u8) -> f32 {
    SPREADS.get(usize::from(cut)).copied().unwrap_or(SPREADS[0])
}

/// The folded tab's stroke width `C` draws; the first entry outside the
/// sheet's four cuts.
pub(crate) fn width(cut: u8) -> f32 {
    WIDTHS.get(usize::from(cut)).copied().unwrap_or(WIDTHS[0])
}

/// The expanded ribbon's tilt `F` draws, in radians; the first entry outside
/// the sheet's five forms.
pub(crate) fn tilt(form: u8) -> f32 {
    TILTS.get(usize::from(form)).copied().unwrap_or(TILTS[0])
}

/// The miniature's tilt `F` draws, in radians; the first entry outside the
/// sheet's five forms.
pub(crate) fn mini_tilt(form: u8) -> f32 {
    MINI_TILTS
        .get(usize::from(form))
        .copied()
        .unwrap_or(MINI_TILTS[0])
}

/// One cubic Bézier of the expanded ribbon, in the sheet's own canvas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Cubic {
    /// Where the curve starts.
    pub(crate) start: (f32, f32),
    /// The first control point.
    pub(crate) control_a: (f32, f32),
    /// The second control point.
    pub(crate) control_b: (f32, f32),
    /// Where the curve ends.
    pub(crate) end: (f32, f32),
}

/// One sampled line of the expanded ribbon: its place `v` along the bundle run
/// and the two cubics it draws, in the sheet's own canvas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Line {
    /// The line's place along the bundle run, 0 to 1.
    pub(crate) v: f32,
    /// The two cubics, joined end to start.
    pub(crate) cubics: [Cubic; 2],
}

/// The expanded ribbon's sampled lines at `drift`: [`LINES`] lines over the
/// sheet's own 405 × 118 canvas, two cubics each (PRD §30). `form` `F` shifts
/// each line's phase, `cut` `C` gives the bundles and their spread, and the
/// last fifth of each bundle is left open. The lines are in the sheet's canvas
/// before [`Frame::sheet`] turns them across the plate.
pub(crate) fn ribbon_lines(form: u8, cut: u8, drift: f32) -> Vec<Line> {
    let strands = f32::from(strands(cut));
    let spread = spread(cut);
    let mut drawn = Vec::with_capacity(LINES);
    for index in 0..LINES {
        let v = index as f32 / (LINES - 1) as f32;
        if (v * strands).fract() > OPEN_TAIL {
            continue;
        }
        let phase = drift + v * spread + f32::from(form);
        let (sin, cos) = phase.sin_cos();
        let end_a = (299. + v * 26., 53. + cos * 41.);
        drawn.push(Line {
            v,
            cubics: [
                Cubic {
                    start: (119. + v * 147., 135.),
                    control_a: (236. + v * 72., 105. + cos * 31.),
                    control_b: (217. + v * 112., -30. + sin * 94.),
                    end: end_a,
                },
                Cubic {
                    start: end_a,
                    control_a: (362. - v * 48., 133. + cos * 88.),
                    control_b: (353. + v * 64., -29. + sin * 58.),
                    end: (425., -10. + v * 91.),
                },
            ],
        });
    }
    drawn
}

/// Where one plate's ribbon stands, in the plate's own pixels: the canvas's
/// origin and its own sheet pixel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Frame {
    /// The canvas origin across the plate.
    pub(crate) x: f32,
    /// The canvas origin down the plate.
    pub(crate) y: f32,
    /// One sheet pixel in logical pixels.
    pub(crate) unit: f32,
}

impl Frame {
    /// The expanded plate's frame: the sheet's 405 × 118 canvas from the
    /// canvas's own origin, one sheet pixel to one pixel at the plate's width.
    pub(crate) fn expanded(area: Rect) -> Self {
        Self {
            x: area.left,
            y: area.top,
            unit: area.width() / CANVAS_WIDTH,
        }
    }

    /// The folded tab's frame: the sheet's 32-unit box over the tab's 22 px art
    /// box.
    pub(crate) fn tab(metrics: Metrics) -> Self {
        Self {
            x: 0.,
            y: 0.,
            unit: metrics.mark / BOX,
        }
    }

    /// This frame as the canvas at `(ox, oy)` draws it: the plate's pixels
    /// shifted into the window's own coordinates.
    pub(crate) fn at(self, ox: f32, oy: f32) -> Self {
        Self {
            x: self.x + ox,
            y: self.y + oy,
            unit: self.unit,
        }
    }

    /// A point of the sheet's canvas in the window's pixels.
    pub(crate) fn point(&self, x: f32, y: f32) -> (f32, f32) {
        (self.x + x * self.unit, self.y + y * self.unit)
    }

    /// A point of the sheet's expanded canvas in the window's pixels: turned
    /// about [`PIVOT`] by `angle`, squeezed to 88% of its width and shifted
    /// [`RIBBON_SHIFT`] px right, then framed (PRD §30).
    pub(crate) fn sheet(&self, angle: f32, x: f32, y: f32) -> (f32, f32) {
        let (sin, cos) = angle.sin_cos();
        let (dx, dy) = (x - PIVOT.0, y - PIVOT.1);
        let turned_x = dx * cos - dy * sin + PIVOT.0;
        let turned_y = dx * sin + dy * cos + PIVOT.1;
        self.point(turned_x * RIBBON_SQUEEZE + RIBBON_SHIFT, turned_y)
    }
}

/// The ribbon's zone in the expanded plate: the whole plate inside its 1 px
/// border, the canvas the curves are drawn on and clipped by the plate's own
/// rounding (PRD §30).
pub(crate) fn ribbon_box(rect: Rect) -> Rect {
    Rect::new(
        rect.left + BORDER,
        rect.top + BORDER,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    )
}

/// The art box in the folded tab: the sheet's 22 px box at the tab's leading
/// inset, on the physical left in every locale as the expanded plate's ribbon
/// is (PRD §30).
pub(crate) fn tab_ribbon_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}

/// The ribbon's ink at `v` over `reading`: the session's dye blended into the
/// second ink and on into the accent ink (PRD §30), its ink held to
/// [`GRAPHIC_CONTRAST`](palette::GRAPHIC_CONTRAST) over the plate it is drawn
/// on (AX-02). The sheet's 0.85 stroke opacity composites on top of that ink.
/// On a pale field the second ink is also the accent ink (`edge == contour`),
/// so the last half of the blend is one stop there.
pub(crate) fn ink(v: f32, reading: Reading) -> u32 {
    let v = v.clamp(0., 1.);
    let blended = if v < BLEND_MID {
        palette::blend(reading.mark, reading.contour, v / BLEND_MID)
    } else {
        palette::blend(
            reading.contour,
            reading.edge,
            (v - BLEND_MID) / (1. - BLEND_MID),
        )
    };
    ink_on_chrome(blended, [reading.ground; 3], palette::GRAPHIC_CONTRAST)
}

/// The folded tab's sine strokes at `drift` in `frame`: one polyline per
/// bundle, each a traversal of `a` from -18 to 18 with
/// `y = (j - (strands - 1) / 2) * (22 / strands) + sin(0.13a(1 + 0.52F) + drift + 0.24j) * 4`,
/// turned by `F`'s miniature tilt about the sheet box's centre (PRD §30).
pub(crate) fn strokes(form: u8, cut: u8, drift: f32, frame: Frame) -> Vec<Vec<(f32, f32)>> {
    let (sin, cos) = mini_tilt(form).sin_cos();
    let count = strands(cut);
    let strands = f32::from(count);
    let gain = 1. + f32::from(form) * MINI_FORM;
    (0..count)
        .map(|j| {
            let j = f32::from(j);
            let offset = (j - (strands - 1.) / 2.) * (MINI_SPAN / strands);
            (-MINI_REACH..=MINI_REACH)
                .map(|a| {
                    let a = a as f32;
                    let y =
                        offset + (MINI_FREQ * a * gain + drift + j * MINI_STRAND).sin() * MINI_Y;
                    frame.point(
                        BOX_CENTRE + a * cos - y * sin,
                        BOX_CENTRE + a * sin + y * cos,
                    )
                })
                .collect()
        })
        .collect()
}

/// When this process first drew a Silk plate: one clock across every window
/// and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The drift angle `elapsed` seconds after the plate was first drawn:
/// [`DRIFT`] radians a second, reduced to one turn in `f64` before the cast so
/// a window open for weeks never loses the ribbon's place to an `f32` second
/// count (PRD §30).
pub(crate) fn drift_at(elapsed: f64) -> f32 {
    ((elapsed * f64::from(DRIFT)) % std::f64::consts::TAU) as f32
}

/// The ribbon's drift angle now: frozen at zero, the sheet's phase-zero frame,
/// where the plate may not animate (ID-05, MT-02), and advancing [`DRIFT`]
/// radians a second otherwise.
pub(crate) fn phase(animates: bool) -> f32 {
    if !animates {
        return 0.;
    }
    let elapsed = crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64();
    drift_at(elapsed)
}

/// Whether `(x, y)` of a `width` × `height` plate is inside its rounded
/// corners: the 4 px left and upper-right corners and Silk's 65 px lower-right
/// sweep, which clip the ribbon the way the sheet's `overflow: hidden` does
/// (PRD §30).
pub(crate) fn inside_plate(x: f32, y: f32, width: f32, height: f32) -> bool {
    if x < 0. || y < 0. || x > width || y > height {
        return false;
    }
    let (left, right, sweep) = (
        EXPANDED.corners_left,
        EXPANDED.corners_right,
        EXPANDED.corners_bottom_right,
    );
    let corner = |cx: f32, cy: f32, radius: f32| {
        let (dx, dy) = (x - cx, y - cy);
        dx * dx + dy * dy <= radius * radius
    };
    if x < left && y < left {
        return corner(left, left, left);
    }
    if x < left && y > height - left {
        return corner(left, height - left, left);
    }
    if x > width - right && y < right {
        return corner(width - right, right, right);
    }
    if x > width - sweep && y > height - sweep {
        return corner(width - sweep, height - sweep, sweep);
    }
    true
}

/// The plate the expanded ribbon is clipped to, from the canvas's own rect:
/// the 1 px border grown back on each side, capped at the sheet's 118 px
/// canvas height so a plate grown for larger text keeps the sheet's drawing
/// (PRD §30).
pub(crate) fn clip_plate(canvas: Rect) -> Rect {
    Rect::new(
        canvas.left - BORDER,
        canvas.top - BORDER,
        canvas.width() + 2. * BORDER,
        (canvas.height() + 2. * BORDER).min(CANVAS_HEIGHT),
    )
}

/// A point `t` of the way along `cubic`, in the sheet's canvas.
fn cubic_at(cubic: &Cubic, t: f32) -> (f32, f32) {
    let u = 1. - t;
    let (a, b, c, d) = (u * u * u, 3. * u * u * t, 3. * u * t * t, t * t * t);
    (
        a * cubic.start.0 + b * cubic.control_a.0 + c * cubic.control_b.0 + d * cubic.end.0,
        a * cubic.start.1 + b * cubic.control_a.1 + c * cubic.control_b.1 + d * cubic.end.1,
    )
}

/// Where the step from `inside` to `outside` crosses the plate's rounded edge,
/// found by bisection.
fn boundary(
    inside: (f32, f32),
    outside: (f32, f32),
    within: &impl Fn((f32, f32)) -> bool,
) -> (f32, f32) {
    let (mut low, mut high) = (0_f32, 1_f32);
    for _ in 0..12 {
        let middle = (low + high) / 2.;
        let point = (
            inside.0 + (outside.0 - inside.0) * middle,
            inside.1 + (outside.1 - inside.1) * middle,
        );
        if within(point) {
            low = middle;
        } else {
            high = middle;
        }
    }
    // The last point known inside the shape, so the cut lands on the plate.
    (
        inside.0 + (outside.0 - inside.0) * low,
        inside.1 + (outside.1 - inside.1) * low,
    )
}

/// The runs of `line` inside `plate`'s rounded shape, in the window's pixels:
/// each cubic of the sheet's ribbon is sampled, and a step that crosses the
/// plate's edge is cut where it crosses, so the ribbon stops at the plate the
/// way the sheet's `overflow: hidden` clips it (PRD §30). GPUI's own overflow
/// clips to the bounding rectangle, not to the rounded corners.
pub(crate) fn clipped(line: &Line, frame: Frame, angle: f32, plate: Rect) -> Vec<Vec<(f32, f32)>> {
    let inside = |point: (f32, f32)| {
        inside_plate(
            point.0 - plate.left,
            point.1 - plate.top,
            plate.width(),
            plate.height(),
        )
    };
    let mut runs: Vec<Vec<(f32, f32)>> = Vec::new();
    let mut run: Vec<(f32, f32)> = Vec::new();
    for cubic in &line.cubics {
        let (x, y) = frame.sheet(angle, cubic.start.0, cubic.start.1);
        let mut previous = (x, y);
        for step in 1..=CLIP_STEPS {
            let t = step as f32 / CLIP_STEPS as f32;
            let (sx, sy) = cubic_at(cubic, t);
            let next = frame.sheet(angle, sx, sy);
            match (inside(previous), inside(next)) {
                (true, true) => {
                    if run.is_empty() {
                        run.push(previous);
                    }
                    run.push(next);
                }
                (true, false) => {
                    if run.is_empty() {
                        run.push(previous);
                    }
                    run.push(boundary(previous, next, &inside));
                    runs.push(std::mem::take(&mut run));
                }
                (false, true) => {
                    run.push(boundary(next, previous, &inside));
                    run.push(next);
                }
                (false, false) => {}
            }
            previous = next;
        }
    }
    if run.len() > 1 {
        runs.push(run);
    }
    runs
}

/// Everything one plate's canvas paints, as plain data: the form `F`, the cut
/// `C`, the drift angle and the sampled lines `F` and `C` resolve.
#[derive(Clone, Debug)]
struct Sketch {
    /// `C`: the bundle count and the stroke width.
    cut: u8,
    /// The plate's density: the expanded ribbon or the tab's strokes.
    density: Density,
    /// The drift angle in radians, frozen where the plate may not move.
    drift: f32,
    /// `F`: the ribbon's tilt.
    form: u8,
    /// Where the ribbon stands in the plate.
    frame: Frame,
    /// The expanded ribbon's sampled lines, in the sheet's canvas; empty in the
    /// folded tab.
    lines: Vec<Line>,
}

/// Where the ribbon's canvas stands for `placement`, from the canvas's own
/// origin: the canvas is pinned to the destination mask, so the frame never
/// follows the handoff's moving clip (MT-01).
pub(crate) fn frame_of(placement: &Placement, metrics: Metrics) -> Frame {
    match placement.display.density {
        Density::Expanded => {
            let rect = placement.rect;
            Frame::expanded(Rect::new(0., 0., rect.width(), rect.height()))
        }
        Density::Tab => Frame::tab(metrics),
    }
}

/// The scene one plate draws from `ink`, or `None` where the workspace holds
/// every slot and there is no form or cut to draw (H-06).
fn sketch(placement: &Placement, metrics: Metrics, ink: &Ink<'_>) -> Option<Sketch> {
    let display = &placement.display;
    let inputs = display.commit.art.inputs?;
    let frame = frame_of(placement, metrics);
    let drift = phase(ink.animates);
    Some(Sketch {
        cut: inputs.cut,
        density: display.density,
        drift,
        form: inputs.form,
        frame,
        lines: match display.density {
            Density::Expanded => ribbon_lines(inputs.form, inputs.cut, drift),
            Density::Tab => Vec::new(),
        },
    })
}

/// The Silk body inside `paint::badge`'s plate: the ribbon's canvas covering
/// the plate (or the tab's 22 px art box), and the words in the column the
/// lead leaves.
pub(crate) fn body(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    // The mask is the canvas in the window's coordinates; the badge's 1 px
    // border shifts every child inward by that pixel, so the element subtracts
    // it to sit exactly on the canvas the measure step returned.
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
    let box_ = match sketch(placement, metrics, ink) {
        Some(scene) => box_.child(ribbon(scene, reading)),
        None => box_,
    };
    div()
        .child(box_)
        .child(words(placement, metrics, reading, ink, plate))
        .into_any_element()
}

/// The expanded plate's words or the folded tab's line, in the column the art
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
/// shapes it in, so the fitted room and the painted words agree (PRD §30).
fn project_line(project: &str, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    div()
        .debug_selector(|| "identity-project".into())
        .flex_none()
        .text_size(px(Style::Silk.project_size(ink.text_size)))
        .text_font(ink.project)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(reading.text))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(project))
        .into_any_element()
}

/// The ribbon's canvas inside the mask box, under `identity-silk`.
fn ribbon(scene: Sketch, reading: Reading) -> AnyElement {
    div()
        .debug_selector(|| "identity-silk".into())
        .absolute()
        .size_full()
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| paint(bounds, window, &scene, reading),
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// Paints the ribbon: the expanded plate's sampled cubics, each in its blend of
/// the dye, or the folded tab's sine strokes in the accent ink (PRD §30).
fn paint(bounds: Bounds<Pixels>, window: &mut Window, scene: &Sketch, reading: Reading) {
    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let frame = scene.frame.at(ox, oy);
    match scene.density {
        Density::Expanded => {
            let angle = tilt(scene.form);
            let alpha = (RIBBON_ALPHA * 255.).round() as u8;
            // The canvas sits inside the plate's 1 px border, so the plate's
            // own rounded shape is the canvas grown by that border on each
            // side: what the ribbon is clipped to (PRD §30).
            let plate = clip_plate(Rect::new(
                ox,
                oy,
                f32::from(bounds.size.width),
                f32::from(bounds.size.height),
            ));
            for line in &scene.lines {
                let colour = (ink(line.v, reading) << 8) | u32::from(alpha);
                for points in clipped(line, frame, angle, plate) {
                    let mut builder = PathBuilder::stroke(px(RIBBON_STROKE * frame.unit));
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
            }
        }
        Density::Tab => {
            let width = width(scene.cut) * frame.unit;
            let colour = (reading.edge << 8) | u32::from(u8::MAX);
            for points in strokes(scene.form, scene.cut, scene.drift, frame) {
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
        }
    }
}
