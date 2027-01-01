// ABOUTME: Raster Rush's art (Atlas volumeArt ix = 19, treatment 35): the 404 × 117 demoscene plate, its sunset, striped sun, star field, ridge, grid and chrome host.
// ABOUTME: Data and plain geometry: the Atlas volume study, the seeded star stream, the sun and slits, the terrain ridge, the grid, the chrome host and the inks.

//! Treatment 35, Raster Rush (D3.35, issue #1999, PRD §60): a 404 × 117 px
//! plate with 5 px corners (Atlas `.folio.t34 { border-radius: 5px }`), one of
//! the volume studies the Atlas draws in its own canvas at the plate's own size
//! (`volumeArt`, `volume[19]`, `k = 34`, `ix = 19`, so the canvas is 404 × 117
//! with no stretch). The issue's arithmetic `ix = k − 15` gives 19 and its
//! `k = 34` is `volume[19]`, so unlike Breakwater and Fair Isle the card is not
//! off by one; the Atlas branch and table remain the design's source of truth.
//!
//! The expanded plate follows that branch in the Atlas's painting order:
//!
//! - the **dyed sunset**: a vertical sky gradient over y 0..85 with stops `P`,
//!   `P`, `B` at alpha `0x99` and `A` at thirds; the Atlas's `P` is the plate's
//!   `paper`, `B` the companion `mix(dye, #63e6ff, .22)` and `A` the accent
//!   `mix(soft, #ff4b96, .14)`;
//! - the **striped sun**: `disk(324, 58, 47, gradient(0, 12, 0, 94, Y, A))`
//!   clipped to `(265, 5, 110, 80)` with `1 + F` paper slits
//!   `box(-53, −32 + 9i, 103, 4 + .32i)` turned about `(324, 54)` by `C·π/4`.
//!   The slit ink is the sky ground `P`, as the issue asks;
//! - the **fixed star field**: 55 `disk(rand()·W, rand()·63, rand()·.94,
//!   F+'bb')` stars from the Park-Miller stream `D` seeds, each draw advancing
//!   the stream once for x, once for y and once for the radius;
//! - the **silhouette ridge**: the Atlas `terrain(217, 0, 190, 100, .73, 2, F,
//!   P)`, a paper polygon sampled at each integer x from 217 to 407 and closed
//!   down to y = 100;
//! - the **perspective grid** below y = 83: the plain paper strip
//!   `box(0, 83, W, 34, P)` and the 19 static lines
//!   `ln(201 + 18i, 83, 201 + 62i, 117, B+'a4', .8)` for `i = −9..9`;
//! - the **chrome host**: the host uppercased and set at 65 px with the Atlas
//!   `transform(1, 0, −.19, 1, 10, 0)` under `at(18, 0)`, a paper shadow pass
//!   at `(3, 63)` and a chrome pass at `(0, 60)` whose seven-stop vertical
//!   gradient over y 8..61 reads `B, F, F, B, P, A, F`; and
//! - the **plain lower strip**: `box(12, 65, 204, 21, P)` over the host's
//!   descenders and the 14 px mono project line `mono(proj, 17, 80, 14, F)`.
//!
//! `F` sets the slit count `1 + F`, the terrain's offset and the chrome host
//! text; `C` turns the slits about `(324, 54)` by `C·π/4`; `D` seeds the 55
//! stars. The Atlas `proj` string is `name + '   #' + num`; the app's display
//! list states the project, ordinal and code as separate `Role` parts, and the
//! expanded plate prints the project, the three-space separator and the
//! ordinal inside the plain strip, as Gold Seam and Afterimage print their
//! lower line. `Role::Host` stays the fitted oversized host painted in the
//! chrome canvas, and `Role::Code` stays in the display list for the accessible
//! wording and the folded tab's line.
//!
//! The folded tab is the Atlas 28 × 28 mini canvas scaled into the 26 px art
//! box: `disk(14, 14, 13, gradient(0, 1, 0, 27, Y, A))` and `1 + F` paper cuts
//! `box(-14, −8 + 4i, 28, 2.35)` turned about `(14, 14)` by `C·π/4`. It drops
//! the ridge, the flare and the grid, as the issue says, and never reads a
//! clock.
//!
//! Inks follow the Atlas `volumeInk` for `k = 34`: the row is `#160f37
//! #fff8fb #ff4b96 #63e6ff #ffc052` (paper, ink, a, b, y) with `dark = true`
//! because `luminance(#160f37) < .32`, so this is a dark study in both themes
//! and `light = ink` (`L = F`), `deep = paper` (`D = P`). In Full colour the
//! paper is `mix(#160f37, dye, .28)`, the ink `mix(#fff8fb, dye, .11)`, the
//! accent `mix(soft, #ff4b96, .14)`, the companion `mix(dye, #63e6ff, .22)`
//! and the third ink `mix(second ink, #ffc052, .45)`, with `soft =
//! mix(dye, white, .52)`. `k = 34` is not in the Atlas theme-nudge list
//! `[15, 16, 20, 24, 30]`, so no nudge applies. Mono and Tinted map each study
//! stop through [`mode_stop`] before the blends and keep the shared model's
//! mapped deep ground for the stock, as Flyback, Herbarium, Gold Seam and Fair
//! Isle do. The study is dark, so [`Field::Deep`] is its field.
//!
//! Motion: only the eight horizontal grid lines scroll and the lettering's
//! glint star twinkles, both under the Atlas `animate` function:
//!
//! - the horizontal lines sit at `y = 83 + 34·((j + .96t) mod 8 / 8)²` for
//!   `j = 0..8` in `B` at alpha `0xc4`, `.86` units wide, so they slide down
//!   the perspective strip at `.96` rows a second and wrap;
//! - the glint is `burst(245 + 4 sin t, 24, 4, 1.7, 7 + 4 sin 3t, F)`, an
//!   eight-vertex four-point star written in the ink `F`.
//!
//! A plate that may not animate (ID-05, MT-02) stands at `t = 0`, where the
//! glint sits at `(245, 24)` with inner radius 1.7 and outer radius 7, and the
//! folded tab never reads a clock.
//!
//! Deviations from the Atlas canvas, all recorded for review:
//!
//! - **AX-02 contrast floors.** The Atlas's `F`, `A`, `B` and `Y` can fall
//!   below the shared 3:1 graphic floor over the dyed paper, so [`light_ink`],
//!   [`dye_ink`], [`companion`] and [`sun_ink`] hold each stop to
//!   [`GRAPHIC_CONTRAST`](palette::GRAPHIC_CONTRAST) over the reading's ground
//!   before painting. The Atlas's translucent `B` sky stop, `B` grid lines and
//!   scrolling lines are composited over that ground and then held
//!   ([`sky_mid`], [`grid_ink`], [`scroll_ink`]) because they always stand on
//!   the paper; the 55 stars keep `F` at the Atlas's `0xbb` alpha as
//!   decoration. Text, muted, edge and dye floors come from the shared
//!   [`Reading`].
//! - **Gradients.** GPUI 0.3 offers two-stop linear gradients and no gradient
//!   fill for paths, so the four-stop sky is laid as a solid paper third and
//!   two linear-gradient thirds ([`sky_stops`]), the two-stop sun and tab sun
//!   are sampled into [`SUN_SAMPLES`] and [`TAB_SUN_SAMPLES`] wedges with the
//!   colour at each centroid height ([`disc_gradient_at`]), and the chrome
//!   host's seven-stop gradient is laid into [`CHROME_BANDS`] horizontal bands
//!   ([`chrome_bands`]) whose boundaries include every Atlas stop.
//! - **Host shear and chrome text.** GPUI 0.3 cannot skew shaped glyphs or
//!   fill them with a gradient, so the host is shaped once and painted once
//!   per chrome band under a horizontal content mask, each band shifting the
//!   glyphs by the shear's displacement at its mid height ([`host_point`]) and
//!   taking the chrome colour there; the paper shadow pass is drawn in the
//!   same bands and shift. The configured project face at
//!   [`HOST_SCALE`] stands in for the Atlas `'Os'` condensed display face, as
//!   Broadside uses it, and the host is fitted to [`HOST_MAX_WIDTH`] with the
//!   window's own shaping (AX-02).
//! - **Text path.** The Atlas sets the project line in its `Data` mono at
//!   14 px; the app draws the project in the configured project face at
//!   [`PROJECT_SCALE`] (the body size, semibold) and the separator and ordinal
//!   in the configured mono face through the shared role map, fitted and
//!   elided by the shared measure step rather than squashed by canvas
//!   `maxWidth`. The printed ordinal is the model's `#n`, not the Atlas
//!   `num2` zero-padded helper, as every treatment prints the model's wording.
//! - **Text room and vertical layout.** The 204 px plain strip at x = 12 leaves
//!   the project its 199 px room ([`TEXT_LEAD`] = 17, [`NAME_MAX`] = 199,
//!   [`TEXT_TRAIL`] = 188), and the project row is centred inside the strip.
//!   The host is fitted to the Atlas's 239 px maximum. At 200% text the plate
//!   grows with [`plate_height`] so the stretched sheet keeps the host's
//!   capitals and the project line inside (AX-02); the sheet's vertical units
//!   stretch with the plate, as Broadside's and Gridline's sheets do.
//! - **Stacking.** The project and ordinal are nodes above the canvas, so the
//!   scrolling grid lines and the glint never overprint the words.
//! - **Fold.** The folded tab keeps the shared 148 × 32 geometry, 5 px corners
//!   (the Atlas `.folio.mini` base radius, which `t34` does not override) and
//!   scales the 28-unit mini canvas into the 26 px art box, as the other
//!   volume studies do.

