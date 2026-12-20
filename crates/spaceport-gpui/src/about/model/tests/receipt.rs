//! The one worked transition on the model's own output: which pairs draw, in what
//! order the points arrive, how bright each batch is drawn, and the tangent that
//! turns from the wire a point was saved from onto the ring it now orbits.

use super::*;
use crate::about::Scene;
use crate::about::model::{orbit, receipt, residue};
use crate::about::render::{math, outer};

/// The four points `spec/geometry.json` probes, as the Deep Packet tips a switch
/// would carry, in the order the kit lists them.
fn anchors() -> Vec<Sample> {
    [
        (0., 0., 0),
        (0.15, 15. / 22., 1),
        (0.25, 16. / 22., 2),
        (0.8, 17. / 22., 3),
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

/// A model that has run long enough to commit, carrying `geometry` out of Deep
/// Packet into Outer Track.
fn committed(geometry: &[Sample]) -> Model {
    let mut model = generative();
    model.advance(0.5);
    model.present(geometry);
    model.leave(Scene::DeepPacket);
    model
}

/// Only the worked pair draws: Deep Packet's tips land on Outer Track's rings, and
/// no other switch carries anything into a drawing at all — the other eight
/// receivers are the change that extends this one.
#[test]
fn only_the_worked_pair_draws() {
    let geometry = anchors();
    let model = committed(&geometry);
    assert_eq!(
        model.receipts(Scene::OuterTrack).iter().count(),
        geometry.len()
    );
    for scene in Scene::ALL {
        if scene == Scene::OuterTrack {
            continue;
        }
        assert!(
            model.receipts(scene).is_empty(),
            "{scene:?} drew residue it has no paragraph for"
        );
    }
    for scene in Scene::ALL {
        let mut other = generative();
        other.advance(0.5);
        other.present(&geometry);
        other.leave(scene);
        assert_eq!(
            other.receipts(Scene::OuterTrack).is_empty(),
            scene != Scene::DeepPacket,
            "{scene:?} carried residue into Outer Track"
        );
    }
}

/// The points arrive in the order the batch took them, each at the place its orbit
/// has reached at the batch's age and at the opacity the batch is drawn at.
#[test]
fn the_points_arrive_in_their_batches_own_order() {
    let geometry = anchors();
    let model = committed(&geometry);
    let receipts: Vec<_> = model.receipts(Scene::OuterTrack).iter().copied().collect();
    assert_eq!(receipts.len(), geometry.len());
    for (saved, receipt) in geometry.iter().zip(&receipts) {
        let landed = orbit::orbit(saved.point, saved.channel, 0.);
        assert_eq!(
            receipt.at, landed.position,
            "the point has not started to travel"
        );
        assert_eq!(receipt.opacity, residue::fade(0, 0.), "the newest peak");
    }
    let behind = receipts.iter().filter(|receipt| receipt.behind).count();
    assert!(
        behind > 0 && behind < receipts.len(),
        "the globe hid {behind} of {} points, which is not a split",
        receipts.len()
    );
}

/// The tangent starts where the point was saved — the direction the Deep Packet
/// wire ran — and turns onto the ring's own by the shortest angle, so it is never
/// more than half a turn from where it started and lands where the ring runs at
/// the end of the arrival.
#[test]
fn the_tangent_turns_onto_the_ring_the_short_way() {
    let saved = Sample {
        channel: 0,
        feature: 0,
        point: Point { x: 0.15, y: 0.68 },
        tangent: 3.,
    };
    let mut model = generative();
    model.advance(0.5);
    model.present(&[saved]);
    model.leave(Scene::DeepPacket);
    let at = |model: &Model| {
        model
            .receipts(Scene::OuterTrack)
            .iter()
            .next()
            .copied()
            .expect("a receipt")
    };
    assert_eq!(at(&model).tangent, saved.tangent, "age zero");
    let mut ahead = model.clone();
    let mut left = f32::INFINITY;
    for step in 1..=5 {
        ahead.advance(0.2);
        let age = 0.2 * f64::from(step);
        let tangent = at(&ahead).tangent;
        let landed = orbit::orbit(saved.point, saved.channel, age);
        let rem = shortest(ring(&landed) - tangent);
        assert!(
            rem.abs() <= left + 1e-3,
            "step {step} turned away from the ring: {} then {}",
            left,
            rem.abs()
        );
        left = rem.abs();
        if age >= 0.8 {
            assert!(
                rem.abs() < 0.05,
                "the tangent never reached the ring at {age} s: {tangent} against {}",
                ring(&landed)
            );
        }
    }
    let tangent = at(&ahead).tangent;
    assert!(
        shortest(saved.tangent - tangent).abs() <= core::f32::consts::PI + 1e-3,
        "the tangent went the long way round"
    );
}

/// The direction the ring runs where `landed` sits, read off the scene's own
/// projection rather than off a second expression of it.
fn ring(landed: &orbit::Orbit) -> f32 {
    let behind = outer::ring_point(outer::CENTRE, landed.major, landed.angle - 0.001);
    let ahead = outer::ring_point(outer::CENTRE, landed.major, landed.angle + 0.001);
    (ahead.y - behind.y).atan2(ahead.x - behind.x)
}

/// `delta` folded into one turn either side of zero: how far round the short way.
fn shortest(delta: f32) -> f32 {
    delta - math::TAU * ((delta + math::TAU / 2.) / math::TAU).floor()
}

/// Three batches of sixty-four points each are the most a frame draws, and the
/// list holds all of them: the bound is the model's own, not the drawing's.
#[test]
fn a_frame_draws_every_point_of_every_batch() {
    let mut model = generative();
    for scene in [Scene::DeepPacket, Scene::DeepPacket, Scene::DeepPacket] {
        model.advance(0.5);
        model.present(&(0..200).map(point_at).collect::<Vec<_>>());
        model.leave(scene);
    }
    let drawn = model.receipts(Scene::OuterTrack).iter().count();
    assert_eq!(drawn, receipt::MOST);
    assert_eq!(receipt::MOST, residue::POINTS * residue::BATCHES);
}

/// A baseline open draws no residue at all, whatever it carries: the model it does
/// not run places nothing.
#[test]
fn the_baseline_draws_no_residue() {
    let model = Model::new(Mode::Baseline, false);
    assert!(model.receipts(Scene::OuterTrack).is_empty());
}
