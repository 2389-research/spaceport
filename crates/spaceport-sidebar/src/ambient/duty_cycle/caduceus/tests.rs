//! What makes the heater do something: the strands stand widest where it is, and
//! both stay inside the glass and inside the ring all the way along.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;
use core::prelude::v1::test;

/// How far strand 0 stands from the tube's axis at `z`.
fn spread(culture: &Culture, z: f32) -> f32 {
    let off = sub(culture.strand(z, 0), culture.pose.place([0., 0., z]));
    off.iter().map(|v| v * v).sum::<f32>().sqrt()
}

#[test]
fn the_strands_stand_widest_at_the_heater_and_stay_in_the_glass() {
    for step in 0..24 {
        let culture = Culture::at(TAU * step as f32 / 24., 1., 0.);
        let widest = spread(&culture, culture.heater);
        for n in 0..=40 {
            let z = REACH * (n as f32 / 20. - 1.);
            let here = spread(&culture, z);
            assert!(here <= widest + 1e-3, "step {step}: wider at {z}");
            assert!(here + 4.8 < 54., "step {step}: through the glass at {z}");
        }
    }
}

#[test]
fn the_heater_keeps_between_the_caps() {
    for step in 0..48 {
        let culture = Culture::at(TAU * step as f32 / 48., 1., 0.);
        assert!(culture.heater.abs() + 6. < REACH);
    }
}
