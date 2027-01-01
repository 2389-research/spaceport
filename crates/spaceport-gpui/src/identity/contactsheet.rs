// ABOUTME: Contact Sheet's art (PRD §48): the 387 × 109 35 mm film plate, its aperture, sun, terrain, trees, grain and tab.
// ABOUTME: Data and plain geometry: the Atlas volume-art house (ix = 7), the F/C tables, the glint and the inks.

//! Treatment 23, Contact Sheet (PRD §48): a 387 × 109 px plate of 35 mm film
//! with square corners (Atlas `.folio.t22 { border-radius: 0 }`), one of the
//! volume studies the Atlas draws in its own canvas at the plate's own size
//! (`volumeArt`, `ix = k − 15 = 7`, so the canvas is 387 × 109 with no
//! stretch).
//!
//! The expanded plate, in the Atlas's painting order: the dark film stock
//! `#211e20` with 28% of the session's dye; two sprocket-hole rows
//! (`roundRect(x, j, 11, 8, 2)` in the ink at y = 5 and 94, x = 6 + 19q); the
//! 121 × 70 picture aperture at (14, 18), clipped over everything inside it:
//! the vertical sky gradient from the companion ink to the warm accent over
//! y = 17..90; the sun disc at `(30 + 21F, 33 + 4C)` with radius
//! `[10, 14, 9, 7, 16][F] + 2C`; three terrain bands (level `.53 + .14j`,
//! frequency `1 + .84F + .45j`, offset `F + j`, mixing the companion ink into
//! the deep ink by `.36 + .2j`); `1 + F` trees at `x = 22 + 25j`; and 680
//! grain particles, 1 × 1 at `14 + 121·rand()` by `18 + 70·rand()`, either the
//! light ink at alpha `48` or the deep ink at alpha `44`, drawn from the
//! Park-Miller stream seeded by `D`. The project and host lines share the
//! text column at x = 148 (the Atlas sets the host line 2 units further right
//! inside that same column), keeping the film strip clear and leaving the
//! trailing 12 px.
//!
//! `F` picks the sun's x (`30 + 21F`), the baseline radius
//! `[10, 14, 9, 7, 16]` and `1 + F` trees; `C` adds `4C` to the sun's y (33)
//! and `2C` to its radius; and the terrain's frequency grows by `.84F`
//! (PRD §48). `D` seeds the 680 fixed grain particles only.
//!
//! Motion: a 26-unit glint sweeps across the aperture only — the Atlas
//! `x = t·41 % 172 − 26` strip at y 18..89 with the light ink's horizontal
//! gradient `[0, 0x44, 0]`, clipped to the aperture. A plate that may not
//! animate (ID-05, MT-02), and the folded tab, draw no glint; a paused render
//! keeps the sun and the foreground, standing at the phase-zero scene.
//!
//! The folded tab is the Atlas's 28 × 28 mini canvas (`W = mini ? 28 : …`):
//! the sky rectangle `box(1, 3, 26, 22, B)`, the mountain polygon through
//! `(1, 23), (1, 17), (4 + 5F, 10), (22 − 4F, 18), (27, 14), (27, 23)` in the
//! deep ink, the sun disc at `(5 + 4F, [10, 15, 8, 11][C])` of radius
//! `[3.5, 4, 6, 5][C]` in the light ink, and `C` knockout bands
//! `box(0, 21 − 4j, 28, 2.3, P)` at the foot. The PRD asks for "one peak",
//! while the Atlas polygon has a main peak and a second rise at (27, 14); the
//! Atlas geometry is kept.
//!
//! Inks follow the Atlas `volumeInk` for `k = 22`: the dark stock `#211e20`
//! with 28% of the dye (it is a dark stock, so `light` is the ink and `deep`
//! is the paper), the ink `#f5ecd4` with 11% of the dye, the warm accent
//! `mix(soft, #ff922e, .14)`, the companion `mix(dye, #89bbf1, .22)` and the
//! volume's third ink `mix(other, #ebd6a1, .45)` (which this treatment's
//! drawing does not paint). The Atlas theme nudge for `k` in
//! `[15, 16, 20, 24, 30]` does not touch treatment 23. The reading's AX-02
//! backing pass may nudge the film stock darker, and the painted stock and the
//! deep ink follow it. In Mono and Tinted the plate takes the mapped dye's
//! dark ramp, as Primary's pale stock takes its pale ramp.
//!
//! Nothing here reads a clock, a title or a palette to decide a form: every
//! constant is PRD §48's or the Atlas's, and the pure functions that read them
//! are pinned by `tests/contactsheet*.rs` without a window. The painter is
//! `contactsheet/paint.rs`.

