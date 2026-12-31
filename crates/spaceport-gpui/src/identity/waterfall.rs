// ABOUTME: Waterfall's art (PRD §35): the 372 × 112 spectrum plate, its 122 frequency columns and five meter marks.
// ABOUTME: Data and plain geometry: the height profiles, the alignments, the noise, the playhead and the painted body.

//! Treatment 10, Waterfall (PRD §35): a 372 × 112 px dark plate with 4 px
//! corners (Atlas `.t9`), the project set at 8.5% of the plate and the host on
//! the row below it, five short meter marks at the upper right, and a spectrum
//! analyzer — 122 frequency columns of separate horizontal segments — in a
//! dark strip reserved along the bottom of the plate.
//!
//! The columns and the marks are the sheet's `device()` block drawn in its
//! 380 × 108 canvas stretched over the 372 × 112 plate: columns at x 8 on a
//! 3-unit pitch, 2 units wide; rows 5 units above the canvas bottom on a 3.35
//! pitch, 2.45 units tall, ten rows to a column.
//!
//! The session hash picks the spectrum. For a column's normalized `x`, `F`
//! chooses the profile — falling `1 − x`, rising `x`, the V `|1 − 2x|`, the
//! peak `1 − |1 − 2x|` or `sin²(7x)` — and the column is
//! `0.12 + 0.82 · profile + 0.07 · noise(D)` high, capped at 1 so no column
//! outgrows the ten-row band. The noise is the Atlas Park-Miller stream seeded
//! by `D`, one sample per column, fixed across frames. `C` aligns the lit
//! segments within the band: the bottom (`j`), the top (`10 − j`), the centre
//! (`5 + j − 5 · height`) or both outer edges (`5 ± (5 − j/2)`).
//!
//! The segments are lit from the session ramp: segment `j` is the dye mixed
//! `j / 10` of the way toward the soft ink. A white playhead sweeps the columns
//! in four seconds (Atlas `|x − t/4 mod 1| < 0.022`) and every column it
//! crosses takes the pale ink; the spectrum itself never moves. A plate that
//! may not animate (ID-05, MT-02) stands at the playhead's phase zero. The
//! five meter marks are 8 × 32 at y 22 from x 262 on a 12-unit pitch, the
//! `F`-th in the soft ink and the other four in the dye at the Atlas's 44%
//! alpha; the words stop before them and above the reserved strip.
//!
//! The folded tab draws the same envelope and alignment in the sheet's 26 × 26
//! mini canvas: 12 columns at x 1 on a 2-unit pitch, 1.7 units wide, rows 1.5
//! units tall on a 2-unit pitch at the same 5-unit floor, ten possible
//! segments a column, all in the pale ink, with no meters and no playhead.
//!
//! The plate is always dark: its material is derived on
//! [`Field::Deep`](super::palette::Field::Deep) whichever theme the window is
//! in, as Orrery, Sprite, Relief and Departures are (the Atlas `newInk` `dark`
//! for k = 9). The heading and the host row keep the shared text inks, as
//! Relief and Departures do. The 44% meter marks are decoration below AX-02's
//! graphic floor, like Departures' unlit lamps; the lit mark, the dye-to-soft
//! ramp, the playhead and the folded tab's columns clear the floor, and
//! `tests/waterfall_colours.rs` measures those pairs.
//!
//! Nothing here reads a clock, a title or a palette to decide a form: every
//! constant is PRD §35's or the Atlas's, and the pure functions that read them
//! are pinned by `tests/waterfall.rs` without a window. The painter is
//! `waterfall/paint.rs`.

use std::sync::OnceLock;
use std::time::Instant;

use super::display::{Density, Metrics};
use super::measure::Rect;
use super::palette::{self, Reading};

/// The painted plate — the frequency columns, the meter marks — lives beside
/// this file in `paint.rs`, so the model here holds no GPUI type.
mod paint;

pub(crate) use paint::body;

