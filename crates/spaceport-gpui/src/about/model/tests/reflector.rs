//! Last Exit's reflectors: the stud a saved point quantizes to, the place it
//! stands as the road's cycle comes round, and the arrival that brings it there.

use super::*;
use crate::about::Scene;
use crate::about::model::{receipt, reflector};
use crate::about::render::exit;
use crate::about::render::vector::Pos;

/// The points a switch out of Deep Packet carries, spread over the art with a
/// direction of their own — the kit's own anchors and a few the road does not
/// already keep a stud at.
fn anchors() -> Vec<Sample> {
    [
        (0.1, 0.2, 0),
        (0.15, 15. / 22., 1),
        (0.35, 0.55, 2),
        (0.5, 0.5, 3),
        (0.78, 0.31, 1),
        (0.95, 0.9, 0),
    ]
    .into_iter()
    .enumerate()
    .map(|(index, (x, y, channel))| Sample {
        channel,
        feature: index as u32,
        point: Point { x, y },
        tangent: 0.35 * index as f32,
    })
    .collect()
}

/// The art's own place of a saved point, in the units the road is drawn in.
fn place(at: Point) -> Pos {
    receipt::saved(at)
}

/// How far apart two points of the art are.
fn apart(one: Pos, other: Pos) -> f32 {
    (one.x - other.x).hypot(one.y - other.y)
}

/// The one receipt a model carrying the one saved point draws on Last Exit.
fn received(model: &Model, clock: f32) -> Receipt {
    model
        .receipts(Scene::LastExit, clock)
        .iter()
        .next()
        .copied()
        .expect("the switch carried a receipt")
}

/// A model that carried `saved` out of Deep Packet into Last Exit.
fn committed(saved: Sample) -> Model {
    let mut model = generative();
    model.advance(0.5);
    model.present(&[saved]);
    model.leave(Scene::DeepPacket);
    model
}

/// A mark stands on the nearest of the 28 reflectors the road keeps, read through
/// the scene's own evaluator rather than through a copy of it.
#[test]
fn a_mark_quantizes_to_the_nearest_reflector() {
    for born in [0., 1.3, 4.7] {
        for saved in anchors() {
            let (side, index) = reflector::nearest(saved.point, born);
            assert!(index < exit::MARKERS, "a mark picked a stud past the 14");
            let landed = exit::marker(side, index, born).centre();
            assert_eq!(
                reflector::ride(saved.point, born, born).target,
                landed,
                "the mark does not stand on the stud it quantized to"
            );
            let here = place(saved.point);
            let near = apart(here, landed);
            for other in [-1., 1.] {
                for stud in 0..exit::MARKERS {
                    let candidate = exit::marker(other, stud, born).centre();
                    assert!(
                        apart(here, candidate) >= near - 1e-2,
                        "a stud nearer than the one the mark picked"
                    );
                }
            }
        }
    }
}

/// The mark keeps its stud as the lane comes round: the one it quantized to is the
/// same on every frame, and the place it stands at is that stud's own at the
/// scene's clock now, so it travels down the lane instead of standing still beside
/// it.
#[test]
fn a_mark_walks_the_lane_with_the_stud_it_picked() {
    let saved = anchors()[3];
    let born = 0.;
    let picked = reflector::nearest(saved.point, born);
    let mut last = reflector::ride(saved.point, born, 0.).target;
    for step in 1..=6 {
        let clock = 0.4 * step as f32;
        assert_eq!(
            reflector::nearest(saved.point, born),
            picked,
            "the mark changed stud with the clock"
        );
        let ride = reflector::ride(saved.point, born, clock);
        assert_eq!(
            ride.target,
            exit::marker(picked.0, picked.1, clock).centre()
        );
        assert_ne!(ride.target, last, "the mark stood still as the lane moved");
        last = ride.target;
    }
}

/// The stud is picked at the second the batch was born — a selection resets both
/// clocks — and no later clock re-picks it: when the receiving scene's clock jumps
/// (the song's playhead after a loop, a seek, a pause) the mark keeps its stud and
/// only walks with it.
#[test]
fn a_jumped_clock_keeps_the_mark_on_the_stud_it_picked_at_the_commit() {
    let saved = anchors()[3];
    let mut model = committed(saved);
    model.advance(1.);
    let (side, index) = reflector::nearest(saved.point, 0.);
    for clock in [0.01, 1., 25.] {
        assert_eq!(
            received(&model, clock).at,
            exit::marker(side, index, clock).centre(),
            "clock {clock} re-picked the stud instead of walking the one picked"
        );
    }
}

/// A mark eases from where it was saved onto its stud along `u²(3 − 2u)`: it is
/// where it was saved at the switch, half way at half the arrival and on the stud
/// at the arrival, and its tangent starts where the source's geometry ran and ends
/// along the lane.
#[test]
fn a_mark_eases_from_where_it_was_saved_onto_its_stud() {
    let saved = anchors()[2];
    let mut model = committed(saved);
    let start = received(&model, 0.);
    assert_eq!(
        start.at,
        place(saved.point),
        "the mark left the art its own way"
    );
    assert_eq!(
        start.tangent, saved.tangent,
        "the tangent was turned too early"
    );
    assert!(!start.behind, "the road draws its residue over its own art");

    model.advance(0.4);
    let half = received(&model, 0.4);
    let half_way = reflector::ride(saved.point, 0., 0.4);
    assert!((half.at.x - (start.at.x + half_way.target.x) / 2.).abs() < 1e-2);
    assert!((half.at.y - (start.at.y + half_way.target.y) / 2.).abs() < 1e-2);

    model.advance(0.4);
    let arrived = received(&model, 0.8);
    let landed = reflector::ride(saved.point, 0., 0.8);
    assert!(
        (arrived.at.x - landed.target.x).abs() < 1e-2,
        "the mark has not arrived"
    );
    assert!(
        (arrived.at.y - landed.target.y).abs() < 1e-2,
        "the mark has not arrived"
    );
    assert!(
        receipt::shortest(arrived.tangent - landed.tangent).abs() < 0.05,
        "the tangent never reached the lane's own"
    );
}
