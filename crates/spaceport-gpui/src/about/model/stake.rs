//! Where residue stands on Sea of RAM: the survey stake a mark is constrained to.
//!
//! The scene's §03 extension constrains incoming points to the banks as survey
//! stakes. The valley is 46 nested profiles, each one a silhouette of the bank at
//! its own row, and a saved point quantizes to the profile nearest its own height
//! — read through [`sea::profile_of`], the march the drawing walks its profiles
//! with. The stake then stands on that profile's own surface at the point's own
//! column, constrained to the bank: a mark that arrives in the open channel is
//! pushed out to the nearer bank, and one beyond the valley's own reach is drawn
//! back to it.
//!
//! The profiles march out of the valley's far end as the scene runs, so the
//! profile a mark picked is picked at the second the batch was born and read again
//! at the clock now: a stake walks down the bank with the profile it stands on
//! instead of hopping to the one behind it. The bank's own surface is the direction
//! its stake carries, read off [`sea::profile`] either side of it.

use super::Point;
use super::receipt::{Ride, saved};
use crate::about::render::sea;

/// How far either side of a stake the two samples its tangent is measured between
/// sit: a few units of the bank, far enough to be the way it runs under the stake
/// and small enough to stay on the bank it stands on.
const SURVEY_STEP: f32 = 4.;

/// The profile nearest `at` at `born`: the one whose own row the point's height is
/// nearest.
pub(super) fn nearest(at: Point, born: f32) -> usize {
    let saved = saved(at);
    let reach = sea::reach(saved.y).clamp(0., 1.);
    let mut best = (f32::INFINITY, 0);
    for index in 0..sea::PROFILES {
        let apart = (sea::profile_of(index, born) - reach).abs();
        if apart < best.0 {
            best = (apart, index);
        }
    }
    best.1
}

/// Where the mark `at` stands: on the profile [`nearest`] quantizes it to, read at
/// `clock` — the scene's own seconds now — so it walks down the bank with that
/// profile.
pub(super) fn ride(at: Point, born: f32, clock: f32) -> Ride {
    let index = nearest(at, born);
    let f = sea::profile_of(index, clock);
    let x = banked(saved(at).x, f, clock);
    Ride {
        tangent: tangent(f, x, clock),
        target: sea::profile(f, x, clock).at,
    }
}

/// The nearest place on the bank a stake at `x` may stand at `f`: the valley draws
/// nothing inside its open channel, so a mark that arrives there is pushed out to
/// the nearer bank, and one past the valley's own reach is drawn back to it.
fn banked(x: f32, f: f32, clock: f32) -> f32 {
    let middle = sea::river_center(f, clock);
    let side = if x < middle { -1. } else { 1. };
    let reach = (x - middle).abs().clamp(sea::channel(f), sea::SHOAL);
    (middle + side * reach).clamp(sea::PROFILE_LEFT, sea::PROFILE_RIGHT)
}

/// Which way the bank runs under a stake at `x`: the direction between the
/// profile's own samples either side of it, read off [`sea::profile`] itself rather
/// than off a second expression of the height field.
fn tangent(f: f32, x: f32, clock: f32) -> f32 {
    let behind = sea::profile(f, x - SURVEY_STEP, clock).at;
    let ahead = sea::profile(f, x + SURVEY_STEP, clock).at;
    (ahead.y - behind.y).atan2(ahead.x - behind.x)
}
