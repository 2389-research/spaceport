//! The stage a study draws on: the gap the sidebar's occupied bands leave it,
//! how large the study is drawn there, and the loop arithmetic the studies
//! share.
//!
//! A stage is a pure function of the panel's size and the bands in it, so a
//! test can pin the geometry rather than the pixels, and the app can derive the
//! same frame again on reveal without restarting anything. Nothing here reads
//! the clock: [`phase`] takes the loop's seconds as an argument. The height a
//! family's studies are composed for is the caller's: [`stage()`] reads the
//! alien ten's table here, and [`stage_span_retaining()`] takes the span of the
//! family it lays out.

/// Pixels kept clear on each side of an occupied band, so no mark of a study
/// touches a row's text.
const PROTECT: f32 = 12.;

/// A gap the panel's next band leaves is taken over the one held so far unless
/// it is more than this much shorter: within two pixels the later gap wins, so
/// a split that lands in one place stops flickering between two.
const TIE: f32 = 2.;

/// Room at or under which only the floor shows: there is no figure to draw.
pub const QUIET_ROOM: f32 = 56.;

/// Room a study needs before it draws at full strength. Between this and
/// [`QUIET_ROOM`] it fades with the room it has.
pub const FULL_ROOM: f32 = 169.;

/// How many times the panel's own width the room has to reach for the wide
/// layout: below this the panel is crowded, and its figure is drawn closer.
pub const WIDE_RATIO: f32 = 1.52;

/// The width the studies are composed at, in logical pixels: [`Stage::scale`]
/// is the panel's width against it, capped by the room.
const BASE_WIDTH: f32 = 232.;

/// The smallest scale a stage is drawn at, so a flat gap still yields finite
/// local units.
const MIN_SCALE: f32 = 0.001;

/// The height each study is composed for, in logical pixels, in the review
/// app's order — Phase Lock, Xenotype, Fold Engine, Rosetta, Intercept, Flux
/// Stack, Sideband, Hypercage, Mind Map, Strata. A taller reserve draws the
/// study larger, up to the width's own scale.
const SPANS: [f32; 10] = [232., 318., 245., 274., 240., 318., 239., 236., 300., 263.];

/// The steps a second of the loop is measured in. A frame's phase is a whole
/// number of these, so the same instant always gives the same geometry however
/// the clock reached it.
const PHASE_TICKS: f64 = 1e8;

/// The steps one loop is measured in, taken from the ambient layer's loop so a
/// study's period cannot drift from the animation's.
const PHASE_STEPS: f64 = crate::ambient::LOOP as f64 * PHASE_TICKS;

/// A full turn in radians: `core.js`'s `T`. Every angle in a study is a share
/// of it, so the loop closes without a seam.
pub const TAU: f32 = std::f32::consts::TAU;

/// How a study is laid out in the gap the sidebar leaves it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StageKind {
    /// Ambient off: the panel draws nothing at all.
    Off,
    /// [`QUIET_ROOM`] or less: only the floor.
    Quiet,
    /// Under [`FULL_ROOM`]: the central figure, with the extra channels faded.
    Dimmed,
    /// The room is at least [`WIDE_RATIO`] times the panel's width tall: the
    /// figure has space round it.
    Wide,
    /// The room is shorter than that, so the figure sits close to its width.
    Close,
}

/// The room a study is given between the sidebar's occupied bands, and how it
/// scales into it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stage {
    /// The top of the gap, in panel pixels from the panel's top edge.
    pub top: f32,
    /// The bottom of the gap, in the same pixels.
    pub bottom: f32,
    /// The gap's height: `bottom - top`.
    pub room: f32,
    /// How strongly a study shows there, from 0 to 1: the room's height ramped
    /// from [`QUIET_ROOM`] to [`FULL_ROOM`]. Every alpha is scaled by it, so a
    /// cramped panel fades rather than crowds.
    pub strength: f32,
    /// Which layout the room admits.
    pub kind: StageKind,
    /// Panel pixels per local unit of a study's own coordinates.
    pub scale: f32,
    /// The height the study is composed for, in local pixels.
    pub span: f32,
    /// Whether the panel is worth drawing a study in at all.
    pub animate: bool,
    /// The gap's middle across the panel: the local origin's column.
    pub x: f32,
    /// The gap's middle down the panel: the local origin's row.
    pub y: f32,
}

/// The gap the sidebar's occupied `bands` leave in a `w` by `h` panel, and how
/// the alien study `i` fills it: `i` indexes the ten spans below, the heights
/// the alien instruments are composed for. A family with a table of its own —
/// the Exo Array's sixteen — asks [`stage_span_retaining()`] for the same gap
/// with its own span.
///
/// `bands` are the occupied runs as `(top, bottom)` pairs, in panel order from
/// the top down; `off` asks for the stage an off ambient layer would have,
/// whose kind is [`StageKind::Off`] and which never animates.
///
/// The gap is the largest run between bands, each side held `PROTECT` pixels
/// clear of them and clipped to the panel, and a near tie goes to the later
/// run.
pub fn stage(i: usize, w: f32, h: f32, bands: &[(f32, f32)], off: bool) -> Stage {
    stage_retaining(i, w, h, bands, off, None)
}

