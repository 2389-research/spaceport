// ABOUTME: Two Pass's art (Atlas volumeArt ix = 18, treatment 34): the 375 × 106 two-ink plate, its graduated halftone, moving knockout stripes and folded ink discs.
// ABOUTME: Data and plain geometry: the Atlas volume study, the screen and stripe geometry, the folded tab discs and lines, and the inks.

//! Treatment 34, Two Pass (PRD §59, Atlas `volumeArt` `ix = 18`): a 375 × 106
//! px plate with square corners (Atlas `.folio.t33 { border-radius: 0 }`), one
//! of the volume studies the Atlas draws in its own canvas at the plate's own
//! size (`volumeArt`, `volume[18]`, `k = 33`, `ix = k − 15 = 18`, so the canvas
//! is 375 × 106 with no stretch). The treatment's `k` is `treatment − 1 = 33`
//! and its CSS class is `t33`; the Atlas table and branch are the design's
//! source of truth and PRD §59 is an outline.
//!
//! The expanded plate follows that branch in the Atlas's painting order:
//!
//! - the **dyed disc**: `disk(70, 53, 50, A)`, one solid circular ink field on
//!   the paper to the left of the type;
//! - the **graduated halftone**:
//!   `dotscreen(89, 50, 52, B, 4, .27 + .34F)`, a 52-unit circular screen at
//!   `(89, 50)` rotated by `0.27 + 0.34F` radians. Its four-unit grid visits
//!   `i, j = −52 … 48` in steps of 4 and keeps every point with
//!   `i² + j² < 52²` — 517 dots — each dot at `(i, j)` of the rotated screen
//!   drawn in the companion ink `B` at radius
//!   `4 · (0.27 + 0.24 · (j + 52) / 52 / 2)`, so the dots grow from 1.117
//!   units at the top to 2.003 at the bottom of the rotated screen;
//! - the **knockout stripes**: at `(53 + 6 sin(0.84t), 54)`, rotated by
//!   `0.65F`, the Atlas draws paper-coloured lines (`P`, 1.7 units wide) from
//!   `(j, −√(46² − j²))` to `(j, +√(46² − j²))` for
//!   `j = −42 … 42` in steps of `[5, 8, 12, 4][C]`, so the paper knocks
//!   through both ink fields inside a 46-unit circle;
//! - the **words**: the project line at x = 151 (`type(name, 151, 53, 32,
//!   'Space', F, 190)`) above the host line at x = 153 (`mono(detail, 153, 81,
//!   16, F)`).
//!
//! `F` sets the halftone screen's angle (`0.27 + 0.34F`), the stripe angle
//! (`0.65F`) and the folded tab's rotation; `C` sets the stripe pitch
//! (`[5, 8, 12, 4][C]`) and the folded tab's line pitch (`[4, 6, 9, 3][C]`).
//! `D` is not read: the plate is drawn from `F`, `C` and the clock alone.
//!
//! Motion: only the knockout stripes move, carrying their 46-unit circle left
//! and right by at most 6 units (`x = 53 + 6 sin(0.84t)`); the dyed disc, the
//! halftone screen and the words stand still. A plate that may not animate
//! (ID-05, MT-02) stands at its rest frame, phase zero → `x = 53`, and the
//! folded tab never reads a clock.
//!
//! The folded tab is the Atlas 28 × 28 mini canvas scaled into the 26 px art
//! box: rotated by `0.65F` about `(14, 14)`, two 9-unit discs at the local
//! centres `(−5, 0)` and `(5, 0)` in the accent `A` and companion `B`, and
//! paper-coloured 1.4-unit lines from `(j, −7)` to `(j, 8)` for `j = −9 … 9`
//! in steps of `[4, 6, 9, 3][C]`. The 10-unit offset between the two disc
//! centres stays readable in every rotation and pitch. The tab's corners are
//! square because the Atlas `.folio.mini:is(…, .t33)` sets `border-radius: 0`.
//!
//! Inks follow the Atlas `volumeInk` for `k = 33`: the row is `#fff1df #231e3e
//! #ff475b #2b58c7 #ff9d32` (paper, ink, a, b, y) with `dark = false` because
//! `luminance(#fff1df) > .32`, so this is a light study in both themes and
//! `light = paper` (`L = P`), `deep = ink` (`D = F`). In Full colour the paper
//! is `mix(#fff1df, dye, .18)`, the ink `mix(#231e3e, dye, .11)`, the accent
//! `mix(dye, #ff475b, .14)` and the companion `mix(soft, #2b58c7, .22)` with
//! `soft = mix(dye, white, .52)`; the row's `y` stop mixes the reading's
//! second ink 45% into `#ff9d32` but this branch paints neither `y` nor the
//! study's ink stop, so they live in the volume model and the ink proof alone.
//! `k = 33` is not in the Atlas theme-nudge list `[15, 16, 20, 24, 30]`, so no
//! nudge applies. Mono and Tinted map each study stop through [`mode_stop`]
//! before the blends and keep the mapped dye mixed 86% toward white for the
//! pale stock, as Breakwater does. The study is light, so [`Field::Pale`] is its
//! field.
//!
//! Deviations from the Atlas canvas, all recorded for review:
//!
//! - **PRD prose vs Atlas stacking.** PRD §59 says one ink field is exposed
//!   through angled knockout stripes; the Atlas (`ix === 18`) draws the solid
//!   accent disc, the companion graduated halftone, then the paper-coloured
//!   stripes over both inside the swinging 46-unit circle. This module follows
//!   the Atlas branch.
//! - **AX-02 contrast floors.** The Atlas's accent `A` and companion `B` can
//!   fall below the shared 3:1 graphic floor over the lightly dyed paper, so
//!   [`disc_ink`] and [`screen_ink`] hold the painted disc and halftone to
//!   [`GRAPHIC_CONTRAST`](palette::GRAPHIC_CONTRAST) over the reading's ground
//!   before painting. The paper stripes are the reading's own ground, painted
//!   as the Atlas knockout, and carry no floor of their own. Text, muted, edge
//!   and dye floors come from the shared [`Reading`].
//! - **Text path.** The Atlas sets the project in its `Space` face and the host
//!   in its `Data` mono, both in the ink `F`. The app draws the project line in
//!   the configured project face at [`PROJECT_SCALE`] (`32 / 16 = 2` times the
//!   body, semibold) and the host line in the configured mono face at the body
//!   size through the shared role map, rather than the Atlas `F` ink. The
//!   Atlas's `name` is the model's project line and its `detail` is the model's
//!   host, ordinal and code parts, fitted and elided by the shared measure step
//!   rather than squashed by canvas `maxWidth`; the host line starts two units
//!   in from the project ([`MONO_INDENT`]).
//! - **Text room.** The project's Atlas 190 px maximum is the shared 190 px
//!   room (`TEXT_LEAD = 151`, `TEXT_TRAIL = 34`); the Atlas host line's default
//!   300 px canvas maximum is not used.
//! - **Vertical text.** The two lines are centred as a column with a 12 px line
//!   gap — the Atlas's 28-unit baseline span (53 → 81) less its 16 px host line
//!   — and at 200% text the plate grows with [`V_PAD`] and the canvas centres
//!   vertically, keeping every word inside (AX-02).
//! - **Stacking.** The project and host lines are nodes above the canvas, so
//!   the knockout stripes never overprint the title or the host line.
//! - **Clipping.** The canvas sits inside the plate's 1 px border and clips to
//!   the art box, so the halftone's edge dots are cut at the plate's bounds as
//!   the Atlas canvas clips at its own 375 × 106 bounds.
//! - **Halftone edge.** The graduated radius at the last grid row is 2.003
//!   units against the 4-unit period, as the Atlas states; the bottom-row dots
//!   meet their neighbours by 0.003 units and every narrower stripe pitch keeps
//!   a positive gap at fractional display scales (the narrowest expanded pitch
//!   is 4 with 1.7-unit lines and the narrowest tab pitch is 3 with 1.4-unit
//!   lines).
//! - **Fold.** The folded tab keeps the shared 148 × 32 geometry and scales the
//!   28-unit mini canvas into a 26 px art box, so its 1.4-unit lines become
//!   1.3 logical pixels and its 3-unit narrowest pitch 2.786 logical pixels.
//!   Its corners are square (Atlas `.folio.mini:is(…, .t33)`).

