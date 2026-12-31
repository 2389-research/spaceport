// ABOUTME: Ex Libris's art (PRD §36): the 344 × 100 bookplate, its double frame, seal, 32 ellipses and rosette.
// ABOUTME: Data and plain geometry: the seal tables, the surrounds, the folded tab and the painted body.

//! Treatment 11, Ex Libris (PRD §36): a 344 × 100 px bookplate with 2 px
//! corners (Atlas `.t10`), the project and host starting 30% in from the
//! plate's leading edge (Atlas `.t10:not(.mini) .main { left: 30%; gap: 8px }`)
//! and the seal at (55, 54) of the sheet's 380 × 108 canvas stretched over the
//! plate (Atlas `device()`: `k === 10`).
//!
//! A double hairline frame stands on the book paper: an outer 1.2-unit frame
//! inset 5 sheet units and an inner 0.45-unit frame inset 8 (Atlas
//! `strokeRect(5, 5, 370, 98)` and `strokeRect(8, 8, 364, 92)`). The seal is
//! 32 overlapping ellipses about (55, 54), each rotated `j · TAU / 32`, with
//! radii `30 + F` across and `40` or `37` down on alternating steps (Atlas
//! `ellipse(0, 0, 30 + id, 40 − j%2 · 3, ...)`).
//!
//! The session hash picks the engraving. `F` selects the ray count [`RAYS`] =
//! [3, 5, 4, 7, 6], the inner radii [`INNER_RADII`] = [12, 7, 5, 16, 10], the
//! central hub radii [`HUB_RADII`] = [6, 3, 3, 10, 5] and the rosette rotation
//! [`ROSETTE_ROTATIONS`] = [0, −1.57, 0.79, −1.2, −1.57] (Atlas `device()`).
//! `C` chooses the surround behind the dyed disc: 0 open guilloché, 1 a dark
//! circle of radius 41 about the seal, 2 a dark square from (14, 13) 82 units
//! on a side, or 3 an eight-point star alternating radii 26 and 45 (Atlas
//! `disk`, `rect`, `spokes`). The dyed disc is radius 28 in the engraving ink
//! with a 0.6-unit rim in the contrasting ink; a 0.6-unit ground ring at
//! radius 25 rings it; the rosette is filled in the plate's ground to knock it
//! out of the disc; and the central hub is filled in the engraving ink (Atlas
//! `disk(55, 54, 28, ink, fg, .6)`, `disk(55, 54, 25, null, bg, .6)`,
//! `path(spokes(...), bg)`, `disk(55, 54, hub, ink)`). `D` is not read: the
//! sheet draws this treatment from `F` and `C` alone.
//!
//! The plate follows the interface's polarity, as the Atlas `newInk` does: on
//! a light theme it is book paper `#faf1db` with 16% of the session's dye
//! mixed in, and on a dark theme it is the shared deep ground, dye mixed 74%
//! toward black. The engraving ink is the session's dye on the paper and the
//! dye's soft ink (52% white) on the deep plate; the contrasting ink is
//! `mix(dye, black, .84)` on paper and `mix(soft, white, .87)` on the deep
//! plate. In Mono and Tinted the pale stock is the mapped dye mixed 86% to
//! white, so Mono stays neutral and Tinted stays one ramp. The words keep the
//! shared text inks, and the project face is the configured one (the Atlas
//! sets it in Silk, serif).
//!
//! The folded tab crops to the seal in the Atlas's 26 × 26 mini canvas
//! (`w = mini ? 26 : 380`, `h = mini ? 26 : 108`, scaled 0.3 and shifted
//! (−10, −11)) with no frame. The Atlas CSS displays that canvas in a 23 × 22
//! `.more.mini .device` box; the app keeps its other folded tabs' 26 px art box
//! and draws the 26-unit canvas at one unit per pixel. The fine cuts are
//! thickened to logical-pixel weights (the 0.48-unit ellipse stroke would be
//! 0.144 px at 0.3×) and the hub is held to half the sheet's radius so the
//! light centre opening stays open at 26 px, especially for the three-ray and
//! seven-ray rosettes (PRD §36).
//!
//! The engraving is still: no clock, no playhead, no ring. Only the shared
//! activity bars may move, so a working or a paused corner draws the same
//! frame and asks for no frames of its own (PRD §36: "Hold the engraving
//! still"). Nothing here reads a clock, a title or a palette to decide a
//! form: every constant is PRD §36's or the Atlas's, and the pure functions
//! are pinned by `tests/exlibris.rs` without a window. The painter is
//! `exlibris/paint.rs`.