use std::sync::OnceLock;
use std::time::Instant;

use spaceport_settings::{ColorMode, Theme, Tint};

use super::display::{Density, Metrics};
use super::measure::Rect;
use super::palette::{self, Reading, Wash};

/// The painted plate — the sprocket rows, the aperture, the sun, terrain,
/// trees, grain and glint, and the tab — lives beside this file in `paint.rs`,
/// so the model here holds no GPUI type.
mod paint;

pub(crate) use paint::body;

/// The treatment ID Contact Sheet draws (PRD §48).
pub(crate) const TREATMENT: u8 = 23;

/// The size the project line is shaped at, against the body's `text_size`:
/// the Atlas draws the project name at 30 px and the host line at 16 px on the
/// 387 px plate (Atlas `type(name, 148, 51, 30, 'Os', F, 198)` and
/// `mono(detail, 150, 78, 16)`), 1.875 times the body.
pub(crate) const PROJECT_SCALE: f32 = 1.875;

/// The room the text column takes from the plate's leading edge: the aperture
/// ends at x = 135 and the Atlas sets the project name at x = 148.
pub(crate) const TEXT_LEAD: f32 = 148.;
/// The room the expanded plate keeps clear at its trailing edge.
pub(crate) const TEXT_TRAIL: f32 = 12.;

/// The padding the expanded plate keeps above and below its two lines when it
/// grows, so a plate grown for larger text never clips them (AX-02).
pub(crate) const V_PAD: f32 = 12.;

/// The plate's 1 px border, which insets the art canvas.
pub(crate) const BORDER: f32 = 1.;

/// Contact Sheet's expanded plate: 387 × 109, square corners, a 10 px line gap
/// and no mark beside the text, because the film plate is the plate's own
/// canvas (PRD §48). The width is fixed, so the narrowest and widest plates
/// are one.
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: 0.,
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

/// Contact Sheet's folded tab: 32 px tall, square corners, with the sheet's
/// 28 × 28 mini canvas drawn in the 26 px art box that leads the initials,
/// host, ordinal and code (PRD §48).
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
/// (Atlas `W = mini ? 28 : info[4]`, `info = [.., 387, 109]`), so one unit is
/// one logical pixel and there is nothing to stretch.
pub(crate) const PLATE_WIDTH: f32 = 387.;
pub(crate) const PLATE_HEIGHT: f32 = 109.;
pub(crate) const CANVAS_WIDTH: f32 = PLATE_WIDTH;
pub(crate) const CANVAS_HEIGHT: f32 = PLATE_HEIGHT;

/// The Atlas's mini canvas for the volume studies (Atlas `W = mini ? 28 : …`).
pub(crate) const MINI_BOX: f32 = 28.;

/// The picture aperture cut into the film stock: `clip(14, 18, 121, 70)`.
pub(crate) const APERTURE: (f32, f32, f32, f32) = (14., 18., 121., 70.);

/// How many points a sun disc is sampled into.
pub(crate) const CIRCLE_SAMPLES: usize = 64;

/// The two sprocket-hole rows and their pitch: `for (let j of [5, 94])
/// for (let x = 6; x < W; x += 19) roundRect(x, j, 11, 8, 2)`.
pub(crate) const SPROCKET_ROWS: [f32; 2] = [5., 94.];
pub(crate) const SPROCKET_X: f32 = 6.;
pub(crate) const SPROCKET_PITCH: f32 = 19.;
pub(crate) const SPROCKET_SIZE: (f32, f32) = (11., 8.);
pub(crate) const SPROCKET_RADIUS: f32 = 2.;
/// How many holes one row carries: 6, 25, …, 386, twenty-one of them.
pub(crate) const SPROCKET_COLUMNS: usize = 21;

/// The sky gradient's vertical run: `gradient(0, 17, 0, 90, B, A)`.
pub(crate) const SKY_TOP: f32 = 17.;
pub(crate) const SKY_BOTTOM: f32 = 90.;