use std::sync::OnceLock;
use std::time::Instant;

use spaceport_settings::contrast::ink_on_chrome;
use spaceport_settings::{ColorMode, Theme, Tint};

use super::display::{Density, Metrics};
use super::measure::Rect;
use super::palette::{self, Field, Reading, Wash};

/// The painted plate — the disc, the halftone, the stripes and the folded tab —
/// lives beside this file in `paint.rs`, so the model here holds no GPUI type.
mod paint;

pub(crate) use paint::body;

/// The treatment ID Two Pass draws (PRD §59).
pub(crate) const TREATMENT: u8 = 34;

/// The size the project line is shaped at, against the body's `text_size`: the
/// Atlas draws the project name at 32 px and the host line at 16 px on the
/// 375 px plate (Atlas `type(name, 151, 53, 32, 'Space', F, 190)` and
/// `mono(detail, 153, 81, 16, F)`), twice the body.
pub(crate) const PROJECT_SCALE: f32 = 32. / 16.;

/// The room the text column takes from the plate's leading edge: the Atlas
/// sets the project at x = 151.
pub(crate) const TEXT_LEAD: f32 = 151.;

/// The Atlas sets the host line at x = 153, two units in from the project
/// inside the same column (`mono(detail, 153, 81, 16, F)`).
pub(crate) const MONO_LEAD: f32 = 153.;

