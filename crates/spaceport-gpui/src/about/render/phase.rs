//! The kit's two phase tables: a sine, sampled 4096 times around a turn and
//! looked up instead of called, because the C build runs freestanding with no
//! host maths to import.
//!
//! The two renderers read theirs differently, and the difference changes what
//! they draw, so both are built and kept:
//!
//! - **Vector** ([`table`]) holds 4097 samples. The last repeats the first, so
//!   an interpolation near the wrap still has a neighbour above it. [`sn`]
//!   floors the index, interpolates between that sample and the next, and masks
//!   the index by 4095.
//! - **Pixel** ([`lut`]) holds 4096 samples and no sentinel. [`s`] truncates
//!   its index toward zero before masking it by 4095, so a point just below
//!   zero reads sample 0 rather than the last one.

use super::math::{self, TAU, TAU_PIXEL};
use std::sync::OnceLock;

/// The table index one radian advances, as both C files write it: `4096 / TAU`,
/// spelled out so neither table inherits the other's rounding.
#[allow(
    clippy::excessive_precision,
    reason = "2026-12-19: the index per radian as both C files spell it, kept verbatim"
)]
const INDEX: f32 = 651.898_646_9;

/// One sample of the kit's sine series. `index` counts table steps from the
/// middle of the turn, and the phase is folded to within a quarter turn of zero
/// before the series is evaluated.
fn wave(index: f32, tau: f32) -> f32 {
    let mut x = index * tau / 4096.;
    if x > tau / 4. {
        x = tau / 2. - x;
    }
    if x < -tau / 4. {
        x = -tau / 2. - x;
    }
    let square = x * x;
    -x * (1. - square * (1. / 6. - square * (1. / 120. - square * (1. / 5040. - square / 362880.))))
}

/// The Vector raster's table: 4096 samples and the sentinel that repeats the
/// first, built once.
pub(in crate::about) fn table() -> &'static [f32; 4097] {
    static TABLE: OnceLock<[f32; 4097]> = OnceLock::new();
    TABLE.get_or_init(|| core::array::from_fn(|index| wave(index as f32 - 2048., TAU)))
}

/// The Pixel raster's table: 4096 samples, built once.
pub(in crate::about) fn lut() -> &'static [f32; 4096] {
    static LUT: OnceLock<[f32; 4096]> = OnceLock::new();
    LUT.get_or_init(|| core::array::from_fn(|index| wave(index as f32 - 2048., TAU_PIXEL)))
}

/// The Vector raster's sine of `a`, interpolated between adjacent samples.
pub(in crate::about) fn sn(a: f32) -> f32 {
    let advance = a * INDEX;
    let index = advance.floor() as i32;
    let between = advance - index as f32;
    let index = (index & 4095) as usize;
    math::lerp(table()[index], table()[index + 1], between)
}

/// The Vector raster's cosine of `a`: its sine a quarter turn on.
pub(in crate::about) fn cs(a: f32) -> f32 {
    sn(a + TAU / 4.)
}

/// The Pixel raster's sine of `x`: the index truncates toward zero, then masks
/// by 4095.
pub(in crate::about) fn s(x: f32) -> f32 {
    let index = (x * INDEX) as i32;
    lut()[(index & 4095) as usize]
}

/// The Pixel raster's cosine of `x`: its sine a quarter turn on.
pub(in crate::about) fn c(x: f32) -> f32 {
    s(x + TAU_PIXEL / 4.)
}