use spaceport_settings::ColorMode;

use super::display::{Density, Metrics};
use super::measure::Rect;
use super::palette::{self, Field, Reading, Wash};

/// The painted plate — the frame, ellipses and seal — lives beside this file
/// in `paint.rs`, so the model here holds no GPUI type.
mod paint;

pub(crate) use paint::body;

/// The treatment ID Ex Libris draws (PRD §36).
pub(crate) const TREATMENT: u8 = 11;

/// The size the project line is shaped at, against the body's `text_size`: the
/// Atlas draws it `9cqw` on the 344 px plate against the host's `4.3cqw`
/// (clamped between 13 and 16 px, so the clamp does not bind at 344), 2.093
/// times the body (Atlas `.t10 .project` and `.more .host`).
pub(crate) const PROJECT_SCALE: f32 = 2.093;

/// The room the text column takes from the plate's leading edge: the Atlas
/// `.t10:not(.mini) .main { left: 30% }` rule on the 344 px plate.
const LEAD_SHARE: f32 = 0.30;
pub(crate) const TEXT_LEAD: f32 = PLATE_WIDTH * LEAD_SHARE;

/// The room the expanded plate keeps clear at its trailing edge: the inner
/// hairline frame stands 8 sheet units in from the canvas's right edge, so the
/// words stop inside it (PRD §36: "Draw a double hairline frame").
pub(crate) const TEXT_TRAIL: f32 = FRAME_INNER_INSET * PLATE_WIDTH / CANVAS_WIDTH;

/// The padding the expanded plate keeps above and below its two lines when it
/// grows: the anchor's own 12 px, so a plate grown for larger text never clips
/// its words (AX-02).
pub(crate) const V_PAD: f32 = 12.;

/// The plate's 1 px border, which insets the art canvas.
pub(crate) const BORDER: f32 = 1.;

/// Ex Libris's expanded plate: 344 × 100, 2 px corners, an 8 px line gap and
/// no mark beside the text, because the seal and frame are the plate's own
/// canvas (PRD §36). The width is fixed, so the narrowest and widest plates
/// are one.
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: 2.,
    corners_left: 2.,
    corners_right: 2.,
    gap: 8.,
    height: 100.,
    inset: TEXT_LEAD,
    mark: 0.,
    mark_gap: 0.,
    narrowest: 344.,
    width: 344.,
    widest: 344.,
};

/// Ex Libris's folded tab: 32 px tall, the app's 6 px control radius, with the
/// seal cropped into the 26 px art box leading the initials, host, ordinal and
/// code (PRD §36: "Crop to the seal").
pub(crate) const TAB: Metrics = Metrics {
    corners_bottom_right: 6.,
    corners_left: 6.,
    corners_right: 6.,
    gap: 7.,
    height: 32.,
    inset: 8.,
    mark: 26.,
    mark_gap: 7.,
    narrowest: 112.,
    width: 148.,
    widest: 240.,
};

/// The sheet's canvas, which `device()` draws in for every treatment (PRD
/// §36): 380 × 108, stretched over the 344 × 100 plate.
pub(crate) const CANVAS_WIDTH: f32 = 380.;
pub(crate) const CANVAS_HEIGHT: f32 = 108.;
/// The plate the sheet canvas lands on (PRD §36).
pub(crate) const PLATE_WIDTH: f32 = 344.;
pub(crate) const PLATE_HEIGHT: f32 = 100.;

