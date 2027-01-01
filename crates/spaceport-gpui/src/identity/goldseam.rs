// ABOUTME: Gold Seam's art (Atlas volumeArt ix = 13, PRD §54): the 368 × 104 kintsugi plate, its glaze speckles, repair network, glint and folded tab.
// ABOUTME: Data and plain geometry: the Park-Miller stream seeded by D, the repair trees, the crack table, the clipped outline and the inks.

//! Treatment 29, Gold Seam (PRD §54): a 368 × 104 px kintsugi plate clipped by
//! the Atlas `.folio.t28:not(.mini)` clip-path `polygon(0 16%, 9% 0, 100% 0,
//! 100% 86%, 93% 100%, 0 100%)` and of the volume studies the Atlas draws in
//! its own canvas at the plate's own size (`volumeArt`, `volume[13]`,
//! `k = 28`, `ix = 13`, so the canvas is 368 × 104 with no stretch). The issue
//! text calls this branch `ix = k − 15 = 14`; the Atlas table places Gold Seam
//! at `volume[13]` and Fair Isle at `volume[14]`, and the `ix === 13` branch
//! draws a brush-lettered host over a fractured dark ceramic field.
//!
//! The expanded plate follows that branch in the Atlas's painting order:
//!
//! - 63 glaze speckles `disk(rand()*W, rand()*H, 2 + rand()*32, F+'04')`: the
//!   ink at `0x04`, up to 34 units in radius, placed by the Park-Miller stream
//!   `D` seeds;
//! - `F + 2` main repairs from the origin `(298, 56)` to
//!   `(298 + 70·cos a, 56 + 72·sin a)` at `a = i·2π/(F + 2) + 0.31F + 0.48C`,
//!   each subdivided `4` times and stroked `2 + 0.73C` wide in the dyed accent
//!   `A`;
//! - three stray boundary repairs behind the type: `(250, 85) → (388, 31)` at
//!   depth 5 and width 2.3, `(182, 110) → (259, 79)` at depth 4 and width 1.4,
//!   and `(−1, 10) → (86, −2)` at depth 3 and width 1.8;
//! - the brush-lettered host at x = 21 in 53 px type (`type(host, 21, 60, 53,
//!   'Pen', F, 190)`) and the mono project line `name + "   #" + num` at x = 23
//!   in 15 px type (`mono(proj, 23, 85, 15, L, 182)`).
//!
//! `D` seeds the stream `rand() = seed(detailSeed(k))`:
//! `n = n × 16807 mod 2147483647`, `(n − 1) / 2147483646`; every draw advances
//! it. The whole fracture network is a pure function of `F`, `C` and `D` — the
//! speckles first, then the main repairs, then the three boundary repairs —
//! computed here in that one order, so motion and resize never reseed it.
//! Each `seam(x, y, tx, ty, level, size)` leaves `2^level` segments: at depth
//! zero it strokes `(x, y) → (tx, ty)` `size` wide, and otherwise it takes the
//! midpoint `((x + tx)/2 + 6·r − 3, (y + ty)/2 + 9·r − 4)` and recurses on the
//! two halves, drawing the leading half first. The stream draws the horizontal
//! jitter before the vertical one, as the Atlas's `let mx = …, my = …` does.
//!
//! Motion: one clipped glint of radius 15 runs the long boundary diagonal,
//! `x = 254 + (19t mod 124)` and `y = 84 − (x − 250)·0.39`, at the Atlas's
//! `0x85` at the centre to nothing at the rim. A plate that may not animate
//! (ID-05, MT-02) stands at `t = 0`, where the glint sits at `(254, 82.44)`,
//! and the folded tab draws no glint at all and never reads a clock.
//!
//! The folded tab is the Atlas 28 × 28 mini canvas scaled into the 26 px art
//! box: `F + 2` cracks from one centre, each the polyline
//! `(0, 0), (4, −4), (6, −1), (14, −4)` turned about `(14, 14)` by
//! `q·2π/(F + 2) + 0.31F + 0.48C` and stroked `[2, 3.4, 1.4, 4][C]` wide in the
//! dyed accent. The Atlas drops the glaze speckles, the secondary repairs and
//! the glint from the mini, and so does this tab.
//!
//! Inks follow the Atlas `volumeInk` for `k = 28`: the row is `#163531 #fff7de
//! #ffd370 #c1ede5 #bb8948` (paper, ink, a, b, y) with `dark = true` because
//! `luminance(#163531) < .32`, so this is a dark study in both themes and
//! `light` is the ink while `deep` is the paper. In Full colour the paper is
//! `mix(#163531, dye, .28)` and the ink `mix(#fff7de, dye, .11)`; the repair
//! accent is `mix(soft, #ffd370, .14)` with `soft = mix(dye, white, .52)`. The
//! Atlas also derives a companion `b = mix(dye, #c1ede5, .22)` and an accent
//! `y = mix(second ink, #bb8948, .45)` this drawing reads no stop of. `k = 28`
//! is not in the Atlas theme-nudge list `[15, 16, 20, 24, 30]`, so no nudge
//! applies. Mono and Tinted keep the shared palette's deep ground for the
//! stock and map each study stop through [`mode_stop`] before mixing, so a
//! monochrome plate carries no hue. The plate is dark in both themes, so
//! [`Field::Deep`] is its field.
//!
//! Deviations from the Atlas canvas, all recorded for review:
//!
//! - **AX-02 contrast floors.** The Atlas's repair accent `A` and ink `F` can
//!   fall below the shared 3:1 graphic floor over the dyed stock, so
//!   [`repair_ink`] and [`light_ink`] hold each painted ink to
//!   [`GRAPHIC_CONTRAST`](palette::GRAPHIC_CONTRAST) over the reading's ground
//!   before painting; the 63 speckles and the glint paint that held ink at the
//!   Atlas's own alphas, so they stay decoration rather than essential
//!   graphics. Text, muted, edge and dye floors come from the shared
//!   [`Reading`].
//! - **Text path.** The Atlas sets the host in its `Pen` brush face at 53 px
//!   and the project line in its `Data` mono face at 15 px. The app draws the
//!   host in the configured mono face at [`HOST_SCALE`] (`53 / 15` of the
//!   body, at the mono face's configured weight) and the project line in the
//!   configured project face at [`PROJECT_SCALE`] (the body size, semibold)
//!   through the shared role map, rather than the Atlas `F` and `L` inks. The Atlas's
//!   `proj` string states `name + "   #" + num`; the app's display list states
//!   the project, ordinal and code as separate `Role` parts, fitted and elided
//!   by the shared measure step rather than squashed by canvas `maxWidth`, and
//!   the printed ordinal is the model's `#n` (the Atlas `num2` zero-padded
//!   helper is not read here). As Afterimage does, the expanded plate prints
//!   only the host and the `project   ordinal` line the Atlas branch draws;
//!   `Role::Code` stays in the display list for the accessible wording and the
//!   folded tab's line.
//! - **Text room.** The Atlas's 190-unit host maximum is [`HOST_MAX_WIDTH`]
//!   and its 182-unit project-line maximum is [`NAME_MAX`], which the shared
//!   21-unit lead and 165-unit trailing margin make the expanded project's
//!   room. The lower line steps two units in from the host's origin
//!   ([`LINE_LEAD`]), as in the Atlas (`mono(proj, 23, …)` against
//!   `type(host, 21, …)`), and the three spaces before the ordinal are
//!   [`SEPARATOR`]. The host maximum bounds the glyph run alone: the bidi
//!   isolate pair the shared list wraps a host in measures 0.6 em in the app's
//!   fallback face but paints as nothing, and at 200% text counting it would
//!   leave room for one glyph and its ellipsis.
//! - **Vertical text.** The two lines are centred as a column with the shared
//!   10 px line gap rather than placed on the Atlas baselines y = 60 and y = 85
//!   (25 apart, 15 of them the mono line's own box); at 200% text the plate
//!   grows with [`V_PAD`] and the canvas centres vertically, keeping every
//!   word inside (AX-02).
//! - **Plate and stacking.** The Atlas floats the canvas over a frosted
//!   `.skin` in `paper + 'f4'`; the app paints [`Reading::ground`] opaque
//!   (MT-02) with a 1 px [`Reading::edge`] stroked inside the clipped outline,
//!   as Broadside paints its `.folio.t17` plate, and the project and host lines
//!   are nodes above the canvas so the repairs and the glint never overprint the
//!   title. The Atlas's `pts` table in this branch is unused and is not ported.
//! - **Clipping.** The `.folio.t28:not(.mini)` clip-path cuts the plate's two
//!   corners and the CSS clips the canvas with it, so gold seam segments are
//!   clipped to the outline a half-plane at a time ([`clip_segment`]) and its
//!   filled shapes by convex clipping ([`clip_convex`]), as Broadside clips
//!   its art.
//! - **Speckles.** The 63 glaze speckles are sampled `CIRCLE_SAMPLES`-gons
//!   painted at the Atlas's `0x04` rather than canvas arcs at that alpha.
//! - **Radial glint.** GPUI 0.3 has no radial gradient, so the Atlas's stop
//!   from `0x85` at the glint's centre to nothing at r = 15 is laid as
//!   [`GLINT_RINGS`] concentric discs ([`glint_radius`], [`glint_alpha`])
//!   whose cumulative alpha follows that stop, clipped to the plate's outline
//!   as the issue asks.
//! - **Fold.** The folded tab keeps the shared 148 × 32 geometry with the
//!   Atlas `.folio.mini` 5 px corners (which `.folio.t28` does not override)
//!   and draws the 28-unit mini canvas in the 26 px art box the initials, host,
//!   ordinal and code follow.