use std::sync::OnceLock;
use std::time::Instant;

use super::display::{Density, Metrics};
use super::measure::{Inputs, Rect};
use super::palette;

/// The painted plate — the sunset, sun, stars, ridge, grid, chrome host and
/// folded sun — lives beside this file in `paint.rs`, so the model here holds
/// no GPUI type.
mod inks;
mod paint;

pub(crate) use inks::*;
pub(crate) use paint::body;

/// The treatment ID Raster Rush draws (D3.35, issue #1999).
pub(crate) const TREATMENT: u8 = 35;

/// The size the project line is shaped at, against the body's `text_size`:
/// the Atlas draws the mono project line at 14 px, the body's own baseline.
pub(crate) const PROJECT_SCALE: f32 = 1.;

/// The Atlas host's 65 px against the 14 px project line, [`HOST_SCALE`] times
/// the body (`type(h, 0, 60, 65, 'Os', chrome, 239)`).
pub(crate) const HOST_SIZE: f32 = 65.;
pub(crate) const LINE_SIZE: f32 = 14.;
pub(crate) const HOST_SCALE: f32 = HOST_SIZE / LINE_SIZE;

/// The room the project line takes from the plate's leading edge: the Atlas
/// sets `mono(proj, 17, 80, 14, F)` at x = 17.
pub(crate) const TEXT_LEAD: f32 = 17.;

