// ABOUTME: Herbarium's art (PRD §51): the 374 × 114 botanical cyanotype plate, its frond fan, dust and swaying sprig.
// ABOUTME: Data and plain geometry: the Atlas volume-art study, the stem and leaf tables, the dust seed, the inks and the tab strokes.

//! Treatment 26, Herbarium (PRD §51): a 374 × 114 px plate with the Atlas
//! `.folio.t25{border-radius:0 0 38px 0}` corners (square except a 38 px
//! rounded lower-right corner), one of the volume studies the Atlas draws in
//! its own canvas at the plate's own size (`volumeArt`, `ix = k − 15 = 10` at
//! its `k = 25`, `volume[10]`, so the canvas is 374 × 114 with no stretch).
//!
//! The expanded plate, in the Atlas's painting order: 1150 dust flecks, each
//! `disk(rand()·374, rand()·114, rand()·.8)` in the light ink at alpha `0x29`
//! from the Park-Miller stream seeded by `D`; the project line at (18, 56) in
//! 34 px type with a 193-unit maximum and the host line at (22, 84) in 16 px
//! mono; and the open fan of fronds: `F` sets `plant` stems `[1, 2, 3, 5, 4]`
//! and the leaf width `frond` `[9, 3, 5, 2, 8]` (PRD §51). Each stem grows
//! from below the lower edge at `x = 297 + (stem − (plant − 1)/2)·11`,
//! `y = 120`, pointing along `r = −1.57 + tilt[C] + (stem − (plant − 1)/2)·.32`
//! with `tilt = [0, −.42, .42, .05]`; its line runs 125 units at 1.45 in the
//! dyed accent `A`, and at each node `i = 0, 1, … < 15` it carries a pair of
//! leaves at `(14 + 7i, 0)` in the stem's frame. `C = 3` thins the nodes to
//! every fifth (`i += 5`), `F = 0` steps by 3 (`i += 3`), `F = 4` by 2
//! (`i += 2`) and every other form every node (`i += 1`). Node `i`'s leaves
//! are `((14 + 16·sin(i/14·π))·(1 − i/32))` long, `frond` units wide, angled
//! `±(.81 + .24·cos(i/6))` off the stem; every leaf is the Atlas `leaf()`
//! cubic lens. The second stem's leaves (`stem === 1`) take the opaque ink
//! `F`, every other stem's the dyed accent `A` at alpha `0xbf`. The fan's
//! source is below the lower edge and its tips are clipped by the plate.
//!
//! Motion: a separate foreground sprig pivots about `(285, 114)` at
//! `−1.45 + .06·sin(1.25·t)` radians: a 94-unit ink stem 1.2 wide and seven
//! ink leaves of 25 × 3 at `x = 21 + 11i`, angled `±.85` off the sprig. The
//! frond fan, the dust and the plate never move, so the one-stem (`F = 0`)
//! and five-stem (`F = 3`) fans keep their identifying shape while the sprig
//! sways. A plate that may not animate (ID-05, MT-02) draws the sprig at its
//! rest angle `−1.45`; the folded tab draws no sprig and never reads a clock.
//!
//! The folded tab is the Atlas's 28 × 28 mini canvas (`W = mini ? 28 : …`):
//! its roots converge at (14, 27) and each of `F`'s `plant` stems leans
//! `(stem − (plant − 1)/2)·.5 + mini_tilt[C]` with `mini_tilt = [0, −.44,
//! .44, .08]`; each stem is a 22-unit ink stroke 1.8 wide, with `(C = 3 ? 1
//! : 4)` pairs of ink leaf strokes from `(0, −4 − 5i)` to
//! `(±(6 − .8·plant), −9 − 5i)` at `frond · .4` wide (PRD §51: "converge
//! roots at (14,27); keep stem count and lean; four pairs of leaf strokes per
//! stem, one pair for C=3"). The app draws that 28-unit canvas into its 26 px
//! art box at `26/28` logical pixels per unit, as Phase Portrait, Patchbay and
//! Contact Sheet do; the Atlas CSS displays the canvas at 22 × 22 px.
//!
//! Inks follow the Atlas `volumeInk` for `k = 25`: the study's own paper
//! `#063a8a` (`lum(#063a8a) < .32`, so the stock is dark in both themes and
//! `light` is the ink while `deep` is the paper), its ink `#f0faff` and its
//! accent `#9edcfd`. In Full colour `volumeInk` computes `paper = mix(#063a8a,
//! dye, .28)`, `ink = mix(#f0faff, dye, .11)` and `a = mix(soft, #9edcfd,
//! .14)` where `soft = mix(dye, white, .52)`; the model also derives a `b`
//! (`mix(dye, #b5fbeb, .22)`) and an accent `y` (`mix(second ink, #ffe9ae,
//! .45)`) this drawing reads no stop of. `k = 25` is not in the Atlas's
//! theme-nudge list `[15, 16, 20, 24, 30]`, so no theme mixes the stock. In
//! Mono and Tinted the study's fixed stops are mapped through the shared
//! palette's ramps before the blends, so Mono stays neutral and Tinted stays
//! on one ramp while the reading's dye, second ink and stock come from
//! [`palette::Reading`]. The plate is always dark in both themes, so
//! [`Field::Deep`] is its field.
//!
//! AX-02 and the shared text path: the Atlas draws the project name in its
//! canvas 'Bod' face and the host line in its mono face before the fronds, so
//! its fronds may cross the words; the app draws every treatment's project
//! line in the configured project face at [`PROJECT_SCALE`] (`34/16` of the
//! body) and its host line through the shared text path's inks, over the art
//! canvas, and centres the column vertically as every other body is. The
//! project line keeps the Atlas's 193-unit column clear at the plate's
//! trailing edge ([`TEXT_TRAIL`]), and the host line takes the remaining 189
//! units from its four-unit indent so it never crosses the same edge. The
//! Atlas's 1150 dust flecks are painted as `2r` quads, the bounding square of
//! its `r ≤ .8` discs.
//!
//! Nothing here reads a clock, a title or a palette to decide a form: every
//! constant is PRD §51's or the Atlas's, and the pure functions that read them
//! are pinned by `tests/herbarium*.rs` without a window. The painter is
//! `herbarium/paint.rs`.

