// ABOUTME: Breakwater's art (Atlas volumeArt ix = 11, PRD §52): the 392 × 116 woodblock plate, its dyed sun, six crests, sliding foreground sea and folded tab.
// ABOUTME: Data and plain geometry: the Atlas volume study, the sun and crest tables, the foreground sea, the folded sun and lines, and the inks.

//! Treatment 27, Breakwater (PRD §52): a 392 × 116 px plate with square
//! corners (Atlas `.folio.t26 { border-radius: 0 }`), one of the volume studies
//! the Atlas draws in its own canvas at the plate's own size (`volumeArt`,
//! `volume[11]`, `k = 26`, `ix = 11`, so the canvas is 392 × 116 with no
//! stretch). The issue text calls this branch `ix = k − 15 = 12`; the Atlas
//! table places Breakwater at `volume[11]` and Bower at `volume[12]`, and the
//! PRD §52 geometry below matches the `ix === 11` branch number for number.
//!
//! The expanded plate follows that branch in the Atlas's painting order:
//!
//! - the dyed sun `disk(263 + 22F, 34 + 4F, [15, 31, 20, 12, 28][F], A)`;
//! - the six crests `for (i = 0; i < 6; i++) wave(252 + 26i,
//!   102 − 26 · sin(.72i + .83C), 26, D)`, where each `wave(x, y, r, v)` fills
//!   the disc in `v` and carves four paper arcs at radius `r − 2 − 3.2i`
//!   (`i = 0..4`) across the upper half circle (`π` to `2π`, 1.25 units wide);
//! - the sliding lower foreground sea: two rows (`j = 0, 1`) of twelve 27-unit
//!   waves at `x = 42i + 8 · sin(.9t + j) + 20j` and
//!   `y = 113 + 13j + 5 · sin(.9t + .7i)` for `i = −1..10`, the upper row in
//!   `D` and the lower row in the companion `B`, each with the same four paper
//!   arcs;
//! - the text column at x = 17: the 31 px project line
//!   `type(name, 17, 45, 31, 'Ecz', D, 214)` above the 16 px mono host line
//!   `mono(detail, 19, 70, 16)` (`host + "  #" + num`).
//!
//! `F` sets the sun's centre and radius, and the folded tab's sun;
//! `C` shifts the six crests' height function and the folded tab's line count.
//! `D` is not read: the plate draws from `F`, `C` and the clock alone. The
//! light sky between the sun and the sea is the plate's own paper.
//!
//! Motion: only the foreground sea moves, at `0.9` rad/s (`phase = .9 · t`,
//! reduced in `f64`); the sun, the six crests, the project and host lines
//! stand still. A plate that may not animate (ID-05, MT-02) stands at phase
//! zero, and the folded tab never reads a clock.
//!
//! The folded tab is the Atlas 28 × 28 mini canvas scaled into the 26 px art
//! box: the sun `disk(5 + 4F, 8, [5, 8, 6, 4, 9][F], A)` and `1 + C` dark sine
//! lines `y = 13 + 4i + 2 · sin(.24x + F)` at 2.7 units, sampled at x = 0..27.
//! The four-unit line pitch becomes `4 · 26 / 28` logical pixels in the 26 px
//! box, and the fourth line still survives the crop.
//!
//! Inks follow the Atlas `volumeInk` for `k = 26`: the row is `#f4e9cd #14284a
//! #e34b31 #29579d #6fb0ba` (paper, ink, a, b, y) with `dark = false` because
//! `luminance(#f4e9cd) > .32`, so this is a light study in both themes. In
//! Full colour the paper is `mix(#f4e9cd, dye, .18)`, the ink
//! `mix(#14284a, dye, .11)`, the sun `mix(dye, #e34b31, .14)` and the
//! companion `mix(soft, #29579d, .22)` with `soft = mix(dye, white, .52)`; the
//! row's `y` stop is not painted and stays in the model proof. `k = 26` is not
//! in the Atlas theme-nudge list `[15, 16, 20, 24, 30]`, so no nudge applies.
//! Mono and Tinted take the mapped dye's pale ramp, 86% toward white, and map
//! each study stop through [`mode_stop`] before mixing, so a monochrome plate
//! carries no hue. The plate is pale in both themes, so [`Field::Pale`] is its
//! field.
//!
//! Deviations from the Atlas canvas, all recorded for review:
//!
//! - **AX-02 contrast floors.** The Atlas's sun `A` and companion `B` can fall
//!   below the shared 3:1 graphic floor over the lightly dyed paper, so
//!   [`sun_ink`], [`deep_ink`] and [`sea_ink`] hold each painted ink to
//!   [`GRAPHIC_CONTRAST`](palette::GRAPHIC_CONTRAST) over the reading's ground
//!   before painting. Text,
//!   muted, edge and dye floors come from the shared [`Reading`].
//! - **Text path.** The Atlas sets the project in its `Ecz` serif and the host
//!   in its `Data` mono. The app draws the project line in the configured
//!   project face at [`PROJECT_SCALE`] (`31 / 16` of the body, semibold) and
//!   the host line in the configured mono face at the body size through the
//!   shared role map, rather than the Atlas `D` and `F` inks. The Atlas's
//!   `detail` line states `host + "  #" + num`; the app's display list states
//!   the host, ordinal and code as separate `Role` parts, fitted and elided by
//!   the shared measure step rather than squashed by canvas `maxWidth`. The
//!   printed ordinal is the model's `#n` (which matches this branch's `#`
//!   splice; the Atlas `num2` zero-padded helper is not read here).
//! - **Text room.** The project's Atlas 214 px maximum is the shared 214 px
//!   room (`TEXT_LEAD = 17`, `TEXT_TRAIL = 161`); the Atlas host line's default
//!   300 px canvas maximum is not used. The host line starts two units in from
//!   the project (`HOST_LEAD = 2`), as in the Atlas.
//! - **Vertical text.** The two lines are centred as a column with the shared
//!   10 px line gap rather than placed on the Atlas baselines y = 45 and 70;
//!   at 200% text the plate grows with [`V_PAD`] and the canvas centres
//!   vertically, keeping every word inside (AX-02).
//! - **Stacking.** The project and host lines are nodes above the canvas, so
//!   the foreground sea never overprints the title.
//! - **Fold.** The folded tab keeps the shared 148 × 32 geometry, 5 px corners
//!   (the Atlas `.folio.mini` base radius, which `t26` does not override) and
//!   scales the 28-unit mini canvas into a 26 px art box, as the other volume
//!   studies do.

