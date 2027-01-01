// ABOUTME: Bower's art (Atlas volumeArt ix = 12, PRD §53): the 393 × 116 plate, its botanical tile, paper label, corner blossoms and inks.
// ABOUTME: Data and plain geometry: constants, leaves, blossoms, the tile field, the label, the medallions and the folded flower.

//! Treatment 28, Bower (PRD §53): the Atlas `volumeArt` branch `ix = 12` (`k =
//! 27`, so the Atlas CSS class is `t27`) drawing in its own 393 × 116 canvas
//! (`volume[12]`: `['Bower','Arts and Crafts textiles', … , 393, 116]`) at one
//! unit per logical pixel.
//!
//! The plate's outline is the Atlas `.folio.t27:not(.mini)` clip-path:
//! `polygon(0 10%, 10% 10%, 10% 0, 100% 0, 100% 90%, 90% 90%, 90% 100%, 0
//! 100%)` — an octagon with a step bitten out of its top-left and its
//! bottom-right corner ([`plate_outline`]), filled in the reading's paper and
//! stroked once in its edge (as Broadside draws its clipped `.folio.t17`). The
//! tile's shapes are cut to three disjoint convex panels that tile that octagon
//! ([`plate_panels`]), so the bites remove them as the CSS clip-path does. The
//! folded tab keeps the Atlas `.folio.mini` 5 px corners: `t27` is in neither
//! `.folio.mini:is(…)` override list (the 0 px and the 26 px pill lists), and
//! `.folio.mini.t27` adds a 2 px inset ring in the third ink `Y` ([`TAB_RING`],
//! [`TAB_CORNER`]).
//!
//! The expanded plate follows the Atlas `if (ix === 12)` branch in order:
//!
//! - the botanical tile, four rows of fifteen: for each row `j` and column `i`
//!   the centre is `x = 32·i + 16·(j mod 2) + 4·F`, `y = 34·j + 5` (PRD §53:
//!   "Offset alternate rows by half a repeat"); two leaves `leaf(x, y, ±.78,
//!   20, 5)` in the companion ink `B`; then `flower(x, y, 9, .5·F)`;
//! - the paper label `box(49, 17, 295, 82, P)`: the same paper the plate stands
//!   on, laid over the tile so the words stand on solid ground (PRD §53:
//!   "reserve solid ground directly behind the text");
//! - the label's double gold border: `stroke(48, 16, 297, 84, Y, 1.25)` and
//!   `stroke(53, 21, 287, 74, Y, .6)`;
//! - the two words, centred on the plate: `center(name, W/2, 57, 34, 'Ecz', F,
//!   208)` and `center(detail, W/2, 80, 16, 'Data', F, 225)`;
//! - the animation, drawn over the label at the plate's two sides: for `x` of
//!   `[51, 342]`, the paper medallion `disk(x, 58, 18, P, Y)` and
//!   `flower(x, 58, 16, .22·sin(1.4·t))`.
//!
//! `flower(x, y, r, z)` draws `3 + F` petals — the Atlas `leaf(x, y, z +
//! i·τ/n, r, r·(.51 − .04·F))` in the accent `A` — then the centre disc of
//! radius `r·[.22, .41, .54, .6][C]` in the gold `Y`, or the ink `F` for
//! `C = 3`, ringed in the deep paper `D` at .6 units; and where `C = 2`, a
//! disc of radius `r·.3` in the paper `P` — the "four-unit opening" (PRD §53)
//! that reads 2.7 units in the tile and 4.8 in the medallion. [`petals`],
//! [`centre_radius`], [`opening_radius`] and [`centre_is_ink`] are its parts.
//!
//! `leaf(x, y, angle, len, wide, v)` is the Atlas's closed cubic lens: from
//! `(0, 0)` to `(len, 0)` with controls `(.18·len, −.8·wide)` and
//! `(.65·len, −wide)`, and back with `(.55·len, wide)` and `(.2·len, wide)`,
//! turned `angle` radians about `(x, y)` ([`leaf`] samples each cubic
//! [`LEAF_SAMPLES`] times into one filled polygon, as the sibling canvases
//! sample their circles).
//!
//! `F` selects the bloom's petal count `3 + F`, the petal width `r·(.51 −
//! .04·F)`, the tile's `4·F` sideways shift and the tile flower's `.5·F`
//! rotation; `C` selects the centre's radius, its ink at `C = 3` and the paper
//! opening at `C = 2`. `D` is not read: the sheet draws this treatment from
//! `F`, `C` and the clock alone.
//!
//! Inks follow the Atlas `volumeInk` for `k = 27`: the row is `13382b fff1c5
//! f39169 81bfa2 e9c365` (paper, ink, a, b, y) and `lum(#13382b) < .32`, so
//! `dark` is true and the study is dark: `light = L = F` and `deep = D = P` in
//! both themes. In Full colour `P = mix(#13382b, dye, .28)`, `F =
//! mix(#fff1c5, dye, .11)`, `A = mix(soft, #f39169, .14)` (`volumeInk`'s
//! `mix(dark ? soft : dye, a, .14)`), `B = mix(dye, #81bfa2, .22)` and `Y =
//! mix(other, #e9c365, .45)`, where `soft = mix(dye, white, .52)` and `other`
//! is the reading's second ink. `k = 27` is not in the Atlas's dark-theme
//! nudge list `[15, 16, 20, 24, 30]`, so the paper takes no theme nudge and the
//! plate stands on its dark study in both themes ([`paper`]).
//!
//! Deliberate deviations from the Atlas branch, each with its reason:
//!
//! - Mono and Tinted use the shared VS-06 model rather than the Atlas's own
//!   `tone()` ramp: the stock is the mapped dye mixed 86% toward black
//!   ([`stock`], as Interchange and Contact Sheet map their dark stocks), and
//!   each study stop is mapped into the mode's ramp ([`mode_stop`]) before it
//!   is mixed, so a monochrome plate carries no hue and a tinted one stays on
//!   its hue.
//! - AX-02 holds every painted stop to [`GRAPHIC_CONTRAST`](palette::
//!   GRAPHIC_CONTRAST) over the plate: the petals `A` ([`petal_fill`]), the
//!   leaves `B` ([`leaf_fill`]) and the gold `Y` ([`gold_stroke`]). The centre
//!   disc stands on the petals it covers and on the plate ([`centre_fill`]),
//!   the `C = 2` opening is the paper moved only as far as it must stand off
//!   that centre ([`opening_fill`]), and the deep `D` ring reads against both
//!   because the petals and the centre are held over the ground it is painted
//!   in.
//! - The words take the reading's own text inks at [`TEXT_CONTRAST`](palette::
//!   TEXT_CONTRAST) over the label face, which is the plate's own ground
//!   ([`deep`]), rather than the Atlas's `F` with no floor; the project line
//!   and the ordinal are `reading.text`, the host and the pane's code
//!   `reading.muted`.
//! - The Atlas's `center(…, max)` scales a run to the maximum width; the app
//!   elides it with the window's own shaping (AX-02). One centred column
//!   [`TEXT_COLUMN_WIDTH`] wide — the Atlas detail maximum of 225 — holds both
//!   lines: [`TEXT_LEAD`] and [`TEXT_TRAIL`] are 84 px either side of
//!   x = 196.5, the project is elided to the Atlas name maximum
//!   [`PROJECT_MAX_WIDTH`] (208) and the host line to the column.
//! - The words keep the Atlas's baselines as line boxes centred on the label:
//!   the project above the host line with [`LINE_GAP`] between them (the
//!   Atlas's 23-unit baseline span less the 16 px detail), centred vertically
//!   on the label's y = 58 in the printed room inside the inner gold border
//!   ([`LABEL_INNER`]). The project is drawn in the configured project face at
//!   [`PROJECT_SCALE`] (34/16) where the Atlas draws `'Ecz'`; the host line is
//!   the model's host, ordinal and code at the body size in the mono face
//!   where the Atlas draws `'Data'`; the app prints the model's ordinal (`#1`,
//!   `Role::Ordinal`) where the Atlas prints `num2` (`01`).
//! - A plate grown for larger text (AX-02) stretches the 393 × 116 sheet with
//!   the plate and grows until the inner 287 × 74 border holds the column with
//!   [`LABEL_V_PAD`] above and below ([`plate_height`]).
//! - The Atlas `.folio:not(.mini)` base 4 px border-radius is not applied: the
//!   clipped octagon is the plate's one outline ([`plate_outline`]), so the
//!   corners the clip does not cut are square, as Broadside's `.folio.t17` are.
//! - The tile the label covers is still drawn, as the Atlas draws it before
//!   the label is laid over it; the label itself is the plate's ground, so an
//!   exhausted workspace (H-06) keeps the plate and the words with no art.
//!
//! Motion: the tile registration never moves. Only the two medallions' blossoms
//! turn, by `.22·sin(1.4·t)` radians about their centres (PRD §53: "Keep the
//! tile registration fixed as highlights change"). A plate that may not animate
//! (ID-05, MT-02) draws the rest frame, phase zero. The folded tab draws the
//! Atlas mini `case 12` alone and reads no clock: `3 + F` outer discs of radius
//! 4 on radius 9 about (14, 14) in `A`, a centre of radius `[3, 5, 7, 8][C]` in
//! `Y` (or `F` at `C = 3`) and, at `C = 2`, the 4-unit paper opening
//! ([`tab_discs`], [`tab_centre_radius`], [`tab_opening`]).
//!
//! Nothing here reads a clock, a title or a palette to decide a form: every
//! constant is the Atlas's or PRD §53's, and the pure functions that read them
//! are pinned by `tests/bower*.rs` without a window. The painter is
//! `bower/paint.rs`.