/// The folded tab's 26 × 26 art box: the sheet's mini `device()` canvas drawn
/// at one unit per logical pixel, matching Departures' and Waterfall's boxes
/// (the Atlas `.more.mini .device` CSS box is 23 × 22).
pub(crate) const TAB_BOX: f32 = 26.;

/// The double hairline frame's insets from the plate's edges in sheet units:
/// the outer 1.2-unit stroke at 5 and the inner 0.45-unit stroke at 8 (Atlas
/// `strokeRect(5, 5, 370, 98)` and `strokeRect(8, 8, 364, 92)`), which on the
/// standard 344 × 100 plate are 370 × 98 and 364 × 92 sheet units.
pub(crate) const FRAME_OUTER_INSET: f32 = 5.;
pub(crate) const FRAME_INNER_INSET: f32 = 8.;
/// The frames' stroke weights in sheet units (Atlas `g.lineWidth = 1.2` and
/// `g.lineWidth = .45`).
pub(crate) const FRAME_OUTER_STROKE: f32 = 1.2;
pub(crate) const FRAME_INNER_STROKE: f32 = 0.45;

/// The seal's centre in the sheet's canvas (Atlas `translate(55, 54)`).
pub(crate) const SEAL_CENTRE: (f32, f32) = (55., 54.);
/// The seal's ellipses: 32 steps, `30 + F` units across and `40` or `37` down
/// on alternating steps (Atlas `for (j = 0; j < 32; j++) ellipse(..., 30 + id,
/// 40 - j%2*3)`).
pub(crate) const ELLIPSES: usize = 32;
pub(crate) const SEAL_RADIUS_X: f32 = 30.;
pub(crate) const SEAL_RADIUS_Y: f32 = 40.;
pub(crate) const SEAL_RADIUS_Y_STEP: f32 = 3.;
/// The ellipses' stroke weight in sheet units (Atlas `g.lineWidth = .48`).
pub(crate) const ELLIPSE_STROKE: f32 = 0.48;
/// How many points one ellipse's path samples: bounded and smooth past a
/// pixel at the printed radii.
pub(crate) const ELLIPSE_SAMPLES: usize = 48;
/// How many points a circle's path samples: bounded and smooth at radius 41.
pub(crate) const CIRCLE_SAMPLES: usize = 64;

/// The dyed disc and the ground ring that rims its inside: radius 28 with a
/// 0.6-unit contrasting rim, and radius 25 stroked 0.6 units in the plate's
/// ground (Atlas `disk(55, 54, 28, ink, fg, .6)` and `disk(55, 54, 25, null,
/// bg, .6)`).
pub(crate) const DISC_RADIUS: f32 = 28.;
pub(crate) const DISC_STROKE: f32 = 0.6;
pub(crate) const RING_RADIUS: f32 = 25.;
pub(crate) const RING_STROKE: f32 = 0.6;

/// `C`'s surrounds: a dark circle of radius 41 about the seal, a dark square
/// from (14, 13) 82 units on a side, or an eight-point star alternating radii
/// 26 and 45 (Atlas `disk(55, 54, 41, fg)`, `rect(14, 13, 82, 82, fg)`,
/// `path(spokes(55, 54, 8, 26, 45), fg)`).
pub(crate) const SURROUND_RADIUS: f32 = 41.;
pub(crate) const SURROUND_SQUARE: (f32, f32, f32, f32) = (14., 13., 82., 82.);
pub(crate) const EIGHT_POINT_RAYS: usize = 8;
pub(crate) const EIGHT_POINT_LOW: f32 = 26.;
pub(crate) const EIGHT_POINT_HIGH: f32 = 45.;