use std::sync::OnceLock;
use std::time::Instant;

use spaceport_settings::contrast::ink_on_chrome;
use spaceport_settings::{ColorMode, Theme, Tint};

use super::display::{Density, Metrics};
use super::measure::Rect;
use super::palette::{self, Field, Reading, Wash};

/// The painted plate — the sun, crests, sliding sea and folded tab — lives
/// beside this file in `paint.rs`, so the model here holds no GPUI type.
mod paint;

pub(crate) use paint::body;

/// The treatment ID Breakwater draws (PRD §52).
pub(crate) const TREATMENT: u8 = 27;

/// The size the project line is shaped at, against the body's `text_size`:
/// the Atlas draws the project name at 31 px and the host line at 16 px on the
/// 392 px plate (Atlas `type(name, 17, 45, 31, 'Ecz', D, 214)` and
/// `mono(detail, 19, 70, 16)`), 1.9375 times the body.
pub(crate) const PROJECT_SCALE: f32 = 31. / 16.;

/// The room the text column takes from the plate's leading edge: the Atlas
/// sets the project at x = 17 and the host line two units in at x = 19.
pub(crate) const TEXT_LEAD: f32 = 17.;

/// The Atlas project line's 214 px maximum width (`type(..., 214)`), which is
/// the shared project room.
pub(crate) const NAME_MAX: f32 = 214.;

/// The room the expanded plate keeps clear at its trailing edge: 392 − 17 −
/// 214, so the project and host lines share the Atlas 214-unit column and the
/// sea remains clear on the right.
pub(crate) const TEXT_TRAIL: f32 = PLATE_WIDTH - TEXT_LEAD - NAME_MAX;

/// Two units the Atlas steps the host line in from the project's origin:
/// `mono(detail, 19, 70, 16)` against `type(name, 17, …)`.
pub(crate) const HOST_LEAD: f32 = 2.;

/// The padding the expanded plate keeps above and below its two lines when it
/// grows, so a plate grown for larger text never clips them (AX-02).
pub(crate) const V_PAD: f32 = 12.;

/// The plate's 1 px border, which insets the art canvas.
pub(crate) const BORDER: f32 = 1.;

/// Breakwater's expanded plate: 392 × 116, square corners, a 10 px line gap
/// and no mark beside the text, because the sun, six crests and sea are the
/// plate's own canvas (PRD §52). The width is fixed, so the narrowest and
/// widest plates are one.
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

