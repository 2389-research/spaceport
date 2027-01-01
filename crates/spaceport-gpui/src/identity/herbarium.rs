// ABOUTME: Herbarium's art (PRD §51): the 374 × 114 botanical plate, its speckles, the fan of fronds and the swaying sprig.
// ABOUTME: Data and plain geometry: the Atlas volume-art study (ix = 10), the stem and frond tables, the cuts and the inks.

//! Treatment 26, Herbarium (PRD §51): a 374 × 114 px botanical cyanotype with
//! square leading corners and one 38 px trailing corner (Atlas
//! `.folio.t25{border-radius:0 0 38px 0}`), one of the volume studies the
//! Atlas draws in its own canvas at the plate's own size (`volumeArt`,
//! `ix = k − 15 = 10`, `k = 25`, so the canvas is 374 × 114 with no stretch).
//!
//! The expanded plate, in the Atlas's painting order: 1150 speckles of the
//! light ink at 41/255, placed by the Park-Miller stream seeded by `D`; the
//! project line at the text lead and the host line one step in; the fan of
//! fronds growing from below the plate's lower edge; and the fine foreground
//! sprig. `F` picks the stem count `[1, 2, 3, 5, 4]` and the frond width
//! `[9, 3, 5, 2, 8]`. The roots stand `11` units apart around x = 297 at
//! y = 120, and each stem turns
//! `−1.57 + CUT_TILT[C] + (stem − (plant − 1)/2)·0.32` radians, where the
//! `C` tilts are `[0, −0.42, 0.42, 0.05]`. Every stem is one 125-unit line
//! stroked 1.45 wide in the dyed accent, carrying a leaf pair at each of the
//! nodes `i = 0..15` stepping `5` for `C = 3`, `3` for `F = 0`, `2` for
//! `F = 4` and `1` otherwise. In the stem's own frame a pair sits at
//! `(14 + 7i, 0)`, its two leaves turned `±(0.81 + 0.24·cos(i/6))` radians,
//! `(14 + 16·sin(i/14·π))·(1 − i/32)` long and `frond` wide: in the ink on
//! the second stem (`stem == 1`), and in the dyed accent at 191/255 on every
//! other.
//!
//! The leaf is the Atlas's own bezier: from its root `(0, 0)` to `(len, 0)`
//! with the controls `(len·.18, −wide·.8)` and `(len·.65, −wide)`, and back
//! from `(len, 0)` to `(0, 0)` with `(len·.55, wide)` and `(len·.2, wide)`.
//!
//! Motion: the sprig stands at (285, 114) and turns
//! `−1.45 + 0.06·sin(1.25·t)` radians: a 94-unit line stroked 1.2 wide in the
//! ink and seven leaves at `(21 + 11i, 0)`, turned `±0.85` radians, 25 long
//! and 3 wide in the ink. Only this sprig reads the clock; every stem, leaf
//! and speckle stands still, so a plate that may not animate (ID-05, MT-02)
//! stands at the rest frame `t = 0` with the sprig at −1.45, and the folded
//! tab draws no sprig at all and never reads a clock.
//!
//! The folded tab is the Atlas's 28 × 28 mini canvas scaled into the 26 px art
//! box: the roots converge at (14, 27), the stem count and the lean stay (the
//! uth stem turning `(u − (plant − 1)/2)·0.5 + TAB_TILT[C]`, where the `C`
//! tilts are `[0, −0.44, 0.44, 0.08]`), each stem is a 22-unit line up the
//! plate's own vertical stroked 1.8 wide in the ink, and four leaf pairs
//! (`1` for `C = 3`) reach `±(6 − 0.8·plant)` across from `y = −4 − 5i` to
//! `y = −9 − 5i`, stroked `frond·0.4` wide in the ink (PRD §51).
//!
//! Inks follow the Atlas `volumeInk` for `k = 25`: the plate stands on the
//! study's own dark stock `#063a8a` (`luminance(#063a8a) < .32`, so the stock
//! is dark in both themes and `light` is the ink while `deep` is the paper)
//! with 28% of the session's dye blended in in Full colour. `k = 25` is not in
//! the Atlas's theme-nudge list `[15, 16, 20, 24, 30]`, so neither theme
//! nudges the stock. The ink `F` is `#f0faff` with 11% of the dye; the dyed
//! accent `A` is the soft ink (`mix(dye, white, .52)`) mixed 14% into
//! `#9edcfd`; the model also derives a companion `b` (`mix(dye, #b5fbeb,
//! .22)`) and an accent `y` (`mix(second ink, #ffe9ae, .45)`) this drawing
//! reads no stop of. In Mono and Tinted the study's fixed stops are mapped
//! through the shared palette's ramps before the blends, so Mono stays neutral
//! and Tinted stays on one ramp while the reading's dye, second ink and stock
//! come from [`palette::Reading`]. The plate is always dark in both themes, so
//! [`Field::Deep`] is its field.
//!
//! AX-02 and the shared text path, as Phase Portrait states it: the Atlas
//! draws the name in its own serif face at 34 px and the host line at 16 px,
//! but the app draws every treatment's project line in the configured project
//! face at [`PROJECT_SCALE`] (`34/16` of the body) and its host line through
//! the shared text path's muted ink rather than the Atlas's `F`, and its
//! ordinal and code through the model's own parts rather than the Atlas's
//! `host #num` detail string. The words column is centred vertically as every
//! other body is, and keeps the Atlas's 193-unit text column clear at its
//! trailing edge ([`TEXT_TRAIL`]). The 1150 speckles are painted as quads of
//! their own diameter, never smaller than one unit across, rather than as
//! sampled circles: the Atlas disc is at most 1.6 px across, a quad is the same
//! speckle at a cost that does not grow, as Contact Sheet paints its 680 grain
//! particles, and the floor keeps a speckle the window would snap away.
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