use std::sync::OnceLock;
use std::time::Instant;

use spaceport_settings::{ColorMode, Theme, Tint};

use super::display::{Density, Metrics};
use super::measure::Rect;
use super::palette::{self, Field, Reading, Wash};

/// The painted plate — the dust, the frond fan, the swaying sprig and the
/// folded tab's stems — lives beside this file in `paint.rs`, so the model
/// here holds no GPUI type.
mod paint;

pub(crate) use paint::body;
#[cfg(test)]
pub(crate) use paint::with_alpha as paint_with_alpha;

/// The treatment ID Herbarium draws (PRD §51).
pub(crate) const TREATMENT: u8 = 26;

/// The size the project line is shaped at, against the body's `text_size`:
/// the Atlas draws the project name at 34 px and the host line at 16 px on the
/// 374 px plate (Atlas `type(name, 18, 56, 34, 'Bod', L, 193)` and
/// `mono(detail, 22, 84, 16, F)`), `34 / 16` times the body.
pub(crate) const PROJECT_SCALE: f32 = 34. / 16.;

/// The room the text column takes from the plate's leading edge: the Atlas
/// sets the project name at x = 18.
pub(crate) const TEXT_LEAD: f32 = 18.;

/// The Atlas's text column: `type(name, 18, 56, 34, 'Bod', L, 193)` gives the
/// project 193 units from the lead, so the plate keeps the rest clear at its
/// trailing edge.
pub(crate) const NAME_MAX: f32 = 193.;
pub(crate) const TEXT_TRAIL: f32 = PLATE_WIDTH - TEXT_LEAD - NAME_MAX;

/// The unit the Atlas steps the host line in from the text lead:
/// `mono(detail, 22, 84, 16, F)` against the project's x = 18.
pub(crate) const HOST_LEAD: f32 = 4.;

/// The padding the expanded plate keeps above and below its two lines when it
/// grows, so a plate grown for larger text never clips them (AX-02).
pub(crate) const V_PAD: f32 = 12.;

/// The plate's 1 px border, which insets the art canvas.
pub(crate) const BORDER: f32 = 1.;

/// Herbarium's expanded plate: 374 × 114, the Atlas `.folio.t25` corners
/// `0 0 38px 0` (a 38 px lower-right corner, square elsewhere), a 10 px line
/// gap and no mark beside the text, because the fan is the plate's own canvas
/// (PRD §51). The width is fixed, so the narrowest and widest plates are one.
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: 38.,
    corners_left: 0.,
    corners_right: 0.,
    gap: 10.,
    height: PLATE_HEIGHT,
    inset: TEXT_LEAD,
    mark: 0.,
    mark_gap: 0.,
    narrowest: PLATE_WIDTH,
    width: PLATE_WIDTH,
    widest: PLATE_WIDTH,
};

/// Herbarium's folded tab: 32 px tall, the Atlas `.folio.mini.t25` corners
/// `0 0 15px 0`, with the 28 × 28 mini canvas drawn in the 26 px art box that
/// leads the initials, host, ordinal and code (PRD §51).
pub(crate) const TAB: Metrics = Metrics {
    corners_bottom_right: 15.,
    corners_left: 0.,
    corners_right: 0.,
    gap: 7.,
    height: 32.,
    inset: 8.,
    mark: 26.,
    mark_gap: 7.,
    narrowest: 112.,
    width: 148.,
    widest: 240.,
};

/// The plate the volume art draws in: the canvas is the plate's own size
/// (Atlas `W = mini ? 28 : info[4]`, `info = [.., 374, 114]`), so one unit is
/// one logical pixel and there is nothing to stretch.
pub(crate) const PLATE_WIDTH: f32 = 374.;
pub(crate) const PLATE_HEIGHT: f32 = 114.;
pub(crate) const CANVAS_WIDTH: f32 = PLATE_WIDTH;
pub(crate) const CANVAS_HEIGHT: f32 = PLATE_HEIGHT;

