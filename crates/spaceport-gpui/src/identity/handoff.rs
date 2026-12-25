// ABOUTME: MT-01's density handoff: the plate travels between the tab and the full shape.
// ABOUTME: A value over the measurement, the instant and the curve: it draws nothing and reads no window.

//! One density change on one owner: the plate the corner was drawing travels to
//! the plate the ladder measured, the shape cut to an interpolated box whose
//! top and right edges stay the anchor (MT-01, LY-01).
//!
//! A reveal takes [`REVEAL`] and a fold [`FOLD`], both on the curve MT-01 states
//! — cubic-bezier `(0.16, 1, 0.3, 1)`. The *copy* on the plate is not the same
//! thing as its shape: the plate holds the outgoing identity's words until
//! [`COPY_SWAP`] and the incoming ones after it, so a growing plate reveals its
//! shape around an opaque tab that is still reading, and a shrinking one loses
//! the outgoing words before the tab's initials arrive. Exactly one copy is ever
//! on the plate, and the swap happens at one instant in both directions, which
//! is what keeps a frame from showing two identities or none (`tests/handoff.rs`
//! sweeps the whole travel).
//!
//! Everything is a function of the instant: [`Handoff::clip`] and
//! [`Handoff::copy`] take `now` from the caller, so the caller's clock is the
//! only clock and `motion::now()` reaches the travel, Slow Animations included.
//! [`Handoff::reverse`] picks the clip up where it is, so a second toggle starts
//! from the shape on screen rather than from an end.
//!
//! [`Handoff::trail`] is the one decoration the travel carries: the shapes the
//! moving edge has just left, which MT-02 sheds first under load
//! ([`degrade`](super::degrade) decides how many).

use std::time::{Duration, Instant};

use super::display::Density;
use super::measure::{Placement, Rect};

/// How long the plate takes to grow from the tab into the full shape (MT-01).
pub(crate) const REVEAL: Duration = Duration::from_millis(195);

/// How long the plate takes to fold back into the tab (MT-01).
pub(crate) const FOLD: Duration = Duration::from_millis(155);

/// How far into a travel the plate still holds the outgoing identity's words
/// before the incoming ones appear (MT-01: the opaque tab is held until the
/// expanded label appears, at about 48 ms).
pub(crate) const COPY_SWAP: Duration = Duration::from_millis(48);

/// How far apart the trail's samples are set: four of them cover the copy swap,
/// so the edge a reader sees smeared is the one that moved while the words held.
pub(crate) const TRAIL_STEP: Duration = Duration::from_millis(12);

/// MT-01's curve: `cubic-bezier(0.16, 1, 0.3, 1)`, as the two control points'
/// `x` and then their `y`, both between the endpoints' 0 and 1.
const CURVE: [f32; 4] = [0.16, 1., 0.3, 1.];

/// One density handoff, from the plate the corner was drawing to the plate it
/// draws now.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Handoff {
    /// The identity whose words the plate holds first.
    from: Placement,
    /// The identity the plate ends on.
    to: Placement,
    /// The box the shape starts from: the `from` plate's own plate, or where a
    /// reversal left the last travel.
    start: Rect,
    /// The instant the travel started.
    since: Instant,
}

/// The travel one frame draws, from the travel that was running, the plate on
/// screen and the plate the ladder measured now.
///
/// A destination that is not the plate on screen is never a travel: a different
/// owner ends the travel and is drawn at once, so one session's words never
/// travel onto another's plate (MT-01, ID-03). The same owner's plate that has
/// changed under a travel turns it round from the clip on screen, and at rest
/// only a density change begins one — from the plate that was measured and
/// drawn, not from a shape the corner never showed.
pub(crate) fn step(
    running: Option<Handoff>,
    shown: Option<&Placement>,
    target: &Placement,
    animate: bool,
    now: Instant,
) -> Option<Handoff> {
    let moves = animate
        && shown.is_some_and(|drawn| drawn.display.commit.owner == target.display.commit.owner);
    match running {
        // Already travelling to the plate measured now.
        Some(travel) if moves && travel.to() == target => Some(travel),
        // The plate changed under the travel, or the travel is asked for the
        // other size again: it turns round from the clip on screen.
        Some(travel) if moves => Some(travel.reverse(target.clone(), now)),
        // A travel the corner may no longer run is dropped, and the plate at
        // rest is the destination.
        Some(_) => None,
        None if moves => shown
            .filter(|drawn| drawn.display.density != target.display.density)
            .map(|drawn| Handoff::begin(drawn.clone(), target.clone(), now)),
        None => None,
    }
}