use std::sync::OnceLock;
use std::time::Instant;

use spaceport_settings::contrast::ink_on_chrome;
use spaceport_settings::{ColorMode, Tint};

use super::display::{Density, Metrics};
use super::measure::Rect;
use super::palette::{self, Reading, Wash};

mod paint;

pub(crate) use paint::body;

/// The treatment ID Bower draws (PRD §53).
pub(crate) const TREATMENT: u8 = 28;

/// The size the project line is shaped at, against the body's `text_size`: the
/// Atlas draws `center(name, W/2, 57, 34, 'Ecz', F, 208)` at 34 px against the
/// 16 px detail, `34 / 16`.
pub(crate) const PROJECT_SCALE: f32 = PROJECT_SIZE / DETAIL_SIZE;

/// The Atlas's two text sizes on the label: the project's 34 px and the
/// detail's 16 px, the body size (`center(name, …, 34, …)` and `center(detail,
/// …, 16, …)`).
pub(crate) const PROJECT_SIZE: f32 = 34.;
pub(crate) const DETAIL_SIZE: f32 = 16.;

/// The Atlas's two baselines on the label, 57 and 80, are [`BASELINE_SPAN`]
/// apart, so the gap between the two 1.0 line boxes is that span less the
/// detail's own size: 7 px.
pub(crate) const BASELINE_SPAN: f32 = 23.;
pub(crate) const LINE_GAP: f32 = BASELINE_SPAN - DETAIL_SIZE;