/// The two units the host line is set in from the project ([`MONO_LEAD`]
/// against [`TEXT_LEAD`]).
pub(crate) const MONO_INDENT: f32 = MONO_LEAD - TEXT_LEAD;

/// The Atlas project line's 190 px maximum width (`type(..., 190)`), which is
/// the shared project room.
pub(crate) const NAME_MAX: f32 = 190.;

/// The room the expanded plate keeps clear at its trailing edge: 375 − 151 −
/// 190, so the project and host lines share the Atlas 190-unit column and the
/// halftone and stripes remain clear on the right.
pub(crate) const TEXT_TRAIL: f32 = PLATE_WIDTH - TEXT_LEAD - NAME_MAX;

/// The Atlas project line's baseline on the 106-unit plate
/// (`type(name, 151, 53, 32, …)`).
#[cfg(test)]
pub(crate) const PROJECT_BASELINE: f32 = 53.;

/// The Atlas host line's baseline on the 106-unit plate
/// (`mono(detail, 153, 81, 16)`).
#[cfg(test)]
pub(crate) const MONO_BASELINE: f32 = 81.;

/// The 16 px host line the Atlas sets on the 106-unit plate; the 12 px gap is
/// the 28-unit baseline span less that line.
#[cfg(test)]
pub(crate) const HOST_LINE: f32 = 16.;

/// The 12 px gap between the two lines: the Atlas 28-unit baseline span
/// (53 → 81) less its 16 px host line.
pub(crate) const LINE_GAP: f32 = 12.;

/// The padding the expanded plate keeps above and below its two lines when it
/// grows, so a plate grown for larger text never clips them (AX-02).
pub(crate) const V_PAD: f32 = 12.;

/// The plate's 1 px border, which insets the art canvas.
pub(crate) const BORDER: f32 = 1.;

/// Two Pass's expanded plate: 375 × 106, square corners
/// (`.folio.t33 { border-radius: 0 }`), a 12 px line gap between the 32 px
/// project line's foot at y = 53 and the 16 px host line's foot at y = 81, and
/// no mark beside the text, because the two ink fields are the plate's own
/// canvas. The width is fixed, so the narrowest and widest plates are one.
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

/// Two Pass's folded tab: 32 px tall, square corners (Atlas
/// `.folio.mini:is(…, .t33) { border-radius: 0 }`), with the 28 × 28 mini
/// canvas drawn in the 26 px art box that leads the initials, host, ordinal and
/// code.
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
/// (`info = volume[18] = [.., 375, 106]`), so one unit is one logical pixel and
/// there is nothing to stretch.
pub(crate) const PLATE_WIDTH: f32 = 375.;
pub(crate) const PLATE_HEIGHT: f32 = 106.;
pub(crate) const CANVAS_WIDTH: f32 = PLATE_WIDTH;
pub(crate) const CANVAS_HEIGHT: f32 = PLATE_HEIGHT;

