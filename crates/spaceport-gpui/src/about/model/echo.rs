//! Where residue comes to rest on Bounce Test: the floor echo a mark becomes.
//!
//! The scene's §03 extension turns incoming marks into floor echoes. The floor is
//! the 17 rows and 33 rays the scene draws ([`bounce::floor_row`] and
//! [`bounce::ray_x`], the scene's own evaluators), so a saved point quantizes to
//! the crossing nearest it: the row its own height is nearest, and on that row the
//! ray its own column is nearest. The mark echoes at that crossing, on the floor
//! plane, and the direction it carries is the ray's own — read off the fan's own
//! two ends ([`bounce::ray_x`]) rather than off a second expression of it. The
//! echo's drawing is a ripple at the crossing and does not turn with that
//! direction; the tangent is the model's to carry, as it is on every receiver.
//!
//! The floor stands still as the scene runs — its rows and rays are fixed, only
//! the balls move over them — so a mark placed on a crossing stays there for the
//! whole of its batch's life and only the arrival moves it.

use super::Point;
use super::receipt::{Ride, saved};
use crate::about::render::bounce;
use crate::about::render::vector::Pos;

/// The floor row nearest the saved point's own height: the one whose line stands
/// closest to it.
pub(super) fn row(at: Point) -> usize {
    let y = saved(at).y;
    let mut best = (f32::INFINITY, 0);
    for index in 0..bounce::FLOOR_ROWS {
        let apart = (bounce::floor_row(index) - y).abs();
        if apart < best.0 {
            best = (apart, index);
        }
    }
    best.1
}

/// The floor ray nearest the saved point's own column at the height `down`: the
/// one whose line stands closest to it there.
pub(super) fn ray(at: Point, down: f32) -> i32 {
    let x = saved(at).x;
    let mut best = (f32::INFINITY, 0);
    for index in -bounce::RAYS..=bounce::RAYS {
        let apart = (bounce::ray_x(index, down) - x).abs();
        if apart < best.0 {
            best = (apart, index);
        }
    }
    best.1
}

/// Where the mark `at` echoes: the crossing of the row and the ray it quantized to.
pub(super) fn ride(at: Point, _born: f32, _clock: f32) -> Ride {
    let row = row(at);
    let down = bounce::floor_row(row);
    let ray = ray(at, down);
    Ride {
        tangent: heading(ray),
        target: Pos {
            x: bounce::ray_x(ray, down),
            y: down,
        },
    }
}

/// Which way the floor's `ray`th line runs: the direction between the fan's own
/// ends, read off [`bounce::ray_x`] rather than off a second expression of it.
fn heading(ray: i32) -> f32 {
    let far = bounce::ray_x(ray, bounce::RAY_TOP);
    let near = bounce::ray_x(ray, bounce::RAY_FOOT);
    (bounce::RAY_FOOT - bounce::RAY_TOP).atan2(near - far)
}