/// The sun's baseline x, step per form, baseline y, step per cut and its five
/// baseline radii (PRD §48: "F sets sun x=30+21F, baseline radius
/// [10,14,9,7,16] … C adds 4C to y=33 and 2C to radius").
pub(crate) const SUN_X_BASE: f32 = 30.;
pub(crate) const SUN_X_STEP: f32 = 21.;
pub(crate) const SUN_Y_BASE: f32 = 33.;
pub(crate) const SUN_Y_STEP: f32 = 4.;
pub(crate) const SUN_RADII: [f32; 5] = [10., 14., 9., 7., 16.];
pub(crate) const SUN_RADIUS_STEP: f32 = 2.;

/// The terrain's three bands: level `.53 + .14j`, frequency
/// `1 + .84F + .45j`, offset `F + j`, and the share the companion ink mixes
/// into the deep ink, `.36 + .2j` (Atlas `terrain()`).
pub(crate) const TERRAIN_BANDS: usize = 3;
pub(crate) const TERRAIN_LEVEL_BASE: f32 = 0.53;
pub(crate) const TERRAIN_LEVEL_STEP: f32 = 0.14;
pub(crate) const TERRAIN_FREQUENCY_BASE: f32 = 1.;
pub(crate) const TERRAIN_FREQUENCY_STEP: f32 = 0.84;
pub(crate) const TERRAIN_FREQUENCY_BAND_STEP: f32 = 0.45;
pub(crate) const TERRAIN_COLOUR_BASE: f32 = 0.36;
pub(crate) const TERRAIN_COLOUR_STEP: f32 = 0.2;
/// The Atlas `terrain()` wave: the main ten-percent cosine (`.038` frequency),
/// the four-and-a-half-percent sine (`.091`) and the two-percent `.39` ripple.
pub(crate) const TERRAIN_WAVE_MAIN: f64 = 0.1;
pub(crate) const TERRAIN_WAVE_MAIN_FREQUENCY: f64 = 0.038;
pub(crate) const TERRAIN_WAVE_SECOND: f64 = 0.045;
pub(crate) const TERRAIN_WAVE_SECOND_FREQUENCY: f64 = 0.091;
pub(crate) const TERRAIN_WAVE_RIPPLE: f64 = 0.02;
pub(crate) const TERRAIN_WAVE_RIPPLE_FREQUENCY: f64 = 0.39;

/// The trees: one per `j <= F`, at `x = 22 + 25j`, a triangle from y = 87 to
/// an apex at `54 + 9·(j mod 2)` and eight units either side (Atlas
/// `poly([[x-8,87],[x,54+j%2*9],[x+8,87]], D)`).
pub(crate) const TREE_X_BASE: f32 = 22.;
pub(crate) const TREE_X_STEP: f32 = 25.;
pub(crate) const TREE_BASE_Y: f32 = 87.;
pub(crate) const TREE_APEX_Y: f32 = 54.;
pub(crate) const TREE_APEX_STEP: f32 = 9.;
pub(crate) const TREE_HALF_WIDTH: f32 = 8.;
/// The most trees any form draws, one past the last form index.
#[cfg(test)]
pub(crate) const TREE_MAX: usize = 5;

/// How many fixed grain particles `D` places (PRD §48: "Use D for 680 fixed
/// grain particles") and the two alpha bytes they take: the light ink at
/// `0x48` and the deep ink at `0x44` (Atlas `L+'48' : D+'44'`).
pub(crate) const GRAIN: usize = 680;
pub(crate) const GRAIN_LIGHT_ALPHA: u32 = 0x48;
pub(crate) const GRAIN_DEEP_ALPHA: u32 = 0x44;
/// The Park-Miller generator the Atlas `seed(n)` runs: `n × 16807 mod 2^31 − 1`
/// and `(n − 1) / (2^31 − 2)`.
pub(crate) const GENERATOR_MULTIPLIER: u64 = 16_807;
pub(crate) const GENERATOR_MODULUS: u64 = 2_147_483_647;
pub(crate) const GENERATOR_SPAN: f64 = 2_147_483_646.;

/// The glint: 26 units wide, sweeping at 41 units a second around a 172-unit
/// run from x = −26 (Atlas `x = t*41 % 172 - 26`, `box(x, 18, 26, 71, …)`),
/// with its peak alpha `0x44` and its box one unit taller than the aperture.
pub(crate) const GLINT_WIDTH: f32 = 26.;
pub(crate) const GLINT_HEIGHT: f32 = 71.;
pub(crate) const GLINT_RATE: f64 = 41.;
pub(crate) const GLINT_PERIOD: f64 = 172.;
pub(crate) const GLINT_LOOP: f64 = 26.;
pub(crate) const GLINT_PEAK_ALPHA: u32 = 0x44;