/// The Atlas's mini canvas for the volume studies (Atlas `W = mini ? 28 : …`).
pub(crate) const MINI_BOX: f32 = 28.;

/// The 1150 dust flecks the Atlas scatters over the plate, each of radius
/// `rand()·.8` in the light ink at alpha `0x29` (`disk(rand()*W, rand()*H,
/// rand()*.8, L+'29')`).
pub(crate) const SPECKLES: usize = 1150;
pub(crate) const SPECKLE_ALPHA: u32 = 0x29;
pub(crate) const SPECKLE_RADIUS: f32 = 0.8;

/// The Park-Miller generator the Atlas `seed(n)` runs: `n × 16807 mod 2^31 − 1`
/// and `(n − 1) / (2^31 − 2)`.
const GENERATOR_MULTIPLIER: u64 = 16_807;
const GENERATOR_MODULUS: u64 = 2_147_483_647;
const GENERATOR_SPAN: f64 = 2_147_483_646.;

/// The stem counts `F` sets: `[1, 2, 3, 5, 4]` (PRD §51: "F gives stem counts
/// [1,2,3,5,4]").
pub(crate) const STEMS: [usize; 5] = [1, 2, 3, 5, 4];
/// The frond widths `F` sets: `[9, 3, 5, 2, 8]` (PRD §51).
pub(crate) const FRONDS: [f32; 5] = [9., 3., 5., 2., 8.];
/// `C`'s tilt: `[0, −.42, .42, .05]` (PRD §51: "C adds [0,−0.42,0.42,0.05] to
/// tilt").
pub(crate) const TILT: [f32; 4] = [0., -0.42, 0.42, 0.05];

/// The stem fan's root line: roots at `x = 297 + (stem − (plant − 1)/2)·11`
/// and `y = 120`, below the plate's lower edge, pointing along
/// `r = −1.57 + tilt[C] + (stem − (plant − 1)/2)·.32`, each 125 units long
/// and stroked 1.45 wide in the dyed accent (Atlas `ln(0, 0, 125, 0, A,
/// 1.45)`).
pub(crate) const STEM_X: f32 = 297.;
pub(crate) const STEM_STEP: f32 = 11.;
pub(crate) const STEM_ROOT_Y: f32 = 120.;
pub(crate) const STEM_BASE_ANGLE: f32 = -1.57;
pub(crate) const STEM_LEAN: f32 = 0.32;
pub(crate) const STEM_LENGTH: f32 = 125.;
pub(crate) const STEM_STROKE: f32 = 1.45;

/// The second stem's leaves take the opaque ink `F`; every other stem's take
/// the dyed accent `A` at alpha `0xbf` (Atlas `stem === 1 ? F : A + 'bf'`).
pub(crate) const HIGHLIGHT_STEM: usize = 1;
pub(crate) const LEAF_ALPHA: u32 = 0xbf;

/// The leaf nodes every stem carries: `i < 15` stepping by 5 for `C = 3`, by
/// 3 for `F = 0`, by 2 for `F = 4` and by 1 otherwise (Atlas
/// `i += cut === 3 ? 5 : id === 0 ? 3 : id === 4 ? 2 : 1`; PRD §51: "Thin C=3
/// leaves to every fifth node").
pub(crate) const NODE_LIMIT: usize = 15;
pub(crate) const NODE_STEP_THINNED: usize = 5;
pub(crate) const NODE_STEP_SPARSE: usize = 3;
pub(crate) const NODE_STEP_DENSE: usize = 2;
/// The leaf's base along the stem: `(14 + 7i, 0)` in the stem's frame.
pub(crate) const LEAF_X: f32 = 14.;
pub(crate) const LEAF_STEP: f32 = 7.;
/// The leaf's length `(14 + 16·sin(i/14·π))·(1 − i/32)`: the base, its swell,
/// the half turn `i/14` and the taper `i/32`.
pub(crate) const LEAF_BASE_LENGTH: f32 = 14.;
pub(crate) const LEAF_SWELL: f32 = 16.;
pub(crate) const LEAF_LENGTH_TURN: f32 = 14.;
pub(crate) const LEAF_TAPER: f32 = 32.;
/// The leaf's angle either side of its stem: `±(.81 + .24·cos(i/6))`.
pub(crate) const LEAF_ANGLE_BASE: f32 = 0.81;
pub(crate) const LEAF_ANGLE_SWING: f32 = 0.24;
pub(crate) const LEAF_ANGLE_TURN: f32 = 6.;
/// The Atlas `leaf()` cubic lens, as shares of the leaf's length `len` and
/// width `wide`: `(len·.18, −wide·.8)` and `(len·.65, −wide)` out to
/// `(len, 0)`, then `(len·.55, wide)` and `(len·.2, wide)` back to the base.
pub(crate) const LEAF_EDGE_FIRST: (f32, f32) = (0.18, -0.8);
pub(crate) const LEAF_EDGE_SECOND: (f32, f32) = (0.65, -1.);
pub(crate) const LEAF_EDGE_THIRD: (f32, f32) = (0.55, 1.);
pub(crate) const LEAF_EDGE_FOURTH: (f32, f32) = (0.2, 1.);
/// How many segments each cubic edge of a leaf is sampled into.
pub(crate) const LEAF_SAMPLES: usize = 12;

