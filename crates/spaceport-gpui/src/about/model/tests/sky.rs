//! Sprite Rider's distant air traffic: the band a mark is held in, the pace it
//! drifts at, the wrap across the stage and the arrival that turns it onto its
//! heading.

use super::*;
use crate::about::Scene;
use crate::about::model::{receipt, sky};
use crate::about::render::{sprite, vector as raster};

/// The points a switch out of Deep Packet carries: one in the open sky, one on the
/// skyline and one below the frame's own sky, so the band is held and not assumed.
fn anchors() -> Vec<Sample> {
    [(0.12, 0.08, 0), (0.5, 0.5, 1), (0.9, 0.95, 2)]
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

/// The one receipt a model carrying the one saved point draws on Sprite Rider.
fn received(model: &Model, clock: f32) -> Receipt {
    model
        .receipts(Scene::SpriteRider, clock)
        .iter()
        .next()
        .copied()
        .expect("the switch carried a receipt")
}

/// A model that carried `saved` out of Deep Packet into Sprite Rider.
fn committed(saved: Sample) -> Model {
    let mut model = generative();
    model.advance(0.5);
    model.present(&[saved]);
    model.leave(Scene::DeepPacket);
    model
}

/// Every mark flies in the sky above the skyline: inside the stage's width and no
/// lower than the highest roof the far row can stand at, at every clock.
#[test]
fn a_mark_flies_in_the_sky_above_the_skyline() {
    for clock in [0., 1.3, 4.7, 25.] {
        for saved in anchors() {
            let landed = sky::ride(saved.point, 0., clock).target;
            assert_eq!(
                landed.y,
                receipt::saved(saved.point)
                    .y
                    .clamp(sky::SKY_TOP, sprite::SKY_FLOOR),
                "the mark left the sky band"
            );
            assert!(
                landed.y >= sky::SKY_TOP && landed.y <= sprite::SKY_FLOOR,
                "the mark at ({}, {}) is not in the sky",
                landed.x,
                landed.y
            );
            assert!(
                (0. ..raster::UNITS_WIDTH).contains(&landed.x),
                "the mark at {} is off the stage",
                landed.x
            );
            assert!(
                landed.y < 336.,
                "the mark at {} stands as low as a roof",
                landed.y
            );
        }
    }
}

/// The traffic crosses the stage leftward at the far row's own pace and wraps: a
/// mark moves one `DRIFT` a second along its column, a mark that reaches the left
/// edge comes back at the right, and the heading it carries is a half turn.
#[test]
fn the_traffic_drifts_leftward_and_wraps_the_stage() {
    let saved = anchors()[0];
    let start = sky::ride(saved.point, 0., 0.).target;
    let later = sky::ride(saved.point, 0., 1.).target;
    assert!(
        (start.x - later.x - sprite::DRIFT).abs() < 1e-2,
        "the mark drifted {} units in a second, not {}",
        start.x - later.x,
        sprite::DRIFT
    );
    assert_eq!(
        sky::ride(saved.point, 0., 0.).tangent,
        core::f32::consts::PI,
        "the mark does not fly the way the far row scrolls"
    );
    // A mark a second's drift in from the left edge comes back at the right.
    let wrap = Point {
        x: (sprite::DRIFT * 0.5) / raster::UNITS_WIDTH,
        y: 0.3,
    };
    let before = sky::ride(wrap, 0., 0.).target;
    let after = sky::ride(wrap, 0., 1.).target;
    assert!(
        before.x < sprite::DRIFT && after.x > raster::UNITS_WIDTH - sprite::DRIFT,
        "the mark at {} came back to {} and did not wrap",
        before.x,
        after.x
    );
    assert!((before.y - after.y).abs() < 1e-3, "the mark changed height");
}

/// A mark leaves where it was saved, eases into the sky along `u²(3 − 2u)` and
/// turns onto the traffic's heading by the arrival, whatever clock the scene's own
/// playhead has jumped to.
#[test]
fn a_mark_eases_into_the_sky_from_where_it_was_saved() {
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
    assert!(!start.behind, "Sprite Rider draws its traffic over its sky");

    model.advance(0.8);
    let arrived = received(&model, 0.8);
    let landed = sky::ride(saved.point, 0., 0.8);
    assert!(
        (arrived.at.x - landed.target.x).abs() < 1e-2
            && (arrived.at.y - landed.target.y).abs() < 1e-2,
        "the mark has not arrived at ({}, {})",
        landed.target.x,
        landed.target.y
    );
    assert!(
        receipt::shortest(arrived.tangent - landed.tangent).abs() < 0.05,
        "the tangent never reached the traffic's own heading"
    );

    // Every later clock only moves the mark it already picked: the place it flies
    // to is the same expression read at that clock, not another mark.
    for clock in [0.81, 1., 25.] {
        let stamp = received(&model, clock);
        let flying = sky::ride(saved.point, 0., clock).target;
        assert_eq!(
            stamp.at, flying,
            "clock {clock} put the mark somewhere the ride does not"
        );
    }
}

/// The heading a mark carries is a fixed direction and not the saved tangent: the
/// same saved point, turned any way at all, flies the same way.
#[test]
fn the_traffic_flies_one_way_whatever_its_point_was_saved_facing() {
    let heading = sky::ride(anchors()[0].point, 0., 0.).tangent;
    for turn in [0., 0.7, 2., 4.5] {
        let saved = Sample {
            tangent: turn,
            ..anchors()[0]
        };
        assert_eq!(
            sky::ride(saved.point, 0., 0.).tangent,
            heading,
            "a mark saved at {turn} flies another way"
        );
    }
}