/// The painted plate — the speckles, the fronds and the sprig — lives beside
/// this file in `paint.rs`, so the model here holds no GPUI type.
mod paint;

pub(crate) use paint::body;
#[cfg(test)]
pub(crate) use paint::with_alpha as paint_with_alpha;

/// The treatment ID Herbarium draws (PRD §51).
pub(crate) const TREATMENT: u8 = 26;

/// The size the project line is shaped at, against the body's `text_size`:
/// the Atlas draws the project name at 34 px on the 374 px plate
/// (`type(name, 18, 56, 34, 'Bod', L, 193)`) against the 16 px host line
/// (`mono(detail, 22, 84, 16, F)`), 2.125 times the body.
pub(crate) const PROJECT_SCALE: f32 = 2.125;

/// The room the text column takes from the plate's leading edge: the Atlas
/// sets the project name at x = 18.
pub(crate) const TEXT_LEAD: f32 = 18.;

/// The Atlas's text column: `type(name, 18, 56, 34, 'Bod', L, 193)` gives the
/// project 193 units from the lead, so the plate keeps the fans clear at its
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

/// Herbarium's expanded plate: 374 × 114, square leading corners and one 38 px
/// trailing corner (Atlas `.folio.t25`), a 10 px line gap and no mark beside
/// the text, because the fronds and sprig are the plate's own canvas
/// (PRD §51). The width is fixed, so the narrowest and widest plates are one.
/// The gap is the shared column's: the Atlas sets the two baselines 28 units
/// apart (56 and 84), and the volume studies with steps of 27 and 30 set 10.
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

/// Herbarium's folded tab: 32 px tall, one 15 px trailing corner as the Atlas
/// mini badge (`.folio.mini.t25`), with the 28 × 28 mini canvas drawn in the
/// 26 px art box that leads the initials, host, ordinal and code (PRD §51).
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

/// How many fixed speckles `D` places across the plate and the radius they
/// reach: `for(let i=0;i<1150;i++)disk(rand()*W, rand()*H, rand()*.8, L+'29')`,
/// the light ink at `0x29`. A speckle is painted at its own diameter, never
/// smaller than one unit across, so one the window would snap away still
/// shows as a single pixel.
pub(crate) const SPECKLES: usize = 1150;
pub(crate) const SPECKLE_RADIUS: f32 = 0.8;
pub(crate) const SPECKLE_ALPHA: u32 = 0x29;
pub(crate) const SPECKLE_FLOOR: f32 = 1.;

