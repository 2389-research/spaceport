//! Transfer's plumbing: what one tank loses the other gains, liquid stays in its
//! tank, the boom reaches both collars through the hub, the gate answers a blocked
//! agent, and the valves keep apart and in the room.

use super::super::tests::solid::keeps_to_budget;
use super::*;
use crate::ambient::{bench::solid::seen, space::sub};

fn at(share: f32, gate: f32, high: f32) -> Pair {
    Pair::at(share, (0.5, 0., gate), (0, high))
}

/// How far `a` is from `b`.
fn apart(a: V3, b: V3) -> f32 {
    sub(a, b).iter().map(|v| v * v).sum::<f32>().sqrt()
}

#[test]
fn a_frame_keeps_to_the_layers_budget() {
    keeps_to_budget(4, 4_800, 18_000);
}

#[test]
fn what_one_tank_loses_the_other_gains() {
    for step in 0..48 {
        let pair = at(step as f32 / 48., 1., 236.);
        assert!((pair.level(-1.) + pair.level(1.) - 1.).abs() < 1e-4);
        for end in [-1., 1.] {
            for n in 0..SIDES {
                let z = pair.surface(end, TAU * n as f32 / SIDES as f32);
                assert!(z.abs() <= pair.half, "liquid stands {z} out of its tank");
            }
        }
    }
}

#[test]
fn the_liquid_runs_the_way_the_beads_do() {
    let rises = |share: f32| at(share + 0.01, 1., 236.).level(1.) - at(share, 1., 236.).level(1.);
    assert!(rises(0.25) > 0. && at(0.25, 1., 236.).flow() > 0.);
    assert!(rises(0.75) < 0. && at(0.75, 1., 236.).flow() < 0.);
}

#[test]
fn the_boom_reaches_both_collars_through_the_hub() {
    for high in [180., 236., 460.] {
        for step in 0..48 {
            let pair = at(step as f32 / 48., 1., high);
            for (f, end) in [(0., -1.), (1., 1.)] {
                let collar = [0., 0., end * (pair.half + DOME + 6.)];
                let off = apart(pair.along(f), pair.tank(end).place(collar));
                assert!(off < 0.1, "the boom ends {off} from its collar");
            }
            let off = apart(pair.along(0.5), pair.ring.place([0., 0., 0.]));
            assert!(off < 22., "the boom passes {off} from the hub's middle");
        }
    }
}

#[test]
fn a_blocked_agent_closes_the_gate() {
    let opening = |blocked| at(0.3, gate(blocked), 236.).opening();
    assert!(opening(1) < 0.7 * opening(0));
    assert!((opening(6) - opening(1)).abs() < 1e-4);
}

#[test]
fn the_valves_keep_apart_and_in_the_room() {
    for (n, high) in [(6, 236.), (13, 460.), (40, 236.), (40, 460.)] {
        for step in 0..24 {
            let pair = at(step as f32 / 24., 1., high);
            let valves: Vec<_> = (0..n).map(|j| seen(pair.valve(j, n)).0).collect();
            for (j, a) in valves.iter().enumerate() {
                let inside = a.0.abs() < 114. && (a.1.abs() as f32) < 0.5 * high;
                assert!(inside, "valve {j} of {n} is at {a:?} in {high}");
                for b in &valves[j + 1..] {
                    let gap = (a.0 - b.0).hypot(a.1 - b.1);
                    assert!(gap > 5., "valve {j} of {n} is crowded: {gap}");
                }
            }
        }
    }
}