/// The folded tab's mini canvas in its own 28-unit space: the sky backdrop
/// `box(1, 3, 26, 22, B)`, the mountain's fixed corners, the sun's x base and
/// step, and the cut's altitude, radius and knockout band tables (Atlas mini
/// `case 7`; PRD §48: "Keep one peak and a sun at x=5+4F. C sets altitude
/// [10,15,8,11], radius [3.5,4,6,5] and C knockout bands at the foot").
pub(crate) const TAB_BACKDROP: (f32, f32, f32, f32) = (1., 3., 26., 22.);
pub(crate) const TAB_MOUNTAIN_LEFT: (f32, f32) = (1., 23.);
pub(crate) const TAB_MOUNTAIN_RISE: (f32, f32) = (1., 17.);
pub(crate) const TAB_MOUNTAIN_PEAK_X: f32 = 4.;
pub(crate) const TAB_MOUNTAIN_PEAK_STEP: f32 = 5.;
pub(crate) const TAB_MOUNTAIN_PEAK_Y: f32 = 10.;
pub(crate) const TAB_MOUNTAIN_VALLEY_X: f32 = 22.;
pub(crate) const TAB_MOUNTAIN_VALLEY_STEP: f32 = 4.;
pub(crate) const TAB_MOUNTAIN_VALLEY_Y: f32 = 18.;
pub(crate) const TAB_MOUNTAIN_END: (f32, f32) = (27., 14.);
pub(crate) const TAB_MOUNTAIN_RIGHT: (f32, f32) = (27., 23.);
pub(crate) const TAB_SUN_X_BASE: f32 = 5.;
pub(crate) const TAB_SUN_X_STEP: f32 = 4.;
pub(crate) const TAB_SUN_ALTITUDES: [f32; 4] = [10., 15., 8., 11.];
pub(crate) const TAB_SUN_RADII: [f32; 4] = [3.5, 4., 6., 5.];
pub(crate) const TAB_BAND_TOP: f32 = 21.;
pub(crate) const TAB_BAND_STEP: f32 = 4.;
pub(crate) const TAB_BAND_WIDTH: f32 = 28.;
pub(crate) const TAB_BAND_HEIGHT: f32 = 2.3;

/// The Atlas's film stock palette (volume row `'211e20 f5ecd4 ff922e 89bbf1
/// ebd6a1'`, read as paper, ink, a, b and y).
pub(crate) const STUDY_PAPER: u32 = 0x0021_1E20;
pub(crate) const STUDY_INK: u32 = 0x00F5_ECD4;
pub(crate) const STUDY_A: u32 = 0x00FF_922E;
pub(crate) const STUDY_B: u32 = 0x0089_BBF1;
#[cfg(test)]
pub(crate) const STUDY_Y: u32 = 0x00EB_D6A1;

/// How far the session's dye mixes into the dark film stock and its ink
/// (Atlas `volumeInk`, dark true: paper `mix(paper, dye, .28)`, ink
/// `mix(ink, dye, .11)`).
pub(crate) const PAPER_DYE_SHARE: f32 = 0.28;
pub(crate) const INK_DYE_SHARE: f32 = 0.11;
/// How far the soft ink mixes into the warm accent, the dye into the blue
/// companion and the reading's third ink into the third ink (Atlas
/// `a = mix(soft, a, .14)`, `b = mix(dye, b, .22)`, `y = mix(other, y, .45)`).
pub(crate) const ACCENT_SHARE: f32 = 0.14;
pub(crate) const COMPANION_SHARE: f32 = 0.22;
#[cfg(test)]
pub(crate) const THIRD_SHARE: f32 = 0.45;
/// How far the soft ink mixes the dye toward white (the Atlas `p.b`).
pub(crate) const SOFT_SHARE: f32 = 0.52;
/// How far the mapped dye mixes toward black for the Mono and Tinted plate, as
/// Primary mixes its pale stock 86% to white.
pub(crate) const MODE_STOCK_SHARE: f32 = 0.86;

