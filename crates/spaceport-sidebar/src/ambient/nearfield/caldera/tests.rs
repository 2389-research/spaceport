//! Caldera's lake: the creature swims round it without a jump and keeps to the
//! crater, rears up only for a fleet with work in hand, the breach lets the river
//! out, and the beacons stand apart.

use super::super::tests::{shift, solid::keeps_to_budget, uniform};
use super::*;
use crate::ambient::nearfield::frame;
use spaceport_client::protocol::AgentStatus;
use spaceport_settings::AmbientOrnaments;

/// The heights of the rooms a sidebar gives a crater.
const ROOMS: [f32; 3] = [230., 300., 460.];
const FRAMES: usize = 720;

fn at(share: f32, rear: f32, high: f32) -> Crater {
    Crater::at(share, 0.6, (rear, 0.5), (0, high))
}

fn apart(a: V3, b: V3) -> f32 {
    let off = sub(a, b);
    dot(off, off).sqrt()
}

#[test]
fn a_frame_keeps_to_the_layers_budget() {
    keeps_to_budget(7, 5_600, 24_000);
}

#[test]
fn the_creature_swims_without_a_jump_and_keeps_to_the_lake() {
    for step in 0..FRAMES {
        let [now, next] = [step, step + 1].map(|n| at(n as f32 / FRAMES as f32, 0., 460.).spine());
        for (k, (a, b)) in now.iter().zip(&next).enumerate() {
            assert!(apart(*a, *b) < 1.5, "knot {k} jumped at {step}");
            assert!(a[0].hypot(a[1]) < LAKE, "knot {k} is ashore at {step}");
        }
        assert!(now[0][2] > 0., "its eyes went under at {step}");
        assert!(now.iter().any(|p| p[2] < -2.), "it floats at {step}");
    }
}

#[test]
fn reared_it_stands_over_the_rim_and_in_the_gap() {
    for high in ROOMS {
        for step in 0..48 {
            let crater = at(step as f32 / 48., 1., high);
            let head = crater.spine()[0];
            assert!(head[2] > 1.4 * CREST, "only {} up", head[2]);
            let (_, y) = seen(crater.pose.place(head)).0;
            assert!(y.abs() < f64::from(0.5 * high), "{y} in {high}");
        }
    }
}

/// Only a fleet with something working or finished opens the reveal, so a still
/// one leaves the creature in its lake.
#[test]
fn a_still_fleet_does_not_wake_it() {
    let drawn = |status, seconds| {
        let fleet = uniform(6, status);
        frame(7, 232., 480., seconds, &[], &fleet).draws.len()
    };
    let woken = drawn(AgentStatus::Working, 7.6);
    assert!(woken > drawn(AgentStatus::Blocked, 7.6) + 100);
    assert!(woken > drawn(AgentStatus::Working, 1.) + 100);
}

/// The breach is open to the lake's own level, so the river never climbs.
#[test]
fn the_river_runs_down_all_the_way() {
    let crater = at(0.2, 0., 460.);
    let mut last = f32::MAX;
    for n in 4..=60 {
        let up = crater.course(n as f32 / 60., 0.)[2];
        assert!(up <= last + 2.5, "climbs to {up} at {n}");
        last = last.min(up);
    }
    let wall = crater.rise(RIM, BREACH + 0.5 * TAU);
    assert!(wall > 0.6 * CREST, "the far wall is {wall}");
}

#[test]
fn the_beacons_stand_apart() {
    for high in ROOMS {
        for n in [2, 13, 40] {
            let crater = at(0.3, 0., high);
            let lamps: Vec<_> = (0..n).map(|j| seen(crater.lamp(j, n)).0).collect();
            for (j, a) in lamps.iter().enumerate() {
                for (k, b) in lamps.iter().enumerate().skip(j + 1) {
                    let apart = (a.0 - b.0).hypot(a.1 - b.1);
                    assert!(apart > 4.5, "{j} and {k} of {n}: {apart} in {high}");
                }
            }
        }
    }
}

#[test]
fn ornaments_off_keeps_the_creature() {
    let drawn = frame(7, 232., 780., 7.5, &[], &shift(13));
    let mut kept = drawn.clone();
    kept.retain_parts(AmbientOrnaments::None);
    let dropped = drawn.draws.len() - kept.draws.len();
    assert!(dropped > 0 && dropped * 5 < drawn.draws.len(), "{dropped}");
}