/// The Atlas's 28 × 28 mini canvas for the volume studies (`W = mini ? 28 : …`).
pub(crate) const MINI_BOX: f32 = 28.;

/// How many points a disc is sampled into.
pub(crate) const CIRCLE_SAMPLES: usize = 64;

/// The solid accent disc `disk(70, 53, 50, A)`.
pub(crate) const DISC_CENTRE: (f32, f32) = (70., 53.);
pub(crate) const DISC_RADIUS: f32 = 50.;

/// The graduated halftone `dotscreen(89, 50, 52, B, 4, .27 + .34F)`: its
/// centre, radius, four-unit grid and screen-angle base and step.
pub(crate) const SCREEN_CENTRE: (f32, f32) = (89., 50.);
pub(crate) const SCREEN_RADIUS: f32 = 52.;
pub(crate) const SCREEN_PERIOD: f32 = 4.;
pub(crate) const SCREEN_ANGLE_BASE: f32 = 0.27;
pub(crate) const SCREEN_ANGLE_STEP: f32 = 0.34;

/// The graduated dot radius `period · (0.27 + 0.24 · (j + r) / r / 2)`.
pub(crate) const SCREEN_DOT_RADIUS_BASE: f32 = 0.27;
pub(crate) const SCREEN_DOT_RADIUS_GROWTH: f32 = 0.24;

/// How many dots the four-unit grid inside the 52-unit screen draws.
pub(crate) const SCREEN_DOT_COUNT: usize = 517;

/// The moving knockout stripes: a 46-unit circle at
/// `(53 + 6 sin(0.84t), 54)` rotated by `0.65F`, paper-coloured lines 1.7 units
/// wide at `j = −42 … 42` in steps of `[5, 8, 12, 4][C]`.
pub(crate) const STRIPE_X_BASE: f32 = 53.;
pub(crate) const STRIPE_Y: f32 = 54.;
pub(crate) const STRIPE_SWING: f32 = 6.;
pub(crate) const STRIPE_RADIUS: f32 = 46.;
pub(crate) const STRIPE_ANGLE_STEP: f32 = 0.65;
pub(crate) const STRIPE_PITCHES: [f32; 4] = [5., 8., 12., 4.];
pub(crate) const STRIPE_WIDTH: f32 = 1.7;
pub(crate) const STRIPE_START: f32 = -42.;
pub(crate) const STRIPE_LIMIT: f32 = 43.;

/// How fast the stripes' swing runs: `sin(0.84t)`, so 0.84 rad/s (Atlas
/// `animate = t => …`; PRD §59).
pub(crate) const STRIPE_RATE: f64 = 0.84;

/// The folded tab's two 9-unit discs on the 28-unit mini canvas: at the local
/// centres `(−5, 0)` and `(5, 0)` rotated by `0.65F` about `(14, 14)`, and the
/// paper-coloured 1.4-unit lines `(j, −7) → (j, 8)` for `j = −9 … 9` in steps
/// of `[4, 6, 9, 3][C]`.
pub(crate) const TAB_CENTRE: f32 = 14.;
pub(crate) const TAB_OFFSET: f32 = 5.;
pub(crate) const TAB_DISC_RADIUS: f32 = 9.;
pub(crate) const TAB_ANGLE_STEP: f32 = 0.65;
pub(crate) const TAB_PITCHES: [f32; 4] = [4., 6., 9., 3.];
pub(crate) const TAB_LINE_START: f32 = -9.;
pub(crate) const TAB_LINE_LIMIT: f32 = 9.;
pub(crate) const TAB_LINE_TOP: f32 = -7.;
pub(crate) const TAB_LINE_BOTTOM: f32 = 8.;
pub(crate) const TAB_LINE_WIDTH: f32 = 1.4;