/// The drawing operations one expanded plate paints, at most: the stock, both
/// sprocket rows, the sky gradient, the sun, the three terrain bands, five
/// trees, the 680 grain particles and the glint's two gradient halves. The
/// folded tab paints its backdrop, mountain, sun and at most three knockout
/// bands. An explicit bounded proxy, not a frame time — the native frame and
/// GPU cost stays owed on #1384.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize =
    1 + 2 * SPROCKET_COLUMNS + 1 + 1 + TERRAIN_BANDS + TREE_MAX + GRAIN + 2;

/// How many draw operations one plate paints for `form`, `cut` and `density`:
/// the stock, both sprocket rows, sky, sun, terrain, trees and grain, plus the
/// glint's two halves in the expanded plate (a still plate paints two fewer),
/// or the tab's backdrop, mountain, sun and `C` bands. A bounded proxy, never
/// a timing.
#[cfg(test)]
pub(crate) fn primitive_count(form: u8, cut: u8, density: Density) -> usize {
    match density {
        Density::Expanded => {
            1 + 2 * SPROCKET_COLUMNS + 1 + 1 + TERRAIN_BANDS + tree_count(form) + GRAIN + 2
        }
        Density::Tab => 1 + 1 + 1 + usize::from(clamped_cut(cut)),
    }
}

/// One grain particle in the aperture's own sheet coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Particle {
    /// Whether it takes the light ink at [`GRAIN_LIGHT_ALPHA`] rather than the
    /// deep ink at [`GRAIN_DEEP_ALPHA`].
    pub(crate) light: bool,
    /// The particle's x across the plate.
    pub(crate) x: f32,
    /// The particle's y down the plate.
    pub(crate) y: f32,
}

/// `F`'s clamped index: past the sheet's five forms the first is read.
pub(crate) fn clamped_form(form: u8) -> u8 {
    if form < 5 { form } else { 0 }
}

/// `C`'s clamped index: past the sheet's four cuts the first is read.
pub(crate) fn clamped_cut(cut: u8) -> u8 {
    if cut < 4 { cut } else { 0 }
}

/// Where the sun's centre sits: `(30 + 21F, 33 + 4C)` in the aperture.
pub(crate) fn sun_centre(form: u8, cut: u8) -> (f32, f32) {
    (
        SUN_X_BASE + f32::from(clamped_form(form)) * SUN_X_STEP,
        SUN_Y_BASE + f32::from(clamped_cut(cut)) * SUN_Y_STEP,
    )
}

/// The sun's radius: `[10, 14, 9, 7, 16][F] + 2C`.
pub(crate) fn sun_radius(form: u8, cut: u8) -> f32 {
    SUN_RADII[usize::from(clamped_form(form))] + f32::from(clamped_cut(cut)) * SUN_RADIUS_STEP
}

/// How many trees `F` draws: `1 + F`.
pub(crate) fn tree_count(form: u8) -> usize {
    1 + usize::from(clamped_form(form))
}

/// One tree's triangle, `j` counted from zero: base corners at `(x ± 8, 87)`
/// with the apex at `(x, 54 + 9·(j mod 2))` and `x = 22 + 25j`.
pub(crate) fn tree_points(index: usize) -> [(f32, f32); 3] {
    let x = TREE_X_BASE + index as f32 * TREE_X_STEP;
    let apex = TREE_APEX_Y + if index % 2 == 1 { TREE_APEX_STEP } else { 0. };
    [
        (x - TREE_HALF_WIDTH, TREE_BASE_Y),
        (x, apex),
        (x + TREE_HALF_WIDTH, TREE_BASE_Y),
    ]
}

/// The terrain band's polygon in sheet coordinates: the Atlas `terrain(14,
/// 18, 121, 70, level, frequency, offset, col)`, sampled at each integer x
/// from 14 to 135 and closed down to the aperture's foot. `band` is clamped to
/// the three bands.
pub(crate) fn terrain_points(form: u8, band: usize) -> Vec<(f32, f32)> {
    let form = clamped_form(form);
    let band = band.min(TERRAIN_BANDS.saturating_sub(1));
    let level = f64::from(TERRAIN_LEVEL_BASE + band as f32 * TERRAIN_LEVEL_STEP);
    let frequency = f64::from(
        TERRAIN_FREQUENCY_BASE
            + f32::from(form) * TERRAIN_FREQUENCY_STEP
            + band as f32 * TERRAIN_FREQUENCY_BAND_STEP,
    );
    let offset = f64::from(form) + band as f64;
    let (x, y, w, h) = APERTURE;
    let steps = w.round() as usize;
    let mut points = Vec::with_capacity(steps + 3);
    points.push((x, y + h));
    for step in 0..=steps {
        let i = step as f64;
        let wave = TERRAIN_WAVE_MAIN * (i * TERRAIN_WAVE_MAIN_FREQUENCY * frequency + offset).cos()
            + TERRAIN_WAVE_SECOND * (i * TERRAIN_WAVE_SECOND_FREQUENCY * frequency + offset).sin()
            + TERRAIN_WAVE_RIPPLE * (i * TERRAIN_WAVE_RIPPLE_FREQUENCY + f64::from(form)).cos();
        let height = f64::from(y) + f64::from(h) * (level + wave);
        points.push((x + step as f32, height as f32));
    }
    points.push((x + w, y + h));
    points
}