/// The Park-Miller generator the Atlas `seed(n)` runs: `n × 16807 mod 2^31 − 1`
/// and `(n − 1) / (2^31 − 2)`.
pub(crate) const GENERATOR_MULTIPLIER: u64 = 16_807;
pub(crate) const GENERATOR_MODULUS: u64 = 2_147_483_647;
pub(crate) const GENERATOR_SPAN: f64 = 2_147_483_646.;

/// The roots of the fan: `x = 297 + (stem − (plant−1)/2)·11`, `y = 120` — 6
/// units below the plate's lower edge, so the fronds grow up from below it.
pub(crate) const STEM_ROOT_X: f32 = 297.;
pub(crate) const STEM_ROOT_Y: f32 = 120.;
pub(crate) const STEM_SPACING: f32 = 11.;

/// A stem: the 125-unit line `ln(0, 0, 125, 0, A, 1.45)` from its root.
pub(crate) const STEM_LENGTH: f32 = 125.;
pub(crate) const STEM_STROKE: f32 = 1.45;

/// The angle a stem starts from: `−1.57` radians, straight up the plate, plus
/// `C`'s tilt `[0, −0.42, 0.42, 0.05]` plus `0.32` for every stem either side
/// of the middle.
pub(crate) const STEM_BASE_ANGLE: f32 = -1.57;
pub(crate) const CUT_TILT: [f32; 4] = [0., -0.42, 0.42, 0.05];
pub(crate) const STEM_TURN: f32 = 0.32;

/// `F`'s five forms: the stem count `[1, 2, 3, 5, 4]` and the frond width
/// `[9, 3, 5, 2, 8]` (PRD §51).
pub(crate) const PLANT: [usize; 5] = [1, 2, 3, 5, 4];
pub(crate) const FROND: [f32; 5] = [9., 3., 5., 2., 8.];
/// The most stems any form grows, one past the last form index.
#[cfg(test)]
pub(crate) const STEM_MAX: usize = 5;

/// The nodes a stem carries: `for(let i=0;i<15;i+=step)`, the step `5` for
/// `C = 3`, `3` for `F = 0`, `2` for `F = 4` and `1` otherwise.
pub(crate) const NODES: usize = 15;

/// A leaf pair's place on its stem: `leaf(14 + i·7, 0, …)`, its length
/// `(14 + 16·sin(i/14·π))·(1 − i/32)` and its turn
/// `±(0.81 + 0.24·cos(i/6))`.
pub(crate) const LEAF_FIRST: f32 = 14.;
pub(crate) const LEAF_SPACING: f32 = 7.;
pub(crate) const LEAF_BASE_LENGTH: f32 = 14.;
pub(crate) const LEAF_LENGTH_SWING: f32 = 16.;
pub(crate) const LEAF_LENGTH_TURN: f32 = 14.;
pub(crate) const LEAF_TAPER: f32 = 32.;
pub(crate) const LEAF_ANGLE_BASE: f32 = 0.81;
pub(crate) const LEAF_ANGLE_SWING: f32 = 0.24;
pub(crate) const LEAF_ANGLE_TURN: f32 = 6.;

/// The leaf's own bezier (`leaf(x, y, angle, len, wide, v)`): the upper side
/// bends its controls out to `len·.18` and `len·.65` at `−wide·.8` and
/// `−wide`, and the lower side returns at `len·.55` and `len·.2` at `wide`.
pub(crate) const LEAF_UPPER_NEAR: f32 = 0.18;
pub(crate) const LEAF_UPPER_WIDE: f32 = 0.8;
pub(crate) const LEAF_UPPER_FAR: f32 = 0.65;
pub(crate) const LEAF_LOWER_FAR: f32 = 0.55;
pub(crate) const LEAF_LOWER_NEAR: f32 = 0.2;