/// The Atlas's plain lower strip `box(12, 65, 204, 21, P)`: the project row's
/// protecting paper from x = 12 to x = 216.
pub(crate) const STRIP_LEFT: f32 = 12.;
pub(crate) const STRIP_TOP: f32 = 65.;
pub(crate) const STRIP_WIDTH: f32 = 204.;
pub(crate) const STRIP_HEIGHT: f32 = 21.;

/// The project line's room inside the strip: 216 − 17 = 199, the shared
/// project room.
pub(crate) const NAME_MAX: f32 = STRIP_LEFT + STRIP_WIDTH - TEXT_LEAD;

/// The room the expanded plate keeps clear at its trailing edge:
/// 404 − 17 − 199 = 188.
pub(crate) const TEXT_TRAIL: f32 = PLATE_WIDTH - TEXT_LEAD - NAME_MAX;

/// The three spaces the Atlas's `proj = name + '   #' + num` puts between the
/// project and the ordinal.
pub(crate) const SEPARATOR: &str = "   ";

/// The Atlas host's 239 px maximum (`type(..., 239)`), which the measure step
/// fits the oversized host to.
pub(crate) const HOST_MAX_WIDTH: f32 = 239.;

/// The padding the expanded plate keeps above and below its two lines when it
/// grows, so a plate grown for larger text never clips them (AX-02).
pub(crate) const V_PAD: f32 = 12.;

/// The top margin [`plate_height`] keeps above the host's capitals once the
/// plate grows, in logical pixels.
pub(crate) const HOST_PAD: f32 = 10.;

/// The share of the host's size its capitals rise above the baseline, which
/// [`plate_height`] keeps inside the stretched sheet.
pub(crate) const HOST_CAP: f32 = 0.75;

/// The plate's 1 px border, which insets the art canvas.
pub(crate) const BORDER: f32 = 1.;

/// Raster Rush's expanded plate: 404 × 117, 5 px corners
/// (`.folio.t34 { border-radius: 5px }`), a 6 px gap between the 65 px host's
/// foot at y = 60 and the 14 px project line's foot at y = 80, and no mark
/// beside the text, because the whole canvas is the plate's own art. The
/// width is fixed, so the narrowest and widest plates are one.
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: 5.,
    corners_left: 5.,
    corners_right: 5.,
    gap: 6.,
    height: PLATE_HEIGHT,
    inset: TEXT_LEAD,
    mark: 0.,
    mark_gap: 0.,
    narrowest: PLATE_WIDTH,
    width: PLATE_WIDTH,
    widest: PLATE_WIDTH,
};

/// Raster Rush's folded tab: 32 px tall, the Atlas `.folio.mini` 5 px corners
/// (which `.folio.t34` does not override), with the 28 × 28 mini canvas drawn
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
/// (Atlas `W = mini ? 28 : info[4]`, `info = [.., 404, 117]`), so one unit is
/// one logical pixel at the standard plate.
pub(crate) const PLATE_WIDTH: f32 = 404.;
pub(crate) const PLATE_HEIGHT: f32 = 117.;
pub(crate) const CANVAS_WIDTH: f32 = PLATE_WIDTH;
pub(crate) const CANVAS_HEIGHT: f32 = PLATE_HEIGHT;

/// The Atlas's 28 × 28 mini canvas for the volume studies.
pub(crate) const MINI_BOX: f32 = 28.;

/// How many points a disc is sampled into.
pub(crate) const CIRCLE_SAMPLES: usize = 64;

/// The sunset: a 4-stop vertical gradient over y 0..85, its stops at thirds
/// (`gradient(0, 0, 0, 85, P, P, B+'99', A)`).
pub(crate) const SKY_HEIGHT: f32 = 85.;
pub(crate) const SKY_STOP: [f32; 4] = [0., SKY_HEIGHT / 3., SKY_HEIGHT * 2. / 3., SKY_HEIGHT];
/// The sky's companion stop alpha: Atlas `B + '99'`, 153/255.
pub(crate) const SKY_STOP_ALPHA: u32 = 0x99;

/// The sun: `disk(324, 58, 47, gradient(0, 12, 0, 94, Y, A))` clipped to
/// `(265, 5, 110, 80)`, with its `1 + F` slits turned about `(324, 54)` by
/// `C·π/4`.
pub(crate) const SUN_CENTRE: (f32, f32) = (324., 58.);
pub(crate) const SUN_RADIUS: f32 = 47.;
pub(crate) const SUN_SLIT_CENTRE: (f32, f32) = (324., 54.);
pub(crate) const SUN_CLIP: (f32, f32, f32, f32) = (265., 5., 110., 80.);
pub(crate) const SUN_GRADIENT_TOP: f32 = 12.;
pub(crate) const SUN_GRADIENT_BOTTOM: f32 = 94.;
/// How many wedges the expanded sun's vertical gradient is sampled into.
pub(crate) const SUN_SAMPLES: usize = 64;

/// The expanded slits: `box(-53, −32 + 9i, 103, 4 + .32i)` for `i = 0..=F`.
pub(crate) const SLIT_X: f32 = -53.;
pub(crate) const SLIT_WIDTH: f32 = 103.;
pub(crate) const SLIT_FIRST_Y: f32 = -32.;
pub(crate) const SLIT_PITCH: f32 = 9.;
pub(crate) const SLIT_HEIGHT_BASE: f32 = 4.;
pub(crate) const SLIT_HEIGHT_STEP: f32 = 0.32;

/// The fixed star field: 55 stars, x in 0..404, y in 0..63, radius up to .94
/// (`disk(rand()·W, rand()·63, rand()·.94, F+'bb')`), in `F` at `0xbb` alpha.
pub(crate) const STAR_COUNT: usize = 55;
pub(crate) const STAR_Y_MAX: f32 = 63.;
pub(crate) const STAR_RADIUS_MAX: f32 = 0.94;
pub(crate) const STAR_ALPHA: u32 = 0xbb;

