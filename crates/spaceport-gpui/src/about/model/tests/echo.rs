//! Bounce Test's floor echoes: the crossing a saved point quantizes to, the ray's
//! direction the echo carries, and the arrival that brings it down onto the floor.

use super::*;
use crate::about::Scene;
use crate::about::model::{echo, receipt};
use crate::about::render::bounce;
use crate::about::render::vector::Pos;

/// The points a switch out of Deep Packet carries: one on the floor, one above the
/// horizon and one off the fan's own left edge, so the floor's bounds are held and
/// not assumed.
fn anchors() -> Vec<Sample> {
    [
        (0.5, 0.78, 0),
        (0.15, 0.9, 1),
        (0.86, 0.4, 2),
        (0.02, 0.99, 3),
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

/// A model that carried `saved` out of Deep Packet into Bounce Test.
fn committed(saved: Sample) -> Model {
    let mut model = generative();
    model.advance(0.5);
    model.present(&[saved]);
    model.leave(Scene::DeepPacket);
    model
}

/// The one receipt a model carrying the one saved point draws on Bounce Test.
fn received(model: &Model, clock: f32) -> Receipt {
    model
        .receipts(Scene::BounceTest, clock)
        .iter()
        .next()
        .copied()
        .expect("the switch carried a receipt")
}

/// A mark echoes at the crossing of the floor row nearest its own height and the
/// floor ray nearest its own column on that row: read through the scene's own
/// evaluators, the row and the ray are the nearest of the 17 and the 33, and the
/// crossing stands inside both the floor's depth and the fan of its rays.
#[test]
fn a_mark_echoes_at_the_nearest_floor_crossing() {
    for saved in anchors() {
        let placed = receipt::saved(saved.point);
        let row = echo::row(saved.point);
        assert!(
            row < bounce::FLOOR_ROWS,
            "the mark picked a row past the 17"
        );
        let down = bounce::floor_row(row);
        for other in 0..bounce::FLOOR_ROWS {
            assert!(
                (bounce::floor_row(other) - placed.y).abs() >= (down - placed.y).abs() - 1e-4,
                "row {other} stands nearer the point's own height"
            );
        }
        let ray = echo::ray(saved.point, down);
        assert!(
            ray.abs() <= bounce::RAYS,
            "the mark picked a ray off the fan"
        );
        let landed = echo::ride(saved.point, 0., 0.).target;
        assert_eq!(
            landed,
            Pos {
                x: bounce::ray_x(ray, down),
                y: down
            }
        );
        for other in -bounce::RAYS..=bounce::RAYS {
            assert!(
                (bounce::ray_x(other, down) - placed.x).abs() >= (landed.x - placed.x).abs() - 1e-4,
                "ray {other} stands nearer the point's own column"
            );
        }
        assert!(
            (bounce::RAY_TOP..=bounce::RAY_FOOT).contains(&landed.y)
                && (bounce::ray_x(-bounce::RAYS, landed.y)..=bounce::ray_x(bounce::RAYS, landed.y))
                    .contains(&landed.x),
            "the mark at ({}, {}) is off the floor",
            landed.x,
            landed.y
        );
    }
}

/// The floor stands still while the balls fly over it, so the crossing a mark
/// picked at the commit is the one it echoes on at every clock, and the direction
/// it carries is the ray's own.
#[test]
fn a_mark_echoes_on_one_crossing_as_the_balls_fly() {
    let saved = anchors()[0];
    let first = echo::ride(saved.point, 0., 0.);
    for clock in [0.01, 1., 25.] {
        let ride = echo::ride(saved.point, 0., clock);
        assert_eq!(
            ride.target, first.target,
            "clock {clock} moved the echo off its crossing"
        );
        assert_eq!(ride.tangent, first.tangent, "clock {clock} turned the echo");
    }
    let ray = echo::ray(saved.point, first.target.y);
    let along = (bounce::RAY_FOOT - bounce::RAY_TOP)
        .atan2(bounce::ray_x(ray, bounce::RAY_FOOT) - bounce::ray_x(ray, bounce::RAY_TOP));
    assert!(
        receipt::shortest(first.tangent - along).abs() < 1e-4,
        "the echo does not carry the ray's own direction"
    );
}

/// A mark leaves where it was saved, eases down onto its crossing along
/// `u²(3 − 2u)` and turns onto the floor ray's direction by the arrival.
#[test]
fn a_mark_eases_from_where_it_was_saved_onto_its_crossing() {
    let saved = anchors()[2];
    let mut model = committed(saved);
    let start = received(&model, 0.);
    assert_eq!(
        start.at,
        receipt::saved(saved.point),
        "the mark left the art its own way"
    );
    assert_eq!(
        start.tangent, saved.tangent,
        "the tangent was turned too early"
    );
    assert!(!start.behind, "Bounce Test draws its echoes over its floor");

    model.advance(0.8);
    let arrived = received(&model, 0.8);
    let landed = echo::ride(saved.point, 0., 0.8);
    assert!(
        (arrived.at.x - landed.target.x).abs() < 1e-2
            && (arrived.at.y - landed.target.y).abs() < 1e-2,
        "the mark has not arrived at ({}, {})",
        landed.target.x,
        landed.target.y
    );
    assert!(
        receipt::shortest(arrived.tangent - landed.tangent).abs() < 0.05,
        "the tangent never reached the ray's own direction"
    );
}
