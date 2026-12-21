#![allow(clippy::unwrap_used, clippy::expect_used)]
mod ramp;

/// Three stops the ramp tests climb through: dark, blue, light.
pub(super) const STOPS: [u32; 3] = [0x101020, 0x4050a0, 0xf0e0d0];
