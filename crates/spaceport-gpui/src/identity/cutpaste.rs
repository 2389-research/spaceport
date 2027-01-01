// ABOUTME: Cut & Paste's art (Atlas volumeArt ix = 16, PRD §57): the 390 × 108 torn plate, its grain, band, slips, strips, burst and folded square.
// ABOUTME: Data and plain geometry: constants, the Park-Miller layout, the clip outline, the bursts, the underline and the volume inks.

//! Treatment 32, Cut & Paste (PRD §57): the Atlas `volumeArt` branch `ix = 16`
//! (`k = 31`, so the Atlas CSS class is `t31`) drawing in its own 390 × 108
//! canvas (`volume[16]`: `['Cut & Paste','Photocopied punk zines', … , 390,
//! 108]`) at one unit per logical pixel.
//!
//! The plate's outline is the Atlas `.folio.t31:not(.mini)` clip-path:
//! `polygon(0 5%, 10% 1%, 44% 4%, 58% 0%, 88% 3%, 100% 0, 99% 17%, 100% 53%,
//! 98% 99%, 88% 97%, 67% 100%, 64% 97%, 28% 100%, 10% 96%, 1% 100%, 2% 56%)`
//! ([`plate_outline`]). It is a simple non-convex torn polygon, so the painter
//! decomposes it into its ear-clipped triangles ([`plate_triangles`]) and clips
//! each art shape to them with Sutherland–Hodgman ([`clip_convex`]), as Bower
//! clips its tile to its three panels. The Atlas `.folio:not(.mini)` base 4 px
//! border-radius is not applied: the clipped outline is the plate's one shape.
//! The folded tab keeps the Atlas `.folio.mini` 0 px corners because `t31` is
//! in `.folio.mini:is(.t15,.t16,.t17,.t18,.t22,.t31,.t33){border-radius:0}`;
//! no `.folio.mini.t31` ring or outline is added.
//!
//! The expanded plate follows the Atlas `if (ix === 16)` branch in order:
//!
//! - 2400 grain boxes `box(rand()*W, rand()*H, rand()*1.6, rand()*2.3,
//!   F+'2a')`, placed by the Park-Miller stream seeded by `D`
//!   ([`grain`], [`GRAINS`], [`GRAIN_ALPHA`]);
//! - the tilted accent band `at(40, 40, -.13, box(-50, -17, W + 10, 45, A))`
//!   and its halftone `dots(-20, -17, W, 42, 3, .65, D+'4c')`
//!   ([`band_quad`], [`dots`], [`DOTS`], [`DOT_ALPHA`]);
//! - the host's slips: with `h = host.toUpperCase()` and `width = min(49,
//!   306 / h.length)`, each character `i` stands at `x = 25 + width·(i + .5)`,
//!   `y = 39 + rand()·6`, turned by `rand()·.24 − .12`, on a
//!   `box(−width/2, −27, width − 1, 51)` slipped in `D` when `i % 3 != 1` and
//!   in `L` otherwise, its letter reversed ([`slips`], [`slip_width`]);
//! - the project strip `at(108, 86, -.016, box(-91, -13, 188, 26, D))`
//!   ([`project_strip_quad`], [`STRIP_TEXT_MAX`]);
//! - the burst `burst(343, 75, [3, 5, 8, 4, 11][F], [18, 22, 11, 15][C], 34, F,
//!   .37·C)` with the two-digit ordinal centred in it ([`expanding_burst`]);
//! - the moving underline `ln(216, 88, 285 + 11·sin(2t), 76, A, 6)`
//!   ([`underline_x_at`], [`UNDERLINE_STROKE`]).
//!
//! `F` picks the burst's point count `[3, 5, 8, 4, 11][F]`; `C` picks its
//! inner radius `[18, 22, 11, 15][C]` and adds `.37·C` radians; `D` seeds the
//! 2400 grain boxes and the two draws each host slip takes after them.
//!
//! The folded tab draws the Atlas mini `if (ix === 16)` branch alone:
//! `at(14, 14, .37·C − .2, () => { box(-11, -11, 22, 22, F); burst(0, 0,
//! [3, 5, 8, 4, 11][F], [4, 7, 3, 6][C], 11, P) })` — a 22-unit ink square
//! turned by `.37·C − .2` with a paper burst reversed out of it
//! ([`tab_square`], [`tab_burst`]).
//!
//! Inks follow the Atlas `volumeInk` for `k = 31`: the row is `eeeada 141414
//! ffff34 ff4988 48ffbf` (paper, ink, a, b, y) and `lum(#eeeada) > .32`, so
//! `dark` is false and the study is light in both themes: `light = L = paper`
//! and `deep = D = ink`. In Full colour `P = mix(#eeeada, dye, .18)`, `F = D =
//! mix(#141414, dye, .11)`, `A = mix(dye, #ffff34, .14)`, `B = mix(soft,
//! #ff4988, .22)` and `Y = mix(other, #48ffbf, .45)` with `soft = mix(dye,
//! white, .52)` and `other` the reading's second ink. `k = 31` is not in the
//! Atlas dark-theme nudge list `[15, 16, 20, 24, 30]`, so neither theme moves
//! the paper. Mono and Tinted use the shared VS-06 model: the stock is the
//! mapped dye mixed 86% toward white ([`stock`]) and each study stop is mapped
//! into the mode's ramp ([`mode_stop`]) before mixing, so a monochrome plate
//! carries no hue and a tinted one stays on its hue. The plate is pale in both
//! themes, so [`Field::Pale`] is its field.
//!
//! Deliberate deviations from the Atlas branch, each with its reason:
//!
//! - **AX-02 contrast floors.** Every opaque shape and every painted word is
//!   held to the shared floor over the surface it stands on: the dark shapes
//!   [`deep_fill`], the accent [`accent_fill`], the burst [`burst_fill`], the
//!   reversed slip and strip words [`lights_on_deep`], the dark word on a light
//!   slip [`deep_on_paper`], the strip code [`code_on_deep`], the ordinal
//!   [`ordinal_on_burst`] and the reversed tab burst [`tab_reversal`]. The
//!   translucent grain (`0x2a`) and halftone dots (`0x4c`) stay the Atlas's
//!   paper texture rather than essential graphics and are not lifted.
//! - **Text path and fitting.** The app draws the project and pane code in the
//!   configured project and mono faces on horizontal line boxes rather than the
//!   Atlas's `'Data'` canvas text; the project is centred in the strip's 172 px
//!   maximum and the code stands beside it ([`STRIP_TEXT_MAX`],
//!   [`STRIP_TEXT_LEAD`]). The Atlas's `.016` radian strip tilt is carried by
//!   the strip box in the canvas while the words stay on horizontal boxes:
//!   GPUI 0.3 cannot rotate shaped glyphs and the app keeps the shared text
//!   path. The host is shaped as one intact run in the configured mono face,
//!   rather than the Atlas's four alternating faces (`Os`, `Bod`, `UI`, `Ecz`),
//!   so scripts that join shape whole and the measure step and painter share
//!   one face. Each grapheme cluster is then fitted to its slip's `width − 5`
//!   maximum ([`TEXT_INSET`]) and the measure step elides the host to
//!   [`HOST_MAX_WIDTH`] at the painted [`HOST_SCALE`] size. The app prints the
//!   model's ordinal (`#1`, `Role::Ordinal`) where the Atlas prints `num2`
//!   (`01`), and prints the pane's code beside the project where the Atlas folds
//!   `#num` into `proj`.
//! - **Glyph rotation.** The slip boxes rotate in the canvas, while each shaped
//!   glyph stands upright on the rotated slip's baseline anchor, as Broadside
//!   carries its tilted host: GPUI 0.3 cannot rotate shaped glyphs.
//! - **Plate growth at 200% text.** A plate grown for larger text (AX-02)
//!   stretches the 390 × 108 sheet with the plate as Broadside and Bower do and
//!   grows until the 51-unit slip cell holds the host's `45/16` size
//!   ([`plate_height`]).
//! - **Clusters and the PRNG.** The Atlas counts UTF-16 code units and splits
//!   `h[i]`; the app counts grapheme clusters ([`clusters`]) so surrogate pairs
//!   and combining marks stay one slip, while the Park-Miller draw order — four
//!   draws for each of the 2400 grain boxes, then two per slip — is the Atlas's
//!   own ([`slips`]). Sub-unit grain boxes are floored to one unit so the window
//!   does not snap them away, and the 1.3-unit halftone dots are painted as
//!   quads rather than sampled circles, as Herbarium's speckles are.
//! - **Exhaustion.** A workspace that holds every slot (H-06) keeps the clipped
//!   plate and the words, drops the grain, band, slips, strip, burst and
//!   underline, and paints the words in the reading's own text inks. The study's
//!   `b` and `y` stops are derived for the model proof and painted nowhere, as
//!   the Atlas branch reads neither.
//! - **Folded tab.** The tab keeps the shared geometry, the Atlas 0 px corners
//!   `t31` overrides to and its 26 px art box, drawing the 28-unit mini canvas
//!   at `mark / 28` per unit.
//!
//! Motion: only the separate underline flexes, its end tracing `285 + 11·sin(2t)`
//! from the fixed `(216, 88)` to `y = 76`; the grain, slips, strip and burst
//! never reshuffle or move. A plate that may not animate (ID-05, MT-02) stands
//! at `t = 0` (`x = 285`), and the folded tab reads no clock.
//!
//! Nothing here reads a clock, a title or a palette to decide a form: every
//! constant is the Atlas's or PRD §57's, and the pure functions that read them
//! are pinned by `tests/cutpaste*.rs` without a window. The painter is
//! `cutpaste/paint.rs`.