/// Breakwater's folded tab: 32 px tall, the Atlas `.folio.mini` 5 px corners
/// (which `.folio.t26` does not override), with the 28 × 28 mini canvas drawn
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
/// (Atlas `W = mini ? 28 : info[4]`, `info = [.., 392, 116]`), so one unit is
/// one logical pixel and there is nothing to stretch.
pub(crate) const PLATE_WIDTH: f32 = 392.;
pub(crate) const PLATE_HEIGHT: f32 = 116.;
pub(crate) const CANVAS_WIDTH: f32 = PLATE_WIDTH;
pub(crate) const CANVAS_HEIGHT: f32 = PLATE_HEIGHT;

/// The Atlas's 28 × 28 mini canvas for the volume studies (`W = mini ? 28 : …`).
pub(crate) const MINI_BOX: f32 = 28.;

/// How many points a disc is sampled into.
pub(crate) const CIRCLE_SAMPLES: usize = 64;

/// The sun's centre: `(263 + 22F, 34 + 4F)` and its five radii
/// `[15, 31, 20, 12, 28][F]`.
pub(crate) const SUN_X_BASE: f32 = 263.;
pub(crate) const SUN_X_STEP: f32 = 22.;
pub(crate) const SUN_Y_BASE: f32 = 34.;
pub(crate) const SUN_Y_STEP: f32 = 4.;
pub(crate) const SUN_RADII: [f32; 5] = [15., 31., 20., 12., 28.];

/// The six crests: `wave(252 + 26i, 102 − 26 · sin(.72i + .83C), 26, D)` for
/// `i = 0..6`.
pub(crate) const CRESTS: usize = 6;
pub(crate) const CREST_X_BASE: f32 = 252.;
pub(crate) const CREST_X_STEP: f32 = 26.;
pub(crate) const CREST_Y_BASE: f32 = 102.;
pub(crate) const CREST_Y_AMPLITUDE: f32 = 26.;
pub(crate) const CREST_INDEX_STEP: f32 = 0.72;
pub(crate) const CREST_CUT_STEP: f32 = 0.83;
pub(crate) const CREST_RADIUS: f32 = 26.;

/// The four paper arcs carved out of each wave: radius `r − 2 − 3.2i` for
/// `i = 0..4`, across the upper half circle, stroked 1.25 units wide.
pub(crate) const ARC_COUNT: usize = 4;
pub(crate) const ARC_INSET: f32 = 2.;
pub(crate) const ARC_STEP: f32 = 3.2;
pub(crate) const ARC_STROKE: f32 = 1.25;
pub(crate) const ARC_SAMPLES: usize = 24;

/// The sliding foreground sea: two rows of twelve 27-unit waves
/// `i = −1..10` at `x = 42i + 8 · sin(.9t + j) + 20j` and
/// `y = 113 + 13j + 5 · sin(.9t + .7i)`.
pub(crate) const SEA_ROWS: usize = 2;
pub(crate) const SEA_FIRST: i32 = -1;
pub(crate) const SEA_COUNT: usize = 12;
pub(crate) const SEA_STEP_X: f32 = 42.;
pub(crate) const SEA_DRIFT: f32 = 8.;
pub(crate) const SEA_ROW_X: f32 = 20.;
pub(crate) const SEA_ROW_Y: f32 = 13.;
pub(crate) const SEA_Y_BASE: f32 = 113.;
pub(crate) const SEA_Y_AMPLITUDE: f32 = 5.;
pub(crate) const SEA_PHASE_STEP: f32 = 0.7;
pub(crate) const SEA_RADIUS: f32 = 27.;

/// How fast the foreground sea's phase advances: `sin(.9t + …)`, so 0.9 rad/s
/// (Atlas `animate = t => …`; PRD §52).
pub(crate) const SEA_RATE: f64 = 0.9;

/// The folded tab's sun (`disk(5 + 4F, 8, [5, 8, 6, 4, 9][F], A)`) and its
/// `1 + C` dark sine lines `y = 13 + 4i + 2 · sin(.24x + F)`, sampled at
/// x = 0..27 in the Atlas 28-unit mini canvas and stroked 2.7 units wide.
pub(crate) const TAB_SUN_X_BASE: f32 = 5.;
pub(crate) const TAB_SUN_X_STEP: f32 = 4.;
pub(crate) const TAB_SUN_Y: f32 = 8.;
pub(crate) const TAB_SUN_RADII: [f32; 5] = [5., 8., 6., 4., 9.];
pub(crate) const TAB_LINE_Y: f32 = 13.;
pub(crate) const TAB_LINE_STEP: f32 = 4.;
pub(crate) const TAB_LINE_AMPLITUDE: f32 = 2.;
pub(crate) const TAB_LINE_FREQUENCY: f32 = 0.24;
pub(crate) const TAB_LINE_POINTS: usize = 28;
pub(crate) const TAB_LINE_STROKE: f32 = 2.7;