use std::sync::OnceLock;
use std::time::Instant;

use spaceport_settings::contrast::ink_on_chrome;
use spaceport_settings::{ColorMode, Theme, Tint};

use super::display::{Density, Metrics};
use super::measure::Rect;
use super::palette::{self, Field, Reading, Wash};

/// The painted plate — the speckle field, the repair network, the glint and the
/// folded tab's cracks — lives beside this file in `paint.rs`, so the model
/// here holds no GPUI type.
mod paint;

pub(crate) use paint::body;

/// The treatment ID Gold Seam draws (PRD §54).
pub(crate) const TREATMENT: u8 = 29;

/// The size the project line is shaped at, against the body's `text_size`:
/// the Atlas draws the mono `proj` line at 15 px (`mono(proj, 23, 85, 15, L,
/// 182)`), the body's own baseline.
pub(crate) const PROJECT_SCALE: f32 = 1.;

/// The Atlas host's 53 px against the 15 px mono line, [`HOST_SCALE`] times the
/// body: `type(host, 21, 60, 53, 'Pen', F, 190)`.
pub(crate) const HOST_SIZE: f32 = 53.;
pub(crate) const LINE_SIZE: f32 = 15.;
pub(crate) const HOST_SCALE: f32 = HOST_SIZE / LINE_SIZE;