/// The stem whose leaves take the study's ink `F` rather than the dyed accent
/// `A` at `0xbf` (`stem === 1 ? F : A+'bf'`).
pub(crate) const INK_STEM: usize = 1;
pub(crate) const LEAF_ALPHA: u32 = 0xbf;

/// The foreground sprig: rooted at (285, 114), at rest turned −1.45 radians,
/// swaying 0.06 radians at 1.25 radians a second
/// (`at(285, 114, −1.45 + .06·sin(t·1.25), …)`), its 94-unit line stroked 1.2
/// wide in the ink and its seven leaves 25 long, 3 wide, at `(21 + 11i, 0)`
/// and turned `±0.85` radians.
pub(crate) const SPRIG_ROOT: (f32, f32) = (285., 114.);
pub(crate) const SPRIG_REST: f32 = -1.45;
pub(crate) const SPRIG_SWAY: f32 = 0.06;
pub(crate) const SPRIG_RATE: f64 = 1.25;
pub(crate) const SPRIG_LENGTH: f32 = 94.;
pub(crate) const SPRIG_STROKE: f32 = 1.2;
pub(crate) const SPRIG_LEAVES: usize = 7;
pub(crate) const SPRIG_LEAF_FIRST: f32 = 21.;
pub(crate) const SPRIG_LEAF_SPACING: f32 = 11.;
pub(crate) const SPRIG_LEAF_ANGLE: f32 = 0.85;
pub(crate) const SPRIG_LEAF_LENGTH: f32 = 25.;
pub(crate) const SPRIG_LEAF_WIDTH: f32 = 3.;

/// The folded tab's fan: the roots converge at (14, 27), the uth stem turns
/// `(u − (plant − 1)/2)·0.5 + TAB_TILT[C]` where the `C` tilts are
/// `[0, −0.44, 0.44, 0.08]`, and each stem is the 22-unit line
/// `ln(0, 0, 0, −22, F, 1.8)`.
pub(crate) const TAB_ROOT: (f32, f32) = (14., 27.);
pub(crate) const TAB_TURN: f32 = 0.5;
pub(crate) const TAB_TILT: [f32; 4] = [0., -0.44, 0.44, 0.08];
pub(crate) const TAB_STEM_LENGTH: f32 = 22.;
pub(crate) const TAB_STEM_STROKE: f32 = 1.8;

/// The folded tab's leaf strokes: four pairs each stem (`1` for `C = 3`), the
/// pair `i` running from `(0, −4 − 5i)` to `(±(6 − 0.8·plant), −9 − 5i)`,
/// stroked `frond·0.4` wide in the ink.
pub(crate) const TAB_PAIR_FIRST: f32 = 4.;
pub(crate) const TAB_PAIR_STEP: f32 = 5.;
pub(crate) const TAB_PAIR_RISE: f32 = 5.;
pub(crate) const TAB_SPREAD: f32 = 6.;
pub(crate) const TAB_PLANT_SHARE: f32 = 0.8;
pub(crate) const TAB_LEAF_STROKE: f32 = 0.4;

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

/// The drawing operations one expanded plate paints, at most: the 1150
/// speckles, the five stems of the fullest form at one node a step with both
/// their leaves at all fifteen nodes, and the sprig's line and seven leaves.
/// An explicit bounded proxy, not a frame time — the native frame and GPU cost
/// stays owed on #1384.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize =
    SPECKLES + STEM_MAX + 2 * NODES * STEM_MAX + 1 + SPRIG_LEAVES;

/// How many draw operations one plate paints for `form`, `cut` and `density`:
/// every expanded plate draws its speckles and the sprig, plus its own stems
/// and leaves; the folded tab draws its stems and leaf strokes alone. A
/// bounded proxy, never a timing.
#[cfg(test)]
pub(crate) fn primitive_count(form: u8, cut: u8, density: Density) -> usize {
    let count = plant(form);
    match density {
        Density::Expanded => {
            let nodes = nodes(form, cut).len();
            SPECKLES + count * (1 + 2 * nodes) + 1 + SPRIG_LEAVES
        }
        Density::Tab => count * (1 + 2 * tab_pairs(cut)),
    }
}

