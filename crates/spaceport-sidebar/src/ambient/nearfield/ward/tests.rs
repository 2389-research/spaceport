//! Ward's key: the wheels ride the edge they are cutting, a clamped tooth is left
//! whole, the key is finished before the jaws turn it, the next blank stops
//! exactly where the last key was held, and nothing jumps.

use super::super::tests::{shift, solid::keeps_to_budget};
use super::*;
use crate::ambient::{
    bench::{Slice, solid::seen},
    census::{self, Census},
    nearfield::{
        frame,
        tests::{fleet, support::unit},
    },
};
use spaceport_settings::AmbientOrnaments;

const STEPS: usize = 2_400;

/// Thirteen agents: three blocked, then five working and five idle.
fn crew() -> Census {
    let mut agents = vec![AgentStatus::Blocked; 3];
    agents.extend([AgentStatus::Working; 5]);
    agents.extend([AgentStatus::Idle; 5]);
    census::census(&fleet(&agents))
}

fn at(seconds: f32, high: f32, c: Slice) -> Machine {
    let bay = Bay {
        i: 0,
        n: 1,
        step: f64::from(high),
        x: 0.,
        y: 0.,
        c,
    };
    Machine::at(seconds / 12., 0.6, 0., high, &bay)
}

/// The machine at every step of the loop and one past its end.
fn running(high: f32) -> Vec<Machine> {
    let counted = crew();
    let bench = Bench::new(&counted, unit(), (116., 230.), 1.);
    (0..=STEPS)
        .map(|n| at(12. * n as f32 / STEPS as f32, high, bench.marks()))
        .collect()
}

#[test]
fn a_frame_keeps_to_the_layers_budget() {
    keeps_to_budget(9, 4_200, 21_000);
}

#[test]
fn a_cutting_wheel_rides_the_edge_it_leaves() {
    let mut cut = 0;
    for machine in running(460.) {
        let place = machine.feed() * machine.stations as f32;
        for side in 0..2 {
            let (at, cutting) = machine.wheel(side);
            if cutting {
                cut += 1;
                let edge = BLADE - machine.cut(side, place);
                assert!((at[0].abs() - WHEEL - edge).abs() < 0.51);
            }
        }
    }
    assert!(cut > STEPS / 3, "the wheels cut for only {cut} steps");
}

#[test]
fn a_clamped_tooth_is_left_whole() {
    for machine in running(460.) {
        for (place, status) in machine.crew.iter().enumerate() {
            let (side, station) = (place / machine.stations, place % machine.stations);
            let deep = machine.cut(side, station as f32 + 0.5);
            match status {
                Some(AgentStatus::Blocked) => assert_eq!(deep, 0.),
                Some(AgentStatus::Working) => assert!(deep > 0.8 * DEEP),
                _ => assert!(deep > 0.),
            }
        }
    }
}

/// The jaws never turn or let go of a key that is still being cut, and the wheels
/// are clear of it when they do.
#[test]
fn the_key_is_finished_before_it_is_turned() {
    for machine in running(460.) {
        let moving = (5.6..LEAVING.1).contains(&machine.s);
        if !moving {
            assert!(machine.s >= LEAVING.1 || machine.turn().abs() < 1e-3);
        } else {
            assert!(machine.clear() > 0.9 * CLEAR);
            for side in 0..2 {
                for n in 0..machine.stations {
                    let middle = n as f32 + 0.5;
                    assert_eq!(machine.made(side, middle), machine.cut(side, middle));
                }
            }
        }
    }
}

#[test]
fn the_wheels_never_jump_and_the_blank_stops_in_the_jaws() {
    let steps = running(460.);
    for pair in steps.windows(2) {
        for side in 0..2 {
            let ((a, _), (b, _)) = (pair[0].wheel(side), pair[1].wheel(side));
            let moved = (a[0] - b[0]).hypot(a[1] - b[1]);
            assert!(moved < 3., "side {side} jumped {moved} at {}", pair[0].s);
        }
    }
    let held = steps.iter().position(|m| m.s >= COMING.1).unwrap_or(1);
    let (last, next) = (&steps[held - 1], &steps[held]);
    assert!(last.coming().abs() < 0.1, "stopped {} short", last.coming());
    // A blank is uncut on both sides, so the one held next is the same.
    let cut: f32 = (0..next.stations)
        .map(|n| next.made(0, n as f32 + 0.5))
        .sum();
    assert_eq!(cut, 0., "the blank came in cut");
}

#[test]
fn every_agent_has_a_station_of_its_own_in_the_gap() {
    for high in [240., 460., 900.] {
        for n in [1, 13, 20] {
            let counted = census::census(&shift(n));
            let bench = Bench::new(&counted, unit(), (116., 230.), 1.);
            for step in 0..24 {
                let machine = at(step as f32 / 2., high, bench.marks());
                let marks: Vec<_> = (0..n).map(|j| seen(machine.mark(j, n)).0).collect();
                for (j, a) in marks.iter().enumerate() {
                    let low = f64::from(0.5 * high) - 4.;
                    assert!(a.0.abs() < 110. && a.1.abs() < low, "{j}: {a:?} in {high}");
                    for b in &marks[j + 1..] {
                        let apart = (a.0 - b.0).hypot(a.1 - b.1);
                        assert!(apart > 5., "{apart} apart, {n} in {high}");
                    }
                }
            }
        }
    }
}

#[test]
fn ornaments_off_drops_only_the_filings() {
    let drawn = frame(9, 232., 780., 3., &[], &shift(13));
    let mut kept = drawn.clone();
    kept.retain_parts(AmbientOrnaments::None);
    let dropped = drawn.draws.len() - kept.draws.len();
    assert!(dropped > 0 && dropped <= 26, "{dropped}");
}
