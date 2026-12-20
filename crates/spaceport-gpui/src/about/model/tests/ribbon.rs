//! Liquid Signal's rail: the middle filament a saved point quantizes to, the place
//! it rides to as the ribbon turns, and the arrival that brings it there.

use super::*;
use crate::about::Scene;
use crate::about::model::{receipt, ribbon};
use crate::about::render::liquid::{self, Sign};
use crate::about::render::math;
use crate::about::render::vector::Pos;

/// The points a switch out of Deep Packet carries: the kit's own anchors and a few
/// across the figure, each with a direction of its own.
fn anchors() -> Vec<Sample> {
    [
        (0.02, 0.2, 0),
        (0.1, 0.72, 1),
        (0.3, 0.4, 2),
        (0.5, 0.5, 3),
        (0.72, 0.62, 1),
        (0.98, 0.28, 0),
        // Past the ribbon's own reach on both ends: a mark on the art's edge still
        // rides the filament nearest it.
        (0., 0.9, 2),
        (1., 0.1, 3),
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

/// The art's own place of a saved point, in the units the ribbons are drawn in.
fn place(at: Point) -> Pos {
    receipt::saved(at)
}

/// How far apart two points of the art are.
fn apart(one: Pos, other: Pos) -> f32 {
    (one.x - other.x).hypot(one.y - other.y)
}

/// The one receipt a model carrying the one saved point draws on Liquid Signal.
fn received(model: &Model, clock: f32) -> Receipt {
    model
        .receipts(Scene::LiquidSignal, clock)
        .iter()
        .next()
        .copied()
        .expect("the switch carried a receipt")
}

/// A model that carried `saved` out of Deep Packet into Liquid Signal.
fn committed(saved: Sample) -> Model {
    let mut model = generative();
    model.advance(0.5);
    model.present(&[saved]);
    model.leave(Scene::DeepPacket);
    model
}

/// A mark rides one of the two middle filaments — the ribbon the knots already
/// travel — at the nearer of the two parameters that pass over it: the filament the
/// scene itself draws, and not a copy of it.
#[test]
fn a_mark_quantizes_to_the_nearest_center_filament() {
    for clock in [0., 1.3, 4.7] {
        for saved in anchors() {
            let (sign, u) = ribbon::nearest(saved.point, clock);
            let filament = liquid::centre(sign);
            let landed = filament.at_param(u, clock);
            assert_eq!(
                ribbon::ride(saved.point, clock, clock).target,
                landed,
                "the mark does not ride the filament it quantized to"
            );
            let here = place(saved.point);
            let reach = ((here.x - liquid::CENTRE.x) / filament.reach).clamp(-1., 1.);
            let near = apart(here, landed);
            for other in Sign::ALL {
                let other = liquid::centre(other);
                for u in [reach.acos(), math::TAU - reach.acos()] {
                    assert!(
                        apart(here, other.at_param(u, clock)) >= near - 1e-2,
                        "{sign:?} is not the nearer middle filament"
                    );
                }
            }
        }
    }
}

/// The mark keeps its parameter as the picture turns, and the place it rides to is
/// the filament's own point at the scene's clock now, so it travels the ribbon
/// rather than standing still beside it.
#[test]
fn a_mark_rides_the_filament_as_the_ribbon_turns() {
    let saved = anchors()[3];
    let born = 0.;
    let (sign, u) = ribbon::nearest(saved.point, born);
    let filament = liquid::centre(sign);
    let mut last = filament.at_param(u, 0.);
    for step in 1..=6 {
        let clock = 0.4 * step as f32;
        assert_eq!(
            ribbon::nearest(saved.point, born),
            (sign, u),
            "the mark changed filament with the clock"
        );
        let ride = ribbon::ride(saved.point, born, clock);
        assert_eq!(ride.target, filament.at_param(u, clock));
        assert_ne!(
            ride.target, last,
            "the mark stood still as the ribbon turned"
        );
        last = ride.target;
    }
}

/// A mark eases from where it was saved onto its filament along `u²(3 − 2u)`, and
/// its tangent starts where the source's geometry ran and ends on the ribbon's own.
#[test]
fn a_mark_eases_from_where_it_was_saved_onto_its_filament() {
    let saved = anchors()[1];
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
    assert!(!start.behind, "a rail draws its residue over its own art");

    model.advance(0.4);
    let half = received(&model, 0.4);
    let half_way = ribbon::ride(saved.point, 0., 0.4);
    assert!((half.at.x - (start.at.x + half_way.target.x) / 2.).abs() < 1e-2);
    assert!((half.at.y - (start.at.y + half_way.target.y) / 2.).abs() < 1e-2);

    model.advance(0.4);
    let arrived = received(&model, 0.8);
    let landed = ribbon::ride(saved.point, 0., 0.8);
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
        "the tangent never reached the ribbon's own"
    );
}