use spaceport_settings::contrast::ink_on_chrome;
use spaceport_settings::{ColorMode, Theme, Tint};

#[cfg(test)]
use super::display::Density;
use super::display::{Display, Metrics, Part, Role};
use super::measure::Rect;
use super::measure::{self, Inputs};
use super::palette::{self, Field, Reading, Wash};

mod geometry;
mod paint;

pub(crate) use geometry::*;
pub(crate) use paint::body;

/// The treatment ID Cut & Paste draws (PRD §57).
pub(crate) const TREATMENT: u8 = 32;

/// The size the project strip is shaped at, against the body's `text_size`:
/// the Atlas draws `center(proj, 4, 5, 16, 'Data', L, 172)` at 16 px against
/// its own 16 px detail baseline, so the strip is the body's own size.
pub(crate) const PROJECT_SCALE: f32 = 1.;

/// The Atlas's body and larger text sizes on this branch: the strip's 16 px,
/// the host's 45 px letters and the burst's 15 px ordinal.
pub(crate) const DETAIL_SIZE: f32 = 16.;
pub(crate) const HOST_SIZE: f32 = 45.;
pub(crate) const ORDINAL_SIZE: f32 = 15.;
pub(crate) const HOST_SCALE: f32 = HOST_SIZE / DETAIL_SIZE;
pub(crate) const ORDINAL_SCALE: f32 = ORDINAL_SIZE / DETAIL_SIZE;

