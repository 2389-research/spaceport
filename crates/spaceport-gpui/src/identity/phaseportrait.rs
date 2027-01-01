// ABOUTME: Phase Portrait's art (PRD §50): the 386 × 108 oscilloscope plate, its graticule, phase curve and moving point.
// ABOUTME: Data and plain geometry: the Atlas volume-art study, the frequency pairs, the amplitude cuts and the inks.

//! Treatment 25, Phase Portrait (PRD §50): a 386 × 108 px plate with 14 px
//! leading corners and 5 px trailing corners (Atlas
//! `.folio.t24{border-radius:14px 5px 5px 14px}`), one of the volume studies
//! the Atlas draws in its own canvas at the plate's own size (`volumeArt`,
//! `ix = k − 15 = 9`, so the canvas is 386 × 108 with no stretch).
//!
//! The expanded plate, in the Atlas's painting order: a 119 × 94 scope at
//! (8, 7) filled with the ink at 11/255; a ten-by-eight graticule — eleven
//! vertical lines at `x = 8 + 11.9·i` (`i = 0..=10`) and nine horizontal lines
//! at `y = 7 + 11.75·i` (`i = 0..=8`), each drawn 0.6 wide in the ink at
//! 56/255 — with crossed axes at `x = 68` and `y = 54` in the ink at 68/255;
//! the phase curve of 401 points about (68, 54), stroked twice as a 4-wide
//! glow in the dyed accent at 57/255 and the 1.35-wide trace in the dyed
//! accent; the project name at (144, 50) and the host line one unit in at
//! (145, 80); and the moving point of 16 discs along the same curve.
//!
//! `F` picks the frequency pair `[(1, 1), (2, 1), (3, 2), (5, 4), (2, 3)]`:
//! `x = 68 + a·sin(fx·u + p)` and `y = 54 + b·cos(fy·u)` over one turn
//! `u = TAU·i/400` (PRD §50). `C` sets `(a, b, p)` to `(52, 38, .25)`,
//! `(28, 38, −.62)`, `(52, 19, 1.2)` or `(45, 38, .54)`. `D` is not read: the
//! study draws from `F` and `C` alone.
//!
//! Motion: the scope, graticule, axes and trace never change frequency. Only
//! the sixteen discs move along the 401-point curve (sampled from the formula
//! below at each paint), the head at
//! `u = 0.91·t` (radius 3.1 in the ink) and its fifteen-disc fading tail
//! stepping back `0.006` radians each (radius 1.6 in the dyed accent). The
//! curve, the plate and the words stand still, so a plate that may not animate
//! (ID-05, MT-02) stands at phase zero with the head at `u = 0`; the folded tab
//! draws no moving point at all and never reads a clock.
//!
//! The folded tab is the Atlas's 28 × 28 mini canvas scaled into the 26 px art
//! box: the same frequency pair and phase with the amplitudes `(12, 11)`,
//! `(7, 12)`, `(12, 6)` and `(11, 11)` for `C`, sampled 121 times about
//! (14, 14) and stroked in the dyed accent 1.65 wide, with no grid and no
//! moving point (PRD §50).
//!
//! Inks follow the Atlas `volumeInk` for `k = 24`: the plate stands on the
//! study's own dark stock `#071b18` (`luminance(#071b18) < .32`, so the stock
//! is dark in both themes and `light` is the ink while `deep` is the paper)
//! with 28% of the session's dye blended in in Full colour; `k = 24` is in the
//! Atlas's theme-nudge list `[15, 16, 20, 24, 30]`, so a dark theme mixes the
//! stock 6.2% toward white (the Atlas `mix(paper, dark ? white : black, .062)`
//! under its `theme` guard). The ink `F` is `#d1ffe5` with 11% of the dye; the
//! dyed accent `A` is the soft ink (`mix(dye, white, .52)`) mixed 14% into
//! `#6fff9a`; the model also derives a companion `b` (`mix(dye, #58deff, .22)`)
//! and an accent `y` (`mix(second ink, #fff873, .45)`) this drawing reads no
//! stop of. In Mono and Tinted the study's fixed stops are mapped through the
//! shared palette's ramps before the blends, so Mono stays neutral and Tinted
//! stays on one ramp while the reading's dye, second ink and stock come from
//! [`palette::Reading`]. The plate is always dark in both themes, so
//! [`Field::Deep`] is its field.
//!
//! AX-02 and the shared text path: the Atlas draws the name in its mono face,
//! but the app draws every treatment's project line in the configured project
//! face at [`PROJECT_SCALE`] (`30/17` of the body) and its host line through
//! the shared text path's muted ink rather than the Atlas's
//! `lum(A) < .32` detail colour, as every other treatment does; the column is
//! centred vertically as every other body is, and keeps the Atlas's 208 px
//! text column clear at its trailing edge ([`TEXT_TRAIL`]).