/// The room the text column takes from the plate's leading edge: the Atlas
/// sets the host at x = 21 (`type(host, 21, 60, 53, 'Pen', F, 190)`).
pub(crate) const TEXT_LEAD: f32 = 21.;

/// The two units the Atlas steps the project line in from the host's origin:
/// `mono(proj, 23, 85, 15, L, 182)` against `type(host, 21, …)`.
pub(crate) const LINE_LEAD: f32 = 2.;

/// The Atlas project line's 182 px maximum (`mono(proj, 23, 85, 15, L, 182)`),
/// which is the shared project room.
pub(crate) const NAME_MAX: f32 = 182.;

/// The Atlas host's 190 px maximum (`type(host, 21, 60, 53, 'Pen', F, 190)`).
pub(crate) const HOST_MAX_WIDTH: f32 = 190.;

/// The room the expanded plate keeps clear at its trailing edge: 368 − 21 −
/// 182, so the project and ordinal line share the Atlas 182-unit column.
pub(crate) const TEXT_TRAIL: f32 = PLATE_WIDTH - TEXT_LEAD - NAME_MAX;

/// The three spaces the Atlas's `proj = name + '   #' + num` puts between the
/// project and the ordinal.
pub(crate) const SEPARATOR: &str = "   ";

/// The gap between the host line and the project line: the Atlas baselines are
/// 25 px apart (60 to 85) and the lower line's box is [`LINE_SIZE`] tall, so
/// the shared 10 px line gap falls out of them.
pub(crate) const BASELINE_SPAN: f32 = 85. - 60.;
pub(crate) const LINE_GAP: f32 = BASELINE_SPAN - LINE_SIZE;

/// The padding the expanded plate keeps above and below its two lines when it
/// grows, so a plate grown for larger text never clips them (AX-02).
pub(crate) const V_PAD: f32 = 12.;

/// The plate's 1 px edge, which the plate layer strokes inside the clipped
/// outline instead of the badge's own border.
pub(crate) const BORDER: f32 = 1.;

/// Gold Seam's expanded plate: 368 × 104 clipped by the Atlas
/// `.folio.t28:not(.mini)` polygon, a 10 px line gap and no mark beside the
/// text, because the repairs and the glint are the plate's own canvas
/// (PRD §54). The width is fixed, so the narrowest and widest plates are one.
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

/// Gold Seam's folded tab: 32 px tall, the Atlas `.folio.mini` 5 px corners
/// (which `.folio.t28` does not override), with the 28 × 28 mini canvas drawn
/// in the 26 px art box that leads the initials, host, ordinal and code.
pub(crate) const TAB: Metrics = Metrics {
    corners_bottom_right: 5.,
    corners_left: 5.,
    corners_right: 5.,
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
/// (Atlas `W = mini ? 28 : info[4]`), so one unit is one logical pixel.
pub(crate) const PLATE_WIDTH: f32 = 368.;
pub(crate) const PLATE_HEIGHT: f32 = 104.;
pub(crate) const CANVAS_WIDTH: f32 = PLATE_WIDTH;
pub(crate) const CANVAS_HEIGHT: f32 = PLATE_HEIGHT;

/// The Atlas's 28 × 28 mini canvas for the volume studies (`W = mini ? 28 : …`).
pub(crate) const MINI_BOX: f32 = 28.;

/// The `.folio.t28:not(.mini)` clip-path `polygon(0 16%, 9% 0, 100% 0, 100%
/// 86%, 93% 100%, 0 100%)`: the top-left corner cut 16% down and 9% across and
/// the bottom-right corner cut 14% up and 7% in.
pub(crate) const LEADING_CUT: f32 = 0.16;
pub(crate) const TOP_CUT: f32 = 0.09;
pub(crate) const TRAILING_CUT: f32 = 0.86;
pub(crate) const BOTTOM_CUT: f32 = 0.93;

/// The 63 glaze speckles `D` places (`disk(rand()*W, rand()*H, 2 + rand()*32,
/// F+'04')`), the ink at `0x04`.
pub(crate) const GLAZE_COUNT: usize = 63;
pub(crate) const GLAZE_MIN_RADIUS: f32 = 2.;
pub(crate) const GLAZE_RADIUS_SPAN: f32 = 32.;
pub(crate) const GLAZE_ALPHA: u32 = 0x04;

/// How many points a disc is sampled into.
pub(crate) const CIRCLE_SAMPLES: usize = 64;

/// The main repairs: `F + 2` trees from `(298, 56)` to `(298 + 70·cos a,
/// 56 + 72·sin a)`, `4` subdivisions deep and `2 + 0.73C` wide.
pub(crate) const BRANCH_BASE: usize = 2;
pub(crate) const REPAIR_ORIGIN: (f32, f32) = (298., 56.);
pub(crate) const REPAIR_REACH_X: f32 = 70.;
pub(crate) const REPAIR_REACH_Y: f32 = 72.;
pub(crate) const REPAIR_LEVEL: u8 = 4;
pub(crate) const REPAIR_WIDTH_BASE: f32 = 2.;
pub(crate) const REPAIR_WIDTH_STEP: f32 = 0.73;
pub(crate) const BRANCH_ANGLE_FORM: f32 = 0.31;
pub(crate) const BRANCH_ANGLE_CUT: f32 = 0.48;

/// The midpoint's jitter: `rand()*6 − 3` across and `rand()*9 − 4` down. The
/// issue states ±4.5 down; the Atlas branch draws `9·r − 4` and is the design
/// source of truth.
pub(crate) const MIDPOINT_SPAN_X: f32 = 6.;
pub(crate) const MIDPOINT_JITTER_X: f32 = 3.;
pub(crate) const MIDPOINT_SPAN_Y: f32 = 9.;
pub(crate) const MIDPOINT_JITTER_Y: f32 = 4.;

/// One stray boundary repair of the Atlas's drawing order: its origin, its tip,
/// its subdivision depth and its stroke width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Boundary {
    /// Where the repair starts.
    pub(crate) from: (f32, f32),
    /// Where it ends.
    pub(crate) to: (f32, f32),
    /// How many times the midpoint recursion halves it.
    pub(crate) level: u8,
    /// The width every leaf is stroked at.
    pub(crate) width: f32,
}