/// `F`'s five rosettes, in the sheet's order (Atlas `[3,5,4,7,6]`,
/// `[12,7,5,16,10]`, `[0,-1.57,.79,-1.2,-1.57]` and `[6,3,3,10,5]`).
pub(crate) const RAYS: [usize; 5] = [3, 5, 4, 7, 6];
pub(crate) const INNER_RADII: [f32; 5] = [12., 7., 5., 16., 10.];
pub(crate) const ROSETTE_ROTATIONS: [f32; 5] = [0., -1.57, 0.79, -1.2, -1.57];
pub(crate) const HUB_RADII: [f32; 5] = [6., 3., 3., 10., 5.];

/// The rosette's outer radius in the expanded plate and in the folded tab
/// (Atlas `mini ? 29 : 22`).
pub(crate) const ROSETTE_REACH: f32 = 22.;
pub(crate) const TAB_ROSETTE_REACH: f32 = 29.;
/// How far the folded tab scales and shifts the sheet's seal (Atlas
/// `g.scale(.3, .3); g.translate(-10, -11)`).
pub(crate) const TAB_SCALE: f32 = 0.3;
pub(crate) const TAB_SHIFT: (f32, f32) = (10., 11.);
/// The folded tab's hub is half the sheet's radius so the light centre opening
/// stays open at 26 px (PRD §36: "Keep a light centre opening sized by F.
/// Thicken fine cuts if a proof loses the three-ray or seven-ray negative
/// space").
pub(crate) const TAB_HUB_SHRINK: f32 = 0.5;
/// The folded tab's thickened fine-cut strokes, in logical pixels at the 26 px
/// art box: the expanded plate's 0.48- and 0.6-unit strokes are 0.43 and
/// 0.54 px there, and the 0.3× tab would draw them as 0.144 and 0.18 px.
pub(crate) const TAB_ELLIPSE_STROKE: f32 = 0.45;
pub(crate) const TAB_RING_STROKE: f32 = 0.55;

/// The book paper the light plate stands on (Atlas `newInk` stock `#faf1db`
/// for this treatment).
pub(crate) const BOOK_PAPER: u32 = 0xFAF1DB;
/// The dye's share into the book paper in Full colour.
pub(crate) const STOCK_SHARE: f32 = 0.16;
/// How much white the mapped dye mixes toward on the pale plate in Mono and
/// Tinted (Atlas `newInk` `mix(a, white, .86)`).
pub(crate) const MODE_STOCK_SHARE: f32 = 0.86;
/// How far the soft ink mixes the dye toward white: the Atlas `p.b`, the
/// engraving ink on the deep plate.
pub(crate) const SOFT_SHARE: f32 = 0.52;
/// How far the contrasting ink mixes the dye toward black on the paper (Atlas
/// `fg`: `mix(a, black, .84)`).
pub(crate) const DEEP_SHARE: f32 = 0.84;
/// How far the contrasting ink mixes the soft ink toward white on the deep
/// plate (Atlas `fg`: `mix(b, white, .87)`).
pub(crate) const PALE_SHARE: f32 = 0.87;

/// The drawing operations one plate paints, at most: the double frame (2, in
/// the expanded plate only), 32 ellipses, one surround, the disc's fill and
/// rim (2), the ground ring, the rosette fill and the hub fill. An explicit
/// bounded proxy, not a frame time: the native frame and GPU cost stays owed
/// on #1384.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize = 2 + ELLIPSES + 1 + 5;

/// `F`'s clamped index: past the sheet's five rosettes the first is read.
pub(crate) fn clamped_form(form: u8) -> u8 {
    if form < 5 { form } else { 0 }
}

/// `C`'s clamped index: past the sheet's four surrounds the open guilloché is
/// read.
pub(crate) fn clamped_cut(cut: u8) -> u8 {
    if cut < 4 { cut } else { 0 }
}

/// The ray count `F` selects (PRD §36: "F selects [3,5,4,7,6] rays").
pub(crate) fn rays(form: u8) -> usize {
    RAYS[usize::from(clamped_form(form))]
}

