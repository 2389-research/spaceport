//! What the render foundation is pinned on: the arithmetic both rasters share,
//! the two phase tables, the coverage and the spans they lay down, the palettes
//! a scene resolves, and the byte order of the surface they all paint into.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;

mod arithmetic;
mod coverage;
mod inks;
mod spans;
mod surface;
mod tables;
