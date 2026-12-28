//! Auger's bore: the ground only ever rises past the screw, the bit meets the
//! pocket's roof as it breaks through, a cage stays where it hangs, nothing jumps
//! between ticks, and a frame keeps to its budget.

use super::super::tests::depth::keeps_to_budget;
use super::*;
use crate::ambient::space::dot;

const ROOM: (f32, f32) = (222., 440.);

fn apart(a: V3, b: V3) -> f32 {
    dot(sub(a, b), sub(a, b)).sqrt()
}

#[test]
fn a_frame_keeps_to_the_layers_budget() {
    keeps_to_budget(18, 2_900, 15_000);
}

#[test]
fn the_ground_rises_past_the_screw_and_slows_on_the_cap() {
    assert_eq!(Works::bored(0.), 0.);
    assert!((Works::bored(1.) - 1.).abs() < 1e-5);
    let pace = |from: f32, to: f32| (Works::bored(to) - Works::bored(from)) / (to - from);
    for step in 0..100 {
        let t = step as f32 / 100.;
        assert!(pace(t, t + 0.01) > 0., "the ground stopped at {t}");
    }
    assert!(pace(0.36, 0.48) < 0.5 * pace(0.05, 0.25));
    assert!(pace(THROUGH + 0.01, THROUGH + 0.05) > 4. * pace(0.36, 0.48));
}

#[test]
fn the_bit_breaks_through_the_roof_of_the_pocket() {
    let opening = |t: f32| {
        let works = Works::at(t, 0.5, ROOM);
        works.open(works.tip() + 8.)
    };
    assert_eq!(opening(0.4), 0., "solid ground is left under the bit");
    assert!(opening(THROUGH) > 1., "the pocket has opened");
    assert!(opening(THROUGH + 0.03) > BORE, "the bit is in the pocket");
}

#[test]
fn nothing_jumps_between_ticks() {
    const FRAMES: usize = 720;
    let states = [
        AgentStatus::Blocked,
        AgentStatus::Working,
        AgentStatus::Done,
        AgentStatus::Idle,
    ];
    for step in 0..FRAMES {
        let at = |step: usize| Works::at((step % FRAMES) as f32 / FRAMES as f32, 1., ROOM);
        let (now, next) = (at(step), at(step + 1));
        for (j, status) in states.into_iter().enumerate() {
            let face = |works: &Works| works.cage(j, 4, status).face();
            let moved = apart(face(&now), face(&next));
            assert!(moved < 2., "{status:?} moved {moved} at {step}");
        }
        let turned = apart(now.helix(1., FLIGHT), next.helix(1., FLIGHT));
        assert!(turned < 5., "the flight jumped {turned} at {step}");
    }
}
