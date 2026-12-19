//! What the render foundation is pinned on: the arithmetic both rasters share,
//! the two phase tables, the coverage and the spans they lay down, the palettes
//! a scene resolves, the byte order of the surface they all paint into, and the
//! lettering, score, frame and ticker every scene shares.

use super::*;

mod arithmetic;
mod coverage;
mod edges;
mod glyphs;
mod inks;
mod mask;
mod score;
mod spans;
mod surface;
mod tables;
mod ticker;
