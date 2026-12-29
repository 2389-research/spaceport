//! Bunting's street: the gust comes from the far end, the cloth keeps its
//! length however it blows, the carp fills and empties, no flag jumps, and a
//! frame keeps to its budget.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::super::tests::depth::{in_a_berth, keeps_to_budget, never_jumps};
use super::*;
use crate::ambient::space::dot;

const HALF: (f32, f32) = (116., 236.);

fn apart(a: V3, b: V3) -> f32 {
    dot(sub(a, b), sub(a, b)).sqrt()
}

#[test]
fn a_frame_keeps_to_the_layers_budget() {
    keeps_to_budget(12, 5_600, 26_000);
}

#[test]
fn the_gust_lifts_the_far_flags_first() {
    in_a_berth(HALF, 13, |berth| {
        let arrives =
            |z: f32| (0..400).position(|n| Street::at(n as f32 / 400., 0.3, berth).wind(z) > 0.7);
        let (far, near) = (arrives(REACH.1).unwrap(), arrives(REACH.0).unwrap());
        assert!(far + 8 < near, "{far} against {near}");
    });
}

/// A flag is cloth: the wind bends it and never stretches it.
#[test]
fn a_flag_keeps_its_length_in_the_wind() {
    in_a_berth(HALF, 13, |berth| {
        for step in 0..48 {
            let street = Street::at(step as f32 / 48., 1., berth);
            let flag = street.hung(0);
            let at = |n: usize| street.cloth(&flag, 0.5, n as f32 / 24.);
            let long: f32 = (0..24).map(|n| apart(at(n), at(n + 1))).sum();
            let share = long / flag.high;
            assert!((0.98..1.1).contains(&share), "{share} at {step}");
        }
    });
}

#[test]
fn the_carp_hangs_in_the_lull_and_swims_in_the_gust() {
    in_a_berth(HALF, 13, |berth| {
        let tail = |t: f32| {
            let (spine, full) = Street::at(t, 0.3, berth).swim();
            (sub(spine[JOINTS], spine[0]), full)
        };
        let (hung, empty) = tail(0.04);
        let (swum, full) = tail(0.45);
        assert!(empty < 0.3 && hung[1] > 2. * hung[0].abs(), "{hung:?}");
        assert!(full > 0.95 && swum[0] > 2. * swum[1].abs(), "{swum:?}");
    });
}

#[test]
fn no_mark_jumps_between_ticks() {
    for n in [1, 13, 40] {
        in_a_berth(HALF, n, |berth| {
            never_jumps(3., |t| {
                let street = Street::at(t, 1., berth);
                (0..n).map(|j| street.mark(j)).collect()
            });
        });
    }
}