/// The treatment ID Waterfall draws (PRD §35).
pub(crate) const TREATMENT: u8 = 10;

/// The size the project line is shaped at, against the body's `text_size`: the
/// Atlas draws it `8.5cqw` on the 372 px plate (31.62 px) against a 15 px host,
/// 2.108 times the body.
pub(crate) const PROJECT_SCALE: f32 = 2.108;

/// The room the text column takes from the plate's leading edge: the Atlas
/// `.more .main { left: 5% }` rule on the 372 px plate.
const LEAD_SHARE: f32 = 0.05;
pub(crate) const TEXT_LEAD: f32 = PLATE_WIDTH * LEAD_SHARE;

/// The room the expanded plate keeps clear at its trailing edge: the sheet's
/// 262nd unit — the left edge of the first meter mark — to the canvas's right
/// edge, at the plate's own horizontal scale (PRD §35: "Put five short meter
/// marks away from the heading").
pub(crate) const TEXT_TRAIL: f32 = (CANVAS_WIDTH - METER_X) * PLATE_WIDTH / CANVAS_WIDTH;

/// The padding the expanded plate keeps above and below its words when it
/// grows: the anchor's own 12 px, so a plate grown for larger text never clips
/// its words (AX-02).
pub(crate) const V_PAD: f32 = 12.;

/// The plate's 1 px border, which insets the art canvas.
pub(crate) const BORDER: f32 = 1.;

/// Waterfall's expanded plate: 372 × 112, 4 px corners, a 6 px line gap and no
/// mark beside the text, because the spectrum is the plate's own canvas (PRD
/// §35). The width is fixed, so the narrowest and widest plates are one.
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: 4.,
    corners_left: 4.,
    corners_right: 4.,
    gap: 6.,
    height: 112.,
    inset: TEXT_LEAD,
    mark: 0.,
    mark_gap: 0.,
    narrowest: 372.,
    width: 372.,
    widest: 372.,
};

/// Waterfall's folded tab: 32 px tall, the app's 6 px control radius, with the
/// sheet's 26 px spectrum box leading the initials, host, ordinal and code
/// (PRD §35: 12 columns and ten possible segments a column).
pub(crate) const TAB: Metrics = Metrics {
    corners_bottom_right: 6.,
    corners_left: 6.,
    corners_right: 6.,
    gap: 7.,
    height: 32.,
    inset: 8.,
    mark: 26.,
    mark_gap: 7.,
    narrowest: 112.,
    width: 148.,
    widest: 240.,
};

/// The sheet's canvas, which `device()` draws in for every treatment (PRD
/// §35): 380 × 108, stretched over the 372 × 112 plate.
pub(crate) const CANVAS_WIDTH: f32 = 380.;
pub(crate) const CANVAS_HEIGHT: f32 = 108.;
/// The plate the sheet canvas lands on (PRD §35).
pub(crate) const PLATE_WIDTH: f32 = 372.;
pub(crate) const PLATE_HEIGHT: f32 = 112.;

/// The folded tab's 26 × 26 art box: the mini `device()` canvas coordinates
/// drawn at their own scale (the Atlas `.more.mini .device` CSS box is
/// 23 × 22), matching Departures' and Punchcard's 26 px tab box.
pub(crate) const TAB_BOX: f32 = 26.;

/// The frequency columns: 122 across the expanded plate (PRD §35), 12 in the
/// folded tab, each with ten possible segments.
pub(crate) const COLUMNS: usize = 122;
pub(crate) const FOLDED_COLUMNS: usize = 12;
pub(crate) const SEGMENTS: usize = 10;

/// The expanded columns in the sheet's canvas: 2 units wide at x 8 on a
/// 3-unit pitch, so the last of 122 ends at x 373 inside the 380 canvas (Atlas
/// `device()` block).
pub(crate) const COLUMN_X: f32 = 8.;
pub(crate) const COLUMN_PITCH: f32 = 3.;
pub(crate) const COLUMN_WIDTH: f32 = 2.;

