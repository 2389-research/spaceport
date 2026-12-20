//! Where residue lies on Liquid Signal's ribbons: the middle filament a mark
//! rides.
//!
//! The scene's §03 extension maps incoming marks to the nearest center filament —
//! the one filament per sign that the knots already travel. A saved point's reach
//! across names the two parameters of that filament which pass over it, one on
//! each side of the figure, and the nearer of the two is where the mark settles on
//! whichever sign's filament comes nearest it. Both are read through
//! [`liquid::centre`] and its own evaluator, so a mark is a point of the ribbon and
//! never a second curve beside it.

use super::Point;
use super::receipt::{Ride, TANGENT_STEP, saved};
use crate::about::render::liquid::{self, Sign};
use crate::about::render::math;
use crate::about::render::vector::Pos;

/// The sign's middle filament nearest `at` at `born`, and the parameter of it that
/// comes nearest the saved point.
pub(super) fn nearest(at: Point, born: f32) -> (Sign, f32) {
    let saved = saved(at);
    let mut best = (f32::INFINITY, Sign::Up, 0.);
    for sign in Sign::ALL {
        let filament = liquid::centre(sign);
        // The filament's reach across is fixed, so the point's own place across
        // names the parameter that passes over it: the cosine's two branches are
        // the near side and the far side of the figure.
        let across = ((saved.x - liquid::CENTRE.x) / filament.reach).clamp(-1., 1.);
        let reach = across.acos();
        for u in [reach, math::TAU - reach] {
            let apart = distance(saved, filament.at_param(u, born));
            if apart < best.0 {
                best = (apart, sign, u);
            }
        }
    }
    (best.1, best.2)
}

/// Where the mark `at` rides: the filament [`nearest`] quantizes it to, read at
/// `clock` — the scene's own seconds now — so it travels the length of the ribbon.
pub(super) fn ride(at: Point, born: f32, clock: f32) -> Ride {
    let (sign, u) = nearest(at, born);
    let filament = liquid::centre(sign);
    Ride {
        tangent: tangent(filament, u, clock),
        target: filament.at_param(u, clock),
    }
}

/// Which way the filament runs at parameter `u`: the direction between two points a
/// thousandth of a radian either side of it, read off the filament itself.
fn tangent(filament: liquid::Strand, u: f32, clock: f32) -> f32 {
    let behind = filament.at_param(u - TANGENT_STEP, clock);
    let ahead = filament.at_param(u + TANGENT_STEP, clock);
    (ahead.y - behind.y).atan2(ahead.x - behind.x)
}

/// How far apart two points of the art are.
fn distance(one: Pos, other: Pos) -> f32 {
    (one.x - other.x).hypot(one.y - other.y)
}