/// The folded tab's stems: roots converging at (14, 27) on the 28 × 28 mini
/// canvas (`at(14, 27, a + …)`), a lean of `(stem − (plant − 1)/2)·.5` plus
/// the mini's tilt `[0, −.44, .44, .08]`, a 22-unit ink stem 1.8 wide and
/// `(C = 3 ? 1 : 4)` pairs of ink leaf strokes from `(0, −4 − 5i)` to
/// `(±(6 − .8·plant), −9 − 5i)` at `frond · .4` wide.
pub(crate) const TAB_ROOT: (f32, f32) = (14., 27.);
pub(crate) const TAB_TILT: [f32; 4] = [0., -0.44, 0.44, 0.08];
pub(crate) const TAB_LEAN: f32 = 0.5;
pub(crate) const TAB_STEM_LENGTH: f32 = 22.;
pub(crate) const TAB_STEM_STROKE: f32 = 1.8;
pub(crate) const TAB_LEAF_PAIRS: usize = 4;
pub(crate) const TAB_LEAF_THINNED: usize = 1;
pub(crate) const TAB_LEAF_BASE_Y: f32 = -4.;
pub(crate) const TAB_LEAF_STEP_Y: f32 = 5.;
pub(crate) const TAB_LEAF_REACH: f32 = 6.;
pub(crate) const TAB_LEAF_PLANT_SHARE: f32 = 0.8;
pub(crate) const TAB_LEAF_RISE: f32 = 5.;
pub(crate) const TAB_LEAF_STROKE_SHARE: f32 = 0.4;

/// The foreground sprig: a pivot at (285, 114), a 94-unit ink stem 1.2 wide
/// and seven ink leaves of 25 × 3 at `x = 21 + 11i`, angled `±.85` off the
/// sprig. Its angle is `−1.45 + .06·sin(1.25·t)` (Atlas `at(285, 114, −1.45
/// + .06·sin(t·1.25), …)`).
pub(crate) const SPRIG_PIVOT: (f32, f32) = (285., 114.);
pub(crate) const SPRIG_BASE_ANGLE: f32 = -1.45;
pub(crate) const SPRIG_SWAY: f32 = 0.06;
pub(crate) const SPRIG_RATE: f64 = 1.25;
pub(crate) const SPRIG_LENGTH: f32 = 94.;
pub(crate) const SPRIG_STROKE: f32 = 1.2;
pub(crate) const SPRIG_LEAVES: usize = 7;
pub(crate) const SPRIG_LEAF_X: f32 = 21.;
pub(crate) const SPRIG_LEAF_STEP: f32 = 11.;
pub(crate) const SPRIG_LEAF_ANGLE: f32 = 0.85;
pub(crate) const SPRIG_LEAF_LENGTH: f32 = 25.;
pub(crate) const SPRIG_LEAF_WIDTH: f32 = 3.;

/// The Atlas's volume study palette for `k = 25`, in the table's order: paper,
/// ink, a, b and y (`'063a8a f0faff 9edcfd b5fbeb ffe9ae'`).
pub(crate) const STUDY_PAPER: u32 = 0x0006_3A8A;
pub(crate) const STUDY_INK: u32 = 0x00F0_FAFF;
pub(crate) const STUDY_A: u32 = 0x009E_DCFD;
/// The two stops the Atlas volume model derives for this study; Herbarium
/// reads no `b` or `y` stop, so only the model proof reads them.
#[cfg(test)]
pub(crate) const STUDY_B: u32 = 0x00B5_FBEB;
#[cfg(test)]
pub(crate) const STUDY_Y: u32 = 0x00FF_E9AE;

/// How far the session's dye mixes into the study's stock and ink (Atlas
/// `volumeInk` for `k = 25` on its dark stock: paper `mix(paper, dye, .28)`,
/// ink `mix(ink, dye, .11)`).
pub(crate) const PAPER_DYE_SHARE: f32 = 0.28;
pub(crate) const INK_DYE_SHARE: f32 = 0.11;
/// How far the soft ink mixes the dye toward white (Atlas `p.b`).
pub(crate) const SOFT_SHARE: f32 = 0.52;
/// How far the session's inks mix into the study's stops (Atlas `volumeInk` on
/// the dark stock: `a = mix(soft, a, .14)`, `b = mix(dye, b, .22)`,
/// `y = mix(other, y, .45)`).
pub(crate) const A_SHARE: f32 = 0.14;
/// How far the companion `b` and accent `y` mix into their stops; read only by
/// the model proof, as the drawing paints neither stop.
#[cfg(test)]
pub(crate) const B_SHARE: f32 = 0.22;
#[cfg(test)]
pub(crate) const Y_SHARE: f32 = 0.45;