/// The three stray boundary repairs the Atlas draws after the main repairs:
/// `seam(250, 85, 388, 31, 5, 2.3)`, `seam(182, 110, 259, 79, 4, 1.4)` and
/// `seam(−1, 10, 86, −2, 3, 1.8)`.
pub(crate) const BOUNDARY: [Boundary; 3] = [
    Boundary {
        from: (250., 85.),
        to: (388., 31.),
        level: 5,
        width: 2.3,
    },
    Boundary {
        from: (182., 110.),
        to: (259., 79.),
        level: 4,
        width: 1.4,
    },
    Boundary {
        from: (-1., 10.),
        to: (86., -2.),
        level: 3,
        width: 1.8,
    },
];

/// One stroke segment in whatever coordinates its caller already holds: two
/// endpoints.
pub(crate) type Segment = ((f32, f32), (f32, f32));

/// The leaves one depth-`level` repair reaches: `2^level`.
pub(crate) const REPAIR_LEAVES: usize = 1 << REPAIR_LEVEL;

/// The leaves the three boundary repairs reach: `2^5 + 2^4 + 2^3`.
#[cfg(test)]
pub(crate) const BOUNDARY_LEAVES: usize = 32 + 16 + 8;

/// The folded tab's cracks: `F + 2` of the polyline `(0, 0), (4, −4), (6, −1),
/// (14, −4)` turned about `(14, 14)`, stroked `[2, 3.4, 1.4, 4][C]` wide.
pub(crate) const TAB_CENTRE: (f32, f32) = (14., 14.);
pub(crate) const TAB_CRACK: [(f32, f32); 4] = [(0., 0.), (4., -4.), (6., -1.), (14., -4.)];
pub(crate) const TAB_WIDTHS: [f32; 4] = [2., 3.4, 1.4, 4.];

/// The clipped glint on the long boundary diagonal: `x = 254 + (19t mod 124)`
/// and `y = 84 − (x − 250)·0.39`, radius 15, `0x85` at its centre.
pub(crate) const GLINT_SPEED: f64 = 19.;
pub(crate) const GLINT_SPAN: f64 = 124.;
pub(crate) const GLINT_X_BASE: f32 = 254.;
pub(crate) const GLINT_DIAGONAL_X: f32 = 250.;
pub(crate) const GLINT_Y_BASE: f32 = 84.;
pub(crate) const GLINT_SLOPE: f32 = 0.39;
pub(crate) const GLINT_RADIUS: f32 = 15.;
pub(crate) const GLINT_PEAK_ALPHA: u32 = 0x85;

/// How many concentric discs stand in for the glint's radial gradient.
pub(crate) const GLINT_RINGS: usize = 12;

/// The Park-Miller generator the Atlas `seed(n)` runs: `n × 16807 mod 2^31 − 1`
/// and `(n − 1) / (2^31 − 2)`.
pub(crate) const GENERATOR_MULTIPLIER: u64 = 16_807;
pub(crate) const GENERATOR_MODULUS: u64 = 2_147_483_647;
pub(crate) const GENERATOR_SPAN: f64 = 2_147_483_646.;

/// The Atlas's volume study palette for `k = 28`, in the table's order: paper,
/// ink, a, b and y (`'163531 fff7de ffd370 c1ede5 bb8948'`).
pub(crate) const STUDY_PAPER: u32 = 0x0016_3531;
pub(crate) const STUDY_INK: u32 = 0x00FF_F7DE;
pub(crate) const STUDY_A: u32 = 0x00FF_D370;
#[cfg(test)]
pub(crate) const STUDY_B: u32 = 0x00C1_EDE5;
/// The fifth stop the Atlas volume model derives; this branch paints no `y`
/// stop, so only the model proof reads it.
#[cfg(test)]
pub(crate) const STUDY_Y: u32 = 0x00BB_8948;

/// How far the session's dye mixes into the dark study's stock and ink (Atlas
/// `volumeInk` for `k = 28` on its dark stock: paper `mix(paper, dye, .28)`,
/// ink `mix(ink, dye, .11)`).
pub(crate) const PAPER_DYE_SHARE: f32 = 0.28;
pub(crate) const INK_DYE_SHARE: f32 = 0.11;
/// How far the soft ink mixes the dye toward white (Atlas `p.b`).
pub(crate) const SOFT_SHARE: f32 = 0.52;
/// How far the session's inks mix into the study's stops (Atlas `volumeInk` on
/// the dark stock: `a = mix(soft, a, .14)`, `b = mix(dye, b, .22)`,
/// `y = mix(other, y, .45)`).
pub(crate) const A_SHARE: f32 = 0.14;
#[cfg(test)]
pub(crate) const B_SHARE: f32 = 0.22;
#[cfg(test)]
pub(crate) const Y_SHARE: f32 = 0.45;
/// The Atlas theme-nudge list is `[15, 16, 20, 24, 30]`; `k = 28` is not in it,
/// so the stock stays the same in both interface themes.
#[cfg(test)]
pub(crate) const THEME_NUDGE_LIST: [u8; 5] = [15, 16, 20, 24, 30];