/// The Atlas's volume study palette for `k = 26`, in the table's order: paper,
/// ink, a, b and y (`'f4e9cd 14284a e34b31 29579d 6fb0ba'`).
pub(crate) const STUDY_PAPER: u32 = 0x00F4_E9CD;
pub(crate) const STUDY_INK: u32 = 0x0014_284A;
pub(crate) const STUDY_A: u32 = 0x00E3_4B31;
pub(crate) const STUDY_B: u32 = 0x0029_579D;
/// The fifth stop the Atlas volume model derives; this branch paints no `y`
/// stop, so only the model proof reads it.
#[cfg(test)]
pub(crate) const STUDY_Y: u32 = 0x006F_B0BA;

/// How far the session's dye mixes into the study's stock and ink (Atlas
/// `volumeInk` for `k = 26` on its light stock: paper `mix(paper, dye, .18)`,
/// ink `mix(ink, dye, .11)`).
pub(crate) const PAPER_DYE_SHARE: f32 = 0.18;
pub(crate) const INK_DYE_SHARE: f32 = 0.11;
/// How far the soft ink mixes the dye toward white (Atlas `p.b`).
pub(crate) const SOFT_SHARE: f32 = 0.52;
/// How far the session's inks mix into the study's stops (Atlas `volumeInk` on
/// the light stock: `a = mix(dye, a, .14)`, `b = mix(soft, b, .22)`,
/// `y = mix(other, y, .45)`).
pub(crate) const A_SHARE: f32 = 0.14;
pub(crate) const B_SHARE: f32 = 0.22;
#[cfg(test)]
pub(crate) const Y_SHARE: f32 = 0.45;
/// The Atlas theme-nudge list is `[15, 16, 20, 24, 30]`; `k = 26` is not in it,
/// so the stock stays the same in both interface themes.
#[cfg(test)]
pub(crate) const THEME_NUDGE_LIST: [u8; 5] = [15, 16, 20, 24, 30];
/// The share Mono and Tinted mix the mapped dye toward white for the pale
/// stock, as Afterimage and Primary do.
pub(crate) const MODE_STOCK_SHARE: f32 = 0.86;

/// The drawing operations one expanded plate paints, at most: the sun, six
/// crests (a disc and four arcs each), and two rows of twelve foreground
/// waves (a disc and four arcs each). An explicit bounded proxy, not a frame
/// time — the native frame and GPU cost stays owed on #1384.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize =
    1 + CRESTS * (1 + ARC_COUNT) + SEA_ROWS * SEA_COUNT * (1 + ARC_COUNT);