use std::sync::OnceLock;
use std::time::Instant;

use spaceport_settings::{ColorMode, Theme, Tint};

use super::display::{Density, Metrics};
use super::measure::Rect;
use super::palette::{self, Field, Reading, Wash};

/// The painted plate — the scope, the graticule, the curve and its moving
/// point — lives beside this file in `paint.rs`, so the model here holds no
/// GPUI type.
mod paint;

pub(crate) use paint::body;
#[cfg(test)]
pub(crate) use paint::with_alpha as paint_with_alpha;

/// The treatment ID Phase Portrait draws (PRD §50).
pub(crate) const TREATMENT: u8 = 25;

/// The size the project line is shaped at, against the body's `text_size`:
/// the Atlas draws the project name at 30 px and the host line at 17 px on the
/// 386 px plate (Atlas `mono(name, 144, 50, 30, F, 208)` and
/// `mono(detail, 145, 80, 17, …)`), 1.7647 times the body.
pub(crate) const PROJECT_SCALE: f32 = 1.7647;

/// The room the text column takes from the plate's leading edge: the Atlas
/// sets the project name at x = 144.
pub(crate) const TEXT_LEAD: f32 = 144.;

/// The Atlas's text column: `mono(name, 144, 50, 30, F, 208)` gives the project
/// 208 units from the lead, so the plate keeps the rest clear at its trailing
/// edge.
pub(crate) const NAME_MAX: f32 = 208.;
pub(crate) const TEXT_TRAIL: f32 = PLATE_WIDTH - TEXT_LEAD - NAME_MAX;

/// The unit the Atlas steps the host line in from the text lead:
/// `mono(detail, 145, 80, 17, …)` against the project's x = 144.
pub(crate) const HOST_LEAD: f32 = 1.;

/// The padding the expanded plate keeps above and below its two lines when it
/// grows, so a plate grown for larger text never clips them (AX-02).
pub(crate) const V_PAD: f32 = 12.;

/// The plate's 1 px border, which insets the art canvas.
pub(crate) const BORDER: f32 = 1.;

/// Phase Portrait's expanded plate: 386 × 108, 14 px leading and 5 px
/// trailing corners, a 10 px line gap and no mark beside the text, because the
/// scope is the plate's own canvas (PRD §50). The width is fixed, so the
/// narrowest and widest plates are one.
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: 5.,
    corners_left: 14.,
    corners_right: 5.,
    gap: 10.,
    height: PLATE_HEIGHT,
    inset: TEXT_LEAD,
    mark: 0.,
    mark_gap: 0.,
    narrowest: PLATE_WIDTH,
    width: PLATE_WIDTH,
    widest: PLATE_WIDTH,
};

/// Phase Portrait's folded tab: 32 px tall, 5 px corners as the Atlas's mini
/// badge (`.folio.mini{border-radius:5px}`), with the 28 × 28 mini canvas
/// drawn in the 26 px art box that leads the initials, host, ordinal and code
/// (PRD §50).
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
/// (Atlas `W = mini ? 28 : info[4]`, `info = [.., 386, 108]`), so one unit is
/// one logical pixel and there is nothing to stretch.
pub(crate) const PLATE_WIDTH: f32 = 386.;
pub(crate) const PLATE_HEIGHT: f32 = 108.;
pub(crate) const CANVAS_WIDTH: f32 = PLATE_WIDTH;
pub(crate) const CANVAS_HEIGHT: f32 = PLATE_HEIGHT;

