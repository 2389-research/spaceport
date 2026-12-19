//! What the handoff is pinned on: the channel order of the bytes it hands the
//! window, the generation it takes for a new picture and not for a new instant,
//! the one job with the replaceable request behind it, the frames it refuses,
//! and the textures it retires — drained at the next paint and on the way out.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;
use crate::about::{Demo, Field};
use core::prelude::v1::test;

mod bytes;
mod lifecycle;
mod view;

/// A box someone has opened: the session every request below is built for.
fn opened() -> AboutSession {
    AboutSession::open(false, Demo::Starfield, Field::Ok)
}

/// The stage's box at 1×: 400 × 225 device pixels.
fn stage() -> Bounds<Pixels> {
    Bounds::new(point(px(0.), px(0.)), size(px(400.), px(225.)))
}

/// The same box as a destination.
fn destination() -> Destination {
    Destination::of(stage(), 1.).expect("the stage holds pixels")
}

/// The frame `input` finishes as, drawn at `destination`: a picture of the
/// right size, for the tests that read the frame's identity rather than its
/// pixels.
fn finished(input: FrameInput, destination: Destination) -> Frame {
    Frame {
        destination,
        input,
        picture: RgbaImage::new(destination.width, destination.height),
    }
}