/// The one centred text column: the Atlas detail maximum of 225 px, centred on
/// the plate's x = 196.5, spanning 84..309 inside the 393 px plate.
pub(crate) const TEXT_COLUMN_WIDTH: f32 = 225.;
pub(crate) const TEXT_CENTRE_X: f32 = PLATE_WIDTH / 2.;
pub(crate) const TEXT_LEAD: f32 = TEXT_CENTRE_X - TEXT_COLUMN_WIDTH / 2.;
pub(crate) const TEXT_TRAIL: f32 = PLATE_WIDTH - TEXT_CENTRE_X - TEXT_COLUMN_WIDTH / 2.;

/// The project's Atlas maximum width (`center(name, …, 208)`, PRD §53): the
/// room the measure step elides the project line to inside the wider column.
pub(crate) const PROJECT_MAX_WIDTH: f32 = 208.;

/// The padding the expanded plate keeps above and below its two lines when it
/// grows (AX-02).
pub(crate) const V_PAD: f32 = 12.;

/// The vertical breathing room inside the inner gold border at 200% text
/// (AX-02).
pub(crate) const LABEL_V_PAD: f32 = 2.;

/// The plate's 1 px outline, which the plate layer strokes instead of the
/// badge's own border: the clipped plate is the badge's shape.
pub(crate) const BORDER: f32 = 1.;

/// The Atlas `.folio.t27:not(.mini)` clip-path's step: 10% of the plate's width
/// and 10% of its height, bitten out of the top-left and the bottom-right
/// corners.
pub(crate) const NOTCH: f32 = 0.10;

/// The Atlas `t27` folded tab's corners: `.folio.mini { border-radius: 5px }`,
/// which `t27` is not in an override list of.
pub(crate) const TAB_CORNER: f32 = 5.;
/// The Atlas `.folio.mini.t27` inset ring: `box-shadow: inset 0 0 0 2px
/// var(--y)`.
pub(crate) const TAB_RING: f32 = 2.;

/// Bower's expanded plate: 393 × 116 with its own clipped corners, a 7 px line
/// gap and no mark beside the text, because the tile, label, borders and
/// medallions are the plate's own canvas (PRD §53). The Atlas
/// `.folio:not(.mini)` base 4 px border-radius is not applied: the clipped
/// octagon is the plate's one outline, so the corners it does not cut are
/// square. The width is fixed, so the narrowest and widest plates are one.
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: 0.,
    corners_left: 0.,
    corners_right: 0.,
    gap: LINE_GAP,
    height: PLATE_HEIGHT,
    inset: TEXT_LEAD,
    mark: 0.,
    mark_gap: 0.,
    narrowest: PLATE_WIDTH,
    width: PLATE_WIDTH,
    widest: PLATE_WIDTH,
};

/// Bower's folded tab: 32 px tall, the Atlas `5 px` corners the mini `t27` tab
/// carries, the app's 8 px leading inset and the 26 px art box in which the
/// 28-unit mini canvas is scaled.
pub(crate) const TAB: Metrics = Metrics {
    corners_bottom_right: TAB_CORNER,
    corners_left: TAB_CORNER,
    corners_right: TAB_CORNER,
    gap: 7.,
    height: 32.,
    inset: 8.,
    mark: 26.,
    mark_gap: 7.,
    narrowest: 112.,
    width: 148.,
    widest: 240.,
};

/// The plate the Atlas `volumeArt` branch draws Bower in: the canvas is the
/// plate's own size (Atlas `volume[12]`'s 393 × 116), so one unit is one
/// logical pixel at the standard plate and a grown plate stretches the sheet
/// with it.
pub(crate) const PLATE_WIDTH: f32 = 393.;
pub(crate) const PLATE_HEIGHT: f32 = 116.;
pub(crate) const CANVAS_WIDTH: f32 = PLATE_WIDTH;
pub(crate) const CANVAS_HEIGHT: f32 = PLATE_HEIGHT;

/// The Atlas mini canvas for the volume studies (`W = mini ? 28 : …`) drawn in
/// the tab's 26 px art box.
pub(crate) const TAB_BOX: f32 = 28.;

