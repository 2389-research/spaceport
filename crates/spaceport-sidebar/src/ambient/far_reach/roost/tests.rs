//! Roost's flock: every bird is home when the loop turns over, a working one
//! flies and a blocked one never leaves its wire, nothing jumps between ticks,
//! and a frame keeps to its budget.

use super::super::{depth::seen, tests::depth::keeps_to_budget};
use super::*;
use crate::ambient::space::dot;

const TALL: (f32, f32) = (116., 236.);

fn apart(a: V3, b: V3) -> f32 {
    dot(sub(a, b), sub(a, b)).sqrt()
}

#[test]
fn a_frame_keeps_to_the_layers_budget() {
    keeps_to_budget(3, 2_900, 12_000);
}

#[test]
fn a_working_bird_flies_and_is_home_when_the_loop_turns() {
    for j in 0..12 {
        let home = Line::at(0., 0.5, TALL, 12);
        assert_eq!(home.spot(j, AgentStatus::Working), home.perch(j));
        let end = Line::at(0.97, 0.5, TALL, 12);
        assert!(apart(end.spot(j, AgentStatus::Working), end.perch(j)) < 0.1);
        let out = Line::at(0.45, 0.5, TALL, 12);
        assert!(apart(out.spot(j, AgentStatus::Working), out.perch(j)) > 25.);
        assert_eq!(out.spot(j, AgentStatus::Blocked), out.perch(j));
    }
}

#[test]
fn no_bird_jumps_between_ticks() {
    const FRAMES: usize = 720;
    for load in [0.3, 1.] {
        for step in 0..FRAMES {
            let now = Line::at(step as f32 / FRAMES as f32, load, TALL, 12);
            let next = Line::at(((step + 1) % FRAMES) as f32 / FRAMES as f32, load, TALL, 12);
            for status in [AgentStatus::Working, AgentStatus::Done, AgentStatus::Idle] {
                for j in 0..12 {
                    let moved = apart(now.spot(j, status), next.spot(j, status));
                    assert!(moved < 8., "bird {j} moved {moved} at {step}");
                }
            }
        }
    }
}

/// No two birds share a perch, however full the wires are.
#[test]
fn every_bird_has_a_perch_of_its_own() {
    for gap in [TALL, (136., 112.), (480., 128.)] {
        for n in [1, 12, 40] {
            let line = Line::at(0., 0.5, gap, n);
            for a in 0..n {
                for b in 0..a {
                    let ((x, y), _) = seen(line.perch(a));
                    let ((u, v), _) = seen(line.perch(b));
                    let gap = (x - u).hypot(y - v);
                    assert!(gap > 5., "birds {a} and {b} of {n} are {gap} apart");
                }
            }
        }
    }
}