/// The Atlas's mini canvas for the volume studies (Atlas `W = mini ? 28 : …`).
pub(crate) const MINI_BOX: f32 = 28.;

/// The scope at the plate's left: `box(8, 7, 119, 94, F+'0b')`.
pub(crate) const SCOPE: (f32, f32, f32, f32) = (8., 7., 119., 94.);

/// The ten-by-eight graticule: eleven vertical lines at `x = 8 + 11.9·i`
/// (`i = 0..=10`) and nine horizontal lines at `y = 7 + 11.75·i` (`i = 0..=8`),
/// drawn 0.6 wide between the scope's own edges, in the ink at 56/255.
pub(crate) const GRATICULE_COLUMNS: usize = 11;
pub(crate) const GRATICULE_ROWS: usize = 9;
pub(crate) const GRID_LEFT: f32 = 8.;
pub(crate) const GRID_RIGHT: f32 = 127.;
pub(crate) const GRID_TOP: f32 = 7.;
pub(crate) const GRID_BOTTOM: f32 = 101.;
pub(crate) const GRID_STEP_X: f32 = 11.9;
pub(crate) const GRID_STEP_Y: f32 = 11.75;
pub(crate) const GRID_STROKE: f32 = 0.6;

/// The crossed axes: `ln(68, 7, 68, 101, F+'44')` and
/// `ln(8, 54, 127, 54, F+'44')`, one unit wide.
pub(crate) const AXIS_X: f32 = 68.;
pub(crate) const AXIS_Y: f32 = 54.;
pub(crate) const AXIS_STROKE: f32 = 1.;

/// The ink alphas the scope and the grid's glow take: the scope fill
/// `F+'0b'`, the graticule `F+'38'`, the axes `F+'44'` and the curve's glow
/// `A+'39'`, as the Atlas writes them.
pub(crate) const SCOPE_ALPHA: u32 = 0x0b;
pub(crate) const GRID_ALPHA: u32 = 0x38;
pub(crate) const AXIS_ALPHA: u32 = 0x44;
pub(crate) const GLOW_ALPHA: u32 = 0x39;

/// The curve's centre and its 401 samples over one turn:
/// `pt(q) = [68 + a sin(fx·q + p), 54 + b cos(fy·q)]`,
/// `pts = 401 × pt(TAU·i/400)`.
pub(crate) const CENTRE: (f32, f32) = (68., 54.);
pub(crate) const CURVE_POINTS: usize = 401;
pub(crate) const CURVE_TURN: f32 = 400.;

/// The curve is stroked twice: a 4-wide glow in the dyed accent at 57/255 and
/// the 1.35-wide trace in the dyed accent (`poly(pts, null, A+'39', 4);
/// poly(pts, null, A, 1.35)`).
pub(crate) const GLOW_STROKE: f32 = 4.;
pub(crate) const CURVE_STROKE: f32 = 1.35;

/// `F`'s five frequency pairs: `x` runs at `[1, 2, 3, 5, 2]` and `y` at
/// `[1, 1, 2, 4, 3]` (PRD §50).
pub(crate) const FREQ_X: [f32; 5] = [1., 2., 3., 5., 2.];
pub(crate) const FREQ_Y: [f32; 5] = [1., 1., 2., 4., 3.];

/// `C`'s four amplitude pairs and phases: `a = [52, 28, 52, 45]`,
/// `b = [38, 38, 19, 38]`, `p = [.25, −.62, 1.2, .54]` (PRD §50).
pub(crate) const AMPLITUDE_X: [f32; 4] = [52., 28., 52., 45.];
pub(crate) const AMPLITUDE_Y: [f32; 4] = [38., 38., 19., 38.];
pub(crate) const PHASE: [f32; 4] = [0.25, -0.62, 1.2, 0.54];

