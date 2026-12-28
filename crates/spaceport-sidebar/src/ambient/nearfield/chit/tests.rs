//! Chit's tape: it is joined to itself with half a turn in it, a chit rides it
//! once round without a jump, the press meets the tape on the slam and not
//! before, and a blocked chit has holes of its own.

use super::super::tests::{shift, solid::keeps_to_budget};
use super::*;
use crate::ambient::{
    nearfield::frame,
    space::{dot, sub},
};
use spaceport_settings::AmbientOrnaments;

/// The gaps a sidebar leaves: tall, shallow and very wide.
const GAPS: [(f32, f32); 3] = [(116., 236.), (116., 100.), (480., 150.)];
const FRAMES: usize = 720;

fn at(share: f32, e: f64, u: f64, gap: (f32, f32)) -> Tape {
    Tape::at(share, 0.6, Story { u, e, luxe: 1. }, gap)
}

fn apart(a: V3, b: V3) -> f32 {
    let off = sub(a, b);
    dot(off, off).sqrt()
}

#[test]
fn a_frame_keeps_to_the_layers_budget() {
    keeps_to_budget(5, 2_400, 11_000);
}

/// One side only: at the join the tape's left edge runs on into its right.
#[test]
fn the_tape_is_joined_with_half_a_turn_in_it() {
    for gap in GAPS {
        let tape = at(0.2, 0., 0., gap);
        for v in [-1., -0.4, 0., 1.] {
            let [last, on, first] =
                [(0.999_99, v), (1., v), (0., -v)].map(|(s, v)| tape.point(s, v, 0.));
            assert!(apart(last, on) < 0.1, "{v} breaks at the join in {gap:?}");
            assert!(apart(on, first) < 0.1, "{v} at the join in {gap:?}");
        }
    }
}

#[test]
fn a_chit_rides_once_round_without_a_jump() {
    for gap in GAPS {
        let ride = |step: usize| at(step as f32 / FRAMES as f32, 0., 0., gap).chit(3, 13);
        let pace = at(0., 0., 0., gap).lap() / FRAMES as f32;
        for step in 0..FRAMES {
            let moved = apart(ride(step), ride(step + 1));
            assert!(
                moved < 2. * pace + 0.5,
                "jumped {moved} at {step} in {gap:?}"
            );
        }
        assert!(apart(ride(0), ride(FRAMES)) < 0.1);
    }
}

#[test]
fn no_two_agents_share_a_row() {
    for gap in GAPS {
        let tape = at(0., 0., 0., gap);
        for n in [1, 13, 40] {
            let mut rows: Vec<_> = (0..n).map(|j| tape.berth(j, n)).collect();
            rows.dedup();
            assert_eq!(rows.len(), n, "{n} in {gap:?}");
        }
    }
}

#[test]
fn the_press_draws_back_and_then_meets_the_tape() {
    let lift = |u| at(0.48, 1., u, GAPS[0]).lift();
    assert!(lift(0.34) > 25., "no wind-up: {}", lift(0.34));
    assert!(lift(0.5) < 1e-3, "short of the tape: {}", lift(0.5));
    let wave = |u| {
        let tape = at(0.48, 1., u, GAPS[0]);
        (0..200).any(|n| tape.wave(n as f32 / 200.).abs() > 1.)
    };
    assert!(!wave(0.4) && wave(0.6), "the wave ran before the slam");
}

#[test]
fn a_blocked_chit_has_holes_of_its_own() {
    let blocked = Tape::holes(4, Some(AgentStatus::Blocked));
    for row in 0..60 {
        assert_eq!(Tape::holes(row, Some(AgentStatus::Blocked)), blocked);
        assert_ne!(Tape::holes(row, Some(AgentStatus::Working)), blocked);
        assert_ne!(Tape::holes(row, None), blocked);
    }
}

#[test]
fn ornaments_off_drops_only_the_dust() {
    let drawn = frame(5, 232., 780., 6.4, &[], &shift(13));
    let mut kept = drawn.clone();
    kept.retain_parts(AmbientOrnaments::None);
    let dropped = drawn.draws.len() - kept.draws.len();
    assert!(dropped > 0 && dropped <= 26, "{dropped}");
}
