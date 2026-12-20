//! Where residue flies on Sprite Rider: the distant air traffic a mark becomes.
//!
//! The scene's §03 extension turns incoming marks into distant air traffic. A
//! mark keeps the column it was saved at and its own height, held to the open sky
//! above the skyline — [`sprite::SKY_FLOOR`] is the highest roof the far row can
//! stand at, so a mark never lands on a building — and drifts across the stage at
//! the far row's own pace, [`sprite::DRIFT`] units a second, the speed the far
//! row's buildings scroll at. Traffic crosses the frame leftward, as that row
//! does, so the tangent it carries is a half turn: the stroke a mark draws leads
//! the way the traffic flies.
//!
//! Nothing here quantizes: the sky is a band, not a set of rails, so a mark lands
//! where it was saved and only the clock moves it. The skyline, the courier and the
//! name are drawn after it, so the traffic is always behind the picture's foreground.

use super::Point;
use super::receipt::{Ride, saved};
use crate::about::render::vector::Pos;
use crate::about::render::{math, sprite, vector};

/// The highest a mark may fly, in Vector's logical units: a clear band above the
/// name the scene slants across the sky and over the courier's own sway.
pub(crate) const SKY_TOP: f32 = 24.;

/// Which way distant traffic flies: a half turn, the way the far row of the
/// skyline scrolls.
const HEADING: f32 = core::f32::consts::PI;

/// Where the mark `at` flies: its own column, wrapped across the stage, and its
/// own height held to the sky, at the clock the scene is showing.
pub(super) fn ride(at: Point, _born: f32, clock: f32) -> Ride {
    let saved = saved(at);
    let across = vector::UNITS_WIDTH;
    let drift = math::phase((saved.x - sprite::DRIFT * clock) / across) * across;
    Ride {
        tangent: HEADING,
        target: Pos {
            x: drift,
            y: saved.y.clamp(SKY_TOP, sprite::SKY_FLOOR),
        },
    }
}
