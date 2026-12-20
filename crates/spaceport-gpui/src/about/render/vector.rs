//! The Vector raster: field.c's lines, boxes, dots and arcs, drawn on an
//! 800 × 450 logical drawing.
//!
//! The full surface is 1600 × 900, two samples a logical unit, and the reduced
//! one is 800 × 450, one sample a unit: the coordinate in a call is in logical
//! units and becomes a sample centre by `sx − 0.5`, where `s` is the samples a
//! unit spans on the surface the call draws into ([`scale`]). The kit's full
//! raster is the supersampled one; the reduced surface is the same drawing with
//! its supersampling dropped on a compact stage. A line is turned onto its
//! longer axis, its endpoints are sorted, and each sample it crosses splits its
//! coverage between the two neighbours either side of it. The weight is scaled
//! by `1.36 + 0.41 slope²` so a line stays as bright at any angle, and the two
//! endpoint samples are attenuated so a join does not show a bright seam.
//!
//! Every coordinate is clipped while it is still signed, before a surface index
//! is formed, and every destination write is a blend, so what a later draw puts
//! down covers what an earlier one did.

use super::palette::Ink;
use super::{Rgba, Surface, math, phase};

/// The logical units a Vector drawing spans.
pub(in crate::about) const UNITS_WIDTH: f32 = 800.;
/// The logical height of a Vector drawing.
pub(in crate::about) const UNITS_HEIGHT: f32 = 450.;
/// The full surface's width in samples: two samples a logical unit.
pub(in crate::about) const WIDTH: usize = 1600;
/// The full surface's height in samples.
pub(in crate::about) const HEIGHT: usize = 900;
/// The reduced surface's width in samples: one sample a logical unit.
pub(in crate::about) const REDUCED_WIDTH: usize = 800;
/// The reduced surface's height in samples.
pub(in crate::about) const REDUCED_HEIGHT: usize = 450;

/// The samples one logical unit spans on `surface`: two on the full
/// supersampled raster and one on the reduced one. Every drawing below reads
/// this rather than a constant, so the same scene draws on both surfaces.
fn scale(surface: &Surface) -> f32 {
    surface.width() as f32 / UNITS_WIDTH
}

/// A point in the Vector raster's logical space: 800 × 450 units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::about) struct Pos {
    pub x: f32,
    pub y: f32,
}

/// The point `radius` from (`x`, `y`) at angle `a`.
pub(in crate::about) fn polar(x: f32, y: f32, radius: f32, a: f32) -> Pos {
    Pos {
        x: x + radius * phase::cs(a),
        y: y + radius * phase::sn(a),
    }
}

/// `colour` laid over the sample at `x`, `y` at `alpha`: nothing is indexed
/// until the point is known to be on the surface.
pub(in crate::about) fn px(surface: &mut Surface, x: i32, y: i32, colour: Rgba, alpha: f32) {
    surface.blend_at(x, y, colour, alpha);
}

/// A box `width` by `height` units from (`x`, `y`), filled at `alpha`. field.c's
/// `box`.
pub(in crate::about) fn rect(
    surface: &mut Surface,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    colour: Rgba,
    alpha: f32,
) {
    let scale = scale(surface);
    let top = (y * scale + 0.5) as i32;
    let left = (x * scale + 0.5) as i32;
    let bottom = ((y + height) * scale + 0.5) as i32;
    let right = ((x + width) * scale + 0.5) as i32;
    let surface_width = surface.width() as i32;
    let surface_height = surface.height() as i32;
    let top = top.max(0);
    let left = left.max(0);
    let bottom = bottom.min(surface_height);
    let right = right.min(surface_width);
    for row in top..bottom {
        for column in left..right {
            px(surface, column, row, colour, alpha);
        }
    }
}