/// The silhouette ridge: `terrain(217, 0, 190, 100, .73, 2, F, P)`, sampled
/// at each integer x and closed down to y = 100.
pub(crate) const TERRAIN_X: f32 = 217.;
pub(crate) const TERRAIN_WIDTH: f32 = 190.;
pub(crate) const TERRAIN_HEIGHT: f32 = 100.;
pub(crate) const TERRAIN_LEVEL: f32 = 0.73;
pub(crate) const TERRAIN_FREQUENCY: f64 = 2.;

/// The perspective grid below y = 83: the plain lower strip and 19 static
/// lines `ln(201 + 18i, 83, 201 + 62i, 117, B+'a4', .8)` for `i = −9..9`.
pub(crate) const GRID_TOP: f32 = 83.;
pub(crate) const GRID_FIRST: i32 = -9;
pub(crate) const GRID_LAST: i32 = 9;
pub(crate) const GRID_X_BASE: f32 = 201.;
pub(crate) const GRID_TOP_STEP: f32 = 18.;
pub(crate) const GRID_BOTTOM_STEP: f32 = 62.;
pub(crate) const GRID_STROKE: f32 = 0.8;
pub(crate) const GRID_ALPHA: u32 = 0xa4;

/// The scrolling horizontal grid lines: 8 lines, one per `j`, moving at `.96`
/// rows a second and wrapping every 8 rows (`B+'c4'`, `.86` units wide).
pub(crate) const SCROLL_LINES: usize = 8;
pub(crate) const SCROLL_RATE: f64 = 0.96;
pub(crate) const SCROLL_STROKE: f32 = 0.86;
pub(crate) const SCROLL_ALPHA: u32 = 0xc4;

/// The glint star: `burst(245 + 4 sin t, 24, 4, 1.7, 7 + 4 sin 3t, F)`.
pub(crate) const GLINT_X_BASE: f32 = 245.;
pub(crate) const GLINT_X_SWING: f32 = 4.;
pub(crate) const GLINT_Y: f32 = 24.;
pub(crate) const GLINT_POINTS: usize = 4;
pub(crate) const GLINT_INNER: f32 = 1.7;
pub(crate) const GLINT_OUTER_BASE: f32 = 7.;
pub(crate) const GLINT_OUTER_SWING: f32 = 4.;

/// The chrome host: `at(18, 0, 0, g.transform(1, 0, −.19, 1, 10, 0);
/// type(h, 3, 63, 65, 'Os', P, 239); type(h, 0, 60, 65, 'Os', chrome, 239))`.
pub(crate) const HOST_ORIGIN_X: f32 = 18.;
pub(crate) const HOST_SHIFT_X: f32 = 10.;
pub(crate) const HOST_SHEAR: f32 = -0.19;
pub(crate) const CHROME_BASELINE: f32 = 60.;
pub(crate) const SHADOW_BASELINE: f32 = 63.;
pub(crate) const SHADOW_OFFSET_X: f32 = 3.;

/// The chrome gradient over y 8..61 with its seven stops
/// `[0, .25, .47, .495, .5, .8, 1]` reading `B, F, F, B, P, A, F`.
pub(crate) const CHROME_TOP: f32 = 8.;
pub(crate) const CHROME_BOTTOM: f32 = 61.;
pub(crate) const CHROME_FRACTIONS: [f32; 7] = [0., 0.25, 0.47, 0.495, 0.5, 0.8, 1.];
/// The number of horizontal bands [`chrome_bands`] lays the chrome gradient in.
pub(crate) const CHROME_BANDS: usize = 13;

/// The folded tab's sun: `disk(14, 14, 13, gradient(0, 1, 0, 27, Y, A))` with
/// `1 + F` cuts `box(-14, −8 + 4i, 28, 2.35)` turned about `(14, 14)` by
/// `C·π/4`.
pub(crate) const TAB_SUN_CENTRE: (f32, f32) = (14., 14.);
pub(crate) const TAB_SUN_RADIUS: f32 = 13.;
pub(crate) const TAB_SUN_GRADIENT_TOP: f32 = 1.;
pub(crate) const TAB_SUN_GRADIENT_BOTTOM: f32 = 27.;
pub(crate) const TAB_SUN_SAMPLES: usize = 32;
pub(crate) const TAB_SLIT_X: f32 = -14.;
pub(crate) const TAB_SLIT_WIDTH: f32 = 28.;
pub(crate) const TAB_SLIT_FIRST_Y: f32 = -8.;
pub(crate) const TAB_SLIT_PITCH: f32 = 4.;
pub(crate) const TAB_SLIT_HEIGHT: f32 = 2.35;

/// The Atlas's volume study palette for `k = 34`, in the table's order: paper,
/// ink, a, b and y (`'160f37 fff8fb ff4b96 63e6ff ffc052'`).
pub(crate) const STUDY_PAPER: u32 = 0x0016_0F37;
pub(crate) const STUDY_INK: u32 = 0x00FF_F8FB;
pub(crate) const STUDY_A: u32 = 0x00FF_4B96;
pub(crate) const STUDY_B: u32 = 0x0063_E6FF;
pub(crate) const STUDY_Y: u32 = 0x00FF_C052;