/// The inner radius `F` selects (PRD §36: "inner radii [12,7,5,16,10]").
pub(crate) fn inner_radius(form: u8) -> f32 {
    INNER_RADII[usize::from(clamped_form(form))]
}

/// The central hub radius `F` selects on the expanded plate (Atlas
/// `[6,3,3,10,5]`).
pub(crate) fn hub_radius(form: u8) -> f32 {
    HUB_RADII[usize::from(clamped_form(form))]
}

/// The rosette rotation `F` selects (Atlas `[0,-1.57,.79,-1.2,-1.57]`).
pub(crate) fn rotation(form: u8) -> f32 {
    ROSETTE_ROTATIONS[usize::from(clamped_form(form))]
}

/// The central hub radius at `density`: the sheet's radius in the expanded
/// plate and half of it in the folded tab, where the light centre opening
/// would otherwise close (PRD §36).
pub(crate) fn hub(form: u8, density: Density) -> f32 {
    match density {
        Density::Expanded => hub_radius(form),
        Density::Tab => hub_radius(form) * TAB_HUB_SHRINK,
    }
}

/// The rosette's outer reach at `density` (Atlas `mini ? 29 : 22`).
pub(crate) fn rosette_reach(density: Density) -> f32 {
    match density {
        Density::Expanded => ROSETTE_REACH,
        Density::Tab => TAB_ROSETTE_REACH,
    }
}

/// `C`'s surround (PRD §36: "C chooses open guilloché, dark circle, square or
/// eight-point surround").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Surround {
    /// `C` = 0: the open guilloché, with only the ellipses engraving the edge.
    Open,
    /// `C` = 1: the dark circle of radius [`SURROUND_RADIUS`].
    Circle,
    /// `C` = 2: the dark square [`SURROUND_SQUARE`].
    Square,
    /// `C` = 3: the eight-point star alternating [`EIGHT_POINT_LOW`] and
    /// [`EIGHT_POINT_HIGH`].
    EightPoint,
}

/// The surround `C` chooses.
pub(crate) fn surround(cut: u8) -> Surround {
    match clamped_cut(cut) {
        1 => Surround::Circle,
        2 => Surround::Square,
        3 => Surround::EightPoint,
        _ => Surround::Open,
    }
}

/// One of the seal's 32 rotated ellipses, in the sheet's canvas: its rotation
/// about [`SEAL_CENTRE`] and its two radii.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Ellipse {
    /// The rotation about the seal's centre, in radians.
    pub(crate) angle: f32,
    /// The radius across the unrotated axis.
    pub(crate) rx: f32,
    /// The radius down the unrotated axis.
    pub(crate) ry: f32,
}

/// The seal's 32 ellipses for `form`: step `j` turns `j · TAU / 32`, spans
/// `30 + F` units and `40` or `40 − 3` down (Atlas `device()`).
pub(crate) fn ellipses(form: u8) -> Vec<Ellipse> {
    let rx = SEAL_RADIUS_X + f32::from(clamped_form(form));
    (0..ELLIPSES)
        .map(|step| Ellipse {
            angle: step as f32 * std::f32::consts::TAU / ELLIPSES as f32,
            rx,
            ry: SEAL_RADIUS_Y
                - if step % 2 == 0 {
                    0.
                } else {
                    SEAL_RADIUS_Y_STEP
                },
        })
        .collect()
}

/// The points of `ellipse` about `centre` in the sheet's canvas, sampled
/// [`ELLIPSE_SAMPLES`] times and closed back to the start.
pub(crate) fn ellipse_points(ellipse: &Ellipse, centre: (f32, f32)) -> Vec<(f32, f32)> {
    let (sin, cos) = (ellipse.angle.sin(), ellipse.angle.cos());
    (0..ELLIPSE_SAMPLES)
        .map(|sample| {
            let turn = std::f32::consts::TAU * sample as f32 / ELLIPSE_SAMPLES as f32;
            let x = ellipse.rx * turn.cos();
            let y = ellipse.ry * turn.sin();
            (centre.0 + x * cos - y * sin, centre.1 + x * sin + y * cos)
        })
        .collect()
}

