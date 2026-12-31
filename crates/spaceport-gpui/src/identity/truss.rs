// ABOUTME: Truss's art (PRD §38): the 383 × 116 exploded axonometric, its four isometric plates, hatching and folded diamonds.
// ABOUTME: Data and plain geometry: radii, pitch, rims, hatching, the folded diamonds and the Atlas inks.

//! Treatment 13, Truss (PRD §38): a 383 × 116 px plate, 6 px corners (Atlas
//! `.t12:not(.mini) { width: 383px; height: 116px; border-radius: 6px }`), the
//! project and host column starting 38% in from the plate's leading edge
//! (Atlas `.t12:not(.mini) .main { left: 38% }`) with a 10 px line gap (the
//! `.more:not(.mini) .main { gap: 10px }` rule it inherits), and four stacked
//! isometric plates drawn around x = 68 in the sheet's 380 × 108 canvas
//! stretched over the plate (Atlas `device()`: `k === 12`, `w = 380`,
//! `h = 108`, `cx = 68`).
//!
//! The sheet's construction, bottom plate first around [`AXIS_X`] = 68: plate
//! `j` from `0` to `3` has its top-surface centre at `y = 84 − j·pitch`,
//! `pitch = 20 + 1.9·sin(1.22·t)`, radius `r` from [`RADII`] indexed by `F`,
//! thickness `hh = 7` and rhombus half-depth `hs = r·0.29`. Each plate draws
//! the back rim `rim(y + 7)` filled with the ground and stroked in the accent
//! (`0.8` units), seventeen vertical hatch straps `rect(x, sy, 0.8, 7)` across
//! the front wall from `i = −8` to `8`, the top surface `rim(y)` filled with
//! the accent when `C` selects the plate and the ground otherwise (`1.4`-unit
//! stroke), and five parallel reverse hatch lines over the top face `for i = 1
//! to 5`, `v = r·i/6`, from `(cx − r + v, y + v·0.29)` to `(cx + v, y − (r −
//! v)·0.29)`, in the ground over a selected dye plate and in the accent over
//! an unselected one (PRD §38: "Draw the back rim, vertical hatching, then top
//! surface." "C selects the filled plate from bottom zero to top three.
//! Reverse hatching over the dye."). The assembly keeps its central axis at x
//! = 68 and stays left of the 38% text lead, so the project always stands
//! outside it.
//!
//! `F` chooses one of [`RADII`]'s five radius sets `[52,38,26,14]`,
//! `[17,28,41,53]`, `[17,48,48,17]`, `[51,16,16,51]` or `[34,34,34,34]`; `C`
//! chooses the filled plate, bottom `0` to top `3`; `D` is not read, because
//! the sheet draws this treatment from `F` and `C` alone.
//!
//! The folded tab draws [`TAB_RADII`]'s stacked diamonds in the 26 × 26 mini
//! canvas: for `j` in `0..4`, radius `r`, centre `y = 21 − j·5.5`, a diamond
//! `[(13 − r, y), (13, y − 3), (13 + r, y), (13, y + 3)]` filled with the
//! contrasting ink when `C` selects it and the ground otherwise, stroked in
//! the contrasting ink (`1.25` units), and the selected layer's `2r × 3.2` bar
//! `rect(13 − r, y − 1.6, 2r, 3.2)` in the contrasting ink (PRD §38: "Outline
//! unselected layers and fill the selected layer.").
//!
//! The field follows the interface polarity. The Atlas `newInk` sets `dark =
//! [7,8,9,13].includes(k) || theme === 1 && ![6,11,14].includes(k)`, and for
//! `k = 12` the first list does not hold it while the second does, so `dark`
//! is `theme === 1`: a dark theme draws the deep ground the shared model's
//! wash already mixes 74% to black (`newInk` `dark` `mix(a, black, .74)`),
//! while a light theme draws the `#f9fbfc` stock with 16% of the dye mixed in
//! Full colour and the mapped dye 86% to white in Mono and Tinted. The accent
//! is `dark ? p.b : p.a` — the soft ink `mix(dye, white, .52)` on the deep
//! field and the dye itself on the pale one — and the folded tab's contrast is
//! `dark ? mix(p.b, white, .87) : mix(p.a, black, .84)`. Both derive from the
//! reading's contrasted dye, so the plate's outlines, hatching and reverses
//! clear AX-02's graphic floor over the ground on either field.
//!
//! The pitch breathes by at most 1.9 sheet units around 20 (`20 + 1.9·sin(1.22
//! t)`), never reorders the plates because `18.1 > 0`, and stands at phase
//! zero when the plate may not animate (ID-05, MT-02), so a reduced-motion
//! frame draws the t = 0 stack. Only the expanded plate asks for frames; the
//! folded tab draws no motion (PRD §38: "Vary pitch by at most 1.9 units
//! around 20. Never reorder plates.").
//!
//! Nothing here reads a clock, a title or a palette to decide a form: every
//! constant is PRD §38's or the Atlas's, and the pure functions that read them
//! are pinned by `tests/truss*.rs` without a window. The painter is
//! `truss/paint.rs`.