/// How far the companion ink mixes into the deep ink for `band`: the Atlas
/// `.36 + .2j`.
pub(crate) fn terrain_share(band: usize) -> f32 {
    let band = band.min(TERRAIN_BANDS.saturating_sub(1));
    TERRAIN_COLOUR_BASE + band as f32 * TERRAIN_COLOUR_STEP
}

/// The `q`-th sprocket hole's rectangle, row counted from the top.
pub(crate) fn sprocket_rect(row: usize, column: usize) -> (f32, f32, f32, f32) {
    let y = SPROCKET_ROWS[row.min(SPROCKET_ROWS.len() - 1)];
    let x = SPROCKET_X + column as f32 * SPROCKET_PITCH;
    (x, y, SPROCKET_SIZE.0, SPROCKET_SIZE.1)
}

/// The folded tab's mountain polygon in its 28-unit space: the Atlas six
/// corners with the peak at `4 + 5F` and the valley at `22 − 4F`.
pub(crate) fn tab_mountain(form: u8) -> [(f32, f32); 6] {
    let form = f32::from(clamped_form(form));
    [
        TAB_MOUNTAIN_LEFT,
        TAB_MOUNTAIN_RISE,
        (
            TAB_MOUNTAIN_PEAK_X + TAB_MOUNTAIN_PEAK_STEP * form,
            TAB_MOUNTAIN_PEAK_Y,
        ),
        (
            TAB_MOUNTAIN_VALLEY_X - TAB_MOUNTAIN_VALLEY_STEP * form,
            TAB_MOUNTAIN_VALLEY_Y,
        ),
        TAB_MOUNTAIN_END,
        TAB_MOUNTAIN_RIGHT,
    ]
}

/// The folded tab's sun: `(5 + 4F, [10, 15, 8, 11][C])` of radius
/// `[3.5, 4, 6, 5][C]`.
pub(crate) fn tab_sun(form: u8, cut: u8) -> (f32, f32, f32) {
    let cut = usize::from(clamped_cut(cut));
    (
        TAB_SUN_X_BASE + f32::from(clamped_form(form)) * TAB_SUN_X_STEP,
        TAB_SUN_ALTITUDES[cut],
        TAB_SUN_RADII[cut],
    )
}

/// The `j`-th knockout band at the tab's foot: `box(0, 21 − 4j, 28, 2.3)`.
pub(crate) fn tab_band(index: usize) -> (f32, f32, f32, f32) {
    (
        0.,
        TAB_BAND_TOP - index as f32 * TAB_BAND_STEP,
        TAB_BAND_WIDTH,
        TAB_BAND_HEIGHT,
    )
}

/// One Park-Miller sample from the running state, as the Atlas `seed()` draws
/// it: `n = n × 16807 mod 2^31 − 1`, `(n − 1) / (2^31 − 2)`. The clamp keeps
/// a seed that lands the stream on zero inside the unit interval.
fn sample(state: &mut u64) -> f64 {
    *state = (*state * GENERATOR_MULTIPLIER) % GENERATOR_MODULUS;
    ((*state as f64 - 1.) / GENERATOR_SPAN).clamp(0., 1.)
}

/// The 680 fixed grain particles `D` places in the aperture (PRD §48): for
/// each particle the Atlas draws x, then y, then the coin that picks the light
/// ink at alpha `0x48` or the deep ink at alpha `0x44`.
pub(crate) fn grain(detail: u32) -> Vec<Particle> {
    let mut state = u64::from(detail);
    let (x0, y0, w, h) = APERTURE;
    let mut particles = Vec::with_capacity(GRAIN);
    for _ in 0..GRAIN {
        let x = x0 + sample(&mut state) as f32 * w;
        let y = y0 + sample(&mut state) as f32 * h;
        let light = sample(&mut state) > 0.5;
        particles.push(Particle { light, x, y });
    }
    particles
}

