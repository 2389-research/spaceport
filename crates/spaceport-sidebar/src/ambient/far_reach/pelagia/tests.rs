//! Pelagia's swimmers: the bell shuts before it climbs, what hangs from it stays
//! hung from it, nothing jumps between ticks, and a frame keeps to its budget.

use super::super::tests::depth::keeps_to_budget;
use super::*;
use crate::ambient::space::{dot, sub};

fn apart(a: V3, b: V3) -> f32 {
    dot(sub(a, b), sub(a, b)).sqrt()
}

#[test]
fn a_frame_keeps_to_the_layers_budget() {
    keeps_to_budget(0, 5_200, 26_000);
}

#[test]
fn a_stroke_shuts_the_bell_and_a_harder_shift_shuts_it_further() {
    let tightest = |load: f32| {
        (0..200)
            .map(|n| Jelly::at(n as f32 / 200., load, 0).shell().0)
            .fold(RIM, f32::min)
    };
    assert!(tightest(1.) < tightest(0.));
    assert!(tightest(0.) < RIM - 5.);
}

/// The lights ride the rim and nothing about the swimmer jumps, across the
/// loop's seam or anywhere else in it.
#[test]
fn no_light_jumps_between_ticks() {
    const FRAMES: usize = 720;
    for i in 0..3 {
        for step in 0..FRAMES {
            let now = Jelly::at(step as f32 / FRAMES as f32, 0.8, i);
            let next = Jelly::at(((step + 1) % FRAMES) as f32 / FRAMES as f32, 0.8, i);
            for j in 0..7 {
                let moved = apart(now.light(j, 7), next.light(j, 7));
                assert!(moved < 3., "light {j} moved {moved} at {step}");
            }
        }
    }
}