/// The room the host's slips take from the plate's leading edge and its
/// 306 px maximum span (`width = min(49, 306 / h.length)`): 25 px in, 59 px
/// clear at the trailing edge.
pub(crate) const TEXT_LEAD: f32 = 25.;
pub(crate) const HOST_MAX_WIDTH: f32 = 306.;
pub(crate) const TEXT_TRAIL: f32 = PLATE_WIDTH - TEXT_LEAD - HOST_MAX_WIDTH;

/// The padding the expanded plate reserves above and below its words when it
/// grows (AX-02), exposed through [`Style::pad`](super::display::Style::pad).
pub(crate) const V_PAD: f32 = 12.;

/// The plate's 1 px outline, which the plate layer strokes instead of the
/// badge's own border: the clipped plate is the badge's shape.
pub(crate) const BORDER: f32 = 1.;

/// Cut & Paste's expanded plate: 390 × 108 with its own clipped torn outline,
/// a 4 px project/code gap and no mark beside the words, because the grain,
/// band, slips, strip and burst are the plate's own canvas (PRD §57). The
/// width is fixed, so the narrowest and widest plates are one.
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: 0.,
    corners_left: 0.,
    corners_right: 0.,
    gap: 4.,
    height: PLATE_HEIGHT,
    inset: TEXT_LEAD,
    mark: 0.,
    mark_gap: 0.,
    narrowest: PLATE_WIDTH,
    width: PLATE_WIDTH,
    widest: PLATE_WIDTH,
};

