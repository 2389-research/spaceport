//! The arithmetic every study shares, named as the handoff's `core.js` names
//! it, so a ported study can be read beside its original. All of it is pure: a
//! study's figure depends on these numbers and nothing else.

/// A full turn in radians: `core.js`'s `T`. Every angle in a study is a share
/// of it, so the loop closes without a seam.
pub const TAU: f32 = std::f32::consts::TAU;

/// `x` held between 0 and 1.
pub fn clamp(x: f32) -> f32 {
    x.clamp(0., 1.)
}

/// The part of `x` after the decimal point, always in 0..1.
pub fn fract(x: f32) -> f32 {
    x - x.floor()
}

/// A bell curve that peaks at 1 when `x` is 0: an excitation that falls away
/// smoothly either side of its source.
pub fn pulse(x: f32) -> f32 {
    (-(x * x)).exp()
}

/// A smoothstep: 0 at or below `a`, 1 at or above `b`, and level at both ends.
/// This is how a study fades in as the panel gives it room.
pub fn ramp(a: f32, b: f32, x: f32) -> f32 {
    let x = clamp((x - a) / (b - a));
    x * x * (3. - 2. * x)
}

/// A number in 0..1 for `i` and `j`, hashed from them alone: every launch
/// scatters the same field, and a test can name a mark's place. The two
/// wrapping u32 multiplications are the format, so the values do not change.
pub fn hash(i: i32, j: i32) -> f32 {
    let mut hash = (i as u32)
        .wrapping_mul(0x9E37_79B9)
        .wrapping_add((j as u32).wrapping_mul(0x85EB_CA6B));
    hash ^= hash >> 15;
    hash = hash.wrapping_mul(0x2C1B_3C6D);
    hash ^= hash >> 12;
    (hash % 10_000) as f32 / 10_000.
}

/// The point `r` from (`x`, `y`) at `angle` radians from the positive x axis.
pub fn polar(x: f32, y: f32, r: f32, angle: f32) -> (f32, f32) {
    (x + r * angle.cos(), y + r * angle.sin())
}

/// `n` steps along an arc of `r` about (`x`, `y`), from `start` through
/// `sweep` radians, with the sine term scaled by `aspect`. A squashed arc is
/// how the instruments draw a membrane or a projected ring.
pub fn arc_points(
    x: f32,
    y: f32,
    r: f32,
    start: f32,
    sweep: f32,
    n: usize,
    aspect: f32,
) -> Vec<(f32, f32)> {
    sample(n, |f, _| {
        let angle = start + sweep * f;
        (x + r * angle.cos(), y + r * aspect * angle.sin())
    })
}

/// `n` steps from 0 to 1 inclusive, each with its index: a curve as the list of
/// points a [`G`](super::engine::G) draws. One step still gives one point.
pub fn sample(n: usize, at: impl Fn(f32, usize) -> (f32, f32)) -> Vec<(f32, f32)> {
    let n = n.max(1);
    (0..=n).map(|i| at(i as f32 / n as f32, i)).collect()
}
