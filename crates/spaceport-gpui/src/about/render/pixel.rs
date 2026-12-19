//! The Pixel raster: disk.c's integer drawing on the 480 × 270 surface.
//!
//! A Pixel surface is whole pixels, not samples: a point is a pixel or it is
//! off the surface, so this raster has no coverage to spread and no blend to
//! make. A rectangle clips to the surface, a point that falls outside is
//! dropped, and every colour written is opaque — alpha is 255 throughout,
//! where the C carries it through the high byte of its packed words and sets it
//! at the final swap.
//!
//! The kit's sprites are stamped a pixel at a time: [`glint`] is one of them, a
//! plus of mixed light laid over whatever is already drawn.

use super::{Rgba, Surface, blend, math};

/// The surface's width in pixels.
pub(in crate::about) const WIDTH: usize = 480;
/// The surface's height in pixels.
pub(in crate::about) const HEIGHT: usize = 270;

/// `colour` at the pixel `x`, `y`, or nothing when the point is off the
/// surface.
pub(in crate::about) fn dot(surface: &mut Surface, x: i32, y: i32, colour: Rgba) {
    if let Some(pixel) = surface.pixel_mut(x, y) {
        // The raster is opaque: alpha is 255 whatever the caller's colour carries.
        *pixel = [colour[0], colour[1], colour[2], 0xff];
    }
}

/// A `width` by `height` rectangle of `colour` from `x`, `y`, clipped to the
/// surface.
pub(in crate::about) fn rect(
    surface: &mut Surface,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    colour: Rgba,
) {
    let right = (surface.width() as i32).min(x.saturating_add(width));
    let bottom = (surface.height() as i32).min(y.saturating_add(height));
    for row in y.max(0)..bottom {
        for column in x.max(0)..right {
            dot(surface, column, row, colour);
        }
    }
}

/// The pixels of the line from `x`, `y` to `end_x`, `end_y`: Bresenham's walk,
/// stepping both axes when the error is shared.
pub(in crate::about) fn line(
    surface: &mut Surface,
    x: i32,
    y: i32,
    end_x: i32,
    end_y: i32,
    colour: Rgba,
) {
    let (mut x, mut y) = (x, y);
    let dx = (i64::from(end_x) - i64::from(x)).abs();
    let dy = -(i64::from(end_y) - i64::from(y)).abs();
    let step_x = if x < end_x { 1 } else { -1 };
    let step_y = if y < end_y { 1 } else { -1 };
    let mut error = dx + dy;
    loop {
        dot(surface, x, y, colour);
        if x == end_x && y == end_y {
            break;
        }
        let doubled = 2 * error;
        if doubled >= dy {
            error += dy;
            x += step_x;
        }
        if doubled <= dx {
            error += dx;
            y += step_y;
        }
    }
}

/// The colour `u` of the way along `palette`: the mix of the two stops either
/// side of it. A palette is at least two colours.
pub(in crate::about) fn ramp(palette: &[Rgba], u: f32) -> Rgba {
    debug_assert!(palette.len() >= 2, "a ramp needs at least two stops");
    let last = palette.len() - 1;
    let at = math::clamp(u) * last as f32;
    let below = (at as usize).min(last - 1);
    blend(palette[below], palette[below + 1], at - below as f32)
}

/// Value noise: the fixed scatter's value at the whole numbers either side of
/// `x` in the row `row`, mixed by how far `x` has moved between them.
pub(in crate::about) fn noise(row: i32, x: f32) -> f32 {
    let whole = x.floor() as i32;
    let between = x - whole as f32;
    let base = row.wrapping_add(whole) as u32;
    math::sample(base) * (1. - between) + math::sample(base.wrapping_add(1)) * between
}

/// A plus of `colour` lightened toward white, `radius` pixels along each arm
/// from `x`, `y`: the kit's lit sprite.
pub(in crate::about) fn glint(surface: &mut Surface, x: i32, y: i32, radius: i32, colour: Rgba) {
    for arm in -radius..=radius {
        let reach = 1. - arm.abs() as f32 / (radius as f32 + 0.1);
        let lit = blend(colour, [0xff, 0xff, 0xff, 0xff], reach);
        dot(surface, x + arm, y, lit);
        dot(surface, x, y + arm, lit);
    }
}