/// A star polygon about `centre` with `rays` points: `2 · rays` vertices
/// alternating `high` and `low` starting at `rotation`, the Atlas `spokes()`
/// helper (j odd takes `low`, j even `high`).
pub(crate) fn spokes(
    centre: (f32, f32),
    rays: usize,
    low: f32,
    high: f32,
    rotation: f32,
) -> Vec<(f32, f32)> {
    (0..rays * 2)
        .map(|step| {
            let radius = if step % 2 == 1 { low } else { high };
            let angle = rotation + step as f32 * std::f32::consts::PI / rays as f32;
            (
                centre.0 + radius * angle.cos(),
                centre.1 + radius * angle.sin(),
            )
        })
        .collect()
}

/// `C`'s eight-point surround: `spokes(55, 54, 8, 26, 45)` in the sheet's
/// canvas.
pub(crate) fn eight_point() -> Vec<(f32, f32)> {
    spokes(
        SEAL_CENTRE,
        EIGHT_POINT_RAYS,
        EIGHT_POINT_LOW,
        EIGHT_POINT_HIGH,
        0.,
    )
}

/// The rosette knocked out of the dyed disc for `form` at `density`: the
/// `F`-selected rays, inner radius, rotation and outer reach (Atlas
/// `spokes(55, 54, [3,5,4,7,6][id], [12,7,5,16,10][id], mini ? 29 : 22,
/// [0,-1.57,.79,-1.2,-1.57][id])`).
pub(crate) fn rosette(form: u8, density: Density) -> Vec<(f32, f32)> {
    spokes(
        SEAL_CENTRE,
        rays(form),
        inner_radius(form),
        rosette_reach(density),
        rotation(form),
    )
}

/// A circle about `centre` in the sheet's canvas, sampled [`CIRCLE_SAMPLES`]
/// times.
pub(crate) fn circle(centre: (f32, f32), radius: f32) -> Vec<(f32, f32)> {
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

/// How many drawing operations one plate paints for `form` and `cut` at
/// `density`: a bounded proxy (at most [`MAX_PRIMITIVES`]), never a timing.
#[cfg(test)]
pub(crate) fn primitive_count(form: u8, cut: u8, density: Density) -> usize {
    let frame = if density == Density::Expanded { 2 } else { 0 };
    let around = if surround(cut) == Surround::Open {
        0
    } else {
        1
    };
    frame + ellipses(form).len() + around + 5
}

/// One sheet unit down a `width`-wide plate: the 380 × 108 canvas stretches to
/// the 344 × 100 plate, so `uy` is 100 / 108 at the plate's own width.
pub(crate) fn unit_y(width: f32) -> f32 {
    (width / PLATE_WIDTH) * PLATE_HEIGHT / CANVAS_HEIGHT
}

/// One of the double frame's rectangles on `area`, its edges `inset` sheet
/// units in from the plate's edges. On the standard plate this is the sheet's
/// stretched `strokeRect`; a plate grown for larger text keeps the frame
/// around the whole plate (AX-02).
pub(crate) fn frame_rect(area: Rect, inset: f32) -> Rect {
    let ux = area.width() / CANVAS_WIDTH;
    let uy = unit_y(area.width());
    Rect::new(
        area.left + inset * ux,
        area.top + inset * uy,
        area.width() - 2. * inset * ux,
        area.height() - 2. * inset * uy,
    )
}

/// Where one plate's sheet stands, in the plate's own pixels: the sheet origin
/// and one sheet unit across and down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Frame {
    /// The sheet origin across the plate.
    pub(crate) x: f32,
    /// The sheet origin down the plate.
    pub(crate) y: f32,
    /// One sheet unit across, in logical pixels.
    pub(crate) ux: f32,
    /// One sheet unit down, in logical pixels.
    pub(crate) uy: f32,
}

