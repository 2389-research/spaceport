//! The stage a study draws on: the gap the sidebar's occupied bands leave it,
//! how large the study is drawn there, and the loop arithmetic the studies
//! share.
//!
//! A stage is a pure function of the panel's size and the bands in it, so a
//! test can pin the geometry rather than the pixels, and the app can derive the
//! same frame again on reveal without restarting anything. Nothing here reads
//! the clock: [`phase`] takes the loop's seconds as an argument. The height a
//! family's studies are composed for is the caller's: [`stage()`] reads the
//! alien ten's table here, and [`stage_span_retaining_in()`] takes the span of the
//! family it lays out.

/// Pixels kept clear on each side of an occupied band, so no mark of a study
/// touches a row's text.
const PROTECT: f32 = 12.;

/// A gap the panel's next band leaves is taken over the one held so far unless
/// it is more than this much shorter: within two pixels the later gap wins, so
/// a split that lands in one place stops flickering between two. The same
/// margin keeps the gap the last frame drew in while the roomiest run is no
/// more than this much taller, so the figure holds still through a drag that
/// lands between two runs of nearly the same room.
const TIE: f32 = 2.;

/// Room at or under which only the floor shows: there is no figure to draw.
pub const QUIET_ROOM: f32 = 56.;

/// The least width a figure is drawn in, in panel pixels. A narrower panel shows
/// only the floor: a figure sized to it would be a speck, repeated down the whole
/// height.
const NARROWEST: f32 = 60.;

/// Room a study needs before it draws at full strength. Between this and
/// [`QUIET_ROOM`] it fades with the room it has.
pub const FULL_ROOM: f32 = 169.;

/// Room the blocked beacon's mark needs before it draws at full strength, in
/// panel pixels: the height the lamp's own glow spans. A shorter gap fades the
/// glow rather than drawing a clipped piece of it.
pub const BEACON_ROOM: f32 = 32.;

/// The least gap the blocked beacon draws a mark in: under this the gap holds
/// no lamp at all, and the beacon paints nothing rather than a tint with no
/// mark to explain it.
pub const BEACON_QUIET_ROOM: f32 = 12.;

/// How many times the panel's own width the room has to reach for the wide
/// layout: below this the panel is crowded, and its figure is drawn closer.
pub const WIDE_RATIO: f32 = 1.52;

/// The width the studies are composed at, in logical pixels: [`Stage::scale_x`]
/// is the panel's width against it, so a study fills a wider panel across, and
/// [`Stage::scale_y`] is that same scale capped by the room.
pub const BASE_WIDTH: f32 = 232.;

/// The smallest scale a stage is drawn at, so a flat gap still yields finite
/// local units.
const MIN_SCALE: f32 = 0.001;

/// The height each study is composed for, in logical pixels, in the review
/// app's order — Phase Lock, Xenotype, Fold Engine, Rosetta, Intercept, Flux
/// Stack, Sideband, Hypercage, Mind Map, Strata. A taller reserve draws the
/// study taller, up to the width's own scale.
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

/// How a scene is laid out in the gap the sidebar leaves it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StageKind {
    /// Ambient off: the panel draws nothing at all.
    Off,
    /// [`QUIET_ROOM`] or less: only the floor.
    Quiet,
    /// Under [`FULL_ROOM`]: the central figure, with the extra channels faded.
    Dimmed,
    /// The blocked beacon's mark, which is a lamp rather than a figure laid out
    /// for a span: it sits at the middle of the gap whatever the room.
    Lit,
    /// The room is at least [`WIDE_RATIO`] times the panel's width tall: the
    /// figure has space round it.
    Wide,
    /// The room is shorter than that, so the figure sits close to its width.
    Close,
}

/// The room a study is given between the sidebar's occupied bands, and how it
/// scales into it: the panel's width sets both scales, and the room caps the
/// vertical one, so a short gap in a wide panel stretches the figure across
/// rather than holding it to its composed width.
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
    /// cramped panel fades rather than crowds. The blocked beacon ramps the
    /// same way over [`BEACON_QUIET_ROOM`] to [`BEACON_ROOM`].
    pub strength: f32,
    /// Which layout the room admits.
    pub kind: StageKind,
    /// Panel pixels per local unit across the panel: the panel's width over
    /// the composed `BASE_WIDTH`, so the composed figure reaches the panel's
    /// width wherever the sidebar is set. The blocked beacon lays its mark out
    /// in panel pixels, so both its scales are 1.
    pub scale_x: f32,
    /// Panel pixels per local unit down the panel: the width's own scale, held
    /// under what the room allows, so a short gap stretches the figure across
    /// rather than letting it overrun the gap.
    pub scale_y: f32,
    /// The height the study is composed for, in local pixels: [`BEACON_ROOM`]
    /// for the blocked beacon's mark.
    pub span: f32,
    /// Whether the panel is worth drawing the scene in at all.
    pub animate: bool,
    /// The gap's middle across the panel: the local origin's column.
    pub x: f32,
    /// The gap's middle down the panel: the local origin's row.
    pub y: f32,
}