/// A line from (`x`, `y`) to (`end_x`, `end_y`) with subpixel coverage on its
/// minor axis. field.c's `ln`.
pub(in crate::about) fn ln(
    surface: &mut Surface,
    x: f32,
    y: f32,
    end_x: f32,
    end_y: f32,
    colour: Rgba,
    alpha: f32,
) {
    let steep = (end_y - y).abs() > (end_x - x).abs();
    let (mut along_x, mut across_y, mut along_end, mut across_end) = if steep {
        (y, x, end_y, end_x)
    } else {
        (x, y, end_x, end_y)
    };
    if along_end < along_x {
        core::mem::swap(&mut along_x, &mut along_end);
        core::mem::swap(&mut across_y, &mut across_end);
    }
    let scale = scale(surface);
    let along_x = along_x * scale - 0.5;
    let across_y = across_y * scale - 0.5;
    let along_end = along_end * scale - 0.5;
    let across_end = across_end * scale - 0.5;
    let slope = (across_end - across_y) / (along_end - along_x + 0.000_01);
    let low = (along_x + 0.5).floor() as i32;
    let high = (along_end + 0.5).floor() as i32;
    let alpha = alpha * (1.36 + 0.41 * slope * slope);
    // The samples the surface holds along the line's longer axis. `low` and
    // `high` stay the endpoints the weights attenuate against, so clipping the
    // walk cannot change a weight.
    let along_surface = if steep {
        surface.height()
    } else {
        surface.width()
    } as i32;
    for at in low.max(0)..=high.min(along_surface - 1) {
        let across = across_y + (at as f32 - along_x) * slope;
        let first = if at == low {
            along_x + 0.5 - low as f32
        } else {
            0.
        };
        let last = if at == high {
            high as f32 + 0.5 - along_end
        } else {
            0.
        };
        let weight = alpha * (1. - first - last);
        let row = across.floor() as i32;
        let between = across - row as f32;
        if steep {
            px(surface, row, at, colour, weight * (1. - between));
            px(surface, row.saturating_add(1), at, colour, weight * between);
        } else {
            px(surface, at, row, colour, weight * (1. - between));
            px(surface, at, row.saturating_add(1), colour, weight * between);
        }
    }
}

/// The line between two points.
pub(in crate::about) fn seg(surface: &mut Surface, from: Pos, to: Pos, colour: Rgba, alpha: f32) {
    ln(surface, from.x, from.y, to.x, to.y, colour, alpha);
}

/// A disc of `radius` units at (`x`, `y`), covered from its middle out and
/// antialiased at the rim.
pub(in crate::about) fn dot(
    surface: &mut Surface,
    x: f32,
    y: f32,
    radius: f32,
    colour: Rgba,
    alpha: f32,
) {
    let scale = scale(surface);
    let x = x * scale - 0.5;
    let y = y * scale - 0.5;
    let radius = radius * scale;
    let surface_width = surface.width() as i32;
    let surface_height = surface.height() as i32;
    let first_row = ((y - radius - 1.) as i32).max(0);
    let last_row = ((y + radius + 1.).floor() as i32).min(surface_height - 1);
    let first_column = ((x - radius - 1.) as i32).max(0);
    let last_column = ((x + radius + 1.).floor() as i32).min(surface_width - 1);
    for row in first_row..=last_row {
        for column in first_column..=last_column {
            let dx = x - column as f32;
            let dy = y - row as f32;
            let cover = radius + 0.5 - (dx * dx + dy * dy).sqrt();
            px(surface, column, row, colour, alpha * math::clamp(cover));
        }
    }
}

/// An arc of `radius` units around (`centre`), from angle `from` through `span`
/// radians, drawn as short segments.
pub(in crate::about) fn arc(
    surface: &mut Surface,
    centre: Pos,
    radius: f32,
    from: f32,
    span: f32,
    colour: Rgba,
    alpha: f32,
) {
    let steps = (5. + span.abs() * radius.sqrt() * 1.28) as i32;
    let mut start = polar(centre.x, centre.y, radius, from);
    for step in 1..=steps {
        let end = polar(
            centre.x,
            centre.y,
            radius,
            from + span * step as f32 / steps as f32,
        );
        seg(surface, start, end, colour, alpha);
        start = end;
    }
}

/// A diamond of `radius` units around `centre`: the four straight segments
/// between its corners.
pub(in crate::about) fn diamond(
    surface: &mut Surface,
    centre: Pos,
    radius: f32,
    colour: Rgba,
    alpha: f32,
) {
    for corner in 0..4 {
        let from = polar(centre.x, centre.y, radius, corner as f32 * math::TAU / 4.);
        let to = polar(
            centre.x,
            centre.y,
            radius,
            (corner + 1) as f32 * math::TAU / 4.,
        );
        seg(surface, from, to, colour, alpha);
    }
}

/// The whole circle of `radius` units around `centre`.
pub(in crate::about) fn ring(
    surface: &mut Surface,
    centre: Pos,
    radius: f32,
    colour: Rgba,
    alpha: f32,
) {
    arc(surface, centre, radius, 0., math::TAU, colour, alpha);
}

