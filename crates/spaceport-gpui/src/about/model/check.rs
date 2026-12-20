//! Where residue lands on Bad Sector's check banks: the block a mark quantizes
//! to.
//!
//! The scene's §03 extension maps incoming marks onto the two check banks. Each
//! bank is 27 sparse columns of blocks stacked six units apart, and a saved point
//! quantizes to the nearest block that column draws — read through [`sector::bank`]
//! and [`sector::banked`], the evaluator and the scatter the drawing paints its
//! banks from, so a mark lands on a block the scene lays down rather than beside
//! one.
//!
//! A column shifts as a whole on the scene's clock, and the block a mark picks is
//! picked at the second the batch was born and read again at the clock now, so a
//! mark sways with the bank it landed on instead of jumping to another block as
//! the column moves. A column's blocks stand at one x, one above the next, so the
//! direction a landed mark carries is read off the column itself: the block above
//! it and the block below.

use super::Point;
use super::receipt::{Ride, saved};
use crate::about::render::sector;

/// The block nearest `at` at `born`: which side of the face its column stands on,
/// which column it is, and which step down the column.
///
/// A column's blocks step down it at one spacing, so the block of a column nearest
/// the point's own height is the first block that column draws counting outward from
/// the step the point's height falls on — which asks the kit's scatter a block at a
/// time rather than all 33 of them at every column of both banks.
pub(super) fn nearest(at: Point, born: f32) -> (f32, usize, i32) {
    let saved = saved(at);
    let mut best = (f32::INFINITY, -1., 0, 0);
    for side in [-1., 1.] {
        for column in 0..sector::BANKS {
            let top = sector::block_centre(sector::bank(side, column, 0, born)).y;
            let Some(step) = drawn(column, top, saved.y) else {
                continue;
            };
            let cell = sector::block_centre(sector::bank(side, column, step, born));
            let (across, down) = (cell.x - saved.x, cell.y - saved.y);
            let apart = across * across + down * down;
            if apart < best.0 {
                best = (apart, side, column, step);
            }
        }
    }
    (best.1, best.2, best.3)
}

/// The block `column` draws nearest `down` the frame, the column's `top` being where
/// the middle of its first block stands: the first block it draws counting outward
/// from the step that height falls on, or nothing where the scatter leaves the
/// column bare.
fn drawn(column: usize, top: f32, down: f32) -> Option<i32> {
    let (first, last) = (*sector::BANK_BLOCKS.start(), *sector::BANK_BLOCKS.end());
    let reach = ((down - top) / sector::BLOCK_STEP).clamp(first as f32, last as f32);
    let under = reach.floor();
    for outward in 0..=(last - first) {
        let pair = [under - outward as f32, under + 1. + outward as f32];
        // The height falls between the two steps of a pair and is nearer the one its
        // own fraction names, so that one is asked of the scatter first.
        let order = if reach - pair[0] <= pair[1] - reach {
            pair
        } else {
            [pair[1], pair[0]]
        };
        for step in order {
            let step = step as i32;
            if sector::BANK_BLOCKS.contains(&step) && sector::banked(column, step) {
                return Some(step);
            }
        }
    }
    None
}

/// Where the mark `at` lands: the block [`nearest`] quantizes it to, read at
/// `clock` — the scene's own seconds now — so it sways with the bank.
pub(super) fn ride(at: Point, born: f32, clock: f32) -> Ride {
    let (side, column, step) = nearest(at, born);
    Ride {
        tangent: column_tangent(side, column, step, clock),
        target: sector::block_centre(sector::bank(side, column, step, clock)),
    }
}

/// Which way the column the mark landed on runs: the direction between the block
/// below the one it picked and the block above it, read off [`sector::bank`]
/// itself rather than off a second expression of the stack.
fn column_tangent(side: f32, column: usize, step: i32, clock: f32) -> f32 {
    let behind = sector::bank(side, column, step - 1, clock);
    let ahead = sector::bank(side, column, step + 1, clock);
    (ahead.y - behind.y).atan2(ahead.x - behind.x)
}