/// The moving point: sixteen discs along the curve, the head at
/// `u = 0.91·t` with radius 3.1 in the ink and its fifteen-disc tail stepping
/// back `0.006` radians each with radius 1.6 in the dyed accent
/// (`disk(...pt(.91*t − i*.006), i ? 1.6 : 3.1, i ? A : F)`).
pub(crate) const TRAIL: usize = 16;
pub(crate) const HEAD_RADIUS: f32 = 3.1;
pub(crate) const TAIL_RADIUS: f32 = 1.6;
pub(crate) const RATE: f64 = 0.91;
pub(crate) const TAIL_STEP: f32 = 0.006;

/// The folded tab's mini curve in its own 28-unit space: 121 samples about
/// (14, 14), the amplitudes `a = [12, 7, 12, 11]` and `b = [11, 12, 6, 11]` by
/// `C`, the same frequencies and phase, stroked in the dyed accent 1.65 wide
/// (Atlas mini `case 9`).
pub(crate) const TAB_CENTRE: (f32, f32) = (14., 14.);
pub(crate) const TAB_POINTS: usize = 121;
pub(crate) const TAB_TURN: f32 = 120.;
pub(crate) const TAB_AMPLITUDE_X: [f32; 4] = [12., 7., 12., 11.];
pub(crate) const TAB_AMPLITUDE_Y: [f32; 4] = [11., 12., 6., 11.];
pub(crate) const TAB_STROKE: f32 = 1.65;

/// The Atlas's volume study palette for `k = 24`, in the table's order: paper,
/// ink, a, b and y (`'071b18 d1ffe5 6fff9a 58deff fff873'`).
pub(crate) const STUDY_PAPER: u32 = 0x0007_1B18;
pub(crate) const STUDY_INK: u32 = 0x00D1_FFE5;
pub(crate) const STUDY_A: u32 = 0x006F_FF9A;
/// The two stops the Atlas volume model derives for this study; Phase Portrait
/// reads no `b` or `y` stop, so only the model proof reads them.
#[cfg(test)]
pub(crate) const STUDY_B: u32 = 0x0058_DEFF;
#[cfg(test)]
pub(crate) const STUDY_Y: u32 = 0x00FF_F873;

/// How far the session's dye mixes into the study's stock and ink (Atlas
/// `volumeInk` for `k = 24` on its dark stock: paper `mix(paper, dye, .28)`,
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
/// How far a dark theme nudges the stock: `k = 24` is in the Atlas's
/// `[15, 16, 20, 24, 30]` list, so on a dark interface theme
/// `paper = mix(paper, white, .062)`. The Atlas's own `dark` (the stock's
/// luminance, `lum(#071b18) < .32`, always true here) is a different switch
/// from the interface theme its `theme &&` guard reads, so the nudge always
/// goes toward white and never toward black.
pub(crate) const THEME_NUDGE: f32 = 0.062;

/// The drawing operations one expanded plate paints, at most: the scope, the
/// eleven vertical and nine horizontal graticule lines, the two axes, the
/// curve's glow and trace, and the head and fifteen-disc tail. An explicit
/// bounded proxy, not a frame time — the native frame and GPU cost stays owed
/// on #1384.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize = 1 + GRATICULE_COLUMNS + GRATICULE_ROWS + 2 + 1 + 1 + TRAIL;

