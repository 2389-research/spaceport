//! Burn Rate's spark origins: where an incoming anchor is drawn onto the band the
//! scene's own sparks launch in, the direction it carries, and the arrival that
//! brings it there.

use super::*;
use crate::about::Scene;
use crate::about::model::{receipt, spark};
use crate::about::render::burn;
use crate::about::render::vector::Pos;

/// The points a switch out of Deep Packet carries: one at each corner of the art
/// and one in its middle, so the whole band is exercised.
fn anchors() -> Vec<Sample> {
    [(0., 0., 0), (1., 1., 1), (0.5, 0.5, 2), (0.25, 0.9, 3)]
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

/// A model that carried `saved` out of Deep Packet into Burn Rate.
fn committed(saved: Sample) -> Model {
    let mut model = generative();
    model.advance(0.5);
    model.present(&[saved]);
    model.leave(Scene::DeepPacket);
    model
}

/// The one receipt a model carrying the one saved point draws on Burn Rate.
fn received(model: &Model, clock: f32) -> Receipt {
    model
        .receipts(Scene::BurnRate, clock)
        .iter()
        .next()
        .copied()
        .expect("the switch carried a receipt")
}

/// An anchor burns inside the band the scene's own sparks launch in and between the
/// rows they climb: its saved column across the art is read across the band and its
/// saved height down the climb, so the corners of the art reach the band's own
/// corners and the middle its middle.
#[test]
fn an_anchor_is_drawn_onto_the_band_the_scene_burns_in() {
    let origin = spark::origin(Point { x: 0., y: 0. });
    assert_eq!(
        origin,
        Pos {
            x: burn::SPARK_LEFT,
            y: burn::SPARK_ORIGIN - burn::SPARK_CLIMB,
        },
        "the art's own top left is not the band's own top left"
    );
    let origin = spark::origin(Point { x: 1., y: 1. });
    assert_eq!(
        origin,
        Pos {
            x: burn::SPARK_LEFT + burn::SPARK_SPAN,
            y: burn::SPARK_ORIGIN,
        },
        "the art's own foot is not the band's own foot"
    );
    for saved in anchors() {
        let landed = spark::ride(saved.point, 0., 0.).target;
        assert!(
            (burn::SPARK_LEFT..=burn::SPARK_LEFT + burn::SPARK_SPAN).contains(&landed.x)
                && (burn::SPARK_ORIGIN - burn::SPARK_CLIMB..=burn::SPARK_ORIGIN)
                    .contains(&landed.y),
            "the anchor at ({}, {}) landed at ({}, {}) off the spark band",
            saved.point.x,
            saved.point.y,
            landed.x,
            landed.y
        );
    }
    // Two anchors apart across the art stay apart on the band: no collapse.
    let left = spark::origin(Point { x: 0.2, y: 0.5 });
    let right = spark::origin(Point { x: 0.6, y: 0.5 });
    assert!(
        (right.x - left.x - 0.4 * burn::SPARK_SPAN).abs() < 1e-3,
        "two anchors collapsed onto {} and {}",
        left.x,
        right.x
    );
}

/// The anchor keeps its place as the scene runs — the band the sparks climb through
/// stands still while the sparks themselves climb — and the direction it carries is
/// the spark's own stroke, two units right and five up.
#[test]
fn an_anchor_keeps_its_place_and_carries_the_sparks_own_stroke() {
    let saved = anchors()[2];
    let first = spark::ride(saved.point, 0., 0.);
    for clock in [0.01, 1., 25.] {
        let ride = spark::ride(saved.point, 0., clock);
        assert_eq!(ride.target, first.target, "clock {clock} moved the anchor");
        assert_eq!(
            ride.tangent, first.tangent,
            "clock {clock} turned the anchor"
        );
    }
    let along = burn::SPARK_STROKE_Y.atan2(burn::SPARK_STROKE_X);
    assert!(
        receipt::shortest(first.tangent - along).abs() < 1e-4,
        "the anchor does not carry the spark's own stroke"
    );
}

/// A mark leaves where it was saved, eases onto its place on the band along
/// `u²(3 − 2u)` and turns onto the spark's own stroke by the arrival.
#[test]
fn a_mark_eases_from_where_it_was_saved_onto_the_spark_band() {
    let saved = anchors()[3];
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
    assert!(!start.behind, "Burn Rate draws its sparks over its own art");

    model.advance(0.8);
    let arrived = received(&model, 0.8);
    let landed = spark::ride(saved.point, 0., 0.8);
    assert!(
        (arrived.at.x - landed.target.x).abs() < 1e-2
            && (arrived.at.y - landed.target.y).abs() < 1e-2,
        "the mark has not arrived at ({}, {})",
        landed.target.x,
        landed.target.y
    );
    assert!(
        receipt::shortest(arrived.tangent - landed.tangent).abs() < 0.05,
        "the tangent never reached the spark's own stroke"
    );
}
