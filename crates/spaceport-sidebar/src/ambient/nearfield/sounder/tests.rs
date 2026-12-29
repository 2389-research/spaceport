//! Sounder's dive: a blade lights a spire as it crosses it and leaves it to fade,
//! the ping is answered only once it has reached the ice, the pod keeps to its
//! gap, and no two lamps on the rim touch.

use super::super::tests::{shift, solid::keeps_to_budget};
use super::*;
use crate::ambient::{bench::solid::seen, nearfield::frame};

const QUIET: (f32, f32) = (0., 0.);

fn at(share: f32, load: f32) -> Floe {
    Floe::at(share, load, QUIET, (0, 226.))
}

#[test]
fn a_frame_keeps_to_the_layers_budget() {
    keeps_to_budget(1, 5_000, 24_000);
}

#[test]
fn a_spire_lights_as_the_blade_crosses_it_and_then_fades() {
    let floe = at(0.4, 0.);
    let just = floe.fresh(floe.bearing() - 0.1);
    let later = floe.fresh(floe.bearing() - 1.8);
    let ahead = floe.fresh(floe.bearing() + 0.4);
    assert!(
        just > 0.8 && later < just && later > 0.,
        "{just} then {later}"
    );
    assert_eq!(ahead, 0., "lit before the blade reached it");
}

#[test]
fn a_busy_fleet_turns_a_second_blade() {
    let behind = |load| {
        let floe = at(0.4, load);
        floe.fresh(floe.bearing() + 0.5 * TAU - 0.1)
    };
    assert!(behind(1.) > 0.5 && behind(0.) < 0.05);
}

#[test]
fn the_ice_answers_only_once_the_ping_has_reached_it() {
    let answer = |u| Floe::at(0.4, 0., (1., u), (0, 226.)).answered();
    assert_eq!(answer(0.4), 0.);
    assert!(answer(0.52) > 0.9);
    assert_eq!(answer(0.9), 0.);
}

#[test]
fn the_pod_and_the_floe_keep_to_the_room() {
    for high in [252., 300., 400.] {
        for step in 0..48 {
            let floe = Floe::at(step as f32 / 48., 1., QUIET, (0, high));
            let pod = seen(floe.pose.place(add(floe.hung(), [0., 0., 12.]))).0.1 as f32;
            let far = seen(floe.under(1., -0.25 * TAU)).0.1 as f32;
            assert!(
                pod < 0.5 * high && far > -0.51 * high,
                "{far}..{pod} in {high}"
            );
        }
    }
}

#[test]
fn no_two_lamps_touch() {
    for n in [5, 13, 24, 40] {
        let floe = at(0.3, 0.5);
        let lamps: Vec<_> = (0..n).map(|j| seen(floe.lamp(j, n)).0).collect();
        for (j, a) in lamps.iter().enumerate() {
            for (k, b) in lamps.iter().enumerate().skip(j + 1) {
                let apart = (a.0 - b.0).hypot(a.1 - b.1);
                assert!(apart > 6., "{j} and {k} of {n} are {apart} apart");
            }
        }
    }
}

#[test]
fn a_longer_gap_opens_another_floe() {
    let drawn = |h| frame(1, 232., h, 3., &[], &shift(13)).draws.len();
    assert!(drawn(1_600.) > drawn(480.) + 500);
}
