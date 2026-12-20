//! Where residue stands on Last Exit's road: the roadside reflector a mark
//! quantizes to.
//!
//! The scene's §03 extension maps incoming marks to roadside reflectors. The road
//! keeps fourteen studs a side, each at its own point of the `.104` cycle, and a
//! saved point quantizes to the one nearest it — read through [`exit::marker`],
//! the evaluator the drawing paints its studs from, so a mark stands on a
//! reflector the road lays down rather than beside one.
//!
//! The ladder recedes from the horizon as the cycle comes round, so the stud a
//! mark picks is picked at the second the batch was born and read again at the
//! scene's own clock now: a mark travels down its lane with the stud it picked
//! instead of hopping to the next one behind it. The lane runs out of the road's
//! vanishing point, which is where every one of the scene's rays leaves, and that
//! is the direction the mark's stroke is turned onto.

use super::Point;
use super::receipt::{Ride, saved};
use crate::about::render::exit;
use crate::about::render::vector::Pos;

/// The stud nearest `at` at `born`: which side of the road it stands on, and
/// which of the fourteen it is.
pub(super) fn nearest(at: Point, born: f32) -> (f32, usize) {
    let saved = saved(at);
    let mut best = (f32::INFINITY, -1., 0);
    for side in [-1., 1.] {
        for index in 0..exit::MARKERS {
            let apart = distance(saved, exit::marker(side, index, born).centre());
            if apart < best.0 {
                best = (apart, side, index);
            }
        }
    }
    (best.1, best.2)
}

/// Where the mark `at` stands: the stud [`nearest`] quantizes it to, read at
/// `clock` — the scene's own seconds now — so it walks the lane with the stud.
pub(super) fn ride(at: Point, born: f32, clock: f32) -> Ride {
    let (side, index) = nearest(at, born);
    let target = exit::marker(side, index, clock).centre();
    Ride {
        tangent: lane(target),
        target,
    }
}

/// Which way the lane runs at `stud`: out of the road's vanishing point, which
/// every ray the road draws leaves from.
fn lane(stud: Pos) -> f32 {
    let vanishing = Pos {
        x: exit::MIDDLE,
        y: exit::HORIZON,
    };
    (stud.y - vanishing.y).atan2(stud.x - vanishing.x)
}

/// How far apart two points of the art are.
fn distance(one: Pos, other: Pos) -> f32 {
    (one.x - other.x).hypot(one.y - other.y)
}