/// How far the session's dye mixes into the dark study's stock and ink (Atlas
/// `volumeInk` for `k = 34` on its dark stock: paper `mix(paper, dye, .28)`,
/// ink `mix(ink, dye, .11)`).
pub(crate) const PAPER_DYE_SHARE: f32 = 0.28;
pub(crate) const INK_DYE_SHARE: f32 = 0.11;
/// How far the soft ink mixes the dye toward white (Atlas `p.b`).
pub(crate) const SOFT_SHARE: f32 = 0.52;
/// How far the session's inks mix into the study's stops (Atlas `volumeInk` on
/// the dark stock: `a = mix(soft, a, .14)`, `b = mix(dye, b, .22)`,
/// `y = mix(other, y, .45)`).
pub(crate) const A_SHARE: f32 = 0.14;
pub(crate) const B_SHARE: f32 = 0.22;
pub(crate) const Y_SHARE: f32 = 0.45;
/// The Atlas theme-nudge list is `[15, 16, 20, 24, 30]`; `k = 34` is not in it,
/// so the stock stays the same in both interface themes.
#[cfg(test)]
pub(crate) const THEME_NUDGE_LIST: [u8; 5] = [15, 16, 20, 24, 30];

/// The last form and cut index the sheet draws: five forms and four cuts.
pub(crate) const FORM_LAST: u8 = 4;
pub(crate) const CUT_LAST: u8 = 3;

/// The drawing operations one expanded plate paints, at most: the three sky
/// quads, [`SUN_SAMPLES`] sun wedges, `1 + F` slits, the 55 stars, the ridge,
/// the lower strip, the 19 static grid lines, both host passes in
/// [`CHROME_BANDS`] bands, the plain project strip, the 8 scrolling lines and
/// the glint. A bounded proxy, never a timing — glyph rasterisation is the text
/// system's cache and the native frame and GPU cost stays owed on #1384.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize = SKY_QUADS
    + SUN_SAMPLES
    + (1 + FORM_LAST as usize)
    + STAR_COUNT
    + TERRAIN_PRIMITIVES
    + LOWER_STRIP_PRIMITIVES
    + GRID_LINES
    + CHROME_BANDS * 2
    + PROJECT_STRIP_PRIMITIVES
    + SCROLL_LINES
    + GLINT_PRIMITIVES;

/// The sky is laid as three quads (a solid first third and two gradients).
#[cfg(test)]
pub(crate) const SKY_QUADS: usize = 3;
/// The ridge, the lower strip, the project strip and the glint are one shape
/// each.
#[cfg(test)]
pub(crate) const TERRAIN_PRIMITIVES: usize = 1;
#[cfg(test)]
pub(crate) const LOWER_STRIP_PRIMITIVES: usize = 1;
#[cfg(test)]
pub(crate) const PROJECT_STRIP_PRIMITIVES: usize = 1;
#[cfg(test)]
pub(crate) const GLINT_PRIMITIVES: usize = 1;
/// The 19 static perspective lines (`i = −9..9`).
#[cfg(test)]
pub(crate) const GRID_LINES: usize = (GRID_LAST - GRID_FIRST + 1) as usize;

/// How many draw operations one plate paints for `density`: every form and cut
/// paints the whole expanded canvas; the folded tab paints its sampled sun and
/// its `1 + F` cuts. A bounded proxy, never a timing.
#[cfg(test)]
pub(crate) fn primitive_count(form: u8, cut: u8, density: Density) -> usize {
    let _ = clamped_cut(cut);
    match density {
        Density::Expanded => {
            SKY_QUADS
                + SUN_SAMPLES
                + slit_count(form) as usize
                + STAR_COUNT
                + TERRAIN_PRIMITIVES
                + LOWER_STRIP_PRIMITIVES
                + GRID_LINES
                + CHROME_BANDS * 2
                + PROJECT_STRIP_PRIMITIVES
                + SCROLL_LINES
                + GLINT_PRIMITIVES
        }
        Density::Tab => TAB_SUN_SAMPLES + slit_count(form) as usize,
    }
}

/// `F`'s clamped index: past the study's five forms the first is read.
pub(crate) fn clamped_form(form: u8) -> u8 {
    if form <= FORM_LAST { form } else { 0 }
}

/// `C`'s clamped index: past the study's four cuts the first is read.
pub(crate) fn clamped_cut(cut: u8) -> u8 {
    if cut <= CUT_LAST { cut } else { 0 }
}

/// How many slits and folded cuts `form` draws: `1 + F`.
pub(crate) fn slit_count(form: u8) -> u8 {
    1 + clamped_form(form)
}

/// One point turned about `centre` by `angle` radians (positive clockwise on
/// screen, as canvas `rotate` turns).
pub(crate) fn rotate(point: (f32, f32), centre: (f32, f32), angle: f32) -> (f32, f32) {
    let (sin, cos) = angle.sin_cos();
    let (dx, dy) = (point.0 - centre.0, point.1 - centre.1);
    (
        centre.0 + dx * cos - dy * sin,
        centre.1 + dx * sin + dy * cos,
    )
}

/// One rectangle's four corners about `centre`, turned by `angle`: clockwise
/// from its local upper left.
fn turned_rect(local: (f32, f32, f32, f32), centre: (f32, f32), angle: f32) -> [(f32, f32); 4] {
    let (x, y, width, height) = local;
    [
        (x, y),
        (x + width, y),
        (x + width, y + height),
        (x, y + height),
    ]
    .map(|corner| rotate((centre.0 + corner.0, centre.1 + corner.1), centre, angle))
}

