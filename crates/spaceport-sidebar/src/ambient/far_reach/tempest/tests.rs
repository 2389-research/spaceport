//! Tempest's weather: the storm slows in front and strikes while it is there,
//! the watch never passes behind the giant, nothing jumps between ticks, and a
//! frame keeps to its budget.

use super::super::tests::depth::keeps_to_budget;
use super::*;
use crate::ambient::bench::solid::seen;

/// The gaps a sidebar leaves: tall, shallow and very wide.
const GAPS: [(f32, f32); 3] = [(116., 236.), (136., 112.), (480., 128.)];

#[test]
fn a_frame_keeps_to_the_layers_budget() {
    keeps_to_budget(1, 2_400, 12_000);
}

#[test]
fn the_storm_faces_the_viewer_for_most_of_the_loop() {
    let seen = (0..240)
        .filter(|&n| Tempest::at(n as f32 / 240., 0.5, GAPS[0]).facing() > 0.2)
        .count();
    assert!(seen > 140, "the storm was in view for {seen} of 240");
}

#[test]
fn every_bolt_strikes_while_the_storm_is_in_view() {
    for bolt in 0..5 {
        let lit: Vec<f32> = (0..1_200)
            .map(|n| Tempest::at(n as f32 / 1_200., 1., GAPS[0]))
            .filter(|scene| scene.bolt(bolt) > 0.05)
            .map(|scene| scene.facing())
            .collect();
        assert!(!lit.is_empty(), "bolt {bolt} never struck");
        assert!(lit.iter().all(|facing| *facing > 0.4), "bolt {bolt}");
    }
}

#[test]
fn no_watch_passes_behind_the_giant_or_jumps() {
    const FRAMES: usize = 720;
    for gap in GAPS {
        for step in 0..FRAMES {
            let scene = Tempest::at(step as f32 / FRAMES as f32, 1., gap);
            let next = Tempest::at(((step + 1) % FRAMES) as f32 / FRAMES as f32, 1., gap);
            for j in 0..12 {
                let ((x, y), _) = seen(scene.watch(j, 12));
                let clear = x.hypot(y) as f32 - scene.limb(0.);
                assert!(clear > 6., "watch {j} is {clear} from the giant in {gap:?}");
                let ((u, v), _) = seen(next.watch(j, 12));
                assert!((u - x).hypot(v - y) < 4., "watch {j} jumped at {step}");
            }
        }
    }
}
