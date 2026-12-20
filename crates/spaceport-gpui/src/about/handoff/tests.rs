//! What the handoff is pinned on: the channel order of the bytes it hands the
//! window, the generation it takes for a new picture and not for a new instant,
//! the one job with the replaceable request behind it, the frames it refuses,
//! and the textures it retires — drained at the next paint and on the way out.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;
use crate::about::{Demo, Field};
use core::prelude::v1::test;

mod bytes;
mod degrade;
mod failure;
mod lifecycle;
mod music;
mod review;
mod switch;
mod view;

/// A box someone has opened: the session every request below is built for.
fn opened() -> AboutSession {
    AboutSession::open(false, Demo::Starfield, Field::Ok, false)
}

/// The stage's box: 400 × 225 logical pixels, which is what it draws at 1×.
fn stage() -> Size<Pixels> {
    size(px(400.), px(225.))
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