/// Cut & Paste's folded tab: 32 px tall with the Atlas `t31` 0 px corners
/// (`.folio.mini:is(…,.t31,…){border-radius:0}`), the 28-unit mini square
/// drawn in the 26 px art box that leads the initials, host, ordinal and code.
pub(crate) const TAB: Metrics = Metrics {
    corners_bottom_right: 0.,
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
/// (Atlas `volume[16]`'s 390 × 108), so one unit is one logical pixel at the
/// standard plate and a grown plate stretches the sheet with it.
pub(crate) const PLATE_WIDTH: f32 = 390.;
pub(crate) const PLATE_HEIGHT: f32 = 108.;
pub(crate) const CANVAS_WIDTH: f32 = PLATE_WIDTH;
pub(crate) const CANVAS_HEIGHT: f32 = PLATE_HEIGHT;

/// The Atlas mini canvas for the volume studies (`W = mini ? 28 : …`) drawn in
/// the tab's 26 px art box.
pub(crate) const TAB_BOX: f32 = 28.;

/// The Atlas `.folio.t31:not(.mini)` clip-path, as fractions of the plate's
/// width and height in order: a torn zine edge around the whole sheet.
pub(crate) const CLIP_PATH: [(f32, f32); 16] = [
    (0.00, 0.05),
    (0.10, 0.01),
    (0.44, 0.04),
    (0.58, 0.00),
    (0.88, 0.03),
    (1.00, 0.00),
    (0.99, 0.17),
    (1.00, 0.53),
    (0.98, 0.99),
    (0.88, 0.97),
    (0.67, 1.00),
    (0.64, 0.97),
    (0.28, 1.00),
    (0.10, 0.96),
    (0.01, 1.00),
    (0.02, 0.56),
];

/// The grain: `for (i = 0; i < 2400; i++) box(rand()*W, rand()*H,
/// rand()*1.6, rand()*2.3, F+'2a')`. Each box is four Park-Miller draws in the
/// order x, y, width, height, at 42/255 alpha in the ink `F`.
pub(crate) const GRAINS: usize = 2400;
pub(crate) const GRAIN_MAX_WIDTH: f32 = 1.6;
pub(crate) const GRAIN_MAX_HEIGHT: f32 = 2.3;
pub(crate) const GRAIN_ALPHA: u32 = 0x2a;
pub(crate) const GRAIN_FLOOR: f32 = 1.;

/// The Park-Miller generator the Atlas `seed(n)` runs: `n × 16807 mod 2^31 − 1`
/// and `(n − 1) / (2^31 − 2)`.
pub(crate) const GENERATOR_MULTIPLIER: u64 = 16_807;
pub(crate) const GENERATOR_MODULUS: u64 = 2_147_483_647;
pub(crate) const GENERATOR_SPAN: f64 = 2_147_483_646.;

/// The tilted accent band: `at(40, 40, -.13, box(-50, -17, W + 10, 45, A))`.
pub(crate) const BAND_ORIGIN: (f32, f32) = (40., 40.);
pub(crate) const BAND_ANGLE: f32 = -0.13;
pub(crate) const BAND_BOX: (f32, f32, f32, f32) = (-50., -17., PLATE_WIDTH + 10., 45.);

/// The band's halftone: `dots(-20, -17, W, 42, 3, .65, D+'4c')`, fourteen rows
/// of 130 0.65-unit discs at 76/255 alpha, odd rows shifted 1.5 units.
pub(crate) const DOT_ORIGIN_X: f32 = -20.;
pub(crate) const DOT_ORIGIN_Y: f32 = -17.;
pub(crate) const DOT_STEP: f32 = 3.;
pub(crate) const DOT_SIZE: f32 = 0.65;
pub(crate) const DOT_ALPHA: u32 = 0x4c;
pub(crate) const DOT_ROWS: usize = 14;
pub(crate) const DOT_COLUMNS: usize = 130;
pub(crate) const DOTS: usize = DOT_ROWS * DOT_COLUMNS;

/// The host's slips: `width = min(49, 306 / h.length)`; each character stands
/// on a `box(-width/2, -27, width - 1, 51)` at `(25 + width·(i + .5),
/// 39 + rand()·6)`, turned `rand()·.24 - .12` radians, its letter within
/// `width - 5` of the slip's centre on baseline `y = 17`.
pub(crate) const SLIP_MAX_WIDTH: f32 = 49.;
pub(crate) const SLIP_GAP: f32 = 1.;
pub(crate) const SLIP_HEIGHT: f32 = 51.;
pub(crate) const SLIP_TOP: f32 = -27.;
pub(crate) const HOST_Y_BASE: f32 = 39.;
pub(crate) const HOST_Y_SPAN: f32 = 6.;
pub(crate) const HOST_BASELINE: f32 = 17.;
pub(crate) const HOST_ROTATION_SPAN: f32 = 0.24;
pub(crate) const HOST_ROTATION_SWING: f32 = 0.12;
pub(crate) const TEXT_INSET: f32 = 5.;

/// The project strip: `at(108, 86, -.016, box(-91, -13, 188, 26, D))` with
/// the Atlas `center(proj, 4, 5, 16, 'Data', L, 172)` room.
pub(crate) const STRIP_ORIGIN: (f32, f32) = (108., 86.);
pub(crate) const STRIP_ANGLE: f32 = -0.016;
pub(crate) const STRIP_BOX: (f32, f32, f32, f32) = (-91., -13., 188., 26.);
pub(crate) const STRIP_TEXT_MAX: f32 = 172.;
pub(crate) const STRIP_TEXT_CENTRE_X: f32 = 112.;
pub(crate) const STRIP_TEXT_Y: f32 = 86.;
pub(crate) const STRIP_TEXT_LEAD: f32 = STRIP_TEXT_CENTRE_X - STRIP_TEXT_MAX / 2.;
#[cfg(test)]
pub(crate) const STRIP_TEXT_TRAIL: f32 = PLATE_WIDTH - STRIP_TEXT_CENTRE_X - STRIP_TEXT_MAX / 2.;

/// The burst: `burst(343, 75, [3, 5, 8, 4, 11][F], [18, 22, 11, 15][C], 34, F,
/// .37·C)` — an outer radius of 34, the inner table by cut and the point
/// counts by form. Even vertices take the outer radius, odd the inner.
pub(crate) const BURST_CENTRE: (f32, f32) = (343., 75.);
pub(crate) const BURST_OUTER: f32 = 34.;
pub(crate) const BURST_INNER: [f32; 4] = [18., 22., 11., 15.];
pub(crate) const BURST_FLARE: [usize; 5] = [3, 5, 8, 4, 11];
pub(crate) const BURST_ROTATION: f32 = 0.37;

/// The ordinal's 26-unit box over the burst: `center(num2, 343, 81, 15, 'UI',
/// P, 26)`.
pub(crate) const ORDINAL_BOX: f32 = 26.;
pub(crate) const ORDINAL_MAX_WIDTH: f32 = 26.;

/// The folded tab's mini burst out of a 22-unit square: `at(14, 14, .37·C −
/// .2, box(-11, -11, 22, 22, F); burst(0, 0, [3, 5, 8, 4, 11][F], [4, 7, 3,
/// 6][C], 11, P))`.
pub(crate) const TAB_CENTRE: (f32, f32) = (14., 14.);
pub(crate) const TAB_SQUARE: f32 = 22.;
pub(crate) const TAB_ANGLE_BASE: f32 = -0.2;
pub(crate) const TAB_INNER: [f32; 4] = [4., 7., 3., 6.];
pub(crate) const TAB_BURST_OUTER: f32 = 11.;

/// The separate underline: `ln(216, 88, 285 + 11·sin(2t), 76, A, 6)`.
pub(crate) const UNDERLINE_FROM: (f32, f32) = (216., 88.);
pub(crate) const UNDERLINE_Y: f32 = 76.;
pub(crate) const UNDERLINE_REST: f32 = 285.;
pub(crate) const UNDERLINE_SWING: f32 = 11.;
pub(crate) const UNDERLINE_RATE: f64 = 2.0;
pub(crate) const UNDERLINE_STROKE: f32 = 6.;

/// The Atlas `volumeInk` row for `k = 31`: paper, ink, a, b and y
/// (`'eeeada 141414 ffff34 ff4988 48ffbf'`).
pub(crate) const STUDY_PAPER: u32 = 0xEEEADA;
pub(crate) const STUDY_INK: u32 = 0x141414;
pub(crate) const STUDY_A: u32 = 0xFFFF34;
#[cfg(test)]
pub(crate) const STUDY_B: u32 = 0xFF4988;
#[cfg(test)]
pub(crate) const STUDY_Y: u32 = 0x48FFBF;

/// The `volumeInk` blends for `k = 31` on its light stock: paper 18%, ink 11%,
/// soft 52%, a 14% over the dye, b 22% over the soft ink and y 45% over the
/// reading's second ink.
pub(crate) const PAPER_DYE_SHARE: f32 = 0.18;
pub(crate) const INK_DYE_SHARE: f32 = 0.11;
pub(crate) const A_SHARE: f32 = 0.14;
pub(crate) const MODE_STOCK_SHARE: f32 = 0.86;
#[cfg(test)]
pub(crate) const SOFT_SHARE: f32 = 0.52;
#[cfg(test)]
pub(crate) const B_SHARE: f32 = 0.22;
#[cfg(test)]
pub(crate) const Y_SHARE: f32 = 0.45;

/// The Atlas theme-nudge list is `[15, 16, 20, 24, 30]`; `k = 31` is not in
/// it, so the stock stays the same in both interface themes.
#[cfg(test)]
pub(crate) const THEME_NUDGE_LIST: [u8; 5] = [15, 16, 20, 24, 30];

/// One fixed grain box in the plate's own coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Grain {
    /// The box's height, up to 2.3 units.
    pub(crate) h: f32,
    /// The box's width, up to 1.6 units.
    pub(crate) w: f32,
    /// The left edge across the plate.
    pub(crate) x: f32,
    /// The upper edge down the plate.
    pub(crate) y: f32,
}

