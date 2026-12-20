//! Where residue grows on Deep Packet: the branch root a mark anchors.
//!
//! The scene's §03 extension turns incoming residual points into branch roots: a
//! mark anchors where a branch leaves the fibres. A branch may leave only the late
//! stretch of a bundle's route ([`branch::LATE`]), so a saved point quantizes to
//! the nearest sample of those four stretches — read through [`packet::trace`],
//! the curve the route is drawn with, marched at a fixed step rather than compared
//! against an approximation of it. The direction it carries is the wire's own
//! there, read off the same curve a short step ahead.
//!
//! The routes move with the scene's clock, so the sample a mark anchors to is
//! picked at the second the batch was born — a selection resets both clocks, so
//! the scene's clock is zero at the commit — and read again at the clock now: a
//! root travels down its wire with the route instead of hopping to the sample the
//! route has carried past the mark.

use super::Point;
use super::receipt::{Ride, saved};
use crate::about::model::branch;
use crate::about::render::packet;
use crate::about::render::vector::Pos;

/// How many equal steps a bundle's late stretch is marched in when a mark picks
/// the sample nearest it. A stretch is 0.18 of a route across 475 units, so this
/// is one sample about every 1.7 units: finer than a mark's own dot.
const MARCH: usize = 48;

/// The short step along a route the wire's direction is measured over: the step the
/// scene's own branches take their heading at.
const STEP: f32 = 0.02;

/// The late-fibre sample nearest `at`, picked at the batch's birth: the bundle and
/// the route parameter of the closest sample of the four late stretches.
///
/// The march runs per mark per frame, four bundles by forty-nine samples; it is a
/// pure function of the saved point and the birth, so it could be hoisted into the
/// batch if the cost ever shows.
pub(super) fn near(at: Point, born: f32) -> (usize, f32) {
    let there = saved(at);
    let (first, last) = branch::LATE;
    let mut best = (f32::INFINITY, (0, first));
    for channel in 0..usize::from(branch::BUNDLES) {
        for step in 0..=MARCH {
            let f = first + (last - first) * step as f32 / MARCH as f32;
            let here = packet::trace(f, channel, 0., born);
            let apart = (here.x - there.x).hypot(here.y - there.y);
            if apart < best.0 {
                best = (apart, (channel, f));
            }
        }
    }
    best.1
}

/// Where the mark `at` anchors its root at `clock`, and which way the wire runs
/// there — read off [`packet::trace`] itself rather than off a second expression
/// of the route.
pub(super) fn ride(at: Point, born: f32, clock: f32) -> Ride {
    let (channel, f) = near(at, born);
    let here = packet::trace(f, channel, 0., clock);
    let ahead = packet::trace(f + STEP, channel, 0., clock);
    Ride {
        tangent: (ahead.y - here.y).atan2(ahead.x - here.x),
        target: Pos {
            x: here.x,
            y: here.y,
        },
    }
}
