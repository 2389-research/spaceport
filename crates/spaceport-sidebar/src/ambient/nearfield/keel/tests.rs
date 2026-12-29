//! Keel's flight: the rock and the gates come on without a jump, the lead clears
//! every gate, it leans into the bend it is about to take, and the formation
//! keeps its order.

use super::super::tests::{fleet, solid::keeps_to_budget, support::ink};
use super::*;
use crate::ambient::{bench::solid::seen, nearfield::frame};

/// The gaps a sidebar leaves: tall, shallow and very wide.
const GAPS: [(f32, f32); 3] = [(116., 236.), (136., 112.), (480., 128.)];

fn at(step: usize, of: usize, gap: (f32, f32)) -> Run {
    Run::at(step as f32 / of as f32, 0.6, 0., gap)
}

#[test]
fn a_frame_keeps_to_the_layers_budget() {
    keeps_to_budget(0, 1_800, 9_000);
}

/// The gorge repeats a whole number of times a loop, so the last row runs into
/// the first.
#[test]
fn the_gorge_has_no_seam() {
    for aside in [-200., -70., 0., 90., 300.] {
        assert_eq!(Run::rise(aside, 0), Run::rise(aside, PERIOD * LAPS));
    }
    assert!(PERIOD.is_multiple_of(GATE), "a gate would jump at the seam");
    let (last, first) = (Run::bend((PERIOD * LAPS) as f32), Run::bend(0.));
    assert!((last - first).abs() < 1e-2);
}

#[test]
fn the_lead_flies_between_the_posts_of_every_gate() {
    for gap in GAPS {
        for step in 0..480 {
            let run = at(step, 480, gap);
            let pose = run.ship();
            let middle = run.ground(Run::bend(run.row(LEAD)), 40., LEAD)[0];
            for tip in [-TIP[0], TIP[0]] {
                let aside = pose.place([tip, TIP[1], TIP[2]])[0] - middle;
                assert!(aside.abs() < 60., "a wing strikes at {step}: {aside}");
            }
        }
    }
}

#[test]
fn the_lead_leans_into_the_bend_it_is_about_to_take() {
    for step in 0..240 {
        let run = at(step, 240, GAPS[0]);
        let row = run.row(LEAD);
        let ahead = Run::bend(row + 3.5) - Run::bend(row + 0.5);
        if ahead.abs() > 4. {
            assert_eq!(run.bank() > 0., ahead > 0., "leans out of it at {step}");
        }
    }
}

#[test]
fn no_escort_jumps_or_touches_its_neighbour() {
    const FRAMES: usize = 720;
    for gap in GAPS {
        for step in 0..FRAMES {
            let (run, next) = (at(step, FRAMES, gap), at(step + 1, FRAMES, gap));
            let places: Vec<_> = (0..12).map(|j| seen(run.post(j, 12)).0).collect();
            for (j, &(x, y)) in places.iter().enumerate() {
                let (u, v) = seen(next.post(j, 12)).0;
                assert!((u - x).hypot(v - y) < 4., "escort {j} jumped at {step}");
                for (k, &(u, v)) in places.iter().enumerate().skip(j + 1) {
                    assert!((u - x).hypot(v - y) > 6., "{j} touches {k} at {step}");
                }
            }
        }
    }
}

/// The gates' lamps answer for the whole fleet: they burn in the blocked ink
/// while anyone is blocked, and in none of it otherwise.
#[test]
fn a_blocked_agent_lights_the_gates() {
    let count = |statuses: &[AgentStatus]| {
        let drawn = frame(0, 232., 780., 3., &[], &fleet(statuses));
        let blocked = drawn.draws.iter().filter(|d| ink(d) == Ink::Blocked);
        blocked.count()
    };
    assert_eq!(count(&[AgentStatus::Working; 3]), 0);
    let one = count(&[AgentStatus::Blocked]);
    let two = count(&[AgentStatus::Blocked; 2]);
    assert!(one > two - one, "the gates kept their own ink");
}
