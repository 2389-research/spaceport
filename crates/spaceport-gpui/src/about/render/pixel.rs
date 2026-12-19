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
//! plus of mixed light laid over whatever is already drawn, [`stars`] is a field
//! of them, and [`sphere`] is the shaded disc Chrome Relay's knot and Liquid
//! Signal's stamps are built from, with [`checked`] the same disc in Bounce
//! Test's chequer. [`sky`] and [`terrain`] are the two grounds the Pixel scenes
//! share: a row-by-row ramp and the value noise a marching landscape reads.

use super::palette::rgb;
use super::{Rgba, Surface, blend, math, phase};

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

/// What a sphere stamp's limb blends toward, and the white of its highlight:
/// disk.c's `ball` gives both to every sphere it stamps, whatever ramp it is
/// drawn in.
const LIMB: Rgba = rgb(0xf9ffff);
const HIGHLIGHT: Rgba = [0xff, 0xff, 0xff, 0xff];

/// The two colours disk.c's checked stamp alternates between, indexed by the low
/// bit of the sample's tile, and the violet its far side falls to. Bounce Test's
/// balls are the only stamp drawn in them.
const CHECK: [Rgba; 2] = [rgb(0xfffdeb), rgb(0xff2145)];
const CHECK_DARK: Rgba = rgb(0x401446);

/// Where a sample of a sphere stamp lies on its disc: the kit's local `a` and
/// `b` either side of the middle, the depth `z` it reconstructs for them, and the
/// shading weight its lit styles ramp along. `None` outside the disc.
fn on_disc(across: i32, down: i32, radius: i32, rot: f32) -> Option<(f32, f32, f32, f32)> {
    let a = across as f32 / radius as f32;
    let b = down as f32 / radius as f32;
    let reach = 1. - a * a - b * b;
    if reach <= 0. {
        return None;
    }
    let z = reach.sqrt();
    let lit = 0.5 + 0.48 * b * z + 0.075 * phase::s(rot + 5. * a) * z;
    Some((a, b, z, lit))
}

/// The shell every sphere stamp wears, whatever its shading: the limb blends
/// toward white and the highlight is white, so a stamped ball reads as a ball in
/// any ramp.
fn shell(a: f32, b: f32, z: f32, shade: Rgba) -> Rgba {
    let mut shade = shade;
    if z < 0.24 {
        shade = blend(shade, LIMB, 1. - z * 4.);
    }
    if (a + 0.34) * (a + 0.34) + (b + 0.49) * (b + 0.49) < 0.018 {
        shade = HIGHLIGHT;
    }
    shade
}

/// One sample of a sphere stamp, `across` and `down` from its middle, or `None`
/// outside its disc. disk.c's `ball` in its lit styles: the ramp is the sphere's
/// own, and the limb and the highlight are the same on every one of them.
///
/// This is the stamp Chrome Relay beads its knot with and Liquid Signal hangs
/// between its bands, so it lives here rather than in either of them.
pub(in crate::about) fn sphere(
    across: i32,
    down: i32,
    radius: i32,
    rot: f32,
    stops: &[Rgba],
) -> Option<Rgba> {
    let (a, b, z, lit) = on_disc(across, down, radius, rot)?;
    Some(shell(a, b, z, ramp(stops, lit)))
}

/// One sample of disk.c's checked stamp, `across` and `down` from its middle, or
/// `None` outside its disc: the sphere's normals are turned onto the stamp's own
/// two axes, and a four-lobed product of them decides which of the two colours
/// the tile the sample lands on is drawn in. Bounce Test's balls are this one,
/// and they wear the same limb and highlight as every other stamped sphere.
pub(in crate::about) fn checked(across: i32, down: i32, radius: i32, rot: f32) -> Option<Rgba> {
    let (a, b, z, _) = on_disc(across, down, radius, rot)?;
    let across_turned = b * 0.925 + a * 0.38;
    let down_turned = a * 0.925 - b * 0.38;
    let m = down_turned * phase::c(rot) + z * phase::s(rot);
    let n = z * phase::c(rot) - down_turned * phase::s(rot);
    // The kit xors a whole-numbered tile index with whether the sample falls in
    // one of the four lobes, and the low bit of that picks the colour.
    let lobe = m * n * (m * m - n * n) * (m * m * m * m - 6. * m * m * n * n + n * n * n * n) > 0.;
    let tile = (4.5 * across_turned).floor() as i32 ^ i32::from(lobe);
    let shade = blend(
        CHECK_DARK,
        CHECK[(tile & 1) as usize],
        0.45 + 0.56 * z - 0.25 * (a + b),
    );
    Some(shell(a, b, z, shade))
}

/// A whole sphere stamped about `centre`: every sample of the disc that
/// [`sphere`] answers with a colour, laid down a pixel at a time.
pub(in crate::about) fn stamp(
    surface: &mut Surface,
    centre: (i32, i32),
    radius: i32,
    rot: f32,
    stops: &[Rgba],
) {
    for down in -radius..=radius {
        for across in -radius..=radius {
            if let Some(shade) = sphere(across, down, radius, rot, stops) {
                dot(surface, centre.0 + across, centre.1 + down, shade);
            }
        }
    }
}

/// disk.c's `sky`: `top` at the first row fading to `bottom` `height` rows down,
/// the whole surface painted a row at a time.
pub(in crate::about) fn sky(surface: &mut Surface, top: Rgba, bottom: Rgba, height: f32) {
    for row in 0..HEIGHT as i32 {
        rect(
            surface,
            0,
            row,
            WIDTH as i32,
            1,
            blend(top, bottom, row as f32 / height),
        );
    }
}

/// disk.c's `stars`: `count` stars drifting left at `speed`, spread down `height`
/// rows, every nineteenth of them a glint while it is bright.
pub(in crate::about) fn stars(
    surface: &mut Surface,
    count: u32,
    height: f32,
    speed: f32,
    ink: Rgba,
    t: f32,
) {
    for star in 0..count {
        let depth = math::sample(star + 33);
        let x = (math::phase(math::sample(star + 141) - t * speed * (0.2 + depth) / WIDTH as f32)
            * WIDTH as f32) as i32;
        let y = (math::sample(star + 359) * height) as i32;
        let brightness = 0.55 + 0.45 * phase::s(2.3 * t + 42. * star as f32);
        if star % 19 == 0 && brightness > 0.62 {
            glint(surface, x, y, (1. + brightness * 2.) as i32, ink);
        } else {
            dot(
                surface,
                x,
                y,
                blend(ink, [0xff, 0xff, 0xff, 0xff], brightness * depth),
            );
        }
    }
}

/// disk.c's `terrain`: the value noise of `x` at the row the height `z` picks,
/// interpolated between the rows either side of it. Every Pixel scene that
/// marches over a landscape reads it, so it lives here rather than in one of
/// them.
pub(in crate::about) fn terrain(x: f32, z: f32) -> f32 {
    let row = z.floor() as i32;
    let between = math::phase(z);
    noise(711 + row * 73, x) * (1. - between) + noise(711 + (row + 1) * 73, x) * between
}