/// The expanded sun's `1 + F` rotatable paper slits: `box(-53, −32 + 9i, 103,
/// 4 + .32i)` turned about `(324, 54)` by `C·π/4`.
pub(crate) fn sun_slits(form: u8, cut: u8) -> Vec<[(f32, f32); 4]> {
    let angle = f32::from(clamped_cut(cut)) * std::f32::consts::FRAC_PI_4;
    (0..slit_count(form))
        .map(|index| {
            let i = f32::from(index);
            turned_rect(
                (
                    SLIT_X,
                    SLIT_FIRST_Y + i * SLIT_PITCH,
                    SLIT_WIDTH,
                    SLIT_HEIGHT_BASE + i * SLIT_HEIGHT_STEP,
                ),
                SUN_SLIT_CENTRE,
                angle,
            )
        })
        .collect()
}

/// The folded tab's `1 + F` rotatable paper cuts: `box(-14, −8 + 4i, 28,
/// 2.35)` turned about `(14, 14)` by `C·π/4`.
pub(crate) fn tab_slits(form: u8, cut: u8) -> Vec<[(f32, f32); 4]> {
    let angle = f32::from(clamped_cut(cut)) * std::f32::consts::FRAC_PI_4;
    (0..slit_count(form))
        .map(|index| {
            let i = f32::from(index);
            turned_rect(
                (
                    TAB_SLIT_X,
                    TAB_SLIT_FIRST_Y + i * TAB_SLIT_PITCH,
                    TAB_SLIT_WIDTH,
                    TAB_SLIT_HEIGHT,
                ),
                TAB_SUN_CENTRE,
                angle,
            )
        })
        .collect()
}

/// The Atlas `terrain(217, 0, 190, 100, .73, 2, F, P)` polygon: the upper-left
/// foot at (217, 100), one sampled point per integer x from 217 to 407, and the
/// lower-right foot at (407, 100). The wave is evaluated in `f64`, as the
/// Atlas's JavaScript does.
pub(crate) fn terrain_points(form: u8) -> Vec<(f32, f32)> {
    let offset = f64::from(clamped_form(form));
    let steps = TERRAIN_WIDTH.round() as usize;
    let mut points = Vec::with_capacity(steps + 3);
    points.push((TERRAIN_X, TERRAIN_HEIGHT));
    for step in 0..=steps {
        let i = step as f64;
        let wave = 0.1 * (i * 0.038 * TERRAIN_FREQUENCY + offset).cos()
            + 0.045 * (i * 0.091 * TERRAIN_FREQUENCY + offset).sin()
            + 0.02 * (i * 0.39 + offset).cos();
        let y = f64::from(TERRAIN_HEIGHT) * (f64::from(TERRAIN_LEVEL) + wave);
        points.push((TERRAIN_X + step as f32, y as f32));
    }
    points.push((TERRAIN_X + TERRAIN_WIDTH, TERRAIN_HEIGHT));
    points
}

/// One Park-Miller sample from the running state, as the Atlas `seed()` draws
/// it: `n = n × 16807 mod 2^31 − 1`, `(n − 1) / (2^31 − 2)`. The clamp keeps a
/// seed that lands the stream on zero inside the unit interval.
fn sample(state: &mut u64) -> f64 {
    *state = (*state * GENERATOR_MULTIPLIER) % GENERATOR_MODULUS;
    ((*state as f64 - 1.) / GENERATOR_SPAN).clamp(0., 1.)
}

/// The Park-Miller generator the Atlas `seed(n)` runs: `n × 16807 mod 2^31 − 1`
/// and `(n − 1) / (2^31 − 2)`.
pub(crate) const GENERATOR_MULTIPLIER: u64 = 16_807;
pub(crate) const GENERATOR_MODULUS: u64 = 2_147_483_647;
pub(crate) const GENERATOR_SPAN: f64 = 2_147_483_646.;

/// One fixed star: its centre across the plate, down the sky and its radius.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Star {
    /// The centre across the plate, in `0..404`.
    pub x: f32,
    /// The centre down the sky, in `0..63`.
    pub y: f32,
    /// The star's radius, up to `.94`.
    pub r: f32,
}

/// The 55 fixed stars `D` places in the sky: for each one the stream draws x,
/// then y, then the radius, as the Atlas `disk(rand()·W, rand()·63,
/// rand()·.94, …)` does.
pub(crate) fn stars(detail: u32) -> Vec<Star> {
    let mut state = u64::from(detail);
    let mut found = Vec::with_capacity(STAR_COUNT);
    for _ in 0..STAR_COUNT {
        let x = sample(&mut state) as f32 * PLATE_WIDTH;
        let y = sample(&mut state) as f32 * STAR_Y_MAX;
        let r = sample(&mut state) as f32 * STAR_RADIUS_MAX;
        found.push(Star { x, y, r });
    }
    found
}

/// One static perspective line `i`: `ln(201 + 18i, 83, 201 + 62i, 117)`,
/// clamped to the Atlas's `i = −9..=9`.
pub(crate) fn grid_line(index: i32) -> ((f32, f32), (f32, f32)) {
    let i = index.clamp(GRID_FIRST, GRID_LAST) as f32;
    (
        (GRID_X_BASE + i * GRID_TOP_STEP, GRID_TOP),
        (GRID_X_BASE + i * GRID_BOTTOM_STEP, PLATE_HEIGHT),
    )
}

/// The y of scrolling horizontal line `index` at `elapsed` seconds:
/// `83 + 34·((j + .96t) mod 8 / 8)²`.
pub(crate) fn scroll_line_y(index: usize, elapsed: f64) -> f32 {
    let j = (index % SCROLL_LINES) as f64;
    let phase = (j + elapsed * SCROLL_RATE).rem_euclid(SCROLL_LINES as f64);
    let fraction = phase / SCROLL_LINES as f64;
    (f64::from(GRID_TOP) + f64::from(PLATE_HEIGHT - GRID_TOP) * fraction * fraction) as f32
}