/// How many draw operations one plate paints for `density`: every form and
/// cut draws the same scope, graticule, axes, two strokes and sixteen discs (or
/// the folded tab's one curve). A bounded proxy, never a timing.
#[cfg(test)]
pub(crate) fn primitive_count(density: Density) -> usize {
    match density {
        Density::Expanded => MAX_PRIMITIVES,
        Density::Tab => 1,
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

/// The frequency pair `F` sets: `[1, 2, 3, 5, 2]` across and `[1, 1, 2, 4, 3]`
/// down (PRD §50).
pub(crate) fn frequencies(form: u8) -> (f32, f32) {
    let form = usize::from(clamped_form(form));
    (FREQ_X[form], FREQ_Y[form])
}

/// The amplitude pair and phase `C` sets: `(52, 38, .25)`, `(28, 38, −.62)`,
/// `(52, 19, 1.2)` or `(45, 38, .54)` (PRD §50).
pub(crate) fn amplitudes(cut: u8) -> (f32, f32, f32) {
    let cut = usize::from(clamped_cut(cut));
    (AMPLITUDE_X[cut], AMPLITUDE_Y[cut], PHASE[cut])
}

/// The folded tab's amplitude pair and the shared phase for `C`:
/// `(12, 11)`, `(7, 12)`, `(12, 6)` or `(11, 11)` (PRD §50).
pub(crate) fn tab_amplitudes(cut: u8) -> (f32, f32) {
    let cut = usize::from(clamped_cut(cut));
    (TAB_AMPLITUDE_X[cut], TAB_AMPLITUDE_Y[cut])
}

/// The curve at `u` in its own 386 × 108 space:
/// `(68 + a·sin(fx·u + p), 54 + b·cos(fy·u))`.
pub(crate) fn point(form: u8, cut: u8, u: f32) -> (f32, f32) {
    let (fx, fy) = frequencies(form);
    let (a, b, p) = amplitudes(cut);
    (
        CENTRE.0 + a * (fx * u + p).sin(),
        CENTRE.1 + b * (fy * u).cos(),
    )
}

/// The `index` — th of the 401 points over one turn, `u = TAU·i/400`
/// (Atlas `pts = 401 × pt(TAU·i/400)`).
pub(crate) fn curve(form: u8, cut: u8) -> Vec<(f32, f32)> {
    (0..CURVE_POINTS)
        .map(|index| {
            let u = std::f32::consts::TAU * index as f32 / CURVE_TURN;
            point(form, cut, u)
        })
        .collect()
}

/// The `index` — th of the folded tab's 121 points about (14, 14): the same
/// frequency pair and phase with `C`'s tab amplitudes, `u = TAU·i/120`
/// (Atlas mini `case 9`).
pub(crate) fn tab_point(form: u8, cut: u8, index: usize) -> (f32, f32) {
    let (fx, fy) = frequencies(form);
    let (a, b) = tab_amplitudes(cut);
    let p = PHASE[usize::from(clamped_cut(cut))];
    let u = std::f32::consts::TAU * index as f32 / TAB_TURN;
    (
        TAB_CENTRE.0 + a * (fx * u + p).sin(),
        TAB_CENTRE.1 + b * (fy * u).cos(),
    )
}

/// The folded tab's 121 points over one turn.
pub(crate) fn tab_curve(form: u8, cut: u8) -> Vec<(f32, f32)> {
    (0..TAB_POINTS)
        .map(|index| tab_point(form, cut, index))
        .collect()
}

/// When this process first drew a Phase Portrait plate: one clock across every
/// window and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The moving point's phase at `elapsed` seconds: `0.91·t`, reduced to one
/// turn in `f64` before the cast so a window open for weeks keeps the point's
/// place.
pub(crate) fn phase_at(elapsed: f64) -> f32 {
    (elapsed * RATE).rem_euclid(std::f64::consts::TAU) as f32
}

/// The moving point's phase now: zero where the plate may not animate (ID-05,
/// MT-02) or on the folded tab, which draws no moving point, and `0.91·t`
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

/// The `index` — th of the sixteen moving discs at `phase`: index 0 is the head
/// at `phase`, and the tail steps back `TAIL_STEP` radians along the same
/// curve (Atlas `pt(.91·t − i·.006)`).
pub(crate) fn trail_point(form: u8, cut: u8, phase: f32, index: usize) -> (f32, f32) {
    point(form, cut, phase - TAIL_STEP * index as f32)
}

/// The `index` — th vertical graticule line: `x = 8 + 11.9·i` from y = 7 to
/// y = 101 (Atlas `ln(8 + 11.9·i, 7, 8 + 11.9·i, 101, F+'38', .6)`).
pub(crate) fn grid_column(index: usize) -> [(f32, f32); 2] {
    let x = GRID_LEFT + GRID_STEP_X * index as f32;
    [(x, GRID_TOP), (x, GRID_BOTTOM)]
}

/// The `index` — th horizontal graticule line: `y = 7 + 11.75·i` from x = 8 to
/// x = 127 (Atlas `ln(8, 7 + 11.75·i, 127, 7 + 11.75·i, F+'38', .6)`).
pub(crate) fn grid_row(index: usize) -> [(f32, f32); 2] {
    let y = GRID_TOP + GRID_STEP_Y * index as f32;
    [(GRID_LEFT, y), (GRID_RIGHT, y)]
}

/// The vertical axis: `ln(68, 7, 68, 101, F+'44')`.
pub(crate) fn axis_vertical() -> [(f32, f32); 2] {
    [(AXIS_X, GRID_TOP), (AXIS_X, GRID_BOTTOM)]
}

/// The horizontal axis: `ln(8, 54, 127, 54, F+'44')`.
pub(crate) fn axis_horizontal() -> [(f32, f32); 2] {
    [(GRID_LEFT, AXIS_Y), (GRID_RIGHT, AXIS_Y)]
}

/// The study's paper for `dye` in Full colour: `mix(#071b18, dye, .28)`,
/// mixed 6.2% toward white on a dark theme (Atlas `volumeInk` for `k = 24`
/// under its `theme` guard, where the study's stock is dark).
pub(crate) fn paper(dye: u32, dark_theme: bool) -> u32 {
    let mixed = palette::blend(STUDY_PAPER, dye, PAPER_DYE_SHARE);
    if dark_theme {
        palette::blend(mixed, 0xffffff, THEME_NUDGE)
    } else {
        mixed
    }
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

/// The study's ink `F` for `reading` in `mode`: `mix(#d1ffe5, dye, .11)`, with
/// the study's ink stop mapped into the colour mode first.
pub(crate) fn ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(mode_stop(STUDY_INK, mode, hue), reading.mark, INK_DYE_SHARE)
}

/// The dyed accent `A` the curve, its glow and the moving tail take:
/// `mix(soft, #6fff9a, .14)` on the dark stock, with the study's stop mapped
/// into the colour mode first.
pub(crate) fn dye_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(soft(reading), mode_stop(STUDY_A, mode, hue), A_SHARE)
}

/// The companion ink `B` the Atlas volume model derives despite Phase Portrait
/// painting no `b` stop: `mix(dye, #58deff, .22)` on the dark stock.
#[cfg(test)]
pub(crate) fn companion_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(reading.mark, mode_stop(STUDY_B, mode, hue), B_SHARE)
}