/// The folded tab's columns in the sheet's mini canvas: 1.7 units wide at
/// x 1 on a 2-unit pitch, so 12 end at x 24.7 inside the 26 box (Atlas mini
/// block).
pub(crate) const FOLDED_X: f32 = 1.;
pub(crate) const FOLDED_PITCH: f32 = 2.;
pub(crate) const FOLDED_WIDTH: f32 = 1.7;

/// The rows: 5 units above the canvas bottom, 3.35 apart, 2.45 tall (Atlas
/// `h-5-[...]*3.35`, `rect(..., 2, 2.45)`).
pub(crate) const ROW_BOTTOM: f32 = 5.;
pub(crate) const ROW_PITCH: f32 = 3.35;
pub(crate) const ROW_HEIGHT: f32 = 2.45;

/// The folded tab's rows in the sheet's mini canvas: 5 units above its floor,
/// 2 apart, 1.5 tall (Atlas `h-5-[...]*2`, `rect(..., 1.7, 1.5)`).
pub(crate) const FOLDED_ROW_BOTTOM: f32 = 5.;
pub(crate) const FOLDED_ROW_PITCH: f32 = 2.;
pub(crate) const FOLDED_ROW_HEIGHT: f32 = 1.5;

/// The top of the band the columns reserve in the sheet's canvas: the top edge
/// of row ten, the highest row the top alignment can light (PRD §35: "Reserve
/// a dark lower strip for 122 frequency columns").
pub(crate) const STRIP_TOP: f32 = CANVAS_HEIGHT - ROW_BOTTOM - SEGMENTS as f32 * ROW_PITCH;

/// The height envelope: `0.12 + 0.82 · profile + up to 0.07 from D`, capped at
/// 1 so a column holds at most [`SEGMENTS`] segments (PRD §35).
pub(crate) const HEIGHT_BASE: f32 = 0.12;
pub(crate) const PROFILE_GAIN: f32 = 0.82;
pub(crate) const NOISE_GAIN: f32 = 0.07;
pub(crate) const MAX_HEIGHT: f32 = 1.;

/// The five meter marks away from the heading: 8 × 32 at y 22 from x 262 on a
/// 12-unit pitch (Atlas `device()` block; PRD §35).
pub(crate) const METERS: usize = 5;
pub(crate) const METER_X: f32 = 262.;
pub(crate) const METER_PITCH: f32 = 12.;
pub(crate) const METER_Y: f32 = 22.;
pub(crate) const METER_WIDTH: f32 = 8.;
pub(crate) const METER_HEIGHT: f32 = 32.;
/// The alpha byte of an unlit meter mark, out of 255: the Atlas `a + '70'`.
pub(crate) const METER_ALPHA: u32 = 0x70;

/// How far the playhead reaches either side of its phase in normalized x: the
/// Atlas `|v − t/4 mod 1| < 0.022`.
pub(crate) const PLAYHEAD_HALF_WIDTH: f32 = 0.022;
/// How long one playhead sweep takes, in seconds (PRD §35: "over four
/// seconds").
pub(crate) const SWEEP_SECONDS: f64 = 4.;

/// How far the soft ink mixes the dye toward white: the Atlas `p.b`, which the
/// ramp climbs toward and the lit meter mark takes.
pub(crate) const SOFT_SHARE: f32 = 0.52;
/// How far the pale ink mixes the soft ink toward white: the Atlas `fg` the
/// playhead and the folded tab's columns are drawn in.
pub(crate) const PALE_SHARE: f32 = 0.87;

/// The Park-Miller generator's multiplier and modulus, the H-01 constants the
/// Atlas `seed()` uses (PRD §35: the noise seed).
const GENERATOR_MULTIPLIER: u64 = 16_807;
const GENERATOR_MODULUS: u64 = 2_147_483_647;
const GENERATOR_SPAN: f64 = 2_147_483_646.;

