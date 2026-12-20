//! What the render foundation is pinned on: the arithmetic both rasters share,
//! the two phase tables, the coverage and the spans they lay down, the palettes
//! a scene resolves, the byte order of the surface they all paint into, the
//! lettering, score, frame and ticker every scene shares, and the eight scenes
//! ported on top of them.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;

mod arithmetic;
mod bounce;
mod burn;
mod coverage;
mod edges;
mod exit;
mod glyphs;
mod inks;
mod liquid;
mod mask;
mod outer;
mod packet;
mod reduced;
mod relay;
mod residue;
mod score;
mod sea;
mod sector;
mod spans;
mod sprite;
mod surface;
mod tables;
mod ticker;
mod transition;