/// The drawing operations one expanded plate paints, at most: the 63 glaze
/// speckles, the `F + 2` main repairs' leaves, the three boundary repairs'
/// leaves and the glint's discs. A repair is stroked as one path, so the window
/// sees fewer paths than this count; it is an explicit bounded proxy, not a
/// frame time — the native frame and GPU cost stays owed on #1384.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize = GLAZE_COUNT
    + (BRANCH_BASE + FORM_LAST as usize) * REPAIR_LEAVES
    + BOUNDARY_LEAVES
    + GLINT_RINGS;

/// The last form and cut index the sheet draws: five forms and four cuts.
pub(crate) const FORM_LAST: u8 = 4;
pub(crate) const CUT_LAST: u8 = 3;

/// How many draw operations one plate paints for `density`: every form and cut
/// paints the 63 speckles, its repairs' leaves and the glint; the folded tab
/// paints its `F + 2` cracks. A bounded proxy, never a timing.
#[cfg(test)]
pub(crate) fn primitive_count(form: u8, cut: u8, density: Density) -> usize {
    let _ = clamped_cut(cut);
    match density {
        Density::Expanded => {
            GLAZE_COUNT + branch_count(form) * REPAIR_LEAVES + BOUNDARY_LEAVES + GLINT_RINGS
        }
        Density::Tab => branch_count(form),
    }
}

/// `F`'s clamped index: past the sheet's five forms the first is read.
pub(crate) fn clamped_form(form: u8) -> u8 {
    if form <= FORM_LAST { form } else { 0 }
}

/// `C`'s clamped index: past the sheet's four cuts the first is read.
pub(crate) fn clamped_cut(cut: u8) -> u8 {
    if cut <= CUT_LAST { cut } else { 0 }
}

/// The host's shape size at `text_size`: the Atlas draws the host at 53 px
/// against its 15 px mono line, [`HOST_SCALE`] times the body.
pub(crate) fn host_size(text_size: f32) -> f32 {
    text_size * HOST_SCALE
}

/// How many repairs the `F` main branches reach: `F + 2`.
pub(crate) fn branch_count(form: u8) -> usize {
    BRANCH_BASE + usize::from(clamped_form(form))
}

/// The starting angle of branch `index`: `i·2π/(F + 2) + 0.31F + 0.48C`.
pub(crate) fn branch_angle(form: u8, cut: u8, index: usize) -> f32 {
    let form = clamped_form(form);
    let turn = std::f32::consts::TAU / branch_count(form) as f32;
    index as f32 * turn
        + f32::from(form) * BRANCH_ANGLE_FORM
        + f32::from(clamped_cut(cut)) * BRANCH_ANGLE_CUT
}

/// Where branch `index` ends: `(298 + 70·cos a, 56 + 72·sin a)`.
pub(crate) fn branch_tip(form: u8, cut: u8, index: usize) -> (f32, f32) {
    let angle = branch_angle(form, cut, index);
    (
        REPAIR_ORIGIN.0 + REPAIR_REACH_X * angle.cos(),
        REPAIR_ORIGIN.1 + REPAIR_REACH_Y * angle.sin(),
    )
}

/// The stroke width of the main repairs: `2 + 0.73C`.
pub(crate) fn repair_width(cut: u8) -> f32 {
    REPAIR_WIDTH_BASE + REPAIR_WIDTH_STEP * f32::from(clamped_cut(cut))
}

/// The plate's clip-path outline in the plate's own pixels: `polygon(0 16%, 9%
/// 0, 100% 0, 100% 86%, 93% 100%, 0 100%)`.
pub(crate) fn plate_outline(width: f32, height: f32) -> [(f32, f32); 6] {
    [
        (0., height * LEADING_CUT),
        (width * TOP_CUT, 0.),
        (width, 0.),
        (width, height * TRAILING_CUT),
        (width * BOTTOM_CUT, height),
        (0., height),
    ]
}

/// One fixed glaze speckle on the plate, in the plate's own units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Speckle {
    /// The radius, from [`GLAZE_MIN_RADIUS`] up to 34.
    pub(crate) r: f32,
    /// The centre across the plate.
    pub(crate) x: f32,
    /// The centre down the plate.
    pub(crate) y: f32,
}

/// One leaf of a repair: the straight segment the Atlas `seam` reaches at depth
/// zero, in the plate's own units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Leaf {
    /// Where the leaf starts.
    pub(crate) from: (f32, f32),
    /// Where it ends.
    pub(crate) to: (f32, f32),
}

/// One repair tree: its origin and tip, its subdivision depth, its stroke width
/// and the leaves the stream founds beneath it in painting order.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Repair {
    /// Where the repair starts.
    pub(crate) from: (f32, f32),
    /// Where it ends.
    pub(crate) to: (f32, f32),
    /// How many times the midpoint recursion halves it.
    pub(crate) level: u8,
    /// The width every leaf is stroked at.
    pub(crate) width: f32,
    /// The leaves, leading half first.
    pub(crate) leaves: Vec<Leaf>,
}

/// The whole fracture network: the glaze speckles first, then the repairs in the
/// Atlas's painting order.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Fracture {
    /// The 63 glaze speckles.
    pub(crate) speckles: Vec<Speckle>,
    /// The `F + 2` main repairs and the three boundary repairs.
    pub(crate) repairs: Vec<Repair>,
}