/// `F`'s five height profiles, in the sheet's order (Atlas
/// `[1-v, v, |1-2v|, 1-|1-2v|, sin²(7v)]`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Profile {
    /// `F` = 0: `1 − x`, falling to the right.
    Falling,
    /// `F` = 1: `x`, rising to the right.
    Rising,
    /// `F` = 2: `|1 − 2x|`, a V with its floor at the middle.
    Valley,
    /// `F` = 3: `1 − |1 − 2x|`, a peak at the middle.
    Peak,
    /// `F` = 4: `sin²(7x)`, seven waves across the strip.
    Wave,
}

/// `C`'s four alignments of the lit segments within the ten-row band (PRD §35).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Alignment {
    /// `C` = 0: the bottom rows, from row 0 up.
    Bottom,
    /// `C` = 1: the top rows, from row 10 down.
    Top,
    /// `C` = 2: the centre, about row 4.5.
    Centre,
    /// `C` = 3: both outer edges, alternating up from the bottom and down from
    /// the top.
    Edges,
}

/// The form index `F` draws: zero outside the sheet's five profiles.
pub(crate) fn clamped_form(form: u8) -> u8 {
    if form < 5 { form } else { 0 }
}

/// The cut index `C` draws: zero outside the sheet's four alignments.
pub(crate) fn clamped_cut(cut: u8) -> u8 {
    if cut < 4 { cut } else { 0 }
}

/// The profile `F` draws (PRD §35: "F chooses falling, rising, V, peak or
/// sin²(7x)").
pub(crate) fn profile_of(form: u8) -> Profile {
    match clamped_form(form) {
        1 => Profile::Rising,
        2 => Profile::Valley,
        3 => Profile::Peak,
        4 => Profile::Wave,
        _ => Profile::Falling,
    }
}

/// The profile `F` draws at normalized `x` across the columns: `0` to `1`.
pub(crate) fn profile(form: u8, x: f32) -> f32 {
    match profile_of(form) {
        Profile::Falling => 1. - x,
        Profile::Rising => x,
        Profile::Valley => (1. - 2. * x).abs(),
        Profile::Peak => 1. - (1. - 2. * x).abs(),
        Profile::Wave => {
            let wave = (7. * x).sin();
            wave * wave
        }
    }
}

/// The alignment `C` draws (PRD §35: "C aligns the segments to the bottom,
/// top, center or both outer edges").
pub(crate) fn alignment(cut: u8) -> Alignment {
    match clamped_cut(cut) {
        1 => Alignment::Top,
        2 => Alignment::Centre,
        3 => Alignment::Edges,
        _ => Alignment::Bottom,
    }
}

/// The row unit of segment `step` in a column `height` high, under `C`: the
/// Atlas `[j, 10-j, 5+j-5·mag, 5±(5-j/2)]` offsets, counted from the band's
/// bottom row. The centre and outer-edge arms read the height rather than the
/// segment count, as the Atlas does.
pub(crate) fn row(cut: u8, step: usize, height: f32) -> f32 {
    let j = step as f32;
    match alignment(cut) {
        Alignment::Bottom => j,
        Alignment::Top => SEGMENTS as f32 - j,
        Alignment::Centre => 5. + j - 5. * height,
        Alignment::Edges => {
            let turn = if step % 2 == 1 { 1. } else { -1. };
            5. + turn * (5. - j * 0.5)
        }
    }
}

/// One Park-Miller sample from the running state, as the Atlas `seed()` draws
/// it: `n = n × 16807 mod 2^31 − 1`, `(n − 1) / (2^31 − 2)`.
fn sample(state: &mut u64) -> f32 {
    *state = (*state * GENERATOR_MULTIPLIER) % GENERATOR_MODULUS;
    ((*state as f64 - 1.) / GENERATOR_SPAN) as f32
}