impl Handoff {
    /// The travel from the plate `from` to the plate `to`, starting at `from`'s
    /// own shape at `now`.
    pub(crate) fn begin(from: Placement, to: Placement, now: Instant) -> Self {
        Self {
            start: from.rect,
            from,
            to,
            since: now,
        }
    }

    /// The travel that turns this one round at `now`: it starts from the clip
    /// on screen and from the words on it, so a repeated toggle never jumps.
    pub(crate) fn reverse(&self, to: Placement, now: Instant) -> Self {
        Self {
            start: self.clip(now),
            from: self.copy(now).clone(),
            to,
            since: now,
        }
    }

    /// The identity on the plate at `now`: the outgoing one until
    /// [`COPY_SWAP`] has passed, and the one the travel ends on after it.
    pub(crate) fn copy(&self, now: Instant) -> &Placement {
        if self.elapsed(now) < COPY_SWAP {
            &self.from
        } else {
            &self.to
        }
    }

    /// The plate `to` this travel ends on.
    pub(crate) fn to(&self) -> &Placement {
        &self.to
    }

    /// The box the plate is cut to at `now`.
    pub(crate) fn clip(&self, now: Instant) -> Rect {
        clip_at(self.start, self.to.rect, self.extent(now))
    }

    /// Whether the shape is still travelling at `now`.
    pub(crate) fn moving(&self, now: Instant) -> bool {
        self.elapsed(now) < self.length()
    }

    /// How far the shape has come at `now`, from 0 at [`Handoff::start`] to 1 at
    /// the plate it ends on.
    pub(crate) fn extent(&self, now: Instant) -> f32 {
        let length = self.length().as_secs_f32();
        if length <= 0. {
            return 1.;
        }
        eased(self.elapsed(now).as_secs_f32() / length)
    }

    /// The shapes the moving edge has just left at `now`, nearest first, at most
    /// `samples` of them, on the same curve as the edge itself (MT-02's trail).
    pub(crate) fn trail(&self, now: Instant, samples: usize) -> Vec<Rect> {
        let elapsed = self.elapsed(now);
        let mut trail = Vec::new();
        for sample in 1..=samples {
            let Some(back) = TRAIL_STEP.checked_mul(sample as u32) else {
                break;
            };
            // A sample older than the travel is the shape it started from: the
            // travel has no history before its first frame.
            if back >= elapsed {
                break;
            }
            let past = now - back;
            trail.push(self.clip(past));
        }
        trail
    }

    /// How long the travel takes: the reveal when the plate grows, the fold when
    /// it shrinks (MT-01). The folded tab is the only smaller rung.
    fn length(&self) -> Duration {
        match self.to.display.density {
            Density::Expanded => REVEAL,
            Density::Tab => FOLD,
        }
    }

    /// How long ago the travel started, as `now` reads it.
    fn elapsed(&self, now: Instant) -> Duration {
        now.saturating_duration_since(self.since)
    }
}

/// The plate between `start` and `end` at `extent`, from 0 at the first to 1 at
/// the second: both plates sit against the same upper-right anchor, so the
/// interpolation moves only the left and lower edges.
fn clip_at(start: Rect, end: Rect, extent: f32) -> Rect {
    let at = |from: f32, to: f32| from + (to - from) * extent;
    Rect {
        bottom: at(start.bottom, end.bottom),
        left: at(start.left, end.left),
        right: at(start.right, end.right),
        top: at(start.top, end.top),
    }
}

/// How much of the travel has come after `k` of its length, eased by
/// [`CURVE`]: 0 at the start, 1 at the end, and most of the way there early.
pub(crate) fn eased(k: f32) -> f32 {
    let k = k.clamp(0., 1.);
    if k <= 0. || k >= 1. {
        return k;
    }
    // The curve is a cubic in a parameter `t`, and MT-01 states it as `x` of
    // that parameter, so the eased value is the `y` at the `t` whose `x` is `k`.
    // Twenty-four halvings put `t` well inside a pixel of a 283 px plate, and
    // the search is monotone, so no frame depends on the one before it.
    let (mut low, mut high) = (0_f32, 1_f32);
    for _ in 0..24 {
        let middle = (low + high) / 2.;
        if curve(middle, CURVE[0], CURVE[2]) < k {
            low = middle;
        } else {
            high = middle;
        }
    }
    curve((low + high) / 2., CURVE[1], CURVE[3])
}

/// One coordinate of a cubic curve running from 0 to 1 through `first` and
/// `second` at parameter `t`.
fn curve(t: f32, first: f32, second: f32) -> f32 {
    let back = 1. - t;
    3. * back * back * t * first + 3. * back * t * t * second + t * t * t
}