/// One Park-Miller sample from the running state, as the Atlas `seed()` draws
/// it: `n = n × 16807 mod 2^31 − 1`, `(n − 1) / (2^31 − 2)`.
fn sample(state: &mut u64) -> f32 {
    *state = (*state * GENERATOR_MULTIPLIER) % GENERATOR_MODULUS;
    ((*state as f64 - 1.) / GENERATOR_SPAN).clamp(0., 1.) as f32
}

/// One Atlas `seam`: at depth zero it leaves the segment `from → to`, and
/// otherwise it halves the segment through the stream's jittered midpoint and
/// recurses on the leading half first.
fn seam(state: &mut u64, from: (f32, f32), to: (f32, f32), level: u8, leaves: &mut Vec<Leaf>) {
    if level == 0 {
        leaves.push(Leaf { from, to });
        return;
    }
    let mid = (
        (from.0 + to.0) / 2. + sample(state) * MIDPOINT_SPAN_X - MIDPOINT_JITTER_X,
        (from.1 + to.1) / 2. + sample(state) * MIDPOINT_SPAN_Y - MIDPOINT_JITTER_Y,
    );
    seam(state, from, mid, level - 1, leaves);
    seam(state, mid, to, level - 1, leaves);
}

/// The whole fracture network for `form`, `cut` and the detail seed `detail`:
/// the 63 speckles the stream places, then the `F + 2` main repairs, then the
/// three boundary repairs. One stream runs through all of them in the Atlas's
/// painting order, and the result depends on nothing else, so a repaint, a
/// resize or a clock tick draws the same cracks (PRD §54).
pub(crate) fn fractures(form: u8, cut: u8, detail: u32) -> Fracture {
    let mut state = u64::from(detail);
    let mut speckles = Vec::with_capacity(GLAZE_COUNT);
    for _ in 0..GLAZE_COUNT {
        let x = sample(&mut state) * PLATE_WIDTH;
        let y = sample(&mut state) * PLATE_HEIGHT;
        let r = GLAZE_MIN_RADIUS + sample(&mut state) * GLAZE_RADIUS_SPAN;
        speckles.push(Speckle { r, x, y });
    }
    let width = repair_width(cut);
    let mut repairs = Vec::with_capacity(branch_count(form) + BOUNDARY.len());
    for index in 0..branch_count(form) {
        let to = branch_tip(form, cut, index);
        let mut leaves = Vec::with_capacity(REPAIR_LEAVES);
        seam(&mut state, REPAIR_ORIGIN, to, REPAIR_LEVEL, &mut leaves);
        repairs.push(Repair {
            from: REPAIR_ORIGIN,
            to,
            level: REPAIR_LEVEL,
            width,
            leaves,
        });
    }
    for repair in &BOUNDARY {
        let mut leaves = Vec::new();
        seam(
            &mut state,
            repair.from,
            repair.to,
            repair.level,
            &mut leaves,
        );
        repairs.push(Repair {
            from: repair.from,
            to: repair.to,
            level: repair.level,
            width: repair.width,
            leaves,
        });
    }
    Fracture { speckles, repairs }
}

/// One crack of the folded tab: the Atlas mini polyline turned about the centre
/// `(14, 14)` by its branch angle, in the 28-unit mini canvas.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Crack {
    /// The rotation the branch angle gives it.
    pub(crate) angle: f32,
    /// The four turned points.
    pub(crate) points: [(f32, f32); 4],
    /// The width it is stroked at: `[2, 3.4, 1.4, 4][C]`.
    pub(crate) width: f32,
}

/// The folded tab's `F + 2` cracks at `C`'s angle step and width (Atlas mini
/// `ix === 13`): each the polyline `(0, 0), (4, −4), (6, −1), (14, −4)` turned
/// about `(14, 14)`.
pub(crate) fn tab_cracks(form: u8, cut: u8) -> Vec<Crack> {
    let width = TAB_WIDTHS[usize::from(clamped_cut(cut))];
    (0..branch_count(form))
        .map(|index| {
            let angle = branch_angle(form, cut, index);
            let (sin, cos) = (angle.sin(), angle.cos());
            let points = TAB_CRACK.map(|(x, y)| {
                (
                    TAB_CENTRE.0 + x * cos - y * sin,
                    TAB_CENTRE.1 + x * sin + y * cos,
                )
            });
            Crack {
                angle,
                points,
                width,
            }
        })
        .collect()
}

/// When this process first drew a Gold Seam plate: one clock across every
/// window and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The glint's elapsed seconds now: zero where the plate may not animate
/// (ID-05, MT-02) or on the folded tab, which draws no glint and never reads a
/// clock.
pub(crate) fn clock(animates: bool, density: Density) -> f64 {
    if !animates || density != Density::Expanded {
        return 0.;
    }
    crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64()
}

/// Where the glint's centre stands at `elapsed` seconds: `x = 254 + (19t mod
/// 124)` and `y = 84 − (x − 250)·0.39`, the Atlas `animate` along the long
/// boundary diagonal. The swing is reduced in `f64` before the cast, so a
/// window open for weeks keeps its place.
pub(crate) fn glint_centre(elapsed: f64) -> (f32, f32) {
    let x = GLINT_X_BASE + (elapsed * GLINT_SPEED).rem_euclid(GLINT_SPAN) as f32;
    (x, GLINT_Y_BASE - (x - GLINT_DIAGONAL_X) * GLINT_SLOPE)
}