/// The first `count` Atlas `seed(D)` samples, in column order: one draw per
/// column, fixed across frames so the envelope never flickers (PRD §35: "Fix
/// the noise seed across frames").
pub(crate) fn noise(detail: u32, count: usize) -> Vec<f32> {
    let mut state = u64::from(detail);
    (0..count).map(|_| sample(&mut state)).collect()
}

/// Column `index`'s normalized `x` across `count` columns: the Atlas
/// `i / (mini ? 12 : 122)`.
pub(crate) fn normalized(index: usize, count: usize) -> f32 {
    index as f32 / count as f32
}

/// A column's height share for `form` at normalized `x` and `noise`: the
/// Atlas `0.12 + 0.82 · profile + 0.07 · rand()`, capped at [`MAX_HEIGHT`] so
/// the ten-row band holds the column (PRD §35).
pub(crate) fn column_height(form: u8, x: f32, noise: f32) -> f32 {
    (HEIGHT_BASE + PROFILE_GAIN * profile(form, x) + NOISE_GAIN * noise).min(MAX_HEIGHT)
}

/// Every column's height share for `form` and `detail`, across `count`
/// columns, in column order (PRD §35: the envelope).
pub(crate) fn heights(form: u8, detail: u32, count: usize) -> Vec<f32> {
    let samples = noise(detail, count);
    samples
        .into_iter()
        .enumerate()
        .map(|(index, sample)| column_height(form, normalized(index, count), sample))
        .collect()
}

/// How many segments a column `height` high lights: the Atlas `j < 10 · mag`
/// loop, which lights `ceil(10 · height)` segments, capped at [`SEGMENTS`] so
/// no column outgrows the ten-row band.
pub(crate) fn segment_count(height: f32) -> usize {
    if height <= 0. {
        return 0;
    }
    let count = (SEGMENTS as f32 * height).ceil();
    (count as usize).min(SEGMENTS)
}

/// The columns `density` draws: 122 across the expanded plate, 12 in the
/// folded tab.
pub(crate) fn columns(density: Density) -> usize {
    match density {
        Density::Expanded => COLUMNS,
        Density::Tab => FOLDED_COLUMNS,
    }
}

/// The sheet canvas's height at `density`: 108 for the expanded plate, 26 for
/// the folded tab's mini canvas.
pub(crate) fn canvas_height(density: Density) -> f32 {
    match density {
        Density::Expanded => CANVAS_HEIGHT,
        Density::Tab => TAB_BOX,
    }
}

/// A column's left edge in the sheet's canvas at `density`.
pub(crate) fn column_x(density: Density, column: usize) -> f32 {
    match density {
        Density::Expanded => COLUMN_X + column as f32 * COLUMN_PITCH,
        Density::Tab => FOLDED_X + column as f32 * FOLDED_PITCH,
    }
}

/// A column's width in the sheet's canvas at `density`.
pub(crate) fn column_width(density: Density) -> f32 {
    match density {
        Density::Expanded => COLUMN_WIDTH,
        Density::Tab => FOLDED_WIDTH,
    }
}

/// The row pitch in the sheet's canvas at `density`.
pub(crate) fn row_pitch(density: Density) -> f32 {
    match density {
        Density::Expanded => ROW_PITCH,
        Density::Tab => FOLDED_ROW_PITCH,
    }
}

/// The room between the canvas bottom and the band's bottom row at `density`.
pub(crate) fn row_bottom(density: Density) -> f32 {
    match density {
        Density::Expanded => ROW_BOTTOM,
        Density::Tab => FOLDED_ROW_BOTTOM,
    }
}

/// A segment's height in the sheet's canvas at `density`.
pub(crate) fn row_height(density: Density) -> f32 {
    match density {
        Density::Expanded => ROW_HEIGHT,
        Density::Tab => FOLDED_ROW_HEIGHT,
    }
}