/// A ring of `radius` units around `centre` with a dot at its middle: field.c's
/// `node`, the mark a scene puts where two wires meet.
pub(in crate::about) fn node(
    surface: &mut Surface,
    centre: Pos,
    radius: f32,
    colour: Rgba,
    alpha: f32,
) {
    ring(surface, centre, radius, colour, alpha);
    dot(surface, centre.x, centre.y, radius * 0.38, colour, alpha);
}

/// `count` ticks around a circle of `radius` units, from `start` through `length`
/// radians, every fifth long and every tenth longer: field.c's `dial`.
pub(in crate::about) fn dial(
    surface: &mut Surface,
    centre: Pos,
    radius: f32,
    start: f32,
    length: f32,
    count: usize,
    colour: Rgba,
) {
    for tick in 0..count {
        let angle = start + length * tick as f32 / count as f32;
        let reach = radius
            + if tick % 10 == 0 {
                10.
            } else if tick % 5 == 0 {
                6.
            } else {
                3.
            };
        seg(
            surface,
            polar(centre.x, centre.y, radius, angle),
            polar(centre.x, centre.y, reach, angle),
            colour,
            if tick % 5 == 0 { 0.93 } else { 0.48 },
        );
    }
}

/// A cross of `reach` units centred on `centre`, in `colour`: field.c's
/// `cross`.
pub(in crate::about) fn cross(
    surface: &mut Surface,
    centre: Pos,
    reach: f32,
    colour: Rgba,
    alpha: f32,
) {
    ln(
        surface,
        centre.x - reach,
        centre.y,
        centre.x + reach,
        centre.y,
        colour,
        alpha,
    );
    ln(
        surface,
        centre.x,
        centre.y - reach,
        centre.x,
        centre.y + reach,
        colour,
        alpha,
    );
}

/// A cross with a lit centre and a diamond round it: field.c's `flare`, the mark
/// a scene puts on a moving feature. The cross and the diamond are the caller's
/// ink; the centre is the frame's foreground.
pub(in crate::about) fn flare(
    surface: &mut Surface,
    centre: Pos,
    reach: f32,
    colour: Rgba,
    inks: &Ink,
) {
    cross(surface, centre, reach, colour, 0.95);
    dot(surface, centre.x, centre.y, reach * 0.24, inks.front, 0.96);
    diamond(surface, centre, 0.53 * reach, colour, 0.87);
}

/// The ellipse `width` and `height` out about (`x`, `y`), turned by `angle` and
/// drawn as 140 segments: field.c's `ellipse`, the ring a coupler or a ping is.
pub(in crate::about) fn ellipse(
    surface: &mut Surface,
    centre: Pos,
    width: f32,
    height: f32,
    angle: f32,
    colour: Rgba,
    alpha: f32,
) {
    let (cos, sin) = (phase::cs(angle), phase::sn(angle));
    let mut last = centre;
    for step in 0..=140 {
        let u = width * phase::cs(step as f32 * math::TAU / 140.);
        let v = height * phase::sn(step as f32 * math::TAU / 140.);
        let point = Pos {
            x: centre.x + cos * u - sin * v,
            y: centre.y + sin * u + cos * v,
        };
        if step > 0 {
            seg(surface, last, point, colour, alpha);
        }
        last = point;
    }
}

/// The scene's dust, field.c's `specks`: `count` specks drifting left across a
/// fixed spread at `rate` units a second, every nineteenth of them a cross in
/// the third ink and the rest a dot in the primary one, each breathing on the
/// scene's clock.
pub(in crate::about) fn specks(surface: &mut Surface, count: u32, rate: f32, inks: &Ink, t: f32) {
    for speck in 0..count {
        let x = 28.
            + 744.
                * math::phase(math::sample(speck + 651) - t * rate * (0.25 + math::sample(speck)));
        let y = 40. + math::sample(speck + 511) * 361.;
        let alpha = 0.24 + 0.36 * (0.5 + 0.5 * phase::sn(t + speck as f32 * 6.41));
        if speck % 19 == 0 {
            let reach = 1.4 + 2. * alpha;
            ln(surface, x - reach, y, x + reach, y, inks.third, alpha);
            ln(surface, x, y - reach, x, y + reach, inks.third, alpha);
        } else {
            dot(
                surface,
                x,
                y,
                0.34 + math::sample(speck + 56) * 0.51,
                inks.primary,
                alpha,
            );
        }
    }
}