use std::sync::OnceLock;
use std::time::Instant;

use spaceport_settings::ColorMode;

use super::display::Metrics;
use super::measure::Rect;
use super::palette::{self, Field, Reading, Wash};

/// The painted plate — the four isometric plates with their back rims,
/// vertical hatching and top surfaces, and the folded tab's stacked diamonds —
/// lives beside this file in `paint.rs`, so the model here holds no GPUI type.
mod paint;

pub(crate) use paint::body;

/// The treatment ID Truss draws (PRD §38).
pub(crate) const TREATMENT: u8 = 13;

/// The size the project line is shaped at, against the body's `text_size`: the
/// Atlas draws it `7.6cqw` on the 383 px plate (29.108 px) against the sheet's
/// `4.1cqw` host (15.703 px), 1.8537 times the body (Atlas `.t12 .project` and
/// `.t12 .host`).
pub(crate) const PROJECT_SCALE: f32 = 1.8537;

/// The room the text column takes from the plate's leading edge: the Atlas
/// `.t12:not(.mini) .main { left: 38% }` rule on the 383 px plate.
const LEAD_SHARE: f32 = 0.38;
pub(crate) const TEXT_LEAD: f32 = PLATE_WIDTH * LEAD_SHARE;

/// The room the expanded plate keeps clear at its trailing edge: the anchor's
/// own 12 px, so the fitted project and host line never run into the rounded
/// corner.
pub(crate) const TEXT_TRAIL: f32 = 12.;

/// The padding the expanded plate keeps above and below its two lines when it
/// grows, so a plate grown for larger text never clips them (AX-02).
pub(crate) const V_PAD: f32 = 12.;

/// The plate's 1 px border, which insets the art canvas.
pub(crate) const BORDER: f32 = 1.;

/// Truss's expanded plate: 383 × 116, 6 px corners, a 10 px line gap and no
/// mark beside the text, because the exploded assembly is the plate's own
/// canvas (PRD §38). The width is fixed, so the narrowest and widest plates
/// are one.
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: 6.,
    corners_left: 6.,
    corners_right: 6.,
    gap: 10.,
    height: PLATE_HEIGHT,
    inset: TEXT_LEAD,
    mark: 0.,
    mark_gap: 0.,
    narrowest: PLATE_WIDTH,
    width: PLATE_WIDTH,
    widest: PLATE_WIDTH,
};

/// Truss's folded tab: 32 px tall, the app's 6 px control radius, with the
/// sheet's 26 px stacked-diamond box leading the initials, host, ordinal and
/// code (PRD §38: "stacked diamonds").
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
/// §38): 380 × 108, stretched over the 383 × 116 plate.
pub(crate) const CANVAS_WIDTH: f32 = 380.;
pub(crate) const CANVAS_HEIGHT: f32 = 108.;
/// The plate the sheet canvas lands on (PRD §38).
pub(crate) const PLATE_WIDTH: f32 = 383.;
pub(crate) const PLATE_HEIGHT: f32 = 116.;

/// The folded tab's 26 × 26 art box: the sheet's mini `device()` canvas drawn
/// at one unit per logical pixel (the Atlas `.more.mini .device` CSS box is
/// 23 × 22), matching Departures', Waterfall's, Ex Libris's and Gridline's
/// boxes.
pub(crate) const TAB_BOX: f32 = 26.;

