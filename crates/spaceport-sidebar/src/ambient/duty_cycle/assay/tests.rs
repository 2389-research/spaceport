//! What makes the reading a reading: the fan is dark whenever it starts over, and
//! every line it throws while it is lit lands where a receiver stands.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;
use core::prelude::v1::test;

#[test]
fn the_fan_is_dark_when_it_starts_over() {
    for turn in 0..6 {
        let q = TAU * turn as f32 / 6.;
        for back in [-1e-4, 1e-4] {
            let (_, shown) = Weighing::at(q + back, 1., 0.).thrown(0);
            assert!(shown < 0.02, "turn {turn} jumps while it is lit: {shown}");
        }
    }
}

#[test]
fn every_lit_line_lands_on_a_receiver() {
    let (first, last) = (-0.15, -0.15 + 2.2);
    for step in 0..240 {
        let weighing = Weighing::at(TAU * step as f32 / 240., 1., 0.);
        for line in 0..LINES {
            let (angle, shown) = weighing.thrown(line);
            assert!(
                shown < 0.3 || (first - 0.06..=last + 0.06).contains(&angle),
                "line {line} misses at step {step}: {angle}"
            );
        }
    }
}
