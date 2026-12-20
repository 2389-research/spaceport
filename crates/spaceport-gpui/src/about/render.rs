//! The drawing the About stage is made of, ported from the Dev Kit's two C
//! renderers: the deterministic maths, both phase tables, the two rasters, the
//! palettes, and the lettering, score and frame every scene shares — so a scene
//! reads one of these instead of re-deriving it.
//!
//! Vector is the kit's float raster — 800 × 450 logical units, one unit two
//! samples, on a 1600 × 900 surface — and Pixel is its integer raster at
//! 480 × 270. They are two drawings rather than one filtered into the other,
//! so each keeps its own phase table: Vector's interpolates between adjacent
//! samples and carries 4097 entries, the last repeating the first, while
//! Pixel's 4096 entries truncate their index and mask it by 4095. That
//! difference is the kit's, and it is preserved.
//!
//! Three habits of the C are part of what it draws, so they are kept here:
//! `f32` for every reference equation; truncation toward zero wherever the C
//! converts to an integer (a table index, a blend's weight, a box's edge —
//! never `floor`); and unsigned wrapping for a hashed index, including
//! expressions that start negative. A phase is `x - x.floor()`, because Rust's
//! `f32::fract` keeps the sign of `x` and would fold a negative coordinate to
//! the wrong end of a table.
//!
//! A surface is opaque RGBA8, top-left origin, one pixel per column: the byte
//! order the stage is uploaded in. The kit's packed colour is `0xRRGGBB`
//! before the final byte swap its little-endian framebuffer needs; a colour
//! here names its channels directly, so nothing is swapped and alpha is
//! always 255.
//!
//! Nothing here reads a clock, names a GPUI type or draws a scene. The caller
//! owns the instant, the surface and the draw order.

// The handoff that draws a frame of its own reads a scene's own pass, the
// frame's edges and score, the inks they are drawn in, the marks a receiving
// scene draws its residue with, the Pixel plate's kept mask, the Pixel ground a
// scene caches, and the two rasters' own sizes.
pub(in crate::about) mod bounce;
pub(in crate::about) mod burn;
pub(in crate::about) mod edges;
pub(in crate::about) mod exit;
mod glyphs;
pub(in crate::about) mod liquid;
pub(in crate::about) mod mask;
pub(in crate::about) mod math;
pub(in crate::about) mod outer;
pub(in crate::about) mod packet;
pub(in crate::about) mod palette;
mod phase;
pub(in crate::about) mod pixel;
pub(in crate::about) mod relay;
pub(in crate::about) mod residue;
pub(in crate::about) mod score;
pub(in crate::about) mod sea;
pub(in crate::about) mod sector;
pub(in crate::about) mod sprite;
mod ticker;
pub(in crate::about) mod vector;

/// One pixel of a surface, in the order the stage is uploaded in: red, green,
/// blue, then an alpha the kit always sets to 255.
pub(in crate::about) type Rgba = [u8; 4];

/// An opaque surface both rasters paint into, `width` pixels to a row from the
/// top left.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::about) struct Surface {
    height: usize,
    pixels: Vec<Rgba>,
    width: usize,
}

impl Surface {
    /// A surface `width` by `height`, every pixel `ground`.
    pub(in crate::about) fn filled(width: usize, height: usize, ground: Rgba) -> Self {
        let pixels = vec![ground; width * height];
        Self {
            height,
            pixels,
            width,
        }
    }

    /// Paints every pixel `ground`, keeping the surface's size and its
    /// allocation: a frame redraws over the one before it rather than
    /// allocating the raster again.
    pub(in crate::about) fn clear(&mut self, ground: Rgba) {
        self.pixels.fill(ground);
    }

    pub(in crate::about) fn height(&self) -> usize {
        self.height
    }

    pub(in crate::about) fn width(&self) -> usize {
        self.width
    }

    /// The pixels in drawing order, a row at a time.
    pub(in crate::about) fn pixels(&self) -> &[Rgba] {
        &self.pixels
    }

    /// Every pixel, in drawing order: the one pass that recolours a finished
    /// picture rather than drawing into it reads the surface here.
    pub(in crate::about) fn pixels_mut(&mut self) -> &mut [Rgba] {
        &mut self.pixels
    }

    /// The pixel at the signed point `x`, `y`, or `None` when it is off the
    /// surface: a coordinate is clipped while it is still signed, before any
    /// index into the surface is formed.
    pub(in crate::about) fn pixel_mut(&mut self, x: i32, y: i32) -> Option<&mut Rgba> {
        let x = usize::try_from(x).ok()?;
        let y = usize::try_from(y).ok()?;
        if x >= self.width {
            return None;
        }
        self.pixels
            .get_mut(y.checked_mul(self.width)?.checked_add(x)?)
    }

    /// `colour` laid over the pixel at `x`, `y` at `weight`. An off-surface
    /// point leaves the surface alone.
    pub(in crate::about) fn blend_at(&mut self, x: i32, y: i32, colour: Rgba, weight: f32) {
        if let Some(destination) = self.pixel_mut(x, y) {
            *destination = blend(*destination, colour, weight);
        }
    }
}

/// `weight` of `to` laid over `from`, the kit's blend on the destination in
/// draw order: the weight is clamped to 0..1, scaled to 0..256 and truncated
/// toward zero, and each channel mixed by 256ths. field.c's `blend` and
/// disk.c's `mix` are this one channel arithmetic, so there is one of it.
pub(in crate::about) fn blend(from: Rgba, to: Rgba, weight: f32) -> Rgba {
    let over = (256. * math::clamp(weight)) as u32;
    let under = 256 - over;
    let channel = |channel: usize| {
        ((u32::from(from[channel]) * under + u32::from(to[channel]) * over) >> 8) as u8
    };
    [channel(0), channel(1), channel(2), 0xff]
}

#[cfg(test)]
mod tests;