/// The Atlas's volume study palette for `k = 33`, in the table's order: paper,
/// ink, a, b and y (`'fff1df 231e3e ff475b 2b58c7 ff9d32'`).
pub(crate) const STUDY_PAPER: u32 = 0x00FF_F1DF;
/// The study's ink `F`/`D`; this branch paints no ink stop because the words
/// take the shared role map, so only the model proof reads it.
#[cfg(test)]
pub(crate) const STUDY_INK: u32 = 0x0023_1E3E;
pub(crate) const STUDY_A: u32 = 0x00FF_475B;
pub(crate) const STUDY_B: u32 = 0x002B_58C7;
/// The fifth stop the Atlas volume model derives; this branch paints no `y`
/// stop, so only the model proof reads it.
#[cfg(test)]
pub(crate) const STUDY_Y: u32 = 0x00FF_9D32;

/// How far the session's dye mixes into the study's pale stock and ink (Atlas
/// `volumeInk` for `k = 33` on its light stock: paper `mix(paper, dye, .18)`,
/// ink `mix(ink, dye, .11)`).
pub(crate) const PAPER_DYE_SHARE: f32 = 0.18;
#[cfg(test)]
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
/// The Atlas theme-nudge list is `[15, 16, 20, 24, 30]`; `k = 33` is not in it,
/// so the stock stays the same in both interface themes.
#[cfg(test)]
pub(crate) const THEME_NUDGE_LIST: [u8; 5] = [15, 16, 20, 24, 30];
/// The share Mono and Tinted mix the mapped dye toward white for the pale
/// stock, as Breakwater does.
pub(crate) const MODE_STOCK_SHARE: f32 = 0.86;

/// How many expanded knockout stripes one plate paints at most: the 4-unit
/// pitch (`C = 3`) draws 22 lines across the 46-unit circle.
#[cfg(test)]
pub(crate) const STRIPE_COUNT_MAX: usize = 22;

/// The drawing operations one expanded plate paints, at most: the dyed disc,
/// the 517 halftone dots, and the 22 knockout stripes at the narrowest pitch.
/// An explicit bounded proxy, not a frame time — the native frame and GPU cost
/// stays owed on #1384, and batching the halftone's dots into one path is a
/// follow-up for that measurement.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize = 1 + SCREEN_DOT_COUNT + STRIPE_COUNT_MAX;

