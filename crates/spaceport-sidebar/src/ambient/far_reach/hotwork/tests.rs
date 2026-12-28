//! Hotwork's shop: the torch stays on the seam it welds, the limbs keep their
//! lengths, the hull stands still while the arm is away, sparks stay over the
//! floor, and a frame keeps to its budget.

use super::super::tests::depth::keeps_to_budget;
use super::*;

const FRAMES: usize = 720;

#[test]
fn a_frame_keeps_to_the_layers_budget() {
    keeps_to_budget(5, 4_800, 24_000);
}

#[test]
fn the_torch_holds_to_a_seam_while_the_arc_is_struck() {
    for step in 0..FRAMES {
        let t = step as f32 / FRAMES as f32;
        let [x, y, z] = Shop::tip(t);
        let off = (y - AXIS.0).hypot(z - AXIS.1) - HULL;
        if Shop::lit(t) {
            let seam = if t < 0.5 { -SEAM } else { SEAM };
            assert!((x - seam).abs() < 2.5, "{x} at {t}");
            assert!((1.9..3.).contains(&off), "{off} off the hull at {t}");
        } else {
            assert_eq!(Shop::turn(t), Shop::turn(t + 0.0001), "turning at {t}");
        }
    }
}

#[test]
fn the_limbs_keep_their_lengths_and_never_jump() {
    for stretch in [0., 1.] {
        let long = |t: f32| {
            let [shoulder, elbow, wrist, tip] = Shop::reach(t, stretch);
            [
                length(sub(elbow, shoulder)),
                length(sub(wrist, elbow)),
                length(sub(tip, wrist)),
            ]
        };
        let first = long(0.);
        for step in 0..FRAMES {
            let t = step as f32 / FRAMES as f32;
            let next = ((step + 1) % FRAMES) as f32 / FRAMES as f32;
            for (now, was) in long(t).iter().zip(first) {
                assert!((now - was).abs() < 0.05, "{now} was {was} at {t}");
            }
            let moved = length(sub(
                Shop::reach(t, stretch)[2],
                Shop::reach(next, stretch)[2],
            ));
            assert!(moved < 5., "{moved} at {t}");
        }
    }
}

#[test]
fn sparks_stay_over_the_floor() {
    for k in 0..SPARKS {
        for step in 0..14 {
            let [_, y, _] = Shop::spark(k, 0.2, step as f32 / 100.);
            assert!(y <= FLOOR + 0.01, "spark {k} at {y}");
        }
    }
}

/// The bead is hottest at the torch and only lies where the torch has been.
#[test]
fn the_bead_cools_behind_the_torch() {
    let shop = Shop::at(0.225, 0.5, 300.);
    let heat = |lag| shop.heat(0, lag);
    assert!(heat(0.02) > heat(0.2) && heat(0.2) > heat(0.45));
    assert_eq!(heat(0.7), None);
    assert_eq!(shop.heat(1, 0.1), None);
}