/// The gap the sidebar's occupied `bands` leave in a `w` by `h` panel, and how
/// the alien study `i` fills it: `i` indexes the ten spans below, the heights
/// the alien instruments are composed for. A family with a table of its own —
/// the Exo Array's sixteen — asks [`stage_span_retaining_in()`] for the same gap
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
/// gap the ambient layer last drew a figure in, in panel pixels — while it is
/// still in contention with the panel's own: the rows leave it clear, it could
/// hold a figure at all, and the roomiest run the rows leave is no more than
/// [`TIE`] taller. A split drag that lands between two runs of nearly the same
/// room therefore leaves the figure where it is, and rows that shrink and free
/// a clearly taller run hand the figure that one instead of leaving it small in
/// the gap it once had.
///
/// A retained gap that stops being in contention is dropped at once, and the
/// roomiest run drawn the same frame: crossfading the figure out of the old gap
/// and into the new one would need a transition duration and both frames' draws
/// faded against each other, and nothing here has either.
pub(super) fn stage_retaining(
    i: usize,
    w: f32,
    h: f32,
    bands: &[(f32, f32)],
    off: bool,
    retained: Option<(f32, f32)>,
) -> Stage {
    stage_retaining_in(i, w, h, bands, off, retained, None)
}

/// [`stage_retaining`] in a fixed `lane` gap when the sidebar locks one: the
/// side panel's ambient lane takes the whole stage rather than the roomiest run
/// its rows leave, while the room's strength and scales still read the lane's
/// height.
pub(super) fn stage_retaining_in(
    i: usize,
    w: f32,
    h: f32,
    bands: &[(f32, f32)],
    off: bool,
    retained: Option<(f32, f32)>,
    lane: Option<(f32, f32)>,
) -> Stage {
    // An index past the table is not a study: it lays out at the first one's
    // span rather than panicking on a caller's arithmetic.
    stage_span_retaining_in(
        SPANS.get(i).copied().unwrap_or(SPANS[0]),
        w,
        h,
        bands,
        off,
        retained,
        lane,
    )
}

/// The gap for a study composed at a `span` of local pixels' height, whatever
/// family it belongs to: the rule is the panel's, not a study's, so the Exo
/// Array's sixteen instruments lay out exactly as the alien ten do. The span
/// comes from the caller's own family's table.
///
/// The gap is the roomiest run the `bands` leave in a `h` tall panel, unless the
/// sidebar locked an ambient `lane`, whose own `top` and `bottom` are the stage's
/// instead. `retained` keeps the gap the ambient layer last drew in while it is
/// still within [`TIE`] of the roomiest run.
pub(super) fn stage_span_retaining_in(
    span: f32,
    w: f32,
    h: f32,
    bands: &[(f32, f32)],
    off: bool,
    retained: Option<(f32, f32)>,
    lane: Option<(f32, f32)>,
) -> Stage {
    let gap = lane.unwrap_or_else(|| chosen_gap(bands, h, retained));
    stage_from_room(span, w, gap, off)
}

/// The stage a study of `span` fills in the `top..bottom` gap of a panel,
/// whether the rows left it or a locked lane fixed it: the room's strength,
/// scales, and kind all read the gap it was given.
fn stage_from_room(span: f32, w: f32, (top, bottom): (f32, f32), off: bool) -> Stage {
    let room = bottom - top;
    let quiet = room <= QUIET_ROOM || w < NARROWEST;
    let strength = if quiet {
        0.
    } else {
        ramp(QUIET_ROOM, FULL_ROOM, room)
    };
    let kind = if off {
        StageKind::Off
    } else if quiet {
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
        scale_x: (w / BASE_WIDTH).max(MIN_SCALE),
        scale_y: (w / BASE_WIDTH).min(room / span).max(MIN_SCALE),
        span,
        animate: !off && !quiet,
        x: w / 2.,
        y: (top + bottom) / 2.,
    }
}