/// The radius of the `index` — th concentric disc of the glint, outermost
/// first: `15·(12 − i)/12`.
pub(crate) fn glint_radius(index: usize) -> f32 {
    let i = index.min(GLINT_RINGS - 1) as f32;
    GLINT_RADIUS * (GLINT_RINGS as f32 - i) / GLINT_RINGS as f32
}

/// The alpha the `index` — th disc paints, outermost first, so that the discs
/// painted so far reach `0x85·(i + 1)/12` of the Atlas radial stop: GPUI 0.3
/// has no radial gradient, and compositing the 12 discs from the rim inward
/// keeps the glow within four steps of `0x85` all the way out.
pub(crate) fn glint_alpha(index: usize) -> u32 {
    let rings = GLINT_RINGS as f32;
    let peak = f32::from(GLINT_PEAK_ALPHA as u16);
    let i = index.min(GLINT_RINGS - 1) as f32;
    let before = 1. - peak * i / rings / 255.;
    let after = 1. - peak * (i + 1.) / rings / 255.;
    ((1. - after / before) * 255.).round().clamp(0., 255.) as u32
}

/// A full circle of `radius` about `centre`, sampled [`CIRCLE_SAMPLES`] times
/// from angle zero, in the plate's canvas.
pub(crate) fn circle_points(centre: (f32, f32), radius: f32) -> Vec<(f32, f32)> {
    (0..CIRCLE_SAMPLES)
        .map(|step| {
            let turn = std::f32::consts::TAU * step as f32 / CIRCLE_SAMPLES as f32;
            (
                centre.0 + radius * turn.cos(),
                centre.1 + radius * turn.sin(),
            )
        })
        .collect()
}

/// The signed area of a polygon: positive when its vertices run clockwise in
/// screen coordinates (y down).
fn signed_area(points: &[(f32, f32)]) -> f32 {
    let mut sum = 0.;
    for index in 0..points.len() {
        let a = points[index];
        let b = points[(index + 1) % points.len()];
        sum += a.0 * b.1 - b.0 * a.1;
    }
    sum / 2.
}

/// Where the segment `p → q` crosses the line `a → b`.
fn crossing(p: (f32, f32), q: (f32, f32), a: (f32, f32), b: (f32, f32)) -> (f32, f32) {
    let (x1, y1, x2, y2) = (p.0, p.1, q.0, q.1);
    let (x3, y3, x4, y4) = (a.0, a.1, b.0, b.1);
    let denominator = (x1 - x2) * (y3 - y4) - (y1 - y2) * (x3 - x4);
    if denominator.abs() < 1e-9 {
        return q;
    }
    let first = x1 * y2 - y1 * x2;
    let second = x3 * y4 - y3 * x4;
    (
        (first * (x3 - x4) - (x1 - x2) * second) / denominator,
        (first * (y3 - y4) - (y1 - y2) * second) / denominator,
    )
}

/// `subject` clipped to the convex polygon `clip` (Sutherland–Hodgman), so a
/// speckle, a glint disc or any other filled shape stays inside the plate's
/// `.folio.t28:not(.mini)` outline as the CSS clip-path keeps it.
pub(crate) fn clip_convex(subject: &[(f32, f32)], clip: &[(f32, f32)]) -> Vec<(f32, f32)> {
    if subject.len() < 3 || clip.len() < 3 {
        return Vec::new();
    }
    let mut clip = clip.to_vec();
    if signed_area(&clip) < 0. {
        clip.reverse();
    }
    let mut output = subject.to_vec();
    for index in 0..clip.len() {
        if output.is_empty() {
            break;
        }
        let a = clip[index];
        let b = clip[(index + 1) % clip.len()];
        // Clockwise in screen coordinates (y down): the interior lies where
        // this cross product is positive.
        let inside = |point: (f32, f32)| {
            (b.0 - a.0) * (point.1 - a.1) - (b.1 - a.1) * (point.0 - a.0) >= -1e-4
        };
        let mut next: Vec<(f32, f32)> = Vec::with_capacity(output.len() + 2);
        for current in 0..output.len() {
            let point = output[current];
            let previous = output[(current + output.len() - 1) % output.len()];
            match (inside(point), inside(previous)) {
                (true, true) => next.push(point),
                (true, false) => {
                    next.push(crossing(previous, point, a, b));
                    next.push(point);
                }
                (false, true) => next.push(crossing(previous, point, a, b)),
                (false, false) => {}
            }
        }
        output = next;
    }
    output
}