/// `F`'s clamped index: past the study's five forms the first is read.
pub(crate) fn clamped_form(form: u8) -> u8 {
    if form < 5 { form } else { 0 }
}

/// `C`'s clamped index: past the study's four cuts the first is read.
pub(crate) fn clamped_cut(cut: u8) -> u8 {
    if cut < 4 { cut } else { 0 }
}

/// The stems `F` grows: `[1, 2, 3, 5, 4]` (PRD §51).
pub(crate) fn plant(form: u8) -> usize {
    PLANT[usize::from(clamped_form(form))]
}

/// The frond width `F` sets: `[9, 3, 5, 2, 8]` (PRD §51).
pub(crate) fn frond(form: u8) -> f32 {
    FROND[usize::from(clamped_form(form))]
}

/// The angle `C` adds to every stem's tilt: `[0, −0.42, 0.42, 0.05]`.
pub(crate) fn tilt(cut: u8) -> f32 {
    CUT_TILT[usize::from(clamped_cut(cut))]
}

/// The angle `C` adds to every folded tab stem: `[0, −0.44, 0.44, 0.08]`.
pub(crate) fn tab_tilt(cut: u8) -> f32 {
    TAB_TILT[usize::from(clamped_cut(cut))]
}

/// The step a stem's nodes take: `5` for `C = 3`, `3` for `F = 0`, `2` for
/// `F = 4` and `1` otherwise (PRD §51: "Thin C=3 leaves to every fifth node").
pub(crate) fn node_step(form: u8, cut: u8) -> usize {
    if clamped_cut(cut) == 3 {
        5
    } else {
        match clamped_form(form) {
            0 => 3,
            4 => 2,
            _ => 1,
        }
    }
}

/// The nodes a stem carries: `0`, then every `node_step` up to 15.
pub(crate) fn nodes(form: u8, cut: u8) -> Vec<usize> {
    (0..NODES).step_by(node_step(form, cut)).collect()
}

/// The leaf pairs the folded tab draws on each stem: `1` for `C = 3`, `4`
/// otherwise (PRD §51).
pub(crate) fn tab_pairs(cut: u8) -> usize {
    if clamped_cut(cut) == 3 { 1 } else { 4 }
}

/// The length of the leaf at `node`: `(14 + 16·sin(i/14·π))·(1 − i/32)`.
pub(crate) fn leaf_length(node: usize) -> f32 {
    let i = node as f32;
    let swing = (i / LEAF_LENGTH_TURN * std::f32::consts::PI).sin();
    (LEAF_BASE_LENGTH + LEAF_LENGTH_SWING * swing) * (1. - i / LEAF_TAPER)
}

/// The turn of the leaf at `node` on the side `side` (`−1` or `1`):
/// `side·(0.81 + 0.24·cos(i/6))`.
pub(crate) fn leaf_angle(node: usize, side: f32) -> f32 {
    side * (LEAF_ANGLE_BASE + LEAF_ANGLE_SWING * (node as f32 / LEAF_ANGLE_TURN).cos())
}

/// One stem of the fan: where it roots on the plate, the angle it turns, how
/// long it runs and how wide it is stroked.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Stem {
    /// The angle the stem turns from the plate's horizontal, in radians.
    pub(crate) angle: f32,
    /// The root, in the plate's own coordinates.
    pub(crate) origin: (f32, f32),
    /// The length along the stem's own axis.
    pub(crate) length: f32,
    /// The stroke width.
    pub(crate) stroke: f32,
}

/// One leaf, in its stem's own frame, or in the sprig's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Leaf {
    /// The turn from the stem's axis, in radians.
    pub(crate) angle: f32,
    /// Whether the leaf takes the study's ink `F` rather than the dyed accent.
    pub(crate) ink: bool,
    /// The length along the leaf's own axis.
    pub(crate) length: f32,
    /// Where the leaf roots, in its stem's frame.
    pub(crate) origin: (f32, f32),
    /// The width across the leaf's axis.
    pub(crate) width: f32,
}