/// The assembly's central axis in the sheet's canvas (PRD §38: "around x=68").
pub(crate) const AXIS_X: f32 = 68.;
/// The bottom plate's top-surface centre down the canvas (Atlas `y = 84 − j·…`).
pub(crate) const BASE_Y: f32 = 84.;
/// The plate pitch around which the expanded stack breathes (PRD §38: "Vary
/// pitch by at most 1.9 units around 20").
pub(crate) const PITCH_BASE: f32 = 20.;
pub(crate) const PITCH_AMPLITUDE: f32 = 1.9;
/// The breathing rate in radians per second (Atlas `1.22·t`).
pub(crate) const PITCH_RATE: f64 = 1.22;
/// How many isometric plates the expanded assembly stacks (PRD §38: four).
pub(crate) const PLATES: usize = 4;
/// The thickness of a plate in sheet units (Atlas `hh = 7`).
pub(crate) const THICKNESS: f32 = 7.;
/// The isometric depth ratio of each plate's rhombus (Atlas `hs = r·.29`).
pub(crate) const DEPTH_SHARE: f32 = 0.29;

/// The vertical hatch straps across a plate's front wall: `i` from −8 to 8
/// inclusive (Atlas `for (let i = -8; i <= 8; i++) rect(x, sy, .8, hh, ink)`).
pub(crate) const WALL_HATCH_LINES: usize = 17;
pub(crate) const WALL_HATCH_WIDTH: f32 = 0.8;
/// The wall hatch's half-span in `i`: the eight steps either side of the axis.
pub(crate) const WALL_HATCH_STEPS: f32 = 8.;

/// The reverse hatch lines over a plate's top face: `i` from 1 to 5 (Atlas
/// `for (let i = 1; i < 6; i++)`).
pub(crate) const TOP_HATCH_LINES: usize = 5;
/// The top hatch's divisor: `v = r·i/6` (Atlas `let v = r*i/6`).
pub(crate) const TOP_HATCH_DIVISOR: f32 = 6.;

/// The strokes' widths in sheet units: the back rim's (`path(…, .8)`), the top
/// surface's (`path(…, 1.4)`) and the hatch lines' (`path(…, .6)`).
pub(crate) const RIM_STROKE: f32 = 0.8;
pub(crate) const TOP_STROKE: f32 = 1.4;
pub(crate) const TOP_HATCH_STROKE: f32 = 0.6;

/// `F`'s five plate-radius sets, bottom to top (PRD §38: "[52,38,26,14],
/// [17,28,41,53], [17,48,48,17], [51,16,16,51] or four 34s").
pub(crate) const RADII: [[f32; PLATES]; 5] = [
    [52., 38., 26., 14.],
    [17., 28., 41., 53.],
    [17., 48., 48., 17.],
    [51., 16., 16., 51.],
    [34., 34., 34., 34.],
];

/// `F`'s five folded-tab diamond-radius sets, bottom to top (PRD §38:
/// "[12,9,6,3], [3,6,9,12], [4,12,12,4], [12,4,4,12] or four 8s").
pub(crate) const TAB_RADII: [[f32; PLATES]; 5] = [
    [12., 9., 6., 3.],
    [3., 6., 9., 12.],
    [4., 12., 12., 4.],
    [12., 4., 4., 12.],
    [8., 8., 8., 8.],
];

/// The folded tab's diamond centres down the 26-unit mini canvas (Atlas
/// `let y = 21 - j*5.5`).
pub(crate) const TAB_BASE_Y: f32 = 21.;
pub(crate) const TAB_PITCH: f32 = 5.5;
pub(crate) const TAB_AXIS_X: f32 = 13.;
/// The folded tab diamond's fixed half-height (Atlas `[13, y-3]` and `[13,
/// y+3]`).
pub(crate) const TAB_HALF_HEIGHT: f32 = 3.;
/// The folded tab's selected-layer bar: `rect(13 − r, y − 1.6, 2r, 3.2)`.
pub(crate) const TAB_BAR_HALF: f32 = 1.6;
/// The folded tab's outline stroke in mini units (Atlas `path(…, 1.25)`).
pub(crate) const TAB_OUTLINE: f32 = 1.25;