/// How many draw operations one plate paints for `density`: every form and
/// cut paints the sun, six crests and two rows of twelve foreground waves; the
/// folded tab paints its sun and `1 + C` sine lines. A bounded proxy, never a
/// timing.
#[cfg(test)]
pub(crate) fn primitive_count(form: u8, cut: u8, density: Density) -> usize {
    let _ = clamped_form(form);
    match density {
        Density::Expanded => MAX_PRIMITIVES,
        Density::Tab => 1 + 1 + usize::from(clamped_cut(cut)),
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

/// The sun's centre `(263 + 22F, 34 + 4F)`.
pub(crate) fn sun_centre(form: u8) -> (f32, f32) {
    let form = f32::from(clamped_form(form));
    (
        SUN_X_BASE + SUN_X_STEP * form,
        SUN_Y_BASE + SUN_Y_STEP * form,
    )
}

/// The sun's radius `[15, 31, 20, 12, 28][F]`.
pub(crate) fn sun_radius(form: u8) -> f32 {
    SUN_RADII[usize::from(clamped_form(form))]
}

/// The `index` — th of the six crests: `(252 + 26i, 102 − 26 · sin(.72i +
/// .83C))` (Atlas `wave(252 + 26i, 102 − 26 sin(i*.72 + cut*.83), 26, D)`).
pub(crate) fn crest_centre(index: usize, cut: u8) -> (f32, f32) {
    let i = index as f32;
    (
        CREST_X_BASE + CREST_X_STEP * i,
        CREST_Y_BASE
            - CREST_Y_AMPLITUDE
                * (CREST_INDEX_STEP * i + CREST_CUT_STEP * f32::from(clamped_cut(cut))).sin(),
    )
}

/// The six crest centres for `C`, in the Atlas's painting order.
pub(crate) fn crests(cut: u8) -> Vec<(f32, f32)> {
    (0..CRESTS).map(|index| crest_centre(index, cut)).collect()
}

/// The four paper arc radii carved out of a wave of `radius`: `r − 2 − 3.2i`
/// for `i = 0..4`.
pub(crate) fn arc_radii(radius: f32) -> [f32; ARC_COUNT] {
    std::array::from_fn(|index| radius - ARC_INSET - ARC_STEP * index as f32)
}

/// The upper half-circle of `radius` about `centre`, from angle π to 2π,
/// sampled [`ARC_SAMPLES`] times inclusive, in the sheet's canvas.
pub(crate) fn arc_points(centre: (f32, f32), radius: f32) -> Vec<(f32, f32)> {
    (0..=ARC_SAMPLES)
        .map(|step| {
            let angle =
                std::f32::consts::PI + std::f32::consts::PI * step as f32 / ARC_SAMPLES as f32;
            (
                centre.0 + radius * angle.cos(),
                centre.1 + radius * angle.sin(),
            )
        })
        .collect()
}

/// A full circle of `radius` about `centre`, sampled [`CIRCLE_SAMPLES`] times
/// from angle zero, in the sheet's canvas.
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

/// Where the `index` — th foreground wave of `row` stands at `phase`
/// (`t = .9 · elapsed`): `x = 42i + 8 sin(phase + row) + 20 row` and
/// `y = 113 + 13 row + 5 sin(phase + .7i)` for `i = −1..10` (Atlas `animate`).
pub(crate) fn sea_wave(row: u8, index: usize, phase: f32) -> (f32, f32) {
    let row = row.min(1);
    let index = index.min(SEA_COUNT.saturating_sub(1));
    let i = SEA_FIRST + index as i32;
    let i_f = i as f32;
    let row_f = f32::from(row);
    (
        SEA_STEP_X * i_f + SEA_DRIFT * (phase + row_f).sin() + row_f * SEA_ROW_X,
        SEA_Y_BASE + row_f * SEA_ROW_Y + SEA_Y_AMPLITUDE * (phase + i_f * SEA_PHASE_STEP).sin(),
    )
}

/// The twelve wave centres of one foreground row `row` at `phase`.
pub(crate) fn sea_row(row: u8, phase: f32) -> Vec<(f32, f32)> {
    (0..SEA_COUNT)
        .map(|index| sea_wave(row, index, phase))
        .collect()
}

/// The folded tab's sun centre `(5 + 4F, 8)` on the 28-unit mini canvas.
pub(crate) fn tab_sun_centre(form: u8) -> (f32, f32) {
    (
        TAB_SUN_X_BASE + TAB_SUN_X_STEP * f32::from(clamped_form(form)),
        TAB_SUN_Y,
    )
}

/// The folded tab's sun radius `[5, 8, 6, 4, 9][F]`.
pub(crate) fn tab_sun_radius(form: u8) -> f32 {
    TAB_SUN_RADII[usize::from(clamped_form(form))]
}

/// The folded tab's `1 + C` dark sine lines: for `i = 0..=C`, twenty-eight
/// points `(x, 13 + 4i + 2 sin(.24x + F))` at x = 0..27 on the 28-unit mini
/// canvas.
pub(crate) fn tab_lines(form: u8, cut: u8) -> Vec<Vec<(f32, f32)>> {
    let form = f32::from(clamped_form(form));
    (0..=clamped_cut(cut))
        .map(|line| {
            (0..TAB_LINE_POINTS)
                .map(|x| {
                    let x = x as f32;
                    (
                        x,
                        TAB_LINE_Y
                            + TAB_LINE_STEP * f32::from(line)
                            + TAB_LINE_AMPLITUDE * (TAB_LINE_FREQUENCY * x + form).sin(),
                    )
                })
                .collect()
        })
        .collect()
}

/// When this process first drew a Breakwater plate: one clock across every
/// window and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The foreground sea's phase at `elapsed` seconds: `0.9 · elapsed`, reduced
/// to one turn in `f64` before the cast so a window open for weeks keeps its
/// place.
pub(crate) fn phase_at(elapsed: f64) -> f32 {
    (elapsed * SEA_RATE).rem_euclid(std::f64::consts::TAU) as f32
}

/// The foreground sea's phase now: zero where the plate may not animate
/// (ID-05, MT-02) or on the folded tab, which never reads a clock, and `0.9t`
/// otherwise.
pub(crate) fn phase(animates: bool, density: Density) -> f32 {
    if !animates || density != Density::Expanded {
        return 0.;
    }
    let elapsed = crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64();
    phase_at(elapsed)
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

/// The plate's stock for a session's wash, before AX-02's contrast pass:
/// `mix(#f4e9cd, dye, .18)` in Full colour and the mapped dye mixed 86% to
/// white in Mono and Tinted. The plate is the same light paper in both
/// interface themes because `k = 26` is not in the Atlas nudge list.
pub(crate) fn stock(wash: Wash, mode: ColorMode, field: Field) -> Wash {
    let ground = match (field, mode) {
        (Field::Pale, ColorMode::Full) => palette::blend(STUDY_PAPER, wash.mark, PAPER_DYE_SHARE),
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

/// The Atlas ink `F`/`D` for the light study: `mix(#14284a, dye, .11)`, with
/// the fixed stop mapped into `mode`'s ramp before mixing.
pub(crate) fn study_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(mode_stop(STUDY_INK, mode, hue), reading.mark, INK_DYE_SHARE)
}

/// The Atlas dyed sun `A`: `mix(dye, #e34b31, .14)`, with the fixed stop
/// mapped into `mode`'s ramp before mixing.
pub(crate) fn accent_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(reading.mark, mode_stop(STUDY_A, mode, hue), A_SHARE)
}

/// The Atlas companion `B`: `mix(soft, #29579d, .22)`, with the fixed stop
/// mapped into `mode`'s ramp before mixing.
pub(crate) fn companion_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(soft(reading), mode_stop(STUDY_B, mode, hue), B_SHARE)
}

/// The Atlas third ink `Y` the volume model derives despite Breakwater painting
/// no `y` stop: `mix(second ink, #6fb0ba, .45)`.
#[cfg(test)]
pub(crate) fn accent_y(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(reading.contour, mode_stop(STUDY_Y, mode, hue), Y_SHARE)
}

/// `colour` held to [`GRAPHIC_CONTRAST`](palette::GRAPHIC_CONTRAST) over the
/// plate `reading` paints: AX-02 moves a stop only as far as the floor needs.
pub(crate) fn held(colour: u32, reading: Reading, target: f32) -> u32 {
    ink_on_chrome(colour, [reading.ground; 3], target)
}

/// The painted deep ink `D`: the crests, the upper foreground sea and the
/// folded tab's sine lines, held to the graphic floor over the paper.
pub(crate) fn deep_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(
        study_ink(reading, mode, hue),
        reading,
        palette::GRAPHIC_CONTRAST,
    )
}

/// The painted sun `A`: held to the graphic floor over the paper.
pub(crate) fn sun_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(
        accent_ink(reading, mode, hue),
        reading,
        palette::GRAPHIC_CONTRAST,
    )
}