/// The stage the blocked beacon draws its mark in: the gap every study shares,
/// lit on the beacon's own terms.
///
/// A beacon is a lamp a few pixels across, not a figure composed for a study's
/// span, so its mark is laid out in panel pixels at the middle of the gap —
/// both scales 1 — and keeps that size however wide the panel or tall the
/// room. Its strength ramps over [`BEACON_QUIET_ROOM`] to [`BEACON_ROOM`] —
/// the gap its own glow spans — rather than over the 56 to 169 pixels a study
/// fades across.
///
/// `bands`, `off` and `retained` mean what they do for [`stage_retaining()`],
/// and a locked `lane` is the stage's gap as it is for a study.
pub(super) fn stage_beacon_retaining_in(
    w: f32,
    h: f32,
    bands: &[(f32, f32)],
    off: bool,
    retained: Option<(f32, f32)>,
    lane: Option<(f32, f32)>,
) -> Stage {
    let (top, bottom) = lane.unwrap_or_else(|| chosen_gap(bands, h, retained));
    let room = bottom - top;
    let lit = !off && room > BEACON_QUIET_ROOM;
    Stage {
        top,
        bottom,
        room,
        strength: ramp(BEACON_QUIET_ROOM, BEACON_ROOM, room),
        kind: if off {
            StageKind::Off
        } else if lit {
            StageKind::Lit
        } else {
            StageKind::Quiet
        },
        scale_x: 1.,
        scale_y: 1.,
        span: BEACON_ROOM,
        animate: lit,
        x: w / 2.,
        y: (top + bottom) / 2.,
    }
}

/// The gap a stage lays its figure in: the roomiest run `bands` leave in a `h`
/// tall panel, or the `retained` one while it is still in contention with it.
///
/// The roomiest run is taken whether or not one is retained: a retained gap that
/// is still clear can still be far shorter than a run the rows freed after it
/// was chosen, and holding it then pins the figure to a gap the panel no longer
/// measures.
fn chosen_gap(bands: &[(f32, f32)], h: f32, retained: Option<(f32, f32)>) -> (f32, f32) {
    let best = gap(bands, h);
    match retained {
        Some((top, bottom))
            if keeps_figure(top, bottom, bands, h) && bottom - top + TIE >= best.1 - best.0 =>
        {
            (top, bottom)
        }
        _ => best,
    }
}

/// The largest run `bands` leave in a `h` tall panel, each side held
/// [`PROTECT`] pixels clear of them and clipped to the panel, with a near tie
/// going to the later run.
pub fn gap(bands: &[(f32, f32)], h: f32) -> (f32, f32) {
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

/// Whether the gap `top..bottom` could hold a figure in a `h` tall panel at
/// all: it lies inside the panel, is roomier than [`QUIET_ROOM`], and no band
/// reaches into it. Whether it is still worth keeping against the roomiest run
/// is the stage's own check, not this one's: a gap can hold a figure and still
/// be beaten by one the rows have since freed.
fn keeps_figure(top: f32, bottom: f32, bands: &[(f32, f32)], h: f32) -> bool {
    bottom - top > QUIET_ROOM
        && top >= 0.
        && bottom <= h
        && bands.iter().all(|&(lo, hi)| hi <= top || lo >= bottom)
}

/// Whether the gap `top..bottom` still clears every band in `rows` by
/// [`PROTECT`], which is what the ambient layer checks before offering a gap it
/// held back to the stage: [`keeps_figure`] is overlap only, so a row that has
/// since moved into the gap the layer still holds would be drawn over.
///
/// The clearance is against the rows alone, with nothing at the panel's edges:
/// a gap runs to the panel's foot as the rows leave it.
pub(super) fn clears_rows(top: f32, bottom: f32, rows: &[(f32, f32)]) -> bool {
    rows.iter()
        .all(|&(lo, hi)| hi + PROTECT <= top || lo >= bottom + PROTECT)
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

/// Which of the `10_000` steps between 0 and 1 `i` and `j` hash to, as the
/// handoff's own `seed()` counts them: the two wrapping u32 multiplications are
/// the format, so the values do not change.
pub fn hash_units(i: i32, j: i32) -> u32 {
    let mut hash = (i as u32)
        .wrapping_mul(0x9E37_79B9)
        .wrapping_add((j as u32).wrapping_mul(0x85EB_CA6B));
    hash ^= hash >> 15;
    hash = hash.wrapping_mul(0x2C1B_3C6D);
    hash ^= hash >> 12;
    hash % 10_000
}

/// A number in 0..1 for `i` and `j`, hashed from them alone: every launch
/// scatters the same field, and a test can name a mark's place.
pub fn hash(i: i32, j: i32) -> f32 {
    hash_units(i, j) as f32 / 10_000.
}

/// `n` steps from 0 to 1 inclusive, each with its index: a curve as the list of
/// points a [`G`](super::draw::G) draws. One step still gives one point.
pub fn sample(n: usize, at: impl Fn(f32, usize) -> (f32, f32)) -> Vec<(f32, f32)> {
    let n = n.max(1);
    (0..=n).map(|i| at(i as f32 / n as f32, i)).collect()
}

#[cfg(test)]
mod tests;