/// One lit segment of a plate in the sheet's canvas: the column it belongs to,
/// its step along the ramp and the top edge of its row.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Segment {
    /// The column index, left to right.
    pub(crate) column: usize,
    /// The ramp step: `0` at the dye, up to [`SEGMENTS`] − 1 toward the soft
    /// ink.
    pub(crate) step: usize,
    /// The top edge of the segment's row in the sheet's canvas.
    pub(crate) top: f32,
}

/// Every segment one plate lights at `density`, in column order and each
/// column bottom-first in its ramp order: `form`, `cut` and `detail` decide
/// the shape (PRD §35).
pub(crate) fn spectrum(form: u8, cut: u8, detail: u32, density: Density) -> Vec<Segment> {
    let count = columns(density);
    let pitch = row_pitch(density);
    let bottom = row_bottom(density);
    let top = canvas_height(density) - bottom;
    let mut segments = Vec::new();
    for (column, height) in heights(form, detail, count).into_iter().enumerate() {
        for step in 0..segment_count(height) {
            segments.push(Segment {
                column,
                step,
                top: top - row(cut, step, height) * pitch,
            });
        }
    }
    segments
}

/// A segment's rectangle in the sheet's canvas at `density`: `x`, `y`, `width`
/// and `height`.
pub(crate) fn segment_rect(segment: &Segment, density: Density) -> (f32, f32, f32, f32) {
    (
        column_x(density, segment.column),
        segment.top,
        column_width(density),
        row_height(density),
    )
}

/// The meter mark `index`'s rectangle in the sheet's canvas: `x`, `y`, `width`
/// and `height` (Atlas `rect(262 + 12j, 22, 8, 32)`).
pub(crate) fn meter_rect(index: usize) -> (f32, f32, f32, f32) {
    (
        METER_X + index as f32 * METER_PITCH,
        METER_Y,
        METER_WIDTH,
        METER_HEIGHT,
    )
}

/// The ink and alpha of meter mark `index` over `reading`: the `F`-th mark in
/// the soft ink and the other four in the dye at [`METER_ALPHA`] (Atlas
/// `j === id ? b : a + '70'`).
pub(crate) fn meter(index: usize, form: u8, reading: Reading) -> (u32, u32) {
    if index == usize::from(clamped_form(form)) {
        (soft(reading), 0xff)
    } else {
        (reading.mark, METER_ALPHA)
    }
}

/// The soft ink: the reading's dye mixed 52% toward white, the Atlas `p.b` the
/// ramp climbs toward and the lit meter mark takes (PRD §35).
pub(crate) fn soft(reading: Reading) -> u32 {
    palette::blend(reading.mark, 0xffffff, SOFT_SHARE)
}

/// The pale ink: the soft ink mixed 87% toward white, the Atlas `fg` the
/// playhead and the folded tab's columns are drawn in (PRD §35: "Sweep a white
/// playhead").
pub(crate) fn pale(reading: Reading) -> u32 {
    palette::blend(soft(reading), 0xffffff, PALE_SHARE)
}

/// The ink of ramp step `step` over `reading`: the dye blended `step / 10` of
/// the way toward the soft ink, the Atlas `mix(a, b, j / 10)` (PRD §35:
/// "separate horizontal segments lit from the session ramp").
pub(crate) fn step_ink(step: usize, reading: Reading) -> u32 {
    palette::blend(
        reading.mark,
        soft(reading),
        step.min(SEGMENTS) as f32 / SEGMENTS as f32,
    )
}

/// Whether the column at normalized `x` falls under the playhead at `phase`:
/// the Atlas `|v − t/4 mod 1| < 0.022`.
pub(crate) fn on_playhead(phase: f32, x: f32) -> bool {
    (x - phase).abs() < PLAYHEAD_HALF_WIDTH
}

/// The playhead's phase `elapsed` seconds after the plate was first drawn: one
/// sweep every [`SWEEP_SECONDS`], reduced to [0, 1) in `f64` before the cast
/// so a window open for weeks never loses the playhead's place (PRD §35).
pub(crate) fn phase_at(elapsed: f64) -> f32 {
    (elapsed / SWEEP_SECONDS).rem_euclid(1.) as f32
}