/// The segment `from → to` clipped to the convex polygon `clip`, half a plane
/// at a time: the part inside, or `None` when the segment never enters it. A
/// seam the Atlas draws out to the plate's edge, or the glint's own reach past
/// it, stops at the `.folio.t28:not(.mini)` outline as the CSS clip-path cuts
/// it.
pub(crate) fn clip_segment(
    from: (f32, f32),
    to: (f32, f32),
    clip: &[(f32, f32)],
) -> Option<((f32, f32), (f32, f32))> {
    if clip.len() < 3 {
        return None;
    }
    let mut clip = clip.to_vec();
    if signed_area(&clip) < 0. {
        clip.reverse();
    }
    let (mut low, mut high) = (0_f32, 1_f32);
    for index in 0..clip.len() {
        let a = clip[index];
        let b = clip[(index + 1) % clip.len()];
        let side =
            |point: (f32, f32)| (b.0 - a.0) * (point.1 - a.1) - (b.1 - a.1) * (point.0 - a.0);
        let (start, end) = (side(from), side(to));
        if start < 0. && end < 0. {
            return None;
        }
        if start < 0. {
            low = low.max(start / (start - end));
        } else if end < 0. {
            high = high.min(start / (start - end));
        }
        if low >= high {
            return None;
        }
    }
    let point = |t: f32| (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
    Some((point(low), point(high)))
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
/// Atlas ink stop leaves no hue in a monochrome plate.
pub(crate) fn mode_stop(colour: u32, mode: ColorMode, hue: u32) -> u32 {
    match mode {
        ColorMode::Full => colour,
        ColorMode::Monochrome => palette::neutral(colour),
        ColorMode::Tinted => palette::tinted(colour, hue),
    }
}

/// The soft ink: the dye mixed 52% toward white, the Atlas `p.b`.
pub(crate) fn soft(reading: Reading) -> u32 {
    palette::blend(reading.mark, 0xffffff, SOFT_SHARE)
}

/// The study's dark paper for `dye` before AX-02's contrast pass:
/// `mix(#163531, dye, .28)`. The Atlas's theme nudge covers `k` in
/// `[15, 16, 20, 24, 30]`, so neither theme moves this study's stock.
pub(crate) fn paper(dye: u32) -> u32 {
    palette::blend(STUDY_PAPER, dye, PAPER_DYE_SHARE)
}

/// The plate's stock for a session's wash, before AX-02's contrast pass: the
/// Atlas `volumeInk` for `k = 28` stands on its own dark paper in Full colour
/// (`mix(#163531, dye, .28)`, nudged by neither theme), and keeps the shared
/// model's mapped deep ground in Mono and Tinted. The stock field is the plate
/// itself: the speckles, the repairs and the glint stand on it.
pub(crate) fn stock(wash: Wash, mode: ColorMode, field: Field) -> Wash {
    let ground = match (field, mode) {
        (Field::Deep, ColorMode::Full) => paper(wash.mark),
        _ => wash.ground,
    };
    Wash {
        ground,
        stock: ground,
        ..wash
    }
}

/// The study's ink `F`: `mix(#fff7de, dye, .11)`, with the fixed stop mapped
/// into `mode`'s ramp before mixing.
pub(crate) fn ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(mode_stop(STUDY_INK, mode, hue), reading.mark, INK_DYE_SHARE)
}

/// The dyed repair accent `A`: `mix(soft, #ffd370, .14)`, with the fixed stop
/// mapped into `mode`'s ramp before mixing.
pub(crate) fn repair_dye(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(soft(reading), mode_stop(STUDY_A, mode, hue), A_SHARE)
}

/// The Atlas companion `B` the volume model derives despite Gold Seam painting
/// no `b` stop: `mix(dye, #c1ede5, .22)` on the dark stock.
#[cfg(test)]
pub(crate) fn companion_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(reading.mark, mode_stop(STUDY_B, mode, hue), B_SHARE)
}

/// The Atlas third ink `Y` the volume model derives despite Gold Seam painting
/// no `y` stop: `mix(second ink, #bb8948, .45)`.
#[cfg(test)]
pub(crate) fn accent_y(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(reading.contour, mode_stop(STUDY_Y, mode, hue), Y_SHARE)
}

/// The light ink `L`: on the dark stock it is the study's ink `F`, which the
/// glaze speckles take at `0x04` and the glint at `0x85`.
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

/// `colour` held to [`GRAPHIC_CONTRAST`](palette::GRAPHIC_CONTRAST) over the
/// plate `reading` paints: AX-02 moves a stop only as far as the floor needs.
pub(crate) fn held(colour: u32, reading: Reading, target: f32) -> u32 {
    ink_on_chrome(colour, [reading.ground; 3], target)
}

/// The painted repair ink: the dyed gold the seams and the folded tab's cracks
/// stroke, held to the graphic floor over the dark plate.
pub(crate) fn repair_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(
        repair_dye(reading, mode, hue),
        reading,
        palette::GRAPHIC_CONTRAST,
    )
}

/// The painted light ink: the study's ink the 63 glaze speckles and the glint
/// take, held to the graphic floor over the dark plate before their alphas
/// make them decoration.
pub(crate) fn light_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(
        light(reading, mode, hue),
        reading,
        palette::GRAPHIC_CONTRAST,
    )
}

/// Whether the study stock is the dark branch of `volumeInk`: Gold Seam's
/// `#163531` is a dark stock (`luminance(#163531) < .32`), so `dark` is true
/// and the field is [`Field::Deep`] in both themes.
#[cfg(test)]
pub(crate) fn study_is_dark() -> bool {
    spaceport_settings::contrast::luminance(STUDY_PAPER) < 0.32
}

/// Where one plate's sheet stands: the canvas origin and one sheet unit.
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
    /// The expanded plate's frame: the plate's own 368 × 104 canvas at one unit
    /// per plate pixel, centred vertically when a plate has grown for larger
    /// text (AX-02).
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

    /// A point of the sheet's canvas in the window's pixels.
    pub(crate) fn point(&self, x: f32, y: f32) -> (f32, f32) {
        (self.x + x * self.u, self.y + y * self.u)
    }
}

/// The expanded plate's art box: the clipped `.folio.t28` plate is the badge's
/// own shape, so the canvas covers the whole measured plate as Broadside's
/// clipped plate does.
pub(crate) fn art_box(rect: Rect) -> Rect {
    rect
}

/// The art box in the folded tab: the 26 px mini canvas box at the tab's
/// leading inset, on the physical left in every locale (PRD §54).
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}
