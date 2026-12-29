//! Cascade's post: a letter lands on a lid as the lid kicks, a barred lid never
//! moves, the reveal opens the stair from the top down, and every box has one
//! agent at most.

use super::super::tests::{shift, solid::keeps_to_budget};
use super::*;
use crate::ambient::{
    bench::solid::seen,
    nearfield::frame,
    space::{dot, sub},
};
use spaceport_settings::AmbientOrnaments;

/// The gaps a sidebar leaves: tall, shallow and very wide.
const GAPS: [(f32, f32); 3] = [(116., 236.), (116., 100.), (480., 150.)];
const FRAMES: usize = 1_440;

fn at(share: f32, e: f64, u: f64, gap: (f32, f32)) -> Stair {
    Stair::at(share, 0.6, Story { u, e, luxe: 1. }, gap, 13)
}

#[test]
fn a_frame_keeps_to_the_layers_budget() {
    keeps_to_budget(8, 3_600, 16_000);
}

/// The lid under a letter is down as it lands and springs up behind it.
#[test]
fn a_lid_kicks_the_letter_that_lands_on_it() {
    for step in 0..FRAMES {
        let stair = at(step as f32 / FRAMES as f32, 0., 0., GAPS[0]);
        for flight in 0..stair.flights {
            for letter in stair.letters(flight) {
                let (on, since) = (letter.floor(), letter - letter.floor());
                if on < 0. || on >= stair.steps as f32 {
                    continue;
                }
                let up = stair.lid(on as usize, flight, None);
                if since < 0.02 {
                    assert!(up < 0.1, "the lid was up already: {up}");
                } else if (0.2..0.4).contains(&since) {
                    assert!(up > 0.7 * KICK, "no kick at {since}: {up}");
                }
            }
        }
    }
}

/// One hop ends where the next begins, lying as flat as it left.
#[test]
fn a_letter_goes_from_lid_to_lid_without_a_break() {
    let stair = at(0.3, 0., 0., GAPS[0]);
    let how = (20., 1.);
    let landed = stair.flight((2., 1), 1., how);
    let leaves = stair.flight((3., 1), 0., how);
    let gap = sub(landed.at, leaves.at);
    assert!(dot(gap, gap) < 1e-4, "{gap:?}");
    assert!(dot(landed.facing(), leaves.facing()) > 0.999);
}

#[test]
fn a_barred_lid_stays_shut() {
    for step in 0..240 {
        let stair = at(step as f32 / 240., 1., step as f64 / 240., GAPS[0]);
        for place in 0..stair.steps {
            assert_eq!(stair.lid(place, 1, Some(AgentStatus::Blocked)), 0.);
        }
    }
}

#[test]
fn the_reveal_runs_down_the_stair_and_shuts_after_it() {
    let lid = |u, step| at(0.42, 1., u, GAPS[0]).wave(step);
    assert!(lid(0.36, 0) > 0.1 && lid(0.36, 8) < 0., "not from the top");
    assert!(lid(1., 8) > 1., "the last lid is still open");
}

#[test]
fn every_agent_has_a_box_of_its_own_in_the_gap() {
    for gap in GAPS {
        for n in [1, 13, 40] {
            for step in 0..24 {
                let story = Story {
                    u: 0.,
                    e: 0.,
                    luxe: 1.,
                };
                let stair = Stair::at(step as f32 / 24., 0.5, story, gap, n);
                let mut boxes: Vec<_> = (0..n).map(|j| stair.berth(j, n)).collect();
                boxes.dedup();
                assert_eq!(boxes.len(), n);
                assert!(boxes.iter().all(|&b| b < stair.steps * stair.flights));
                for j in 0..n {
                    let (x, y) = seen(stair.mark(j, n)).0;
                    let (wide, high) = (f64::from(gap.0) - 5., f64::from(gap.1) - 5.);
                    assert!(
                        x.abs() < wide && y.abs() < high,
                        "{j} of {n} at {x}, {y} in {gap:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn ornaments_off_drops_only_the_scraps() {
    let drawn = frame(8, 232., 780., 5., &[], &shift(13));
    let mut kept = drawn.clone();
    kept.retain_parts(AmbientOrnaments::None);
    let dropped = drawn.draws.len() - kept.draws.len();
    assert!(dropped > 0 && dropped <= 30, "{dropped}");
}