/// The two cubic sides one leaf is filled from, in the leaf's own frame: each
/// bends from the leaf's current point to [`end`](LeafCurve::end) through two
/// controls.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LeafCurve {
    /// The first control, nearest the leaf's root.
    pub(crate) control_a: (f32, f32),
    /// The second control, nearest the leaf's tip.
    pub(crate) control_b: (f32, f32),
    /// Where the curve ends.
    pub(crate) end: (f32, f32),
}

/// The fan `F` grows and `C` leans: `plant` stems rooted
/// `11` units apart around x = 297 at y = 120, the middle one upright.
pub(crate) fn stems(form: u8, cut: u8) -> Vec<Stem> {
    let count = plant(form);
    let offset = (count as f32 - 1.) / 2.;
    let lean = tilt(cut);
    (0..count)
        .map(|stem| {
            let place = stem as f32 - offset;
            Stem {
                angle: STEM_BASE_ANGLE + lean + place * STEM_TURN,
                origin: (STEM_ROOT_X + place * STEM_SPACING, STEM_ROOT_Y),
                length: STEM_LENGTH,
                stroke: STEM_STROKE,
            }
        })
        .collect()
}

/// The leaves one stem carries: a pair at each of `nodes`, both `frond` wide,
/// the second stem's in the study's ink `F` and every other stem's in the
/// dyed accent at 191/255.
pub(crate) fn leaves(form: u8, cut: u8, stem: usize) -> Vec<Leaf> {
    let width = frond(form);
    let ink = stem == INK_STEM;
    let mut found = Vec::new();
    for node in nodes(form, cut) {
        for side in [-1., 1.] {
            found.push(Leaf {
                angle: leaf_angle(node, side),
                ink,
                length: leaf_length(node),
                origin: (LEAF_FIRST + node as f32 * LEAF_SPACING, 0.),
                width,
            });
        }
    }
    found
}

/// The foreground sprig's stem at the sway `angle`: rooted at (285, 114),
/// running 94 units along its own axis, stroked 1.2 wide.
pub(crate) fn sprig_stem(angle: f32) -> Stem {
    Stem {
        angle,
        origin: SPRIG_ROOT,
        length: SPRIG_LENGTH,
        stroke: SPRIG_STROKE,
    }
}

/// The sprig's seven leaves, all in the ink: at `(21 + 11i, 0)` in the sprig's
/// frame, turned `±0.85` radians, 25 long and 3 wide.
pub(crate) fn sprig_leaves() -> Vec<Leaf> {
    (0..SPRIG_LEAVES)
        .map(|index| Leaf {
            angle: if index % 2 == 1 { 1. } else { -1. } * SPRIG_LEAF_ANGLE,
            ink: true,
            length: SPRIG_LEAF_LENGTH,
            origin: (SPRIG_LEAF_FIRST + index as f32 * SPRIG_LEAF_SPACING, 0.),
            width: SPRIG_LEAF_WIDTH,
        })
        .collect()
}

/// The two cubic sides of a leaf `length` long and `width` wide, in the leaf's
/// own frame: out from `(0, 0)` to `(length, 0)` along the upper side, and
/// back to `(0, 0)` along the lower.
pub(crate) fn leaf_outline(length: f32, width: f32) -> [LeafCurve; 2] {
    [
        LeafCurve {
            control_a: (length * LEAF_UPPER_NEAR, -width * LEAF_UPPER_WIDE),
            control_b: (length * LEAF_UPPER_FAR, -width),
            end: (length, 0.),
        },
        LeafCurve {
            control_a: (length * LEAF_LOWER_FAR, width),
            control_b: (length * LEAF_LOWER_NEAR, width),
            end: (0., 0.),
        },
    ]
}