/// One host slip in the plate's own coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Slip {
    /// The slip's rotation about its centre, within ±0.12 radians.
    pub(crate) offset: f32,
    /// The slip's centre across the plate.
    pub(crate) x: f32,
    /// The slip's centre down the plate.
    pub(crate) y: f32,
}

/// The host's shape size at `text_size`: the Atlas's 45 px against its 16 px
/// strip (`45 / 16`).
pub(crate) fn host_size(text_size: f32) -> f32 {
    text_size * HOST_SCALE
}

/// The ordinal's shape size at `text_size`: the Atlas's 15 px against its
/// 16 px strip.
pub(crate) fn ordinal_size(text_size: f32) -> f32 {
    text_size * ORDINAL_SCALE
}

/// `text` uppercased with Unicode mappings, as the Atlas's
/// `host.toUpperCase()`.
pub(crate) fn upper(text: &str) -> String {
    text.chars().flat_map(char::to_uppercase).collect()
}

/// The expanded plate's height for `text_size`: 108 unless the stretched
/// 51-unit slip cell cannot hold the host's `45/16` size, in which case the
/// plate grows until it can (AX-02).
pub(crate) fn plate_height(text_size: f32) -> f32 {
    let needed = CANVAS_HEIGHT * host_size(text_size) / SLIP_HEIGHT;
    PLATE_HEIGHT.max(needed)
}