/// The tile field: four rows (`j = 0..4`) of fifteen columns (`i = −1..14`) on
/// a 32 × 34 pitch, alternate rows offset 16 and the whole field shifted 4·F,
/// the first row's centres at y = 5.
pub(crate) const TILE_ROWS: usize = 4;
pub(crate) const TILE_COLUMNS: usize = 15;
pub(crate) const TILES: usize = TILE_ROWS * TILE_COLUMNS;
pub(crate) const TILE_FIRST_COLUMN: i32 = -1;
pub(crate) const TILE_PITCH_X: f32 = 32.;
pub(crate) const TILE_PITCH_Y: f32 = 34.;
pub(crate) const TILE_ROW_SHIFT: f32 = 16.;
pub(crate) const TILE_FORM_SHIFT: f32 = 4.;
pub(crate) const TILE_TOP: f32 = 5.;

/// Each tile's two leaves: `leaf(x, y, ±.78, 20, 5, B)`.
pub(crate) const TILE_LEAF_ANGLE: f32 = 0.78;
pub(crate) const TILE_LEAF_LENGTH: f32 = 20.;
pub(crate) const TILE_LEAF_WIDTH: f32 = 5.;

/// Each tile's flower: radius 9, turned the Atlas's `.5·F` radians.
pub(crate) const TILE_FLOWER_RADIUS: f32 = 9.;
pub(crate) const TILE_FLOWER_PHASE: f32 = 0.5;

/// The blossom's petal table: `3 + F` petals, each `r·(.51 − .04·F)` wide.
pub(crate) const PETAL_BASE: usize = 3;
pub(crate) const PETAL_SHARE: f32 = 0.51;
pub(crate) const PETAL_STEP: f32 = 0.04;

/// The blossom's centre radii by cut: `[.22, .41, .54, .6]·r`, the ink at
/// `C = 3` and the paper opening `r·.3` at `C = 2`.
pub(crate) const CENTRE_SHARES: [f32; 4] = [0.22, 0.41, 0.54, 0.6];
pub(crate) const OPENING_SHARE: f32 = 0.3;
/// The centre disc's same-paper ring width: `disk(x, y, r, …, D, .6)`.
pub(crate) const CENTRE_RING: f32 = 0.6;

/// The leaf's first cubic in the leaf's own frame, as fractions of `len` and
/// `wide`: the two controls between the origin and `(len, 0)` (Atlas `leaf`).
pub(crate) const LEAF_FORWARD: [f32; 4] = [0.18, -0.8, 0.65, -1.];
/// The leaf's return cubic, as fractions of `len` and `wide`: the two controls
/// between `(len, 0)` and the origin.
pub(crate) const LEAF_BACK: [f32; 4] = [0.55, 1., 0.2, 1.];
/// How many points each cubic segment of a leaf is sampled into.
pub(crate) const LEAF_SAMPLES: usize = 12;
/// How many points a disc is sampled into.
pub(crate) const CIRCLE_SAMPLES: usize = 64;

/// The label the tile repeats behind: the paper box `box(49, 17, 295, 82, P)`
/// and its two gold borders `stroke(48, 16, 297, 84, Y, 1.25)` and
/// `stroke(53, 21, 287, 74, Y, .6)`.
pub(crate) const LABEL_BOX: (f32, f32, f32, f32) = (49., 17., 295., 82.);
pub(crate) const LABEL_OUTER: (f32, f32, f32, f32) = (48., 16., 297., 84.);
pub(crate) const LABEL_OUTER_STROKE: f32 = 1.25;
pub(crate) const LABEL_INNER: (f32, f32, f32, f32) = (53., 21., 287., 74.);
pub(crate) const LABEL_INNER_STROKE: f32 = 0.6;
/// The printed room inside the inner gold border: 287 × 74, whose centre is the
/// label's own (196.5, 58) and whose height bounds the grown text column.
pub(crate) const LABEL_INNER_HEIGHT: f32 = LABEL_INNER.3;
/// The label's centre in the plate: (196.5, 58), the plate's own centre.
pub(crate) const LABEL_CENTRE: (f32, f32) = (
    LABEL_BOX.0 + LABEL_BOX.2 / 2.,
    LABEL_BOX.1 + LABEL_BOX.3 / 2.,
);

/// The two medallions the animation redraws over the label: `disk(x, 58, 18,
/// P, Y)` and `flower(x, 58, 16, .22·sin(1.4·t))` for `x` of `[51, 342]`.
pub(crate) const MEDALLION_XS: [f32; 2] = [51., 342.];
pub(crate) const MEDALLION_Y: f32 = 58.;
pub(crate) const MEDALLION_DISC: f32 = 18.;
pub(crate) const MEDALLION_RING: f32 = 1.;
pub(crate) const MEDALLION_FLOWER: f32 = 16.;

/// The blossom's swing: `.22·sin(1.4·t)` radians about its centre.
pub(crate) const SWING: f32 = 0.22;
pub(crate) const SWING_RATE: f64 = 1.4;

/// The folded tab's flower: `3 + F` outer discs of radius 4 on radius 9 about
/// (14, 14), a centre of radius `[3, 5, 7, 8][C]` and the 4-unit paper opening
/// at `C = 2` (Atlas mini `case 12`).
pub(crate) const TAB_CENTRE: (f32, f32) = (14., 14.);
pub(crate) const TAB_ORBIT: f32 = 9.;
pub(crate) const TAB_DISC_RADIUS: f32 = 4.;
pub(crate) const TAB_CENTRE_RADII: [f32; 4] = [3., 5., 7., 8.];
pub(crate) const TAB_OPENING: f32 = 4.;