/// The accent `Y` the Atlas volume model derives despite Phase Portrait
/// painting no `y` stop: `mix(second ink, #fff873, .45)` on the dark stock.
#[cfg(test)]
pub(crate) fn accent_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(reading.contour, mode_stop(STUDY_Y, mode, hue), Y_SHARE)
}

/// The light ink `L`: on the dark stock it is the study's ink `F`.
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
/// Atlas `volumeInk` for `k = 24` stands on its own dark paper in Full colour
/// (`mix(#071b18, dye, .28)`, nudged toward white on a dark theme), and keeps
/// the shared model's mapped deep ground in Mono and Tinted. The stock field is
/// the plate itself: the scope leaves the stock showing around it.
pub(crate) fn stock(wash: Wash, mode: ColorMode, field: Field, dark: bool) -> Wash {
    let ground = match (field, mode) {
        (Field::Deep, ColorMode::Full) => paper(wash.mark, dark),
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
/// border (PRD §50).
pub(crate) fn art_box(rect: Rect) -> Rect {
    Rect::new(
        rect.left + BORDER,
        rect.top + BORDER,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    )
}

/// The art box in the folded tab: the 26 px scope box at the tab's leading
/// inset, on the physical left in every locale (PRD §50).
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
    /// The expanded plate's frame: the plate's own 386 × 108 canvas at one unit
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