/// The painted companion `B` of the lower foreground row: held to the graphic
/// floor over the paper.
pub(crate) fn sea_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(
        companion_ink(reading, mode, hue),
        reading,
        palette::GRAPHIC_CONTRAST,
    )
}

/// Whether the study stock is the dark branch of `volumeInk`: Breakwater's
/// `#f4e9cd` is a light stock (`luminance(#f4e9cd) > .32`), so `dark` is false
/// and the field is [`Field::Pale`] in both themes.
#[cfg(test)]
pub(crate) fn study_is_dark() -> bool {
    spaceport_settings::contrast::luminance(STUDY_PAPER) < 0.32
}

/// Where one plate's sheet stands, in the plate's own pixels: the canvas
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
    /// The expanded plate's frame: the plate's own 392 × 116 canvas at one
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

    /// A point of the sheet's canvas in the window's pixels.
    pub(crate) fn point(&self, x: f32, y: f32) -> (f32, f32) {
        (self.x + x * self.u, self.y + y * self.u)
    }
}

/// The art canvas in the expanded plate: the whole plate inside its 1 px
/// border (PRD §52).
pub(crate) fn art_box(rect: Rect) -> Rect {
    Rect::new(
        rect.left + BORDER,
        rect.top + BORDER,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    )
}

/// The art box in the folded tab: the 26 px mini canvas box at the tab's
/// leading inset, on the physical left in every locale (PRD §52).
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}