/// The Atlas `volumeInk` row for `k = 27`: paper, ink, a, b and y
/// (`'13382b fff1c5 f39169 81bfa2 e9c365'`).
pub(crate) const STUDY_PAPER: u32 = 0x13382B;
pub(crate) const STUDY_INK: u32 = 0xFFF1C5;
pub(crate) const STUDY_A: u32 = 0xF39169;
pub(crate) const STUDY_B: u32 = 0x81BFA2;
pub(crate) const STUDY_Y: u32 = 0xE9C365;

/// The `volumeInk` blends for `k = 27` on its dark stock: paper 28%, ink 11%,
/// soft 52%, a 14% over the soft ink, b 22% over the dye and y 45% over the
/// reading's second ink.
pub(crate) const PAPER_DYE_SHARE: f32 = 0.28;
pub(crate) const INK_DYE_SHARE: f32 = 0.11;
pub(crate) const SOFT_SHARE: f32 = 0.52;
pub(crate) const A_SHARE: f32 = 0.14;
pub(crate) const B_SHARE: f32 = 0.22;
pub(crate) const Y_SHARE: f32 = 0.45;

/// How far the mapped dye mixes toward black for Mono and Tinted, as
/// Interchange's and Contact Sheet's dark stocks do.
pub(crate) const MODE_STOCK_SHARE: f32 = 0.86;

/// The drawing operations one expanded plate paints at most: its own fill and
/// edge, the label box and its two borders, then each of the 60 tiles and the
/// 2 medallions as two leaves, up to seven petals, a centre fill and ring and
/// the `C = 2` opening. An explicit bounded proxy, not a frame time: glyph
/// rasterisation is the text system's cache and the native frame and GPU cost
/// stays owed on #1384.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize =
    5 + (TILES + MEDALLION_XS.len()) * (4 + PETAL_BASE + 4 + 1);

/// How many drawing operations one plate paints for `form` and `cut` at
/// `density`: the plate, label and borders, each tile's two leaves, petals,
/// ringed centre and opening, and each medallion's ringed paper disc, petals,
/// ringed centre and opening; the folded tab's ring, outer discs, centre and
/// opening. A bounded proxy, never a timing.
#[cfg(test)]
pub(crate) fn primitive_count(form: u8, cut: u8, density: Density) -> usize {
    let petals = PETAL_BASE + usize::from(clamped_form(form));
    let opening = usize::from(clamped_cut(cut) == 2);
    match density {
        Density::Expanded => 5 + (TILES + MEDALLION_XS.len()) * (4 + petals + opening),
        Density::Tab => 1 + petals + 1 + opening,
    }
}

/// The form index `F` draws: zero outside the sheet's five forms.
pub(crate) fn clamped_form(form: u8) -> u8 {
    if form < 5 { form } else { 0 }
}

/// The cut index `C` draws: zero outside the sheet's four cuts.
pub(crate) fn clamped_cut(cut: u8) -> u8 {
    if cut < 4 { cut } else { 0 }
}

/// The petal count `F` draws: `3 + F`.
pub(crate) fn petals_of(form: u8) -> usize {
    PETAL_BASE + usize::from(clamped_form(form))
}

/// The petal width `F` draws at `radius`: `radius · (.51 − .04·F)`.
pub(crate) fn petal_wide(radius: f32, form: u8) -> f32 {
    radius * (PETAL_SHARE - PETAL_STEP * f32::from(clamped_form(form)))
}

/// The centre radius `C` draws at `radius`: `radius · [.22, .41, .54, .6][C]`.
pub(crate) fn centre_radius(radius: f32, cut: u8) -> f32 {
    radius * CENTRE_SHARES[usize::from(clamped_cut(cut))]
}

/// Whether `C` draws the centre in the ink `F` rather than the gold `Y`: `C =
/// 3` (Atlas `cut === 3 ? F : Y`).
pub(crate) fn centre_is_ink(cut: u8) -> bool {
    clamped_cut(cut) == 3
}

/// The paper opening's radius at `radius`, or `None` where `C` draws no
/// opening: `radius · .3` at `C = 2` (Atlas `if (cut === 2) disk(x, y, r·.3,
/// P)`).
pub(crate) fn opening_radius(radius: f32, cut: u8) -> Option<f32> {
    (clamped_cut(cut) == 2).then_some(radius * OPENING_SHARE)
}

/// One cubic Bézier point at `t`, from `from` through `first` and `second` to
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

/// The Atlas `leaf(x, y, angle, len, wide, v)` as one filled polygon in the
/// plate's canvas: the closed lens from the origin along +x to `len`, `wide`
/// either side, turned `angle` radians about `(x, y)`. Each cubic segment is
/// sampled [`LEAF_SAMPLES`] times and the path closes back on its start.
pub(crate) fn leaf(x: f32, y: f32, angle: f32, len: f32, wide: f32) -> Vec<(f32, f32)> {
    let (sin, cos) = angle.sin_cos();
    let turn = |(px, py): (f32, f32)| (x + px * cos - py * sin, y + px * sin + py * cos);
    let mut points = Vec::with_capacity(2 * LEAF_SAMPLES);
    let segments = [
        ((0., 0.), LEAF_FORWARD, (len, 0.)),
        ((len, 0.), LEAF_BACK, (0., 0.)),
    ];
    for (from, controls, to) in segments {
        let first = (controls[0] * len, controls[1] * wide);
        let second = (controls[2] * len, controls[3] * wide);
        for step in 0..LEAF_SAMPLES {
            let t = step as f32 / LEAF_SAMPLES as f32;
            points.push(turn(cubic(from, first, second, to, t)));
        }
    }
    points
}