/// Where the 26-unit glint starts at `elapsed` seconds: the Atlas
/// `t·41 % 172 − 26`.
pub(crate) fn glint_x(elapsed: f64) -> f32 {
    ((elapsed * GLINT_RATE).rem_euclid(GLINT_PERIOD) - GLINT_LOOP) as f32
}

/// When this process first drew a Contact Sheet plate: one clock across every
/// window and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The glint's leading x now: `None` in the folded tab and where the plate may
/// not animate (ID-05, MT-02), and the Atlas sweep otherwise.
pub(crate) fn glint(animates: bool, density: Density) -> Option<f32> {
    if !animates || density != Density::Expanded {
        return None;
    }
    let elapsed = crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64();
    Some(glint_x(elapsed))
}

/// The art canvas in the expanded plate: the whole plate inside its 1 px
/// border (PRD §48).
pub(crate) fn art_box(rect: Rect) -> Rect {
    Rect::new(
        rect.left + BORDER,
        rect.top + BORDER,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    )
}

/// The art box in the folded tab: the 26 px study box at the tab's leading
/// inset, on the physical left in every locale (PRD §48).
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}

/// The plate's dark film stock for a session's wash: the Atlas `#211e20` stock
/// with 28% of the session's dye in Full colour, and the mapped dye mixed 86%
/// toward black in Mono and Tinted; no theme nudge applies to treatment 23.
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

/// The film stock for `dye`: `mix(#211e20, dye, .28)`.
pub(crate) fn paper(dye: u32) -> u32 {
    palette::blend(STUDY_PAPER, dye, PAPER_DYE_SHARE)
}

/// The pigment `colour` mapped into `mode`'s ramp: unchanged in Full colour,
/// the neutral value in Monochrome and `hue`'s ramp in Tinted (PRD VS-06), so
/// the study's own stops leave no hue in a monochrome plate.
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

/// The ink for `dye` in `mode`: `mix(#f5ecd4, dye, .11)`, with the study's ink
/// stop mapped into the colour mode first.
pub(crate) fn ink(dye: u32, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(mode_stop(STUDY_INK, mode, hue), dye, INK_DYE_SHARE)
}

/// The soft ink: the dye mixed 52% toward white, the Atlas `p.b`.
pub(crate) fn soft(reading: Reading) -> u32 {
    palette::blend(reading.mark, 0xffffff, SOFT_SHARE)
}

/// The warm accent: `mix(soft, #ff922e, .14)` (Atlas `a`), with the study's
/// stop mapped into the colour mode first.
pub(crate) fn accent_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(soft(reading), mode_stop(STUDY_A, mode, hue), ACCENT_SHARE)
}

/// The companion: `mix(dye, #89bbf1, .22)` (Atlas `b`), with the study's stop
/// mapped into the colour mode first.
pub(crate) fn companion_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(reading.mark, mode_stop(STUDY_B, mode, hue), COMPANION_SHARE)
}

/// The volume's third ink: `mix(other, #ebd6a1, .45)` (Atlas `y`). Contact
/// Sheet's drawing does not paint it; the ink model still derives it.
#[cfg(test)]
pub(crate) fn third_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(reading.contour, mode_stop(STUDY_Y, mode, hue), THIRD_SHARE)
}

/// The terrain band's ink: `mix(B, deep, .36 + .2j)` (Atlas `mix(B,D,…)`).
pub(crate) fn terrain_ink(reading: Reading, band: usize, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(
        companion_ink(reading, mode, hue),
        deep(reading),
        terrain_share(band),
    )
}

/// The plate's deep ink: the stock itself, since the dark film's deep is its
/// paper. The reading's contrast pass may have nudged that backing darker
/// (AX-02), so the painted stock, the trees, the deep grain and the tab's
/// mountain all take [`Reading::ground`] and stay one colour.
pub(crate) fn deep(reading: Reading) -> u32 {
    reading.ground
}

/// The plate's light ink: the ink itself, since the dark film's light is its
/// ink.
pub(crate) fn light(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    ink(reading.mark, mode, hue)
}
