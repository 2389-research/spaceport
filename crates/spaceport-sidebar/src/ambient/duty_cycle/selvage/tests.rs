//! What makes the rig real: a stay keeps to the surface its straight line sweeps,
//! the shuttle never touches it, and both hoops close the loop on a stay.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;
use core::prelude::v1::test;

#[test]
fn a_straight_stay_lies_on_the_bank_the_shuttle_rides() {
    for step in 0..24 {
        let rig = Rig::at(TAU * step as f32 / 24., 1., 0.);
        let (low, high) = rig.ends(5);
        let (from, to) = (round(HOOP, low, -RISE), round(HOOP, high, RISE));
        for n in 0..=10 {
            let u = n as f32 / 10.;
            let at = add(scale(from, 1. - u), scale(to, u));
            let off = at[0].hypot(at[1]);
            assert!((off - rig.girth(at[2])).abs() < 0.01, "step {step} at {u}");
        }
    }
}

#[test]
fn the_shuttle_clears_every_stay_and_both_hoops() {
    for step in 0..96 {
        let rig = Rig::at(TAU * step as f32 / 96., 1., 0.);
        let ride = rig.ride(0.);
        let off = ride[0].hypot(ride[1]);
        // Its hull is 5.4 across at its widest.
        assert!(off - rig.girth(ride[2]) > 5.4, "touched at step {step}");
        assert!(ride[2].abs() + 13. < RISE, "struck a hoop at step {step}");
    }
}

#[test]
fn the_throat_closes_and_opens_again() {
    let waist = |q: f32| Rig::at(q, 1., 0.).girth(0.);
    assert!(waist(0.) > 0.95 * HOOP);
    assert!(waist(TAU / 2.) < 0.4 * HOOP);
}
