//! What makes the survey true: the bell clears the bed it is towed over, and a pole
//! is freshest just after the bell has read it.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;
use core::prelude::v1::test;

#[test]
fn the_bell_never_strikes_the_bed_and_never_leaves_the_block() {
    for step in 0..96 {
        let survey = Survey::at(TAU * step as f32 / 96., 1., 0.);
        assert!(survey.along.abs() < LONG);
        for x in [-10., 0., 10.] {
            let bed = Survey::height(x, survey.along);
            assert!(bed + 8. < BELL - 7., "struck at step {step}: {bed}");
        }
    }
}

#[test]
fn a_ping_lands_on_the_bed_the_fan_lights() {
    // The fan's foot is the bed's own surface, so nothing floats over a hollow.
    let survey = Survey::at(1.1, 1., 0.);
    let foot = survey.ground(0.5 * WIDE, survey.along);
    let bed = survey.place(
        0.5 * WIDE,
        Survey::height(0.5 * WIDE, survey.along),
        survey.along,
    );
    assert_eq!(foot, bed);
}