/// The off-white stock the pale plate stands on in Full colour: the Atlas
/// `newInk` stock for `k = 12` (`#f9fbfc`).
pub(crate) const STOCK: u32 = 0xF9FBFC;
/// The dye's share into the stock in Full colour (Atlas `mix(stock, a, .16)`).
pub(crate) const STOCK_SHARE: f32 = 0.16;
/// How much white the mapped dye mixes toward on the pale plate in Mono and
/// Tinted (Atlas `newInk` `mix(a, white, .86)`).
pub(crate) const MODE_STOCK_SHARE: f32 = 0.86;
/// How far the soft ink mixes the dye toward white: the Atlas `p.b`, the
/// accent on the deep field (Atlas `newInk` `accent: dark ? p.b : p.a`).
pub(crate) const SOFT_SHARE: f32 = 0.52;
/// How far the contrasting ink mixes the dye toward black on the pale field
/// (Atlas `fg`: `mix(a, black, .84)`).
pub(crate) const DEEP_SHARE: f32 = 0.84;
/// How far the contrasting ink mixes the soft ink toward white on the deep
/// field (Atlas `fg`: `mix(b, white, .87)`).
pub(crate) const PALE_SHARE: f32 = 0.87;

/// The drawing operations one plate paints, at most: per isometric plate the
/// back rim's fill and stroke (2), its seventeen vertical hatch straps, the
/// top surface's fill and stroke (2) and its five reverse hatch strokes. An
/// explicit bounded proxy, not a frame time: glyph rasterisation is the text
/// system's cache and the native frame and GPU cost stays owed on #1384.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize = PLATES * (2 + WALL_HATCH_LINES + 2 + TOP_HATCH_LINES);

/// The form index `F` draws: zero outside the sheet's five forms.
pub(crate) fn clamped_form(form: u8) -> u8 {
    if form < 5 { form } else { 0 }
}

/// The cut index `C` draws: zero outside the sheet's four cuts.
pub(crate) fn clamped_cut(cut: u8) -> u8 {
    if cut < 4 { cut } else { 0 }
}

/// The radii `F` chooses for the four isometric plates, bottom to top.
pub(crate) fn radii(form: u8) -> [f32; PLATES] {
    RADII[usize::from(clamped_form(form))]
}

/// The radii `F` chooses for the folded tab's four stacked diamonds, bottom to
/// top.
pub(crate) fn tab_radii(form: u8) -> [f32; PLATES] {
    TAB_RADII[usize::from(clamped_form(form))]
}

/// Whether `C` selects the plate at `index`: one plate is filled from bottom
/// zero to top three (PRD §38).
pub(crate) fn selected(cut: u8, index: usize) -> bool {
    index == usize::from(clamped_cut(cut))
}

/// The plate pitch `elapsed` seconds after the plate was first drawn: the
/// Atlas `20 + 1.9·sin(1.22·t)`, the phase reduced in `f64` so a window open
/// for weeks keeps the breathing (PRD §38).
pub(crate) fn pitch_at(elapsed: f64) -> f32 {
    let angle = (PITCH_RATE * elapsed).rem_euclid(std::f64::consts::TAU);
    PITCH_BASE + PITCH_AMPLITUDE * angle.sin() as f32
}

/// When this process first drew a Truss plate: one clock across every window
/// and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The plate pitch now: frozen at [`PITCH_BASE`] where the plate may not
/// animate (ID-05, MT-02), and breathing at the Atlas's rate otherwise.
pub(crate) fn pitch(animates: bool) -> f32 {
    if !animates {
        return PITCH_BASE;
    }
    let elapsed = crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64();
    pitch_at(elapsed)
}

/// The top-surface centre of plate `index` at `pitch`: the Atlas
/// `y = 84 − j·pitch`. `index` is a plate in `0..PLATES`.
pub(crate) fn plate_centre(index: usize, pitch: f32) -> f32 {
    BASE_Y - index as f32 * pitch
}

/// A rhombus about `(AXIS_X, y)` with half-width `r` and half-depth
/// `r·0.29`, in the Atlas `rim()` order: left, bottom, right, top.
pub(crate) fn rhombus(y: f32, r: f32) -> [(f32, f32); 4] {
    let half_depth = r * DEPTH_SHARE;
    [
        (AXIS_X - r, y),
        (AXIS_X, y + half_depth),
        (AXIS_X + r, y),
        (AXIS_X, y - half_depth),
    ]
}