/// The gap the sidebar's `bands` leave for study `i`, keeping `retained` — the
/// gap the ambient layer last drew a figure in, in panel pixels — while the
/// rows still leave it clear of them and roomy enough for a figure. A split
/// that changes which gap is largest therefore leaves the figure where it is
/// until the rows reach it.
///
/// A retained gap that stops being viable is dropped at once: crossfading the
/// figure out of the old gap and into the new one would need a transition
/// duration and both frames' draws faded against each other, and nothing here
/// has either.
pub(super) fn stage_retaining(
    i: usize,
    w: f32,
    h: f32,
    bands: &[(f32, f32)],
    off: bool,
    retained: Option<(f32, f32)>,
) -> Stage {
    // An index past the table is not a study: it lays out at the first one's
    // span rather than panicking on a caller's arithmetic.
    stage_span_retaining(
        SPANS.get(i).copied().unwrap_or(SPANS[0]),
        w,
        h,
        bands,
        off,
        retained,
    )
}

/// The same gap for a study composed at a `span` of local pixels' height,
/// whatever family it belongs to: the rule is the panel's, not a study's, so
/// the Exo Array's sixteen instruments lay out exactly as the alien ten do.
/// The span comes from the caller's own family's table.
///
/// `bands`, `off` and `retained` mean what they do for [`stage_retaining()`].
pub(super) fn stage_span_retaining(
    span: f32,
    w: f32,
    h: f32,
    bands: &[(f32, f32)],
    off: bool,
    retained: Option<(f32, f32)>,
) -> Stage {
    let held = match retained {
        Some((top, bottom)) if keeps_figure(top, bottom, bands, h) => (top, bottom),
        _ => gap(bands, h),
    };
    let (top, bottom) = held;
    let room = bottom - top;
    let strength = ramp(QUIET_ROOM, FULL_ROOM, room);
    let kind = if off {
        StageKind::Off
    } else if room <= QUIET_ROOM {
        StageKind::Quiet
    } else if room < FULL_ROOM {
        StageKind::Dimmed
    } else if room >= w * WIDE_RATIO {
        StageKind::Wide
    } else {
        StageKind::Close
    };
    Stage {
        top,
        bottom,
        room,
        strength,
        kind,
        scale: (w / BASE_WIDTH).min(room / span).max(MIN_SCALE),
        span,
        animate: !off && room > QUIET_ROOM,
        x: w / 2.,
        y: (top + bottom) / 2.,
    }
}

/// The largest run `bands` leave in a `h` tall panel, each side held
/// [`PROTECT`] pixels clear of them and clipped to the panel, with a near tie
/// going to the later run.
fn gap(bands: &[(f32, f32)], h: f32) -> (f32, f32) {
    let (mut top, mut bottom) = (0., 0.);
    let mut last = 0.;
    for (lo, hi) in bands.iter().copied().chain([(h, h)]) {
        // A band's own top edge leaves room above it, but the panel's foot
        // does not: the sentinel that closes the walk has no band below it.
        let clear = if lo < h { PROTECT } else { 0. };
        let end = (lo - clear).min(h).max(0.);
        if end >= last && end - last >= bottom - top - TIE {
            top = last;
            bottom = end;
        }
        last = (hi + PROTECT).max(last).min(h);
    }
    (top, bottom)
}

/// Whether the gap `top..bottom` still holds a figure in a `h` tall panel: it
/// lies inside the panel, is roomier than [`QUIET_ROOM`], and no band reaches
/// into it.
fn keeps_figure(top: f32, bottom: f32, bands: &[(f32, f32)], h: f32) -> bool {
    bottom - top > QUIET_ROOM
        && top >= 0.
        && bottom <= h
        && bands.iter().all(|&(lo, hi)| hi <= top || lo >= bottom)
}

/// How far through the loop `time` seconds are, in 0..1: rounded to a step
/// first, so a frame is the same at the same instant however it was reached,
/// and wrapped, so the loop has no seam at its end.
pub fn phase(time: f32) -> f32 {
    let step = (f64::from(time) * 1e8).round();
    let wrapped = ((step % PHASE_STEPS) + PHASE_STEPS) % PHASE_STEPS;
    (wrapped / PHASE_STEPS) as f32
}

/// `x` held between 0 and 1.
pub fn clamp(x: f32) -> f32 {
    x.clamp(0., 1.)
}

/// The part of `x` after the decimal point, always in 0..1.
pub fn fract(x: f32) -> f32 {
    x - x.floor()
}

/// A bell curve that peaks at 1 when `x` is 0: an excitation that falls away
/// smoothly either side of its source.
pub fn pulse(x: f32) -> f32 {
    (-(x * x)).exp()
}

/// A smoothstep: 0 at or below `a`, 1 at or above `b`, and level at both ends.
/// This is how a study fades in as the panel gives it room.
pub fn ramp(a: f32, b: f32, x: f32) -> f32 {
    let x = clamp((x - a) / (b - a));
    x * x * (3. - 2. * x)
}

/// A number in 0..1 for `i` and `j`, hashed from them alone: every launch
/// scatters the same field, and a test can name a mark's place. The two
/// wrapping u32 multiplications are the format, so the values do not change.
pub fn hash(i: i32, j: i32) -> f32 {
    let mut hash = (i as u32)
        .wrapping_mul(0x9E37_79B9)
        .wrapping_add((j as u32).wrapping_mul(0x85EB_CA6B));
    hash ^= hash >> 15;
    hash = hash.wrapping_mul(0x2C1B_3C6D);
    hash ^= hash >> 12;
    (hash % 10_000) as f32 / 10_000.
}

/// `n` steps from 0 to 1 inclusive, each with its index: a curve as the list of
/// points a [`G`](super::draw::G) draws. One step still gives one point.
pub fn sample(n: usize, at: impl Fn(f32, usize) -> (f32, f32)) -> Vec<(f32, f32)> {
    let n = n.max(1);
    (0..=n).map(|i| at(i as f32 / n as f32, i)).collect()
}

#[cfg(test)]
mod tests;
