//! Where residue lies on Chrome Relay's trefoil: the pass a mark quantizes to.
//!
//! The scene's §03 extension maps incoming marks to the nearest strand. A saved
//! point's direction about the face names the parameter at which each of the 42
//! passes comes round to it, and the pass whose own curve is nearest the point
//! there is the strand the mark rides — read through [`relay::Pass`] rather than
//! through a second copy of the trefoil's equation, so a mark cannot sit beside a
//! strand it claims.
//!
//! Both ends are in Vector's logical units, the space the trefoil is drawn in: a
//! mark that arrived in normalized coordinates would have to be multiplied by the
//! box it is drawn in, and the strand it quantized to would move with the stage.

use super::Point;
use super::receipt::{Ride, TANGENT_STEP, saved};
use crate::about::render::relay;
use crate::about::render::vector::Pos;

/// The pass nearest `at` at `born`, and the parameter round it that comes nearest
/// the point's own direction about the face.
pub(super) fn nearest(at: Point, born: f32) -> (usize, f32) {
    let saved = saved(at);
    let direction = (saved.y - relay::CENTRE.y).atan2(saved.x - relay::CENTRE.x);
    let mut best = (f32::INFINITY, 0, 0.);
    for index in 0..relay::STRANDS {
        let pass = relay::Pass::new(index, born);
        // A pass reaches `2u + v` round the face at parameter `u`, so the
        // direction the point sits in names that parameter for this pass — and
        // `u + π` names the same direction too, because `2(u + π) + v` is
        // `2u + v` a full turn on. Both branches are candidates; the nearer one
        // is where the mark quantizes.
        let base = (direction - pass.phase()) * 0.5;
        for u in [base, base + std::f32::consts::PI] {
            let apart = distance(saved, pass.at(u));
            if apart < best.0 {
                best = (apart, index, u);
            }
        }
    }
    (best.1, best.2)
}

/// Where the mark `at` rides on the trefoil: the strand [`nearest`] quantizes it
/// to, read at `clock` — the scene's own seconds now — so it turns with the pass.
pub(super) fn ride(at: Point, born: f32, clock: f32) -> Ride {
    let (index, u) = nearest(at, born);
    let pass = relay::Pass::new(index, clock);
    Ride {
        tangent: tangent(&pass, u),
        target: pass.at(u),
    }
}

/// Which way the trefoil runs at parameter `u`: the direction between two points a
/// thousandth of a radian either side of it, read off the pass itself.
fn tangent(pass: &relay::Pass, u: f32) -> f32 {
    let behind = pass.at(u - TANGENT_STEP);
    let ahead = pass.at(u + TANGENT_STEP);
    (ahead.y - behind.y).atan2(ahead.x - behind.x)
}

/// How far apart two points of the art are.
fn distance(one: Pos, other: Pos) -> f32 {
    (one.x - other.x).hypot(one.y - other.y)
}