/// The drawing operations one expanded plate paints, at most: the 1150 dust
/// flecks, five stem lines, five stems' fifteen nodes of paired leaves, and
/// the sprig's stem and seven leaves. An explicit bounded proxy, not a frame
/// time — the native frame and GPU cost stays owed on #1384.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize =
    SPECKLES + MAX_STEMS + MAX_STEMS * NODE_LIMIT * 2 + SPRIG_LEAVES + 1;
/// The most stems any form draws, one past the last form index.
#[cfg(test)]
pub(crate) const MAX_STEMS: usize = 5;

/// How many draw operations one plate paints for `form`, `cut` and `density`:
/// every expanded form draws its 1150 dust flecks, its stem lines, its nodes'
/// paired leaves and the sprig's eight ink marks; the folded tab draws its
/// stems and leaf pairs. A bounded proxy, never a timing.
#[cfg(test)]
pub(crate) fn primitive_count(form: u8, cut: u8, density: Density) -> usize {
    let stems = stem_count(form);
    match density {
        Density::Expanded => {
            SPECKLES + stems + stems * nodes(form, cut).len() * 2 + SPRIG_LEAVES + 1
        }
        Density::Tab => stems * (1 + 2 * tab_leaf_pairs(cut)),
    }
}

/// One dust fleck in the plate's own sheet coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Particle {
    /// The fleck's radius, up to [`SPECKLE_RADIUS`].
    pub(crate) radius: f32,
    /// The fleck's x across the plate.
    pub(crate) x: f32,
    /// The fleck's y down the plate.
    pub(crate) y: f32,
}

/// `F`'s clamped index: past the study's five forms the first is read.
pub(crate) fn clamped_form(form: u8) -> u8 {
    if form < 5 { form } else { 0 }
}

/// `C`'s clamped index: past the study's four cuts the first is read.
pub(crate) fn clamped_cut(cut: u8) -> u8 {
    if cut < 4 { cut } else { 0 }
}

/// The stem count `F` sets: `[1, 2, 3, 5, 4]`.
pub(crate) fn stem_count(form: u8) -> usize {
    STEMS[usize::from(clamped_form(form))]
}

/// The frond width `F` sets: `[9, 3, 5, 2, 8]`.
pub(crate) fn frond_width(form: u8) -> f32 {
    FRONDS[usize::from(clamped_form(form))]
}

/// The node step `F` and `C` set: 5 for `C = 3`, 3 for `F = 0`, 2 for `F = 4`
/// and 1 otherwise.
pub(crate) fn node_step(form: u8, cut: u8) -> usize {
    let form = clamped_form(form);
    if clamped_cut(cut) == 3 {
        NODE_STEP_THINNED
    } else if form == 0 {
        NODE_STEP_SPARSE
    } else if form == 4 {
        NODE_STEP_DENSE
    } else {
        1
    }
}

/// The nodes every stem carries for `form` and `cut`: `i = 0, step, … < 15`.
pub(crate) fn nodes(form: u8, cut: u8) -> Vec<usize> {
    (0..NODE_LIMIT).step_by(node_step(form, cut)).collect()
}

/// Where a stem's root stands: `(297 + (stem − (plant − 1)/2)·11, 120)`.
pub(crate) fn stem_origin(form: u8, stem: usize) -> (f32, f32) {
    let plant = stem_count(form) as f32;
    let across = stem as f32 - (plant - 1.) / 2.;
    (STEM_X + across * STEM_STEP, STEM_ROOT_Y)
}

/// The angle a stem points along: `−1.57 + tilt[C] + (stem − (plant −
/// 1)/2)·.32`.
pub(crate) fn stem_angle(form: u8, cut: u8, stem: usize) -> f32 {
    let plant = stem_count(form) as f32;
    let across = stem as f32 - (plant - 1.) / 2.;
    STEM_BASE_ANGLE + TILT[usize::from(clamped_cut(cut))] + across * STEM_LEAN
}

/// A stem's line from its root 125 units along its angle, in the plate's own
/// coordinates.
pub(crate) fn stem_line(form: u8, cut: u8, stem: usize) -> [(f32, f32); 2] {
    let origin = stem_origin(form, stem);
    let angle = stem_angle(form, cut, stem);
    [origin, offset(origin, (STEM_LENGTH, 0.), angle)]
}

/// Node `node`'s leaf length: `(14 + 16·sin(i/14·π))·(1 − i/32)`.
pub(crate) fn leaf_length(node: usize) -> f32 {
    let turn = node as f32 / LEAF_LENGTH_TURN * std::f32::consts::PI;
    (LEAF_BASE_LENGTH + LEAF_SWELL * turn.sin()) * (1. - node as f32 / LEAF_TAPER)
}

/// Node `node`'s angle off its stem for `side` (`−1` or `1`):
/// `side·(.81 + .24·cos(i/6))`.
pub(crate) fn leaf_angle(node: usize, side: i8) -> f32 {
    side as f32 * (LEAF_ANGLE_BASE + LEAF_ANGLE_SWING * (node as f32 / LEAF_ANGLE_TURN).cos())
}