impl Frame {
    /// The expanded plate's frame: the sheet's 380 × 108 canvas stretched
    /// across the 344 px plate at the plate's own 100 / 108 vertical scale. A
    /// plate grown for larger text keeps that scale and centres the sheet, so
    /// the seal stays centred and unstreched while the frame follows the
    /// plate's edges (PRD §36, AX-02).
    pub(crate) fn expanded(area: Rect) -> Self {
        let ux = area.width() / CANVAS_WIDTH;
        let uy = unit_y(area.width());
        let sheet = CANVAS_HEIGHT * uy;
        Self {
            x: area.left,
            y: area.top + (area.height() - sheet) / 2.,
            ux,
            uy,
        }
    }

    /// The folded tab's frame: the Atlas's 26 × 26 mini canvas scaled 0.3 and
    /// shifted (−10, −11) into the tab's 26 px art box (Atlas `g.scale(.3,.3);
    /// g.translate(-10,-11)`).
    pub(crate) fn tab(metrics: Metrics) -> Self {
        let unit = TAB_SCALE * metrics.mark / TAB_BOX;
        Self {
            x: -TAB_SHIFT.0 * unit,
            y: -TAB_SHIFT.1 * unit,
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
/// border (PRD §36).
pub(crate) fn art_box(rect: Rect) -> Rect {
    Rect::new(
        rect.left + BORDER,
        rect.top + BORDER,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    )
}

/// The art box in the folded tab: the 26 px seal box at the tab's leading
/// inset, on the physical left in every locale (PRD §36).
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}

/// The plate's stock for a session's wash, before AX-02's contrast pass: on
/// the pale field the Atlas's `#faf1db` book paper with 16% of the dye in Full
/// colour and the mapped dye mixed 86% to white in Mono and Tinted, so Mono
/// stays neutral and Tinted stays one ramp; the deep field keeps the shared
/// model's 74% black ground. The stock field is the ground itself: the seal
/// box carries no separate stock over the plate.
pub(crate) fn stock(wash: Wash, mode: ColorMode, field: Field) -> Wash {
    let ground = match (field, mode) {
        (Field::Pale, ColorMode::Full) => palette::blend(BOOK_PAPER, wash.mark, STOCK_SHARE),
        (Field::Pale, ColorMode::Monochrome | ColorMode::Tinted) => {
            palette::blend(wash.mark, 0xffffff, MODE_STOCK_SHARE)
        }
        (Field::Deep, _) => wash.ground,
    };
    Wash {
        ground,
        stock: ground,
        ..wash
    }
}

/// The soft ink: the reading's dye mixed 52% toward white, the Atlas `p.b`
/// that engraves the deep plate.
pub(crate) fn soft(reading: Reading) -> u32 {
    palette::blend(reading.mark, 0xffffff, SOFT_SHARE)
}

/// The engraving ink over `field`: the session's dye on book paper, the soft
/// ink on the deep plate (Atlas `ink = p.accent`, `a` on paper and `b` on the
/// deep plate).
pub(crate) fn engraving(reading: Reading, field: Field) -> u32 {
    match field {
        Field::Pale => reading.mark,
        Field::Deep => soft(reading),
    }
}

/// The contrasting ink over `field`: `mix(dye, black, .84)` on book paper and
/// `mix(soft, white, .87)` on the deep plate, which draws `C`'s surround and
/// the dyed disc's 0.6-unit rim (Atlas `fg`).
pub(crate) fn surround_ink(reading: Reading, field: Field) -> u32 {
    match field {
        Field::Pale => palette::blend(reading.mark, 0x000000, DEEP_SHARE),
        Field::Deep => palette::blend(soft(reading), 0xffffff, PALE_SHARE),
    }
}
