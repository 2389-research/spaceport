//! Sea of RAM's survey stakes: the profile a saved point quantizes to, the bank
//! the mark is constrained to, and the arrival that brings it there.

use super::*;
use crate::about::Scene;
use crate::about::model::{receipt, stake};
use crate::about::render::sea;
use crate::about::render::vector::Pos;

/// The points a switch out of Deep Packet carries, spread over the art with a
/// direction of their own — the kit's own anchors, one in the open channel and one
/// past the valley's own reach.
fn anchors() -> Vec<Sample> {
    [
        (0.1, 0.2, 0),
        (0.15, 15. / 22., 1),
        (0.5, 0.55, 2),
        (0.5, 0.4, 3),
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

/// The art's own place of a saved point, in the units the valley is drawn in.
fn place(at: Point) -> Pos {
    receipt::saved(at)
}

/// The one receipt a model carrying the one saved point draws on Sea of RAM.
fn received(model: &Model, clock: f32) -> Receipt {
    model
        .receipts(Scene::SeaOfRam, clock)
        .iter()
        .next()
        .copied()
        .expect("the switch carried a receipt")
}

/// A model that carried `saved` out of Deep Packet into Sea of RAM.
fn committed(saved: Sample) -> Model {
    let mut model = generative();
    model.advance(0.5);
    model.present(&[saved]);
    model.leave(Scene::DeepPacket);
    model
}

/// A mark stands on the profile whose own row its height is nearest, and it stands
/// on the bank rather than in the river: read through the scene's own evaluator, the
/// mark is a point of one of the valley's silhouettes, clear of the open channel and
/// inside the ground the valley is drawn over.
#[test]
fn a_mark_stands_on_the_bank_of_the_profile_it_quantized_to() {
    for clock in [0., 1.3, 4.7] {
        for saved in anchors() {
            let index = stake::nearest(saved.point, clock);
            assert!(index < sea::PROFILES, "a mark picked a profile past the 46");
            let landed = stake::ride(saved.point, clock, clock).target;
            let reach = sea::reach(place(saved.point).y).clamp(0., 1.);
            let near = (sea::profile_of(index, clock) - reach).abs();
            for other in 0..sea::PROFILES {
                assert!(
                    (sea::profile_of(other, clock) - reach).abs() >= near - 1e-4,
                    "profile {other} stands nearer the point's own row"
                );
            }
            let f = sea::profile_of(index, clock);
            assert_eq!(
                landed,
                sea::profile(f, landed.x, clock).at,
                "the mark does not stand on the profile it quantized to"
            );
            let middle = sea::river_center(f, clock);
            let across = (landed.x - middle).abs();
            assert!(
                across >= sea::channel(f) - 1e-2,
                "the mark stands in the open channel"
            );
            assert!(
                across <= sea::SHOAL + 1e-2,
                "the mark stands past the valley's own reach"
            );
            assert!(
                (sea::PROFILE_LEFT..=sea::PROFILE_RIGHT).contains(&landed.x),
                "the mark stands outside the frame"
            );
        }
    }
}

/// The mark keeps its profile as the valley marches: the one it quantized to is the
/// same on every frame, and the place it stands at is that profile's own at the
/// scene's clock now, so it walks down the bank instead of standing still beside it.
#[test]
fn a_mark_walks_down_the_bank_with_the_profile_it_picked() {
    let saved = anchors()[4];
    let born = 0.;
    let picked = stake::nearest(saved.point, born);
    let mut last = stake::ride(saved.point, born, 0.).target;
    let mut moved = 0;
    for step in 1..=6 {
        let clock = 0.4 * step as f32;
        assert_eq!(
            stake::nearest(saved.point, born),
            picked,
            "the mark changed profile with the clock"
        );
        let ride = stake::ride(saved.point, born, clock);
        assert_eq!(
            ride.target,
            sea::profile(sea::profile_of(picked, clock), ride.target.x, clock).at
        );
        if ride.target != last {
            moved += 1;
        }
        last = ride.target;
    }
    assert!(moved > 0, "the mark stood still as the valley marched");
}

/// The profile is picked at the second the batch was born — a selection resets both
/// clocks — and no later clock re-picks it: when the receiving scene's clock jumps
/// the mark keeps its profile and only walks with it.
#[test]
fn a_jumped_clock_keeps_the_mark_on_the_profile_it_picked_at_the_commit() {
    let saved = anchors()[4];
    let mut model = committed(saved);
    model.advance(1.);
    let index = stake::nearest(saved.point, 0.);
    for clock in [0.01, 1., 25.] {
        let stamp = received(&model, clock);
        let landed = stake::ride(saved.point, 0., clock);
        assert_eq!(
            stamp.at, landed.target,
            "clock {clock} re-picked the profile instead of walking the one picked"
        );
        assert_eq!(
            stake::nearest(saved.point, 0.),
            index,
            "clock {clock} moved the mark to another profile"
        );
    }
}

/// A mark eases from where it was saved onto its stake along `u²(3 − 2u)`: it is
/// where it was saved at the switch, half way at half the arrival and on the bank at
/// the arrival, and its tangent starts where the source's geometry ran and ends
/// along the bank's own surface.
#[test]
fn a_mark_eases_from_where_it_was_saved_onto_its_stake() {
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
    assert!(
        !start.behind,
        "the valley draws its residue over its own art"
    );

    model.advance(0.4);
    let half = received(&model, 0.4);
    let half_way = stake::ride(saved.point, 0., 0.4);
    assert!((half.at.x - (start.at.x + half_way.target.x) / 2.).abs() < 1e-2);
    assert!((half.at.y - (start.at.y + half_way.target.y) / 2.).abs() < 1e-2);

    model.advance(0.4);
    let arrived = received(&model, 0.8);
    let landed = stake::ride(saved.point, 0., 0.8);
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
        "the tangent never reached the bank's own"
    );
}

/// A mark that arrives in the open channel is pushed out to the nearer bank rather
/// than left standing in the river the valley keeps quiet, and one that arrives past
/// the valley's reach is drawn back onto it.
#[test]
fn a_mark_in_the_water_or_past_the_valley_stands_on_the_bank() {
    let clock = 0.;
    for (x, y) in [(0.5, 0.5), (0.5, 0.3), (0., 0.6), (1., 0.6)] {
        let saved = Point { x, y };
        let landed = stake::ride(saved, clock, clock).target;
        let f = sea::profile_of(stake::nearest(saved, clock), clock);
        let across = (landed.x - sea::river_center(f, clock)).abs();
        assert!(
            across >= sea::channel(f) - 1e-2,
            "the mark at ({x}, {y}) stands in the open channel"
        );
        assert!(
            (sea::PROFILE_LEFT..=sea::PROFILE_RIGHT).contains(&landed.x),
            "the mark at ({x}, {y}) stands outside the frame"
        );
        assert!(
            landed.y <= sea::ground(f) + 1e-2,
            "the mark at ({x}, {y}) stands under the ground it is surveyed from"
        );
    }
}