/// Where node `node`'s leaves attach on `stem`, in the plate's coordinates:
/// the stem frame's `(14 + 7i, 0)`.
pub(crate) fn leaf_base(form: u8, cut: u8, stem: usize, node: usize) -> (f32, f32) {
    let origin = stem_origin(form, stem);
    let angle = stem_angle(form, cut, stem);
    offset(origin, (LEAF_X + node as f32 * LEAF_STEP, 0.), angle)
}

/// The `side` leaf at `node` on `stem`, as its closed cubic lens in the
/// plate's coordinates.
pub(crate) fn leaf_polygon(
    form: u8,
    cut: u8,
    stem: usize,
    node: usize,
    side: i8,
) -> Vec<(f32, f32)> {
    let base = leaf_base(form, cut, stem, node);
    let angle = stem_angle(form, cut, stem) + leaf_angle(node, side);
    leaf_outline(
        base,
        angle,
        leaf_length(node),
        frond_width(form),
        LEAF_SAMPLES,
    )
}

/// The angle a folded tab stem points along: `(stem − (plant − 1)/2)·.5 +
/// mini_tilt[C]`.
pub(crate) fn tab_angle(form: u8, cut: u8, stem: usize) -> f32 {
    let plant = stem_count(form) as f32;
    (stem as f32 - (plant - 1.) / 2.) * TAB_LEAN + TAB_TILT[usize::from(clamped_cut(cut))]
}

/// A folded tab stem's line from the shared root (14, 27) 22 units up its
/// angle, in the mini canvas's coordinates.
pub(crate) fn tab_stem(form: u8, cut: u8, stem: usize) -> [(f32, f32); 2] {
    let angle = tab_angle(form, cut, stem);
    [TAB_ROOT, offset(TAB_ROOT, (0., -TAB_STEM_LENGTH), angle)]
}

/// How many leaf pairs a folded tab stem carries: four, or one for `C = 3`.
pub(crate) fn tab_leaf_pairs(cut: u8) -> usize {
    if clamped_cut(cut) == 3 {
        TAB_LEAF_THINNED
    } else {
        TAB_LEAF_PAIRS
    }
}

/// The `index` leaf stroke on `side` for a folded tab stem, in the mini
/// canvas's coordinates: from `(0, −4 − 5i)` to `(side·(6 − .8·plant), −9 −
/// 5i)` in the stem's frame.
pub(crate) fn tab_leaf(form: u8, cut: u8, stem: usize, index: usize, side: i8) -> [(f32, f32); 2] {
    let angle = tab_angle(form, cut, stem);
    let plant = stem_count(form) as f32;
    let base_y = TAB_LEAF_BASE_Y - index as f32 * TAB_LEAF_STEP_Y;
    let reach = side as f32 * (TAB_LEAF_REACH - plant * TAB_LEAF_PLANT_SHARE);
    [
        offset(TAB_ROOT, (0., base_y), angle),
        offset(TAB_ROOT, (reach, base_y - TAB_LEAF_RISE), angle),
    ]
}

/// How wide a folded tab leaf stroke is: `frond · .4`.
pub(crate) fn tab_leaf_width(form: u8) -> f32 {
    frond_width(form) * TAB_LEAF_STROKE_SHARE
}

/// One Park-Miller sample from the running state, as the Atlas `seed()` draws
/// it: `n = n × 16807 mod 2^31 − 1`, `(n − 1) / (2^31 − 2)`. The clamp keeps
/// a seed that lands the stream on zero inside the unit interval.
fn sample(state: &mut u64) -> f64 {
    *state = (*state * GENERATOR_MULTIPLIER) % GENERATOR_MODULUS;
    ((*state as f64 - 1.) / GENERATOR_SPAN).clamp(0., 1.)
}

/// The 1150 dust flecks `D` places across the 374 × 114 plate: for each fleck
/// the Atlas draws x, then y, then its radius `rand()·.8`.
pub(crate) fn dust(detail: u32) -> Vec<Particle> {
    let mut state = u64::from(detail);
    let mut particles = Vec::with_capacity(SPECKLES);
    for _ in 0..SPECKLES {
        let x = sample(&mut state) as f32 * CANVAS_WIDTH;
        let y = sample(&mut state) as f32 * CANVAS_HEIGHT;
        let radius = sample(&mut state) as f32 * SPECKLE_RADIUS;
        particles.push(Particle { radius, x, y });
    }
    particles
}

/// The sprig's sway at `elapsed` seconds: `.06·sin(1.25·t)` radians, zero at
/// rest.
pub(crate) fn sprig_sway(elapsed: f64) -> f32 {
    (f64::from(SPRIG_SWAY) * (elapsed * SPRIG_RATE).sin()) as f32
}