/// All eight scrolling horizontal lines at `elapsed` seconds, in `j` order.
pub(crate) fn scroll_lines(elapsed: f64) -> Vec<f32> {
    (0..SCROLL_LINES)
        .map(|index| scroll_line_y(index, elapsed))
        .collect()
}

/// The Atlas `burst(x, y, n, a, b, f)`: a closed polygon of `2n` vertices at
/// `i · π / n` about `centre`, each alternating radius `inner` (odd) and
/// `outer` (even), so the first vertex stands east at the outer radius.
pub(crate) fn burst_points(
    centre: (f32, f32),
    count: usize,
    inner: f32,
    outer: f32,
) -> Vec<(f32, f32)> {
    let count = count.max(1);
    let step = std::f32::consts::PI / count as f32;
    (0..count * 2)
        .map(|index| {
            let radius = if index % 2 == 1 { inner } else { outer };
            let angle = index as f32 * step;
            (
                centre.0 + radius * angle.cos(),
                centre.1 + radius * angle.sin(),
            )
        })
        .collect()
}

/// The glint star at `elapsed` seconds: `burst(245 + 4 sin t, 24, 4, 1.7,
/// 7 + 4 sin 3t, F)`.
pub(crate) fn glint_points(elapsed: f64) -> Vec<(f32, f32)> {
    let inner = GLINT_INNER;
    let outer = GLINT_OUTER_BASE + GLINT_OUTER_SWING * (3. * elapsed).sin() as f32;
    let x = GLINT_X_BASE + GLINT_X_SWING * elapsed.sin() as f32;
    burst_points((x, GLINT_Y), GLINT_POINTS, inner, outer)
}

/// A full circle of `radius` about `centre`, sampled [`CIRCLE_SAMPLES`] times
/// from angle zero.
pub(crate) fn circle_points(centre: (f32, f32), radius: f32) -> Vec<(f32, f32)> {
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

/// One wedge of a sampled disc: the centre and the two rim points at `index`
/// and `index + 1` of `count`.
pub(crate) fn sector_points(
    centre: (f32, f32),
    radius: f32,
    index: usize,
    count: usize,
) -> [(f32, f32); 3] {
    let count = count.max(1);
    let step = std::f32::consts::TAU / count as f32;
    let (a0, a1) = (step * index as f32, step * (index + 1) as f32);
    [
        centre,
        (centre.0 + radius * a0.cos(), centre.1 + radius * a0.sin()),
        (centre.0 + radius * a1.cos(), centre.1 + radius * a1.sin()),
    ]
}

/// The height at which sampled wedge `index` reads a vertical gradient: the
/// centroid radius `2r/3` at the wedge's mid angle.
pub(crate) fn sector_mid_y(centre: (f32, f32), radius: f32, index: usize, count: usize) -> f32 {
    let count = count.max(1);
    let mid = std::f32::consts::TAU * (index as f32 + 0.5) / count as f32;
    centre.1 + radius * (2. / 3.) * mid.sin()
}

/// The colour at height `y` of a vertical gradient running `top_colour` at
/// `top_y` to `bottom_colour` at `bottom_y`.
pub(crate) fn disc_gradient_at(
    y: f32,
    top_y: f32,
    bottom_y: f32,
    top_colour: u32,
    bottom_colour: u32,
) -> u32 {
    let span = bottom_y - top_y;
    if span <= 0. {
        return top_colour;
    }
    let share = ((y - top_y) / span).clamp(0., 1.);
    palette::blend(top_colour, bottom_colour, share)
}

/// The chrome gradient's colour at `y` for its seven held `stops`, clamping to
/// the first and last stop outside `8..61` and interpolating linearly between
/// each pair as canvas gradients do.
pub(crate) fn chrome_colour_at(y: f32, stops: [u32; 7]) -> u32 {
    if y <= CHROME_TOP {
        return stops[0];
    }
    if y >= CHROME_BOTTOM {
        return stops[6];
    }
    let t = (y - CHROME_TOP) / (CHROME_BOTTOM - CHROME_TOP);
    for index in 0..CHROME_FRACTIONS.len() - 1 {
        let (start, end) = (CHROME_FRACTIONS[index], CHROME_FRACTIONS[index + 1]);
        if t <= end {
            let span = end - start;
            let share = if span <= 0. {
                0.
            } else {
                ((t - start) / span).clamp(0., 1.)
            };
            return palette::blend(stops[index], stops[index + 1], share);
        }
    }
    stops[6]
}

/// One horizontal band of the chrome host: its sheet y bounds and the held
/// gradient colour at its mid height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ChromeBand {
    /// The upper sheet y.
    pub top: f32,
    /// The lower sheet y.
    pub bottom: f32,
    /// The held chrome colour sampled at the band's mid height.
    pub colour: u32,
}

/// The chrome gradient's sections over y 8..61, with their stop heights and
/// how many bands each is laid in: `B→F`, `F`, `F→B`, `B→P`, `P→A`, `A→F`.
const CHROME_SECTIONS: [(f32, f32, usize); 6] = [
    (CHROME_TOP, 21.25, 3),
    (21.25, 32.91, 1),
    (32.91, 34.235, 1),
    (34.235, 34.5, 1),
    (34.5, 50.4, 3),
    (50.4, CHROME_BOTTOM, 2),
];