/// `point` in the frame rooted at `origin` and turned `angle`, as the Atlas
/// `at(x, y, r, …)` transforms it: the plate's own coordinates, turned
/// positive clockwise.
pub(crate) fn at(origin: (f32, f32), angle: f32, point: (f32, f32)) -> (f32, f32) {
    let (sin, cos) = angle.sin_cos();
    (
        origin.0 + point.0 * cos - point.1 * sin,
        origin.1 + point.0 * sin + point.1 * cos,
    )
}

/// `point`, in a leaf's own frame, placed on the plate: the leaf's own turn
/// about its root in `stem`'s frame, then `stem`'s about its own.
pub(crate) fn on_plate(stem: &Stem, leaf: &Leaf, point: (f32, f32)) -> (f32, f32) {
    at(stem.origin, stem.angle, at(leaf.origin, leaf.angle, point))
}

/// One stem of the folded tab: its turn about the shared root and the leaf
/// strokes it carries, in the stem's own frame.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TabStem {
    /// The angle from the stem's own vertical, in radians.
    pub(crate) angle: f32,
    /// The leaf strokes, a pair at each of the tab's nodes.
    pub(crate) leaves: Vec<TabLeaf>,
}

/// One leaf stroke of the folded tab, in its stem's own frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TabLeaf {
    /// Where the stroke starts.
    pub(crate) from: (f32, f32),
    /// Where the stroke ends.
    pub(crate) to: (f32, f32),
}

/// The folded tab's stems: `plant` stems converged at (14, 27), the uth turned
/// `(u − (plant − 1)/2)·0.5 + TAB_TILT[C]`, each carrying `1` leaf pair for
/// `C = 3` and `4` otherwise.
pub(crate) fn tab_stems(form: u8, cut: u8) -> Vec<TabStem> {
    let count = plant(form);
    let offset = (count as f32 - 1.) / 2.;
    let lean = tab_tilt(cut);
    let spread = TAB_SPREAD - TAB_PLANT_SHARE * count as f32;
    let pairs = tab_pairs(cut);
    (0..count)
        .map(|stem| {
            let mut found = Vec::with_capacity(2 * pairs);
            for pair in 0..pairs {
                let y = TAB_PAIR_FIRST + TAB_PAIR_STEP * pair as f32;
                for side in [-1., 1.] {
                    found.push(TabLeaf {
                        from: (0., -y),
                        to: (side * spread, -y - TAB_PAIR_RISE),
                    });
                }
            }
            TabStem {
                angle: (stem as f32 - offset) * TAB_TURN + lean,
                leaves: found,
            }
        })
        .collect()
}

/// One fixed speckle on the plate, in the plate's own coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Speckle {
    /// The radius, up to [`SPECKLE_RADIUS`].
    pub(crate) r: f32,
    /// The centre across the plate.
    pub(crate) x: f32,
    /// The centre down the plate.
    pub(crate) y: f32,
}

/// One Park-Miller sample from the running state, as the Atlas `seed()` draws
/// it: `n = n × 16807 mod 2^31 − 1`, `(n − 1) / (2^31 − 2)`. The clamp keeps
/// a seed that lands the stream on zero inside the unit interval.
fn sample(state: &mut u64) -> f64 {
    *state = (*state * GENERATOR_MULTIPLIER) % GENERATOR_MODULUS;
    ((*state as f64 - 1.) / GENERATOR_SPAN).clamp(0., 1.)
}

/// The 1150 speckles `D` places across the plate: for each one the stream
/// draws its x, then its y, then its radius up to 0.8 unit, in that order
/// (Atlas `disk(rand()*W, rand()*H, rand()*.8, …)`).
pub(crate) fn speckles(detail: u32) -> Vec<Speckle> {
    let mut state = u64::from(detail);
    let mut found = Vec::with_capacity(SPECKLES);
    for _ in 0..SPECKLES {
        let x = sample(&mut state) as f32 * PLATE_WIDTH;
        let y = sample(&mut state) as f32 * PLATE_HEIGHT;
        let r = sample(&mut state) as f32 * SPECKLE_RADIUS;
        found.push(Speckle { r, x, y });
    }
    found
}

