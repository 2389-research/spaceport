//! Buoyancy's craft: the bags pull before the gondola follows, a blocked bag has
//! sunk below the cluster, the cloud deck passes from over the craft to under it,
//! nothing jumps between ticks, and a frame keeps to its budget.

use super::super::tests::depth::keeps_to_budget;
use super::*;
use crate::ambient::space::dot;

const ROOM: f32 = 440.;

#[test]
fn a_frame_keeps_to_the_layers_budget() {
    keeps_to_budget(16, 2_450, 17_200);
}

/// The lines stretch as the burner lifts the bags, before the gondola moves.
#[test]
fn the_bags_pull_before_the_gondola_follows() {
    let stretch = |t: f32| {
        let flight = Flight::at(t, 0.5, ROOM);
        flight.hoop()[1] - flight.cluster().0[1]
    };
    let rest = stretch(LIT);
    let most = (0..40)
        .map(|n| stretch(LIT + 0.12 * n as f32 / 40.))
        .fold(0., f32::max);
    assert!(most > rest + 6., "{most} against {rest} at rest");
}

#[test]
fn a_blocked_bag_has_sunk_below_the_cluster() {
    for step in 0..60 {
        let flight = Flight::at(step as f32 / 60., 0.5, ROOM);
        let lowest = (0..12)
            .map(|j| flight.front(j, FRONT, 1.).at[1])
            .fold(f32::MIN, f32::max);
        for j in 0..4 {
            assert!(flight.sunk(j, 4).at[1] > lowest, "bag {j} at {step}");
        }
    }
}

#[test]
fn the_cloud_deck_passes_the_craft_once_a_loop() {
    let deck = |step: usize| Flight::at(step as f32 / 240., 0.5, ROOM).deck();
    assert!((1..240).all(|step| deck(step) >= deck(step - 1)));
    // It opens and closes far out of view, so its return is never seen.
    assert!(deck(0) < -700. && deck(239) > 700.);
}

#[test]
fn nothing_jumps_between_ticks() {
    const FRAMES: usize = 720;
    for step in 0..FRAMES {
        let at = |step: usize| Flight::at((step % FRAMES) as f32 / FRAMES as f32, 1., ROOM);
        let (now, next) = (at(step), at(step + 1));
        let pairs = [
            (now.front(8, FRONT, 1.).at, next.front(8, FRONT, 1.).at),
            (now.sunk(1, 2).at, next.sunk(1, 2).at),
            (now.view.place(now.hoop()), next.view.place(next.hoop())),
        ];
        for (from, to) in pairs {
            let moved = dot(sub(from, to), sub(from, to)).sqrt();
            assert!(moved < 2.5, "{moved} at {step}");
        }
        assert!((now.burn - next.burn).abs() < 0.1, "the burner at {step}");
    }
}