/// The chrome host's bands for `stops`: one [`B`] band above the gradient, the
/// six gradient sections split into [`CHROME_BANDS`] bands and one [`F`] band
/// below it. The boundaries include every Atlas stop, so the sharp horizon at
/// y ≈ 34.2 is preserved.
pub(crate) fn chrome_bands(stops: [u32; 7]) -> Vec<ChromeBand> {
    let mut bands = Vec::with_capacity(CHROME_BANDS);
    bands.push(ChromeBand {
        top: 0.,
        bottom: CHROME_TOP,
        colour: stops[0],
    });
    for (start, end, count) in CHROME_SECTIONS {
        let step = (end - start) / count as f32;
        for band in 0..count {
            let top = start + step * band as f32;
            let bottom = start + step * (band + 1) as f32;
            bands.push(ChromeBand {
                top,
                bottom,
                colour: chrome_colour_at((top + bottom) / 2., stops),
            });
        }
    }
    bands.push(ChromeBand {
        top: CHROME_BOTTOM,
        bottom: PLATE_HEIGHT,
        colour: stops[6],
    });
    bands
}

/// The Atlas `transform(1, 0, −.19, 1, 10, 0)` under `at(18, 0)` applied to a
/// point at `baseline_y` and `local_x`, before any band adjustment:
/// `x = 18 + 10 + local_x − .19·y`, `y = baseline_y`.
pub(crate) fn host_origin(local_x: f32, baseline_y: f32) -> (f32, f32) {
    (
        HOST_ORIGIN_X + HOST_SHIFT_X + local_x + HOST_SHEAR * baseline_y,
        baseline_y,
    )
}

/// The point `advance` along the sheared host at `baseline_y` when its glyph is
/// sliced at `band_mid`: the origin shifted by the shear's difference
/// `−.19·(band_mid − baseline_y)`, in sheet coordinates.
pub(crate) fn host_point(local_x: f32, baseline_y: f32, band_mid: f32, advance: f32) -> (f32, f32) {
    let (origin_x, _) = host_origin(local_x, baseline_y);
    (
        origin_x + advance + HOST_SHEAR * (band_mid - baseline_y),
        baseline_y,
    )
}

/// The scale that fits a host shape `width` px wide inside [`HOST_MAX_WIDTH`]:
/// at most one, never growing a short run (AX-02).
pub(crate) fn host_fit(width: f32) -> f32 {
    if width <= 0. {
        return 1.;
    }
    (HOST_MAX_WIDTH / width).min(1.)
}

/// The host's shape size at `text_size`: the Atlas's 65 px against its 14 px
/// project line.
pub(crate) fn host_size(text_size: f32) -> f32 {
    text_size * HOST_SCALE
}

/// The host's shape size and Atlas 239 px maximum for the measure step's
/// oversized host, answering `(host_size, room)`.
pub(crate) fn host_room(inputs: &Inputs<'_>) -> (f32, f32) {
    let size = host_size(inputs.text_size);
    let overhead = super::measure::isolate_overhead(super::display::Role::Host, inputs, size);
    (size, HOST_MAX_WIDTH + overhead)
}

/// The expanded plate's height at `text_size`: the 117 px sheet, the two-line
/// column with [`V_PAD`], or the height the stretched sheet needs for the
/// host's capitals with [`HOST_PAD`] above them, whichever is tallest (AX-02).
pub(crate) fn plate_height(text_size: f32) -> f32 {
    let host = host_size(text_size);
    let content = host + text_size * PROJECT_SCALE + EXPANDED.gap + 2. * V_PAD;
    let head = (host * HOST_CAP + HOST_PAD) * PLATE_HEIGHT / CHROME_BASELINE;
    PLATE_HEIGHT.max(content).max(head)
}

/// When this process first drew a Raster Rush plate: one clock across every
/// window and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The motion clock in seconds: zero where the plate may not animate (ID-05,
/// MT-02) or on the folded tab, which never reads a clock, and the elapsed
/// seconds otherwise.
pub(crate) fn clock(animates: bool, density: Density) -> f64 {
    if !animates || density != Density::Expanded {
        return 0.;
    }
    crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64()
}

/// Where one plate's sheet stands, in the plate's own pixels: the canvas
/// origin and one sheet unit across and down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Frame {
    /// The sheet origin across the plate.
    pub x: f32,
    /// The sheet origin down the plate.
    pub y: f32,
    /// One sheet unit across, in logical pixels.
    pub ux: f32,
    /// One sheet unit down, in logical pixels.
    pub uy: f32,
}

impl Frame {
    /// The expanded plate's frame: the plate's own 404 × 117 sheet, stretched
    /// over the plate so a plate grown for larger text stretches the sheet
    /// vertically with it (AX-02), as Broadside's and Gridline's do.
    pub(crate) fn expanded(area: Rect) -> Self {
        Self {
            x: area.left,
            y: area.top,
            ux: area.width() / CANVAS_WIDTH,
            uy: area.height() / CANVAS_HEIGHT,
        }
    }

    /// The folded tab's frame: the Atlas's 28 × 28 mini canvas drawn into the
    /// 26 px art box at one scale, one unit being `mark / MINI_BOX` logical
    /// pixels.
    pub(crate) fn tab(metrics: Metrics) -> Self {
        let unit = metrics.mark / MINI_BOX;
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

    /// A sheet rectangle as `(left, top, width, height)` in the window's
    /// pixels.
    pub(crate) fn rect(&self, x: f32, y: f32, width: f32, height: f32) -> (f32, f32, f32, f32) {
        (
            self.x + x * self.ux,
            self.y + y * self.uy,
            width * self.ux,
            height * self.uy,
        )
    }
}

/// The art canvas in the expanded plate: the whole plate inside its 1 px
/// border (D3.35).
pub(crate) fn art_box(rect: Rect) -> Rect {
    Rect::new(
        rect.left + BORDER,
        rect.top + BORDER,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    )
}

/// The art box in the folded tab: the 26 px mini canvas box at the tab's
/// leading inset, on the physical left in every locale (D3.35).
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}