/// One blossom's petals about `centre`: `3 + F` leaves of `radius` length,
/// spaced evenly from `phase`, each [`petal_wide`] wide.
pub(crate) fn petals(
    centre: (f32, f32),
    radius: f32,
    phase: f32,
    form: u8,
) -> Vec<Vec<(f32, f32)>> {
    let count = petals_of(form);
    let wide = petal_wide(radius, form);
    (0..count)
        .map(|index| {
            let turn = std::f32::consts::TAU * index as f32 / count as f32;
            leaf(centre.0, centre.1, phase + turn, radius, wide)
        })
        .collect()
}

/// A circle of `radius` about `centre` in the plate's canvas, sampled
/// [`CIRCLE_SAMPLES`] times from angle zero.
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

/// The `index`-th tile's centre in the plate's canvas, row by row: four rows
/// of fifteen columns, `x = 32·i + 16·(j mod 2) + 4·F` for `i = −1..14` and `y
/// = 34·j + 5`.
pub(crate) fn tile(index: usize, form: u8) -> (f32, f32) {
    let column = TILE_FIRST_COLUMN + (index % TILE_COLUMNS) as i32;
    let row = index / TILE_COLUMNS;
    let shift = if row.is_multiple_of(2) {
        0.
    } else {
        TILE_ROW_SHIFT
    };
    (
        column as f32 * TILE_PITCH_X + shift + f32::from(clamped_form(form)) * TILE_FORM_SHIFT,
        row as f32 * TILE_PITCH_Y + TILE_TOP,
    )
}

/// The tile at `centre`'s leaf pair: `leaf(x, y, −.78, 20, 5, B)` and
/// `leaf(x, y, .78, 20, 5, B)`.
pub(crate) fn tile_leaves(centre: (f32, f32)) -> [Vec<(f32, f32)>; 2] {
    [
        leaf(
            centre.0,
            centre.1,
            -TILE_LEAF_ANGLE,
            TILE_LEAF_LENGTH,
            TILE_LEAF_WIDTH,
        ),
        leaf(
            centre.0,
            centre.1,
            TILE_LEAF_ANGLE,
            TILE_LEAF_LENGTH,
            TILE_LEAF_WIDTH,
        ),
    ]
}

/// The tile flower's starting rotation: `.5·F` radians.
pub(crate) fn tile_phase(form: u8) -> f32 {
    f32::from(clamped_form(form)) * TILE_FLOWER_PHASE
}

/// The folded tab's outer disc centres: `3 + F` discs on radius [`TAB_ORBIT`]
/// about [`TAB_CENTRE`], evenly spaced from angle zero.
pub(crate) fn tab_discs(form: u8) -> Vec<(f32, f32)> {
    let count = petals_of(form);
    (0..count)
        .map(|index| {
            let turn = std::f32::consts::TAU * index as f32 / count as f32;
            (
                TAB_CENTRE.0 + TAB_ORBIT * turn.cos(),
                TAB_CENTRE.1 + TAB_ORBIT * turn.sin(),
            )
        })
        .collect()
}

/// The folded tab's centre radius for `cut`: `[3, 5, 7, 8][C]`.
pub(crate) fn tab_centre_radius(cut: u8) -> f32 {
    TAB_CENTRE_RADII[usize::from(clamped_cut(cut))]
}

/// The folded tab's paper opening radius for `cut`: 4 units at `C = 2`.
pub(crate) fn tab_opening(cut: u8) -> Option<f32> {
    (clamped_cut(cut) == 2).then_some(TAB_OPENING)
}

/// The plate's clipped outline in the plate's own pixels: the Atlas
/// `.folio.t27:not(.mini)` `polygon(0 10%, 10% 10%, 10% 0, 100% 0, 100% 90%,
/// 90% 90%, 90% 100%, 0 100%)`, clockwise from the leading edge's first step.
pub(crate) fn plate_outline(width: f32, height: f32) -> [(f32, f32); 8] {
    let (step_x, step_y) = (width * NOTCH, height * NOTCH);
    [
        (0., step_y),
        (step_x, step_y),
        (step_x, 0.),
        (width, 0.),
        (width, height - step_y),
        (width - step_x, height - step_y),
        (width - step_x, height),
        (0., height),
    ]
}

/// Four corners clockwise from the upper left, for a rectangle in the plate's
/// canvas.
pub(crate) fn rect_corners(x: f32, y: f32, width: f32, height: f32) -> [(f32, f32); 4] {
    [
        (x, y),
        (x + width, y),
        (x + width, y + height),
        (x, y + height),
    ]
}