/// When this process first drew a Waterfall plate: one clock across every
/// window and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The playhead's phase now: frozen at zero where the plate may not animate
/// (ID-05, MT-02), and sweeping once every [`SWEEP_SECONDS`] otherwise.
pub(crate) fn phase(animates: bool) -> f32 {
    if !animates {
        return 0.;
    }
    let elapsed = crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64();
    phase_at(elapsed)
}

/// One sheet unit down a `width`-wide plate: the 380 × 108 canvas stretches to
/// the 372 × 112 plate, so `uy` is 112 / 108 at the plate's own width.
pub(crate) fn unit_y(width: f32) -> f32 {
    (width / PLATE_WIDTH) * PLATE_HEIGHT / CANVAS_HEIGHT
}

/// The height the reserved lower strip keeps on a `width`-wide plate: the
/// sheet's [`STRIP_TOP`] to the canvas bottom at the plate's vertical scale
/// (PRD §35: "Reserve a dark lower strip").
pub(crate) fn strip_height(width: f32) -> f32 {
    (CANVAS_HEIGHT - STRIP_TOP) * unit_y(width)
}

/// The height the words keep above the strip on a `width` × `height` plate: a
/// plate grown for larger text grows the heading area and keeps the strip at
/// its own scale along the bottom (AX-02).
pub(crate) fn title_height(width: f32, height: f32) -> f32 {
    height - strip_height(width)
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
    /// The expanded plate's frame: the sheet's 380 × 108 canvas stretched
    /// across the 372 px plate at the plate's own 112 / 108 vertical scale. A
    /// plate grown for larger text keeps that scale, with the strip anchored
    /// to its lower edge through [`Frame::band`] and the meter marks to its top
    /// through [`Frame::point`] (PRD §35).
    pub(crate) fn expanded(area: Rect) -> Self {
        let ux = area.width() / CANVAS_WIDTH;
        Self {
            x: area.left,
            y: area.top,
            ux,
            uy: unit_y(area.width()),
        }
    }

    /// The folded tab's frame: the sheet's 26 × 26 mini canvas in the tab's
    /// 26 px art box (PRD §35).
    pub(crate) fn tab(metrics: Metrics) -> Self {
        let unit = metrics.mark / TAB_BOX;
        Self {
            x: 0.,
            y: 0.,
            ux: unit,
            uy: unit,
        }
    }

    /// This frame as the canvas at `(ox, oy)` draws it.
    pub(crate) fn at(self, ox: f32, oy: f32) -> Self {
        Self {
            x: self.x + ox,
            y: self.y + oy,
            ..self
        }
    }

    /// A point of the sheet's canvas in the window's pixels, anchored to the
    /// plate's top edge: where the meter marks stand.
    pub(crate) fn point(&self, x: f32, y: f32) -> (f32, f32) {
        (self.x + x * self.ux, self.y + y * self.uy)
    }

    /// A point of the sheet's canvas in the window's pixels, anchored to
    /// `area`'s lower edge: where the reserved strip's columns stand, so a
    /// plate grown for larger text never lifts them into the words.
    pub(crate) fn band(&self, area: Rect, x: f32, y: f32) -> (f32, f32) {
        (
            self.x + x * self.ux,
            area.bottom - (CANVAS_HEIGHT - y) * self.uy,
        )
    }
}

/// The art canvas in the expanded plate: the whole plate inside its 1 px
/// border (PRD §35).
pub(crate) fn art_box(rect: Rect) -> Rect {
    Rect::new(
        rect.left + BORDER,
        rect.top + BORDER,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    )
}

/// The art box in the folded tab: the sheet's 26 px spectrum box at the tab's
/// leading inset, on the physical left in every locale (PRD §35).
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}