/// The `index`-th plate's back rim: its bottom face, [`THICKNESS`] units below
/// the top surface (Atlas `path(rim(y + hh), bg, ink)`).
pub(crate) fn back_rim(index: usize, form: u8, pitch: f32) -> [(f32, f32); 4] {
    rhombus(plate_centre(index, pitch) + THICKNESS, radii(form)[index])
}

/// The `index`-th plate's top surface (Atlas `path(rim(y), j === cut ? ink :
/// bg, ink, 1.4)`).
pub(crate) fn top_surface(index: usize, form: u8, pitch: f32) -> [(f32, f32); 4] {
    rhombus(plate_centre(index, pitch), radii(form)[index])
}

/// The `index`-th plate's vertical hatch straps across its front wall, each as
/// `(x, y, width, height)`: `rect(cx + r·i/8, y + hs·(1 − |i/8|), 0.8, 7)` for
/// `i` in `−8..=8`.
pub(crate) fn wall_hatch(index: usize, form: u8, pitch: f32) -> Vec<(f32, f32, f32, f32)> {
    let r = radii(form)[index];
    let y = plate_centre(index, pitch);
    let half_depth = r * DEPTH_SHARE;
    (0..WALL_HATCH_LINES)
        .map(|step| {
            let i = step as f32 - WALL_HATCH_STEPS;
            let share = i / WALL_HATCH_STEPS;
            (
                AXIS_X + r * share,
                y + half_depth * (1. - share.abs()),
                WALL_HATCH_WIDTH,
                THICKNESS,
            )
        })
        .collect()
}

/// The `index`-th plate's reverse hatch lines over its top face, each as two
/// endpoints: for `i` in `1..=5`, `v = r·i/6`, from `(cx − r + v, y + v·0.29)`
/// to `(cx + v, y − (r − v)·0.29)`.
pub(crate) fn top_hatch(index: usize, form: u8, pitch: f32) -> Vec<[(f32, f32); 2]> {
    let r = radii(form)[index];
    let y = plate_centre(index, pitch);
    (1..=TOP_HATCH_LINES)
        .map(|step| {
            let v = r * step as f32 / TOP_HATCH_DIVISOR;
            [
                (AXIS_X - r + v, y + v * DEPTH_SHARE),
                (AXIS_X + v, y - (r - v) * DEPTH_SHARE),
            ]
        })
        .collect()
}

/// The `index`-th folded-tab diamond, bottom to top: centre `y = 21 − j·5.5`,
/// radius `r` from [`TAB_RADII`] and a fixed 3-unit half-height (Atlas
/// `path([[13-r,y],[13,y-3],[13+r,y],[13,y+3]])`).
pub(crate) fn tab_diamond(index: usize, form: u8) -> [(f32, f32); 4] {
    let r = tab_radii(form)[index];
    let y = TAB_BASE_Y - index as f32 * TAB_PITCH;
    [
        (TAB_AXIS_X - r, y),
        (TAB_AXIS_X, y - TAB_HALF_HEIGHT),
        (TAB_AXIS_X + r, y),
        (TAB_AXIS_X, y + TAB_HALF_HEIGHT),
    ]
}

/// The selected folded-tab layer's bar: `(x, y, width, height)` =
/// `(13 − r, y − 1.6, 2r, 3.2)` (Atlas `rect(13-r, y-1.6, 2*r, 3.2, fg)`).
pub(crate) fn tab_bar(index: usize, form: u8) -> (f32, f32, f32, f32) {
    let r = tab_radii(form)[index];
    let y = TAB_BASE_Y - index as f32 * TAB_PITCH;
    (TAB_AXIS_X - r, y - TAB_BAR_HALF, 2. * r, 2. * TAB_BAR_HALF)
}

/// The soft ink: the reading's dye mixed 52% toward white, the Atlas `p.b` the
/// accent takes on the deep field (PRD §38).
pub(crate) fn soft(reading: Reading) -> u32 {
    palette::blend(reading.mark, 0xffffff, SOFT_SHARE)
}

/// The plate, hatch and rim accent over `field`: the session's dye on the pale
/// field and the soft ink on the deep one (Atlas `ink = p.accent`, `dark ?
/// p.b : p.a`).
pub(crate) fn ink(reading: Reading, field: Field) -> u32 {
    match field {
        Field::Pale => reading.mark,
        Field::Deep => soft(reading),
    }
}