/// The plate's clipped region as three disjoint convex panels that tile the
/// `.folio.t27` octagon: the left column below the top-left bite, the middle
/// band and the right column above the bottom-right bite. The tile's shapes
/// are clipped to each, so the bites remove them as the CSS clip-path does.
pub(crate) fn plate_panels(width: f32, height: f32) -> [[(f32, f32); 4]; 3] {
    let (step_x, step_y) = (width * NOTCH, height * NOTCH);
    [
        rect_corners(0., step_y, step_x, height - step_y),
        rect_corners(step_x, 0., width - 2. * step_x, height),
        rect_corners(width - step_x, 0., step_x, height - step_y),
    ]
}

/// When this process first drew a Bower plate: one clock across every window
/// and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The blossom's swing `elapsed` seconds after the plate was first drawn:
/// [`SWING`] times the sine of [`SWING_RATE`] radians a second, reduced to one
/// turn in `f64` before the cast.
pub(crate) fn swing_at(elapsed: f64) -> f32 {
    let angle = (elapsed * SWING_RATE).rem_euclid(std::f64::consts::TAU) as f32;
    angle.sin() * SWING
}

/// The blossom's swing for `animates` at `elapsed` seconds: zero, the rest
/// frame, where the plate may not animate, and [`swing_at`] where it may.
pub(crate) fn swing_elapsed(animates: bool, elapsed: f64) -> f32 {
    if animates { swing_at(elapsed) } else { 0. }
}

/// The blossom's swing now: the rest frame where the plate may not animate
/// (ID-05, MT-02), and the running swing otherwise.
pub(crate) fn swing(animates: bool) -> f32 {
    if !animates {
        return 0.;
    }
    let elapsed = crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64();
    swing_elapsed(animates, elapsed)
}

/// The scene's swing for `density` and `animates`: the running swing on the
/// expanded plate and zero in the folded tab, which reads no clock.
pub(crate) fn scene_swing(density: Density, animates: bool) -> f32 {
    match density {
        Density::Expanded => swing(animates),
        Density::Tab => 0.,
    }
}

/// The word column's height at `text_size`: the project line, the gap and the
/// host line, as the measure step grows the plate.
pub(crate) fn column_height(text_size: f32) -> f32 {
    PROJECT_SCALE * text_size + text_size + EXPANDED.gap
}

/// The printed room inside the inner gold border at `plate_height`, after the
/// expanded frame's y-scale and [`LABEL_V_PAD`] above and below (AX-02).
pub(crate) fn label_band(plate_height: f32) -> f32 {
    LABEL_INNER_HEIGHT * plate_height / CANVAS_HEIGHT - 2. * LABEL_V_PAD
}

/// The expanded plate's height for a word column `column_height` tall: the
/// standard 116 unless the scaled inner border cannot hold the column with
/// [`LABEL_V_PAD`] to spare (AX-02).
pub(crate) fn expanded_height(column_height: f32) -> f32 {
    let needed = (column_height + 2. * LABEL_V_PAD) * CANVAS_HEIGHT / LABEL_INNER_HEIGHT;
    PLATE_HEIGHT.max(needed)
}

/// The expanded plate's height at `text_size`: the standard 116 unless the
/// scaled inner border cannot hold the word column with [`LABEL_V_PAD`] to
/// spare (AX-02).
pub(crate) fn plate_height(text_size: f32) -> f32 {
    expanded_height(column_height(text_size))
}

/// The tint hue a wash means: the custom colour, or the theme's accent for
/// [`Tint::Theme`], as the palette reads it.
pub(crate) fn hue(tint: Tint, accent: u32) -> u32 {
    match tint {
        Tint::Custom(colour) => colour,
        Tint::Theme => accent,
    }
}

/// The pigment `colour` mapped into `mode`'s ramp: unchanged in Full colour,
/// the neutral value in Monochrome and `hue`'s ramp in Tinted (VS-06), so the
/// study's own stops leave no hue in a monochrome plate.
pub(crate) fn mode_stop(colour: u32, mode: ColorMode, hue: u32) -> u32 {
    match mode {
        ColorMode::Full => colour,
        ColorMode::Monochrome => palette::neutral(colour),
        ColorMode::Tinted => palette::tinted(colour, hue),
    }
}

/// The soft ink: the reading's dye mixed 52% toward white.
pub(crate) fn soft(reading: Reading) -> u32 {
    palette::blend(reading.mark, 0xffffff, SOFT_SHARE)
}

/// The plate's deep ink `D`: on `k = 27`'s dark stock the deep ink is the
/// study's paper, the reading's own ground, which AX-02's contrast pass may
/// have moved darker so every other ink reads over it.
pub(crate) fn deep(reading: Reading) -> u32 {
    reading.ground
}

/// The study's paper for `dye` in Full colour: `mix(#13382b, dye, .28)`. `k =
/// 27` is not in the Atlas's dark-theme nudge list, so this paper stands in
/// both themes.
pub(crate) fn paper(dye: u32) -> u32 {
    palette::blend(STUDY_PAPER, dye, PAPER_DYE_SHARE)
}

