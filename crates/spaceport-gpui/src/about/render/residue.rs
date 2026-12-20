//! The marks a receiving scene draws its residue with: a dot and a short stroke
//! along the geometry the point rides, on Vector's coverage raster, and the same
//! points as single cells on Pixel's integer raster, held to the batch's mean
//! opacity by the ordered dither.
//!
//! A scene hands the inks it draws its own residue in — the marks belong to the
//! receiver, not to the drawing — and the scene keeps the order: every receiver
//! draws its residue after the geometry it lands on and before its foreground
//! shapes, its name and the score strips, so none of those is ever covered.

use super::vector::{self, Pos};
use super::{Rgba, Surface, phase, pixel};
use crate::about::model::{Receipt, Receipts, residue};

/// How long a residue point's stroke is, in logical units, and how big its dot is:
/// enough to say which way the geometry it came from ran, and never enough to read
/// as one of the scene's own nodes.
const STROKE: f32 = 4.5;
const DOT: f32 = 1.35;

/// The share of a point's opacity its stroke is drawn at, so the dot leads the
/// direction it carries.
const STROKE_SHARE: f32 = 0.7;

/// The residue on Vector's coverage raster: each point where its rail has put it,
/// at the share of its peak its batch is drawn at, with a short stroke along the
/// tangent it carries.
pub(in crate::about) fn points<'a>(
    surface: &mut Surface,
    receipts: impl Iterator<Item = &'a Receipt>,
    dot: Rgba,
    stroke: Rgba,
) {
    for receipt in receipts {
        vector::dot(
            surface,
            receipt.at.x,
            receipt.at.y,
            DOT,
            dot,
            receipt.opacity,
        );
        vector::seg(
            surface,
            receipt.at,
            Pos {
                x: receipt.at.x + STROKE * phase::cs(receipt.tangent),
                y: receipt.at.y + STROKE * phase::sn(receipt.tangent),
            },
            stroke,
            receipt.opacity * STROKE_SHARE,
        );
    }
}

/// The same residue on Pixel's integer raster: each point at the nearest cell of
/// the plate's own grid, with the stable ordered dither that holds the batch to its
/// Vector opacity on average rather than at every cell.
pub(in crate::about) fn cells(surface: &mut Surface, receipts: &Receipts, ink: Rgba) {
    let across = pixel::WIDTH as f32 / vector::UNITS_WIDTH;
    let down = pixel::HEIGHT as f32 / vector::UNITS_HEIGHT;
    for receipt in receipts.iter() {
        let x = (receipt.at.x * across) as i32;
        let y = (receipt.at.y * down) as i32;
        if residue::dithered(receipt.opacity, x, y) {
            pixel::dot(surface, x, y, ink);
        }
    }
}