/// The folded tab's contrasting ink over `field`: `mix(dye, black, .84)` on
/// the pale field and `mix(soft, white, .87)` on the deep one (Atlas `fg`).
pub(crate) fn contrast(reading: Reading, field: Field) -> u32 {
    match field {
        Field::Pale => palette::blend(reading.mark, 0x000000, DEEP_SHARE),
        Field::Deep => palette::blend(soft(reading), 0xffffff, PALE_SHARE),
    }
}

/// A plate's top-surface fill over `field`: the accent when `C` selects it,
/// the ground otherwise (Atlas `j === cut ? ink : bg`).
pub(crate) fn top_fill(reading: Reading, field: Field, selected: bool) -> u32 {
    if selected {
        ink(reading, field)
    } else {
        reading.ground
    }
}

/// The ink of a plate's reverse hatch over `field`: the ground over a selected
/// dye plate and the accent over an unselected one (Atlas `j === cut ? bg :
/// ink`).
pub(crate) fn hatch_ink(reading: Reading, field: Field, selected: bool) -> u32 {
    if selected {
        reading.ground
    } else {
        ink(reading, field)
    }
}

/// A folded-tab layer's fill over `field`: the contrasting ink when `C`
/// selects it and the ground otherwise (Atlas `j === cut ? fg : bg`).
pub(crate) fn tab_fill(reading: Reading, field: Field, selected: bool) -> u32 {
    if selected {
        contrast(reading, field)
    } else {
        reading.ground
    }
}

/// How many drawing operations one plate paints for `form` and `cut` at
/// `density`: a bounded proxy (at most [`MAX_PRIMITIVES`]), never a timing. The
/// expanded plate counts each plate's rim, wall hatch, top and top hatch; the
/// folded tab counts each diamond's fill and stroke and the selected layer's
/// bar.
#[cfg(test)]
pub(crate) fn primitive_count(form: u8, cut: u8, density: super::display::Density) -> usize {
    match density {
        super::display::Density::Expanded => (0..PLATES)
            .map(|index| {
                2 + wall_hatch(index, form, PITCH_BASE).len()
                    + 2
                    + top_hatch(index, form, PITCH_BASE).len()
            })
            .sum(),
        super::display::Density::Tab => (0..PLATES)
            .map(|index| 2 + usize::from(selected(cut, index)))
            .sum(),
    }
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
    /// The expanded plate's frame: the sheet's 380 × 108 canvas stretched over
    /// the 383 × 116 plate, as the Atlas canvas fills the badge. A plate grown
    /// for larger text stretches the canvas with it, so the assembly keeps its
    /// canvas bounds (AX-02).
    pub(crate) fn expanded(area: Rect) -> Self {
        Self {
            x: area.left,
            y: area.top,
            ux: area.width() / CANVAS_WIDTH,
            uy: area.height() / CANVAS_HEIGHT,
        }
    }

    /// The folded tab's frame: the sheet's 26 × 26 mini canvas in the tab's
    /// 26 px art box, one unit per logical pixel.
    pub(crate) fn tab(metrics: Metrics) -> Self {
        let unit = metrics.mark / TAB_BOX;
        Self {
            x: 0.,
            y: 0.,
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
/// border (PRD §38).
pub(crate) fn art_box(rect: Rect) -> Rect {
    Rect::new(
        rect.left + BORDER,
        rect.top + BORDER,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    )
}

/// The art box in the folded tab: the 26 px diamond box at the tab's leading
/// inset, on the physical left in every locale (PRD §38).
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}

/// The plate's stock for a session's wash, before AX-02's contrast pass: the
/// Atlas `newInk` for `k = 12` follows the interface polarity, so on the pale
/// field it is the `#f9fbfc` stock with 16% of the dye in Full colour and the
/// mapped dye mixed 86% to white in Mono and Tinted; on the deep field it
/// keeps the shared model's 74% black ground (the Atlas Full-colour `newInk`
/// `mix(a, black, .74)`). The stock field is the ground itself: the diamond
/// box carries no separate stock over the plate.
pub(crate) fn stock(wash: Wash, mode: ColorMode, field: Field) -> Wash {
    let ground = match (field, mode) {
        (Field::Pale, ColorMode::Full) => palette::blend(STOCK, wash.mark, STOCK_SHARE),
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