/// The plate's stock for a session's wash, before AX-02's contrast pass: the
/// Atlas `volumeInk` for `k = 27` stands on its own dark paper in Full colour
/// (`mix(#13382b, dye, .28)`), and takes the mapped dye mixed 86% toward black
/// in Mono and Tinted, as Interchange's and Contact Sheet's dark stocks do.
pub(crate) fn stock(wash: Wash, mode: ColorMode) -> Wash {
    let ground = match mode {
        ColorMode::Full => paper(wash.mark),
        ColorMode::Monochrome | ColorMode::Tinted => {
            palette::blend(wash.mark, 0x000000, MODE_STOCK_SHARE)
        }
    };
    Wash {
        ground,
        stock: ground,
        ..wash
    }
}

/// The Atlas ink `F`/`L` for `reading` in `mode`: `mix(#fff1c5, dye, .11)`,
/// the `C = 3` centre's pole.
pub(crate) fn light_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(mode_stop(STUDY_INK, mode, hue), reading.mark, INK_DYE_SHARE)
}

/// The Atlas accent `A`: `mix(soft, #f39169, .14)` on this dark study
/// (`volumeInk`'s `dark ? soft : dye`), the petals' ink.
pub(crate) fn petal_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(soft(reading), mode_stop(STUDY_A, mode, hue), A_SHARE)
}

/// The Atlas companion `B`: `mix(dye, #81bfa2, .22)` on this dark study
/// (`volumeInk`'s `dark ? dye : soft`), the tile leaves' ink.
pub(crate) fn leaf_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(reading.mark, mode_stop(STUDY_B, mode, hue), B_SHARE)
}

/// The Atlas third ink `Y`: `mix(other, #e9c365, .45)` with `other` the
/// reading's second ink, the label's borders, the centre discs and the tab's
/// ring.
pub(crate) fn gold_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(reading.contour, mode_stop(STUDY_Y, mode, hue), Y_SHARE)
}

/// `colour` held to [`GRAPHIC_CONTRAST`](palette::GRAPHIC_CONTRAST) over the
/// plate `reading` paints: AX-02 moves a stop only as far as the floor needs.
fn held(colour: u32, reading: Reading, target: f32) -> u32 {
    ink_on_chrome(colour, [reading.ground; 3], target)
}

/// The petals' painted ink: the Atlas accent `A`, held to the graphic floor
/// over the plate.
pub(crate) fn petal_fill(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(
        petal_ink(reading, mode, hue),
        reading,
        palette::GRAPHIC_CONTRAST,
    )
}

/// The tile leaves' painted ink: the Atlas companion `B`, held to the graphic
/// floor over the plate.
pub(crate) fn leaf_fill(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(
        leaf_ink(reading, mode, hue),
        reading,
        palette::GRAPHIC_CONTRAST,
    )
}

/// The gold's painted stroke: the Atlas third ink `Y`, held to the graphic
/// floor over the plate.
pub(crate) fn gold_stroke(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(
        gold_ink(reading, mode, hue),
        reading,
        palette::GRAPHIC_CONTRAST,
    )
}

/// The centre disc's painted ink for `cut`, held to the graphic floor over the
/// petals `petal` it stands on: the Atlas ink `F` at `C = 3` and the gold `Y`
/// otherwise. The petals hold the disc on every cut, so a mid-luminance bloom
/// and a dark plate can keep the disc distinct from the petals it covers; the
/// deep paper ring reads against them because [`petal_fill`] clears the plate.
pub(crate) fn centre_fill(reading: Reading, mode: ColorMode, hue: u32, cut: u8, petal: u32) -> u32 {
    let atlas = if centre_is_ink(cut) {
        light_ink(reading, mode, hue)
    } else {
        gold_ink(reading, mode, hue)
    };
    ink_on_chrome(atlas, [petal; 3], palette::GRAPHIC_CONTRAST)
}

/// The `C = 2` opening's painted ink over the centre disc `centre`: the
/// reading's paper, moved only as far as it has to stand off the centre.
pub(crate) fn opening_fill(reading: Reading, centre: u32) -> u32 {
    ink_on_chrome(
        reading.ground,
        [centre, centre, centre],
        palette::GRAPHIC_CONTRAST,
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
    /// The expanded plate's frame: the 393 × 116 sheet stretched over the
    /// plate, one unit across per pixel on the fixed width and the grown height
    /// scaling the art with it (AX-02).
    pub(crate) fn expanded(area: Rect) -> Self {
        Self {
            x: area.left,
            y: area.top,
            ux: area.width() / CANVAS_WIDTH,
            uy: area.height() / CANVAS_HEIGHT,
        }
    }

    /// The folded tab's frame: the 28 × 28 mini canvas in the tab's 26 px art
    /// box, one canvas unit per `mark / 28` logical pixels.
    pub(crate) fn tab(metrics: Metrics) -> Self {
        let unit = metrics.mark / TAB_BOX;
        Self {
            x: 0.,
            y: 0.,
            ux: unit,
            uy: unit,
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

    /// A point of the sheet's canvas in the window's pixels.
    pub(crate) fn point(&self, x: f32, y: f32) -> (f32, f32) {
        (self.x + x * self.ux, self.y + y * self.uy)
    }
}

/// The art canvas in the expanded plate: the whole plate, whose clipped
/// `.folio.t27` shape the treatment draws itself.
pub(crate) fn art_box(rect: Rect) -> Rect {
    rect
}

/// The art box in the folded tab: the 26 px flower box at the tab's 8 px
/// leading inset, on the physical left in every locale.
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}