/// When this process first drew a Herbarium plate: one clock across every
/// window and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The foreground sprig's angle now: its rest angle `−1.45` where the plate
/// may not animate (ID-05, MT-02) or on the folded tab, which draws no sprig,
/// and `−1.45 + .06·sin(1.25·t)` otherwise.
pub(crate) fn sprig(animates: bool, density: Density) -> f32 {
    if !animates || density != Density::Expanded {
        return SPRIG_BASE_ANGLE;
    }
    let elapsed = crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64();
    SPRIG_BASE_ANGLE + sprig_sway(elapsed)
}

/// The sprig's stem at `angle`: from (285, 114) 94 units along the angle.
pub(crate) fn sprig_stem(angle: f32) -> [(f32, f32); 2] {
    [SPRIG_PIVOT, offset(SPRIG_PIVOT, (SPRIG_LENGTH, 0.), angle)]
}

/// The `index` leaf of the sprig at `angle`, as its closed cubic lens in the
/// plate's coordinates: base `(21 + 11i, 0)` in the sprig's frame, angled
/// `±.85` off the sprig, 25 long and 3 wide.
pub(crate) fn sprig_leaf(angle: f32, index: usize) -> Vec<(f32, f32)> {
    let local = (SPRIG_LEAF_X + index as f32 * SPRIG_LEAF_STEP, 0.);
    let base = offset(SPRIG_PIVOT, local, angle);
    let side = if index % 2 == 1 { 1. } else { -1. };
    leaf_outline(
        base,
        angle + side * SPRIG_LEAF_ANGLE,
        SPRIG_LEAF_LENGTH,
        SPRIG_LEAF_WIDTH,
        LEAF_SAMPLES,
    )
}

/// `(x, y)` turned by `angle` about the origin.
fn turned(x: f32, y: f32, angle: f32) -> (f32, f32) {
    let (sin, cos) = angle.sin_cos();
    (x * cos - y * sin, x * sin + y * cos)
}

/// The local point `local` turned by `angle` and placed at `origin`.
fn offset(origin: (f32, f32), local: (f32, f32), angle: f32) -> (f32, f32) {
    let (x, y) = turned(local.0, local.1, angle);
    (origin.0 + x, origin.1 + y)
}

/// One cubic edge at `t` from `from` with controls `first` and `second` to
/// `to`.
fn cubic(
    from: (f32, f32),
    first: (f32, f32),
    second: (f32, f32),
    to: (f32, f32),
    t: f32,
) -> (f32, f32) {
    let u = 1. - t;
    let (a, b, c, d) = (u * u * u, 3. * u * u * t, 3. * u * t * t, t * t * t);
    (
        a * from.0 + b * first.0 + c * second.0 + d * to.0,
        a * from.1 + b * first.1 + c * second.1 + d * to.1,
    )
}

/// The Atlas `leaf(x, y, angle, len, wide)` lens: a closed polygon sampled
/// from the two cubic edges, `samples` per edge, turned by `angle` about
/// `base`.
fn leaf_outline(
    base: (f32, f32),
    angle: f32,
    length: f32,
    width: f32,
    samples: usize,
) -> Vec<(f32, f32)> {
    let first = (length * LEAF_EDGE_FIRST.0, width * LEAF_EDGE_FIRST.1);
    let second = (length * LEAF_EDGE_SECOND.0, width * LEAF_EDGE_SECOND.1);
    let third = (length * LEAF_EDGE_THIRD.0, width * LEAF_EDGE_THIRD.1);
    let fourth = (length * LEAF_EDGE_FOURTH.0, width * LEAF_EDGE_FOURTH.1);
    let tip = (length, 0.);
    let mut local: Vec<(f32, f32)> = Vec::with_capacity(2 * samples);
    for step in 0..=samples {
        let t = step as f32 / samples as f32;
        local.push(cubic((0., 0.), first, second, tip, t));
    }
    for step in 1..samples {
        let t = step as f32 / samples as f32;
        local.push(cubic(tip, third, fourth, (0., 0.), t));
    }
    local
        .into_iter()
        .map(|(x, y)| offset(base, (x, y), angle))
        .collect()
}

/// The study's paper for `dye` in Full colour: `mix(#063a8a, dye, .28)`. The
/// study is not in the Atlas's theme-nudge list, so the stock is the same in
/// both themes.
pub(crate) fn paper(dye: u32) -> u32 {
    palette::blend(STUDY_PAPER, dye, PAPER_DYE_SHARE)
}

/// The pigment `colour` mapped into `mode`'s ramp: unchanged in Full colour,
/// the neutral value in Monochrome and `hue`'s ramp in Tinted (VS-06).
pub(crate) fn mode_stop(colour: u32, mode: ColorMode, hue: u32) -> u32 {
    match mode {
        ColorMode::Full => colour,
        ColorMode::Monochrome => palette::neutral(colour),
        ColorMode::Tinted => palette::tinted(colour, hue),
    }
}

/// The hue a tint names: the custom colour, or the theme's accent for
/// [`Tint::Theme`], as [`palette::Wash::of`] reads it.
pub(crate) fn hue(tint: Tint, theme: &Theme) -> u32 {
    match tint {
        Tint::Custom(colour) => colour,
        Tint::Theme => theme.primary(),
    }
}