/// The scale that fits an ordinal shaped `width` by `height` into the burst's
/// `box_width` by `box_height` and the Atlas's [`ORDINAL_MAX_WIDTH`]: at most
/// one, never growing a short run, so the number stays inside the burst at any
/// text scale (AX-02).
pub(crate) fn ordinal_scale(width: f32, height: f32, box_width: f32, box_height: f32) -> f32 {
    if width <= 0. || height <= 0. || ORDINAL_MAX_WIDTH <= 0. {
        return 0.;
    }
    (ORDINAL_MAX_WIDTH / width)
        .min(box_width / width)
        .min(box_height / height)
        .min(1.)
}

/// Cut & Paste's project room: the Atlas `center(proj, 4, 5, 16, 'Data', L,
/// 172)` maximum less the pane's code and a gap when the code stands beside the
/// project in the strip, or `None` when the code alone overflows the strip.
pub(crate) fn project_room(
    display: &Display,
    metrics: Metrics,
    inputs: &Inputs<'_>,
) -> Option<f32> {
    let room = STRIP_TEXT_MAX;
    let has_project = display
        .project
        .as_deref()
        .is_some_and(|project| !project.is_empty());
    let reserved = display
        .line
        .iter()
        .find(|part| part.role == Role::Code)
        .map_or(0., |part| {
            let gap = if has_project { metrics.gap } else { 0. };
            (inputs.advance)(Role::Code, &part.shaped(), inputs.text_size) + gap
        });
    (reserved <= room).then(|| (room - reserved).max(0.))
}

/// Cut & Paste's host fit: the host is painted at the Atlas `45 / 16` size and
/// elided to the Atlas 306 px band maximum width, with the window's own
/// shaping (Atlas `min(49, 306 / h.length)`). A host that cannot fit even
/// elided folds the badge to its tab rather than dropping the headline.
pub(crate) fn fit_host(display: &mut Display, inputs: &Inputs<'_>) -> bool {
    let Some(index) = display.line.iter().position(|part| part.role == Role::Host) else {
        return true;
    };
    let size = host_size(inputs.text_size);
    let room = HOST_MAX_WIDTH;
    let shaped = |part: &Part| (inputs.advance)(Role::Host, &part.shaped(), size);
    if shaped(&display.line[index]) <= room {
        return true;
    }
    let sample = Part {
        role: Role::Host,
        text: "a".to_owned(),
    };
    let overhead = (inputs.advance)(Role::Host, &sample.shaped(), size)
        - (inputs.advance)(Role::Host, "a", size);
    let budget = (room - overhead).max(0.);
    let fitted = measure::elide(&display.line[index].text, budget, inputs, Role::Host, size);
    if fitted.is_empty() {
        return false;
    }
    display.line[index].text = fitted;
    shaped(&display.line[index]) <= room
}