/// How many draw operations one plate paints for `density`: the expanded plate
/// paints its dyed disc, its 517 dots and its cut's stripe count; the folded
/// tab paints its two discs and its cut's line count. A bounded proxy, never a
/// timing.
#[cfg(test)]
pub(crate) fn primitive_count(form: u8, cut: u8, density: Density) -> usize {
    let _ = clamped_form(form);
    match density {
        Density::Expanded => 1 + SCREEN_DOT_COUNT + stripe_offsets(cut).len(),
        Density::Tab => 2 + tab_offsets(cut).len(),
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

/// `point` rotated by `angle` radians about the origin, as the Atlas
/// `at(x, y, r, …)` rotates its canvas before translating.
fn rotate(point: (f32, f32), angle: f32) -> (f32, f32) {
    let (sin, cos) = angle.sin_cos();
    (point.0 * cos - point.1 * sin, point.0 * sin + point.1 * cos)
}

/// The halftone screen's angle `0.27 + 0.34F`, in radians.
pub(crate) fn screen_angle(form: u8) -> f32 {
    SCREEN_ANGLE_BASE + SCREEN_ANGLE_STEP * f32::from(clamped_form(form))
}

/// One dot of the graduated halftone: its centre in the sheet's canvas and its
/// radius in sheet units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Dot {
    /// The dot's centre on the plate's canvas.
    pub(crate) centre: (f32, f32),
    /// The dot's radius on the plate's canvas.
    pub(crate) radius: f32,
}

/// The graduated halftone's 517 dots for `form`, in the Atlas's grid order
/// (local `i` outer, local `j` inner): every four-unit grid point inside the
/// 52-unit screen, rotated by [`screen_angle`] about `(89, 50)` and drawn at
/// radius `4 · (0.27 + 0.24 · (j + 52) / 52 / 2)`.
pub(crate) fn screen_dots(form: u8) -> Vec<Dot> {
    let angle = screen_angle(form);
    let r = SCREEN_RADIUS;
    let mut dots = Vec::with_capacity(SCREEN_DOT_COUNT);
    let mut i = -r;
    while i < r {
        let mut j = -r;
        while j < r {
            if i * i + j * j < r * r {
                let radius = SCREEN_PERIOD
                    * (SCREEN_DOT_RADIUS_BASE + SCREEN_DOT_RADIUS_GROWTH * (j + r) / r / 2.);
                let (x, y) = rotate((i, j), angle);
                dots.push(Dot {
                    centre: (SCREEN_CENTRE.0 + x, SCREEN_CENTRE.1 + y),
                    radius,
                });
            }
            j += SCREEN_PERIOD;
        }
        i += SCREEN_PERIOD;
    }
    dots
}

/// The knockout stripes' local columns `j = −42 … 42` in steps of
/// `[5, 8, 12, 4][C]` (`j < 43`).
pub(crate) fn stripe_offsets(cut: u8) -> Vec<f32> {
    let pitch = stripe_pitch(cut);
    let mut offsets = Vec::new();
    let mut j = STRIPE_START;
    while j < STRIPE_LIMIT {
        offsets.push(j);
        j += pitch;
    }
    offsets
}

/// The knockout stripes' rotation `0.65F` radians.
pub(crate) fn stripe_angle(form: u8) -> f32 {
    STRIPE_ANGLE_STEP * f32::from(clamped_form(form))
}

/// The stripe pitch `[5, 8, 12, 4][C]`.
pub(crate) fn stripe_pitch(cut: u8) -> f32 {
    STRIPE_PITCHES[usize::from(clamped_cut(cut))]
}

/// The stripes' circle centre across the plate at `phase`:
/// `53 + 6 sin(phase)`.
pub(crate) fn stripe_x(phase: f32) -> f32 {
    STRIPE_X_BASE + STRIPE_SWING * phase.sin()
}

/// The knockout stripes for `form`, `cut` at `phase`, as `(from, to)` pairs in
/// the sheet's canvas: each local column `j` reaches
/// `(j, ±√(46² − j²))`, rotated by `0.65F` about the circle's origin and
/// translated to `(53 + 6 sin(phase), 54)`.
pub(crate) fn stripe_segments(form: u8, cut: u8, phase: f32) -> Vec<((f32, f32), (f32, f32))> {
    let angle = stripe_angle(form);
    let x = stripe_x(phase);
    stripe_offsets(cut)
        .into_iter()
        .map(|j| {
            let h = (STRIPE_RADIUS * STRIPE_RADIUS - j * j).sqrt();
            let from = rotate((j, -h), angle);
            let to = rotate((j, h), angle);
            ((x + from.0, STRIPE_Y + from.1), (x + to.0, STRIPE_Y + to.1))
        })
        .collect()
}

/// The folded tab's rotation `0.65F` radians.
pub(crate) fn tab_angle(form: u8) -> f32 {
    TAB_ANGLE_STEP * f32::from(clamped_form(form))
}

/// The folded tab's line pitch `[4, 6, 9, 3][C]`.
pub(crate) fn tab_pitch(cut: u8) -> f32 {
    TAB_PITCHES[usize::from(clamped_cut(cut))]
}

/// The folded tab's two disc centres on the 28-unit mini canvas: the local
/// centres `(−5, 0)` and `(5, 0)` rotated by `0.65F` about `(14, 14)`.
pub(crate) fn tab_disc_centres(form: u8) -> ((f32, f32), (f32, f32)) {
    let angle = tab_angle(form);
    let first = rotate((-TAB_OFFSET, 0.), angle);
    let second = rotate((TAB_OFFSET, 0.), angle);
    (
        (TAB_CENTRE + first.0, TAB_CENTRE + first.1),
        (TAB_CENTRE + second.0, TAB_CENTRE + second.1),
    )
}

/// The folded tab's line columns `j = −9 … 9` in steps of
/// `[4, 6, 9, 3][C]`.
pub(crate) fn tab_offsets(cut: u8) -> Vec<f32> {
    let pitch = tab_pitch(cut);
    let mut offsets = Vec::new();
    let mut j = TAB_LINE_START;
    while j <= TAB_LINE_LIMIT {
        offsets.push(j);
        j += pitch;
    }
    offsets
}

/// The folded tab's paper lines for `form`, `cut`, as `(from, to)` pairs on the
/// 28-unit mini canvas: each local column `j` runs from `(j, −7)` to `(j, 8)`,
/// rotated by `0.65F` about `(14, 14)`.
pub(crate) fn tab_lines(form: u8, cut: u8) -> Vec<((f32, f32), (f32, f32))> {
    let angle = tab_angle(form);
    tab_offsets(cut)
        .into_iter()
        .map(|j| {
            let from = rotate((j, TAB_LINE_TOP), angle);
            let to = rotate((j, TAB_LINE_BOTTOM), angle);
            (
                (TAB_CENTRE + from.0, TAB_CENTRE + from.1),
                (TAB_CENTRE + to.0, TAB_CENTRE + to.1),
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

/// When this process first drew a Two Pass plate: one clock across every
/// window and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The stripes' phase at `elapsed` seconds: `0.84 · elapsed`, reduced to one
/// turn in `f64` before the cast so a window open for weeks keeps its place.
pub(crate) fn phase_at(elapsed: f64) -> f32 {
    (elapsed * STRIPE_RATE).rem_euclid(std::f64::consts::TAU) as f32
}

/// The stripes' phase now: zero where the plate may not animate (ID-05,
/// MT-02) or on the folded tab, which never reads a clock, and `0.84t`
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
/// `mix(#fff1df, dye, .18)` in Full colour and the mapped dye mixed 86% to
/// white in Mono and Tinted. The plate is the same light paper in both
/// interface themes because `k = 33` is not in the Atlas nudge list.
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

/// The Atlas ink `F` for the light study: `mix(#231e3e, dye, .11)`, with the
/// fixed stop mapped into `mode`'s ramp before mixing. This branch paints its
/// words through the shared role map, so only the model proof reads it.
#[cfg(test)]
pub(crate) fn study_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(mode_stop(STUDY_INK, mode, hue), reading.mark, INK_DYE_SHARE)
}

/// The Atlas dyed disc `A`: `mix(dye, #ff475b, .14)`, with the fixed stop
/// mapped into `mode`'s ramp before mixing.
pub(crate) fn accent_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(reading.mark, mode_stop(STUDY_A, mode, hue), A_SHARE)
}

/// The Atlas companion `B`: `mix(soft, #2b58c7, .22)`, with the fixed stop
/// mapped into `mode`'s ramp before mixing.
pub(crate) fn companion_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(soft(reading), mode_stop(STUDY_B, mode, hue), B_SHARE)
}

/// The accent `Y` the Atlas volume model derives despite Two Pass painting no
/// `y` stop: `mix(second ink, #ff9d32, .45)`.
#[cfg(test)]
pub(crate) fn accent_y(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(reading.contour, mode_stop(STUDY_Y, mode, hue), Y_SHARE)
}

/// `colour` held to [`GRAPHIC_CONTRAST`](palette::GRAPHIC_CONTRAST) over the
/// plate `reading` paints: AX-02 moves a stop only as far as the floor needs.
pub(crate) fn held(colour: u32, reading: Reading, target: f32) -> u32 {
    ink_on_chrome(colour, [reading.ground; 3], target)
}

/// The painted accent disc `A`: held to the graphic floor over the paper.
pub(crate) fn disc_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(
        accent_ink(reading, mode, hue),
        reading,
        palette::GRAPHIC_CONTRAST,
    )
}

/// The painted halftone `B`: held to the graphic floor over the paper.
pub(crate) fn screen_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(
        companion_ink(reading, mode, hue),
        reading,
        palette::GRAPHIC_CONTRAST,
    )
}

/// Whether the study stock is the dark branch of `volumeInk`: Two Pass's
/// `#fff1df` is a light stock (`luminance(#fff1df) > .32`), so `dark` is false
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
    /// The expanded plate's frame: the plate's own 375 × 106 canvas at one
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
/// border (PRD §59).
pub(crate) fn art_box(rect: Rect) -> Rect {
    Rect::new(
        rect.left + BORDER,
        rect.top + BORDER,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    )
}

/// The art box in the folded tab: the 26 px mini canvas box at the tab's
/// leading inset, on the physical left in every locale (PRD §59).
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}
