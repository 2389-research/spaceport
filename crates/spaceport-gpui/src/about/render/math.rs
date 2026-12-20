//! The arithmetic both renderers share: the phase the kit wraps with, the
//! integer hash it draws its fixed scatter from, and the two constants its
//! files spell a full turn in. B1's model reads the same hash — a seed's scene
//! key is the integer stage a scene's own scatter is drawn from — and the same
//! wrap, interpolation and full turn for the residue it places.
//!
//! Every value here is a pure function of its argument, so a frame is the same
//! on every launch and a test can pin an exact result.

/// A phase in 0..1: `x` less its floor.
///
/// This is the C's `fract`. Rust's `f32::fract` keeps the sign of `x`, which
/// would fold a negative coordinate to the wrong end of a phase table.
pub(in crate::about) fn phase(x: f32) -> f32 {
    x - x.floor()
}

/// The kit's integer hash: two xorshift-multiply rounds, high bits mixed back
/// down into the low ones. The multiplies wrap, because an overflow here is
/// part of the value the kit draws, not a mistake.
pub(in crate::about) fn hash(n: u32) -> u32 {
    let mut n = n;
    n ^= n >> 16;
    n = n.wrapping_mul(0x7feb_352d);
    n ^= n >> 15;
    n = n.wrapping_mul(0x846c_a68b);
    n ^ (n >> 16)
}

/// A stable value in 0..1 from `n`: the low 16 bits of [`hash`] over 65536.
/// Never a fresh random number — the kit scatters once and keeps it.
pub(in crate::about) fn sample(n: u32) -> f32 {
    (hash(n) & 0xffff) as f32 / 65536.
}

/// `a` held to 0..1, the way the kit's `clamp` holds it: a NaN stays a NaN
/// rather than becoming one end of the range.
pub(in crate::about) fn clamp(a: f32) -> f32 {
    a.clamp(0., 1.)
}

/// `u` of the way from `a` to `b`.
pub(in crate::about) fn lerp(a: f32, b: f32, u: f32) -> f32 {
    a + (b - a) * u
}

/// A full turn as field.c spells it: `6.283185307f`.
#[allow(
    clippy::approx_constant,
    clippy::excessive_precision,
    reason = "2026-12-19: field.c's own spelling of a full turn, kept verbatim"
)]
pub(in crate::about) const TAU: f32 = 6.283_185_307;

/// A full turn as disk.c spells it: `6.28318530718f`.
///
/// The two literals round to the same `f32`; they stay apart because each
/// table is built from its own file's value, and a scene reads the constant of
/// the raster it draws in.
#[allow(
    clippy::approx_constant,
    clippy::excessive_precision,
    reason = "2026-12-19: disk.c's own spelling of a full turn, kept verbatim"
)]
pub(in crate::about) const TAU_PIXEL: f32 = 6.283_185_307_18;