/// The tint hue a wash means: the custom colour, or the theme's accent for
/// [`Tint::Theme`], as the palette reads it.
pub(crate) fn hue(tint: Tint, theme: &Theme) -> u32 {
    match tint {
        Tint::Custom(colour) => colour,
        Tint::Theme => theme.primary(),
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

/// The study's paper for `dye` in Full colour: `mix(#eeeada, dye, .18)`. `k =
/// 31` is not in the Atlas's dark-theme nudge list, so this paper stands in
/// both themes.
pub(crate) fn paper(dye: u32) -> u32 {
    palette::blend(STUDY_PAPER, dye, PAPER_DYE_SHARE)
}

/// The plate's stock for a session's wash, before AX-02's contrast pass:
/// `mix(#eeeada, dye, .18)` in Full colour and the mapped dye mixed 86% toward
/// white in Mono and Tinted, as Breakwater and Afterimage map their pale
/// stocks.
pub(crate) fn stock(wash: Wash, mode: ColorMode, field: Field) -> Wash {
    let ground = match (field, mode) {
        (Field::Pale, ColorMode::Full) => paper(wash.mark),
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

/// The Atlas ink `F`/`D` for the light study: `mix(#141414, dye, .11)`, with
/// the fixed stop mapped into `mode`'s ramp before mixing.
pub(crate) fn study_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(mode_stop(STUDY_INK, mode, hue), reading.mark, INK_DYE_SHARE)
}

/// The Atlas accent `A`: `mix(dye, #ffff34, .14)` on the light study, with the
/// fixed stop mapped into `mode`'s ramp before mixing.
pub(crate) fn accent_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(reading.mark, mode_stop(STUDY_A, mode, hue), A_SHARE)
}

/// The soft ink: the reading's dye mixed 52% toward white, the Atlas `p.b`.
#[cfg(test)]
pub(crate) fn soft(reading: Reading) -> u32 {
    palette::blend(reading.mark, 0xffffff, SOFT_SHARE)
}

/// The Atlas companion `B`: `mix(soft, #ff4988, .22)` on the light study, kept
/// for the model proof though this branch paints no `b` stop.
#[cfg(test)]
pub(crate) fn companion_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(soft(reading), mode_stop(STUDY_B, mode, hue), B_SHARE)
}

/// The Atlas third ink `Y`: `mix(second ink, #48ffbf, .45)`, kept for the
/// model proof though this branch paints no `y` stop.
#[cfg(test)]
pub(crate) fn accent_y(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(reading.contour, mode_stop(STUDY_Y, mode, hue), Y_SHARE)
}

/// `colour` held to the graphic floor over the plate `reading` paints: AX-02
/// moves a stop only as far as the floor needs.
pub(crate) fn held(colour: u32, reading: Reading, target: f32) -> u32 {
    ink_on_chrome(colour, [reading.ground; 3], target)
}

/// The opaque deep ink `D`/`F` shapes: the dark slips, the project strip and
/// the tab's square, held to [`GRAPHIC_CONTRAST`](palette::GRAPHIC_CONTRAST)
/// over the paper.
pub(crate) fn deep_fill(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(
        study_ink(reading, mode, hue),
        reading,
        palette::GRAPHIC_CONTRAST,
    )
}

/// The accent `A` shapes: the tilted band and the flexing underline, held to
/// the graphic floor over the paper.
pub(crate) fn accent_fill(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(
        accent_ink(reading, mode, hue),
        reading,
        palette::GRAPHIC_CONTRAST,
    )
}

/// The burst's painted ink `F`: the deep ink held over the paper it stands on.
pub(crate) fn burst_fill(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(
        study_ink(reading, mode, hue),
        reading,
        palette::GRAPHIC_CONTRAST,
    )
}

/// The paper `L` on a deep slip or strip: the reading's paper held to
/// [`TEXT_CONTRAST`](palette::TEXT_CONTRAST) over the deep shape it stands on.
pub(crate) fn lights_on_deep(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    let deep = deep_fill(reading, mode, hue);
    ink_on_chrome(reading.ground, [deep; 3], palette::TEXT_CONTRAST)
}

/// The deep ink `D` on a light slip: the study ink held to the text floor over
/// the paper.
pub(crate) fn deep_on_paper(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    ink_on_chrome(
        study_ink(reading, mode, hue),
        [reading.ground; 3],
        palette::TEXT_CONTRAST,
    )
}

/// The pane's code on the strip: the reading's muted ink held to the text
/// floor over the deep shape.
pub(crate) fn code_on_deep(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    let deep = deep_fill(reading, mode, hue);
    ink_on_chrome(reading.muted, [deep; 3], palette::TEXT_CONTRAST)
}

/// The ordinal over the burst: the reading's paper held to the text floor over
/// the burst's fill.
pub(crate) fn ordinal_on_burst(reading: Reading, burst: u32) -> u32 {
    ink_on_chrome(reading.ground, [burst; 3], palette::TEXT_CONTRAST)
}

/// The reversed paper burst in the folded tab, held to the graphic floor over
/// the deep square.
pub(crate) fn tab_reversal(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    let deep = deep_fill(reading, mode, hue);
    ink_on_chrome(reading.ground, [deep; 3], palette::GRAPHIC_CONTRAST)
}

/// Whether the study stock is the dark branch of `volumeInk`: Cut & Paste's
/// `#eeeada` is a light stock (`luminance > .32`), so `dark` is false and the
/// field is [`Field::Pale`] in both themes.
#[cfg(test)]
pub(crate) fn study_is_dark() -> bool {
    spaceport_settings::contrast::luminance(STUDY_PAPER) < 0.32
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
    /// The expanded plate's frame: the 390 × 108 sheet stretched over the
    /// plate, one unit per pixel at the standard plate and the grown plate
    /// scaling the sheet with it (AX-02).
    pub(crate) fn expanded(area: Rect) -> Self {
        Self {
            x: area.left,
            y: area.top,
            ux: area.width() / CANVAS_WIDTH,
            uy: area.height() / CANVAS_HEIGHT,
        }
    }

    /// The folded tab's frame: the 28 × 28 mini canvas drawn into the tab's
    /// 26 px art box, one unit per `mark / 28` logical pixels.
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

    /// The sheet rectangle `(x, y, w, h)` in the window's pixels.
    pub(crate) fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> (f32, f32, f32, f32) {
        (
            self.x + x * self.ux,
            self.y + y * self.uy,
            w * self.ux,
            h * self.uy,
        )
    }
}

/// The art canvas in the expanded plate: the whole plate, whose clipped
/// `.folio.t31` shape the treatment draws itself.
pub(crate) fn art_box(rect: Rect) -> Rect {
    rect
}

/// The art box in the folded tab: the 26 px mini square box at the tab's 8 px
/// leading inset, on the physical left in every locale.
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}