/// The soft ink: the dye mixed 52% toward white, the Atlas `p.b`.
pub(crate) fn soft(reading: Reading) -> u32 {
    palette::blend(reading.mark, 0xffffff, SOFT_SHARE)
}

/// The study's ink `F` (the light ink `L` on the dark stock) for `reading` in
/// `mode`: `mix(#f0faff, dye, .11)`, with the study's ink stop mapped into the
/// colour mode first.
pub(crate) fn ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(mode_stop(STUDY_INK, mode, hue), reading.mark, INK_DYE_SHARE)
}

/// The dyed accent `A` the stems and their leaves take: `mix(soft, #9edcfd,
/// .14)` on the dark stock, with the study's stop mapped into the colour mode
/// first.
pub(crate) fn dye_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(soft(reading), mode_stop(STUDY_A, mode, hue), A_SHARE)
}

/// The companion ink `B` the Atlas volume model derives despite Herbarium
/// painting no `b` stop: `mix(dye, #b5fbeb, .22)` on the dark stock.
#[cfg(test)]
pub(crate) fn companion_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(reading.mark, mode_stop(STUDY_B, mode, hue), B_SHARE)
}

/// The accent `Y` the Atlas volume model derives despite Herbarium painting
/// no `y` stop: `mix(second ink, #ffe9ae, .45)` on the dark stock.
#[cfg(test)]
pub(crate) fn accent_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(reading.contour, mode_stop(STUDY_Y, mode, hue), Y_SHARE)
}

/// The light ink `L` and the study's ink `F`: both are [`ink`] on the dark
/// stock.
pub(crate) fn light(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    ink(reading, mode, hue)
}

/// The deep ink `D`: on the dark stock it is the study's paper — the reading's
/// contrast-adjusted ground. Read only by the model proof, as the drawing
/// paints no `D` stop.
#[cfg(test)]
pub(crate) fn deep(reading: Reading) -> u32 {
    reading.ground
}

/// The plate's stock for a session's wash, before AX-02's contrast pass: the
/// Atlas `volumeInk` for `k = 25` stands on its own dark paper in Full colour
/// (`mix(#063a8a, dye, .28)`, with no theme nudge), and keeps the shared
/// model's mapped deep ground in Mono and Tinted. The stock field is the plate
/// itself: the dust, the fan and the sprig stand on it.
pub(crate) fn stock(wash: Wash, mode: ColorMode, field: Field) -> Wash {
    let ground = match (field, mode) {
        (Field::Deep, ColorMode::Full) => paper(wash.mark),
        (Field::Deep, ColorMode::Monochrome | ColorMode::Tinted) => wash.ground,
        (Field::Pale, _) => wash.ground,
    };
    Wash {
        ground,
        stock: ground,
        ..wash
    }
}

/// The art canvas in the expanded plate: the whole plate inside its 1 px
/// border (PRD §51).
pub(crate) fn art_box(rect: Rect) -> Rect {
    Rect::new(
        rect.left + BORDER,
        rect.top + BORDER,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    )
}

/// The art box in the folded tab: the 26 px mini canvas box at the tab's
/// leading inset, on the physical left in every locale (PRD §51).
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}

/// Where one plate's study stands, in the plate's own pixels: the canvas
/// origin and one sheet unit across and down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Frame {
    /// The canvas origin across the plate.
    pub(crate) x: f32,
    /// The canvas origin down the plate.
    pub(crate) y: f32,
    /// One sheet unit across and down, in logical pixels.
    pub(crate) u: f32,
}

impl Frame {
    /// The expanded plate's frame: the plate's own 374 × 114 canvas at one
    /// unit per plate pixel, centred vertically when a plate has grown for
    /// larger text (AX-02).
    pub(crate) fn expanded(area: Rect) -> Self {
        let u = area.width() / CANVAS_WIDTH;
        let sheet = CANVAS_HEIGHT * u;
        Self {
            x: area.left,
            y: area.top + (area.height() - sheet) / 2.,
            u,
        }
    }

    /// The folded tab's frame: the Atlas's 28 × 28 mini canvas drawn into the
    /// 26 px art box at one scale, one unit being `mark / MINI_BOX` logical
    /// pixels.
    pub(crate) fn tab(metrics: Metrics) -> Self {
        Self {
            x: 0.,
            y: 0.,
            u: metrics.mark / MINI_BOX,
        }
    }

    /// This frame moved to the canvas origin `(ox, oy)`.
    pub(crate) fn at(self, ox: f32, oy: f32) -> Self {
        Self {
            x: self.x + ox,
            y: self.y + oy,
            ..self
        }
    }

    /// A sheet point in the window's pixels.
    pub(crate) fn point(&self, x: f32, y: f32) -> (f32, f32) {
        (self.x + x * self.u, self.y + y * self.u)
    }

    /// The sheet rectangle `(x, y, w, h)` in the window's pixels.
    pub(crate) fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> (f32, f32, f32, f32) {
        (
            self.x + x * self.u,
            self.y + y * self.u,
            w * self.u,
            h * self.u,
        )
    }
}
