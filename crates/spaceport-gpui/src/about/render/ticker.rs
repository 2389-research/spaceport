//! The ticker: the About's own line, shaped once into a 16 px strip, scrolled
//! past as one image.
//!
//! The strip is the caller's: whatever shaped the localized line into pixels
//! hands them over as a [`Surface`] sixteen rows tall, and this module never
//! shapes it again. What it does is draw that strip into a ticker-sized image
//! for an instant: the source moves 46 columns a second, and each column of the
//! image sits `3 + round(3 sin(.038x + 3t))` rows down, so the line rides a
//! shallow wave as it goes.
//!
//! One image rather than a text element a column: what a frame draws does not
//! change count with the clock, which is what keeps a moving line of copy out
//! of the layout.

use super::Surface;

/// How tall the shaped line's strip is.
pub(in crate::about) const STRIP_HEIGHT: usize = 16;
/// How tall the ticker's image is: the strip when it rides as low as it goes.
pub(in crate::about) const HEIGHT: usize = 22;
/// The columns of the strip that pass a second.
pub(in crate::about) const RATE: f32 = 46.;
/// The row the strip's middle sits on, and how far either side of it a column
/// may ride.
const CENTRE: i32 = 3;
const RIDE: f32 = 3.;

/// How far down the image column `x` sits at `t`: `3 + round(3 sin(.038x + 3t))`.
pub(in crate::about) fn lift(x: usize, t: f32) -> i32 {
    CENTRE + (RIDE * (0.038 * x as f32 + 3. * t).sin()).round() as i32
}

/// The ticker: the line as it was shaped, and the image it draws.
pub(in crate::about) struct Ticker {
    strip: Surface,
}

impl Ticker {
    /// A ticker over `strip`, a line already shaped into [`STRIP_HEIGHT`] rows,
    /// or `None` when it is another height.
    pub(in crate::about) fn new(strip: Surface) -> Option<Self> {
        (strip.height() == STRIP_HEIGHT).then_some(Self { strip })
    }

    /// The shaped line this ticker draws.
    pub(in crate::about) fn strip(&self) -> &Surface {
        &self.strip
    }

    /// The column of the strip that column `x` shows at `t`: the source moves
    /// [`RATE`] columns a second and wraps at the line's end.
    pub(in crate::about) fn source(&self, x: usize, t: f32) -> usize {
        let moved = x as i64 + (RATE * t) as i64;
        moved.rem_euclid(self.strip.width() as i64) as usize
    }

    /// The whole ticker at `t` as one image `width` wide: each column of the
    /// image is one column of the strip, placed at its own lift.
    pub(in crate::about) fn image(&self, width: usize, t: f32) -> Surface {
        let mut image = Surface::filled(width, HEIGHT, [0, 0, 0, 0]);
        for x in 0..width {
            let source = self.source(x, t);
            let down = lift(x, t);
            for row in 0..STRIP_HEIGHT {
                let pixel = self.strip.pixels()[row * self.strip.width() + source];
                if pixel[3] == 0 {
                    continue;
                }
                if let Some(destination) = image.pixel_mut(x as i32, row as i32 + down) {
                    *destination = pixel;
                }
            }
        }
        image
    }
}