/// When this process first drew a Herbarium plate: one clock across every
/// window and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The sprig's angle at `elapsed` seconds: `−1.45 + 0.06·sin(1.25·t)`, the
/// argument reduced to one turn in `f64` before the cast so a window open for
/// weeks keeps the sprig's place.
pub(crate) fn sway_at(elapsed: f64) -> f32 {
    let turn = (elapsed * SPRIG_RATE).rem_euclid(std::f64::consts::TAU) as f32;
    SPRIG_REST + SPRIG_SWAY * turn.sin()
}

/// The sprig's angle now: the rest frame where the plate may not animate
/// (ID-05, MT-02) or on the folded tab, which draws no sprig, and
/// `−1.45 + 0.06·sin(1.25·t)` otherwise.
pub(crate) fn sway(animates: bool, density: Density) -> f32 {
    if !animates || density != Density::Expanded {
        return SPRIG_REST;
    }
    let elapsed = crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64();
    sway_at(elapsed)
}

/// The study's paper for `dye` in Full colour: `mix(#063a8a, dye, .28)`. The
/// Atlas's theme nudge covers `k` in `[15, 16, 20, 24, 30]`, so neither theme
/// moves this study's stock.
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

/// The study's ink `F` for `reading` in `mode`: `mix(#f0faff, dye, .11)`, with
/// the study's ink stop mapped into the colour mode first.
pub(crate) fn ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(mode_stop(STUDY_INK, mode, hue), reading.mark, INK_DYE_SHARE)
}

/// The dyed accent `A` the stems and the thin leaves take:
/// `mix(soft, #9edcfd, .14)` on the dark stock, with the study's stop mapped
/// into the colour mode first.
pub(crate) fn dye_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(soft(reading), mode_stop(STUDY_A, mode, hue), A_SHARE)
}

/// The companion ink `B` the Atlas volume model derives despite Herbarium
/// painting no `b` stop: `mix(dye, #b5fbeb, .22)` on the dark stock.
#[cfg(test)]
pub(crate) fn companion_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(reading.mark, mode_stop(STUDY_B, mode, hue), B_SHARE)
}

/// The accent `Y` the Atlas volume model derives despite Herbarium painting no
/// `y` stop: `mix(second ink, #ffe9ae, .45)` on the dark stock.
#[cfg(test)]
pub(crate) fn accent_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(reading.contour, mode_stop(STUDY_Y, mode, hue), Y_SHARE)
}

/// The light ink `L`: on the dark stock it is the study's ink `F`, which the
/// 1150 speckles take at 41/255.
pub(crate) fn light(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    ink(reading, mode, hue)
}

/// The deep ink `D`: on the dark stock it is the study's paper — the reading's
/// contrast-adjusted ground, equal to [`paper`] when the contrast pass leaves
/// the stock alone. Read only by the model proof, as the drawing paints no `D`
/// stop.
#[cfg(test)]
pub(crate) fn deep(reading: Reading) -> u32 {
    reading.ground
}

/// The plate's stock for a session's wash, before AX-02's contrast pass: the
/// Atlas `volumeInk` for `k = 25` stands on its own dark paper in Full colour
/// (`mix(#063a8a, dye, .28)`, nudged by neither theme), and keeps the shared
/// model's mapped deep ground in Mono and Tinted. The stock field is the plate
/// itself: the speckles, the fronds and the sprig stand on it.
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

/// The art box in the folded tab: the 26 px botanical box at the tab's leading
/// inset, on the physical left in every locale (PRD §51).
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

    /// The sheet rectangle `(x, y, w, h)` in the window's pixels.
    pub(crate) fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> (f32, f32, f32, f32) {
        (
            self.x + x * self.u,
            self.y + y * self.u,
            w * self.u,
            h * self.u,
        )
    }

    /// A sheet point in the window's pixels.
    pub(crate) fn point(&self, x: f32, y: f32) -> (f32, f32) {
        (self.x + x * self.u, self.y + y * self.u)
    }
}