/// The ordinal's 26 × 26 box centred on the burst, stretched with a grown
/// plate: the box the ordinal layer paints in.
pub(crate) fn ordinal_box(area: Rect) -> Rect {
    let frame = Frame::expanded(area);
    let (x, y) = frame.point(BURST_CENTRE.0, BURST_CENTRE.1);
    let width = ORDINAL_BOX * frame.ux;
    let height = ORDINAL_BOX * frame.uy;
    Rect::new(x - width / 2., y - height / 2., width, height)
}

/// The form index `F` draws: zero outside the sheet's five forms.
pub(crate) fn clamped_form(form: u8) -> u8 {
    if form < 5 { form } else { 0 }
}

/// The cut index `C` draws: zero outside the sheet's four cuts.
pub(crate) fn clamped_cut(cut: u8) -> u8 {
    if cut < 4 { cut } else { 0 }
}

/// The drawing operations one expanded plate paints at most: its own fill and
/// edge, the 2400 grain boxes, the band and its 1820 halftone dots, the strip
/// box, the burst and the underline. An explicit bounded proxy, not a frame
/// time: glyph rasterisation is the text system's cache and the native frame
/// and GPU cost stays owed on #1384.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize = 2 + GRAINS + 1 + DOTS + 1 + 1 + 1;

/// How many drawing operations one plate paints for `form` and `cut` at
/// `density`: the expanded plate's plate, grain, band, dots, strip box, burst
/// and underline, or the folded tab's square and burst. A bounded proxy, never
/// a timing.
#[cfg(test)]
pub(crate) fn primitive_count(form: u8, cut: u8, density: Density) -> usize {
    let _ = (clamped_form(form), clamped_cut(cut));
    match density {
        Density::Expanded => MAX_PRIMITIVES,
        Density::Tab => 2,
    }
}
