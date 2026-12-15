//! The pointer's position on a slider, from 0 at the left edge to 1 at the right.
//! Chat snaps to the nearest step. Settings rounds to a whole number. Each
//! draws the thumb at the resulting value, which can differ from the pointer.

use gpui::{Bounds, Pixels};

/// Where `x` sits along `bounds`, from 0 at its start to 1 at its end. A track
/// measured narrower than a pixel, or not measured at all, counts as a pixel
/// wide, so a press on a collapsed track still reads 0 or 1; a pointer that is
/// not a number stays one, for the caller's value to reject.
pub fn pointer_fraction(x: Pixels, bounds: Bounds<Pixels>) -> f32 {
    let width = f32::from(bounds.size.width).max(1.);
    ((f32::from(x) - f32::from(bounds.left())) / width).clamp(0., 1.)
}

#[cfg(test)]
mod tests;
