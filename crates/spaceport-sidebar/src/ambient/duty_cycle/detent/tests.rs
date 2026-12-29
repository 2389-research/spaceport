//! What makes the door a door: bolted before it is shut, unbolted before it moves,
//! no gap at the seams while it is closed, and nothing past the housing when open.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;
use core::prelude::v1::test;

fn at(share: f32) -> Door {
    Door::at(TAU * share, 1., 0.)
}

#[test]
fn the_bolts_draw_before_the_shoes_move_and_drop_after_they_are_home() {
    for step in 0..=1000 {
        let door = at(step as f32 / 1000.);
        assert!(
            door.open <= 0. || door.unbolted >= 0.999,
            "a shoe moved behind its bolt at {step}"
        );
    }
    assert_eq!((at(0.).open, at(0.).unbolted), (0., 0.));
    assert!(at(0.5).open > 0.999, "the door never opens");
}

#[test]
fn an_open_shoe_stays_behind_the_housing() {
    // The housing's own outer edge, where it is narrowest.
    const { assert!(WAY + 1. + DRAW < HOUSING) };
}
