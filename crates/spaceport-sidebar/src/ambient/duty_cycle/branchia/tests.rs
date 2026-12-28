//! What makes the graft breathe: the two ranks mirror each other, a breath reaches
//! the arch's foot after its head, and no blade ever folds through its twin.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;
use core::prelude::v1::test;

#[test]
fn the_two_ranks_never_cross() {
    for step in 0..48 {
        let graft = Graft::at(TAU * step as f32 / 48., 1., 0.);
        // Square on, so left and right are the rank's own.
        let graft = Graft {
            pose: Pose::FRONT,
            ..graft
        };
        for blade in 0..BLADES {
            let t = (blade as f32 + 0.5) / BLADES as f32;
            for piece in 1..=PIECES {
                let u = piece as f32 / PIECES as f32;
                let (left, right) = (graft.leaf(t, -1., u, 0.), graft.leaf(t, 1., u, 0.));
                assert!(
                    (left[0] + right[0]).abs() < 1e-3,
                    "blade {blade} is lopsided"
                );
                assert!(right[0] > 0., "blade {blade} crossed at step {step}");
            }
        }
    }
}

#[test]
fn a_breath_reaches_the_foot_after_the_head() {
    let widest = |t: f32| {
        (0..240)
            .map(|step| TAU / 2. * step as f32 / 240.)
            .max_by(|&a, &b| {
                let breath = |q: f32| Graft::at(q, 1., 0.).breath(t);
                breath(a).total_cmp(&breath(b))
            })
            .expect("a loop has instants")
    };
    assert!(widest(0.2) < widest(0.4) && widest(0.4) < widest(0.6));
}
