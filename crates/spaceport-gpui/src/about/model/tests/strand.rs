//! Chrome Relay's rail: the strand a saved point quantizes to, the place it rides
//! to as the trefoil turns, and the arrival that brings it there.

use super::*;
use crate::about::Scene;
use crate::about::model::{receipt, strand};
use crate::about::render::relay;
use crate::about::render::vector::Pos;

/// The points a switch out of Deep Packet carries, spread over the art with a
/// direction of their own — the kit's own anchors and a few the trefoil does not
/// already pass through.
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

/// The art's own place of a saved point, in the units the trefoil is drawn in.
fn place(at: Point) -> Pos {
    receipt::saved(at)
}

/// How far apart two points of the art are.
fn apart(one: Pos, other: Pos) -> f32 {
    (one.x - other.x).hypot(one.y - other.y)
}

/// The one receipt a model carrying the one saved point draws on Chrome Relay.
fn received(model: &Model, clock: f32) -> Receipt {
    model
        .receipts(Scene::ChromeRelay, clock)
        .iter()
        .next()
        .copied()
        .expect("the switch carried a receipt")
}

/// A model that carried `saved` out of Deep Packet into Chrome Relay.
fn committed(saved: Sample) -> Model {
    let mut model = generative();
    model.advance(0.5);
    model.present(&[saved]);
    model.leave(Scene::DeepPacket);
    model
}

/// A mark lands on one of the trefoil's own strands: the pass whose candidate
/// point — the place the pass puts at the parameter the point's direction about
/// the face names — is the nearest of the 42, read through the scene's own
/// evaluator rather than through a copy of it.
#[test]
fn a_mark_quantizes_to_the_nearest_strand() {
    for clock in [0., 1.3, 4.7] {
        for saved in anchors() {
            let (index, u) = strand::nearest(saved.point, clock);
            assert!(index < relay::STRANDS, "a mark picked a strand past the 42");
            let landed = relay::Pass::new(index, clock).at(u);
            assert_eq!(
                strand::ride(saved.point, clock, clock).target,
                landed,
                "the mark does not ride the strand it quantized to"
            );
            let here = place(saved.point);
            let direction = (here.y - relay::CENTRE.y).atan2(here.x - relay::CENTRE.x);
            let near = apart(here, landed);
            for other in 0..relay::STRANDS {
                let pass = relay::Pass::new(other, clock);
                // A pass comes round to the point's direction twice: at `u` and
                // at `u + π` (2(u + π) + v ≡ 2u + v). Both are candidates; the
                // nearer branch of every strand must be no nearer than the one
                // the mark picked.
                let base = (direction - pass.phase()) * 0.5;
                for candidate in [pass.at(base), pass.at(base + std::f32::consts::PI)] {
                    assert!(
                        apart(here, candidate) >= near - 1e-2,
                        "strand {other} comes nearer than the one the mark picked"
                    );
                }
            }
        }
    }
}

/// The mark keeps its strand as the picture turns: the parameter it quantized to is
/// the same on every frame, and the place it rides to is that strand's own point at
/// the scene's clock now, so it travels with the trefoil instead of standing still
/// beside it.
#[test]
fn a_mark_rides_the_strand_as_the_trefoil_turns() {
    let saved = anchors()[3];
    let born = 0.;
    let (index, u) = strand::nearest(saved.point, born);
    let mut last = strand::ride(saved.point, born, 0.).target;
    for step in 1..=6 {
        let clock = 0.4 * step as f32;
        assert_eq!(
            strand::nearest(saved.point, born),
            (index, u),
            "the mark changed strand with the clock"
        );
        let ride = strand::ride(saved.point, born, clock);
        assert_eq!(ride.target, relay::Pass::new(index, clock).at(u));
        assert_ne!(
            ride.target, last,
            "the mark stood still as the trefoil turned"
        );
        last = ride.target;
    }
}

/// The strand is picked at the second the batch was born — a selection resets
/// both clocks — and no later clock re-picks it: when the receiving scene's clock
/// jumps (the song's playhead after a loop, a seek, a pause) the mark keeps its
/// strand and only turns with it.
#[test]
fn a_jumped_clock_keeps_the_mark_on_the_strand_it_picked_at_the_commit() {
    let saved = anchors()[3];
    let mut model = committed(saved);
    model.advance(1.);
    let (index, u) = strand::nearest(saved.point, 0.);
    for clock in [0.01, 1., 25.] {
        let receipt = received(&model, clock);
        assert_eq!(
            receipt.at,
            relay::Pass::new(index, clock).at(u),
            "clock {clock} re-picked the strand instead of turning the one picked"
        );
    }
}

/// A mark eases from where it was saved onto its strand along `u²(3 − 2u)`: it is
/// where it was saved at the switch, half way at half the arrival and on its strand
/// at the arrival, and its tangent starts where the source's geometry ran and ends
/// on the strand's own.
#[test]
fn a_mark_eases_from_where_it_was_saved_onto_its_strand() {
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
    assert!(!start.behind, "a rail draws its residue over its own art");

    model.advance(0.4);
    let half = received(&model, 0.4);
    let half_way = strand::ride(saved.point, 0., 0.4);
    assert!((half.at.x - (start.at.x + half_way.target.x) / 2.).abs() < 1e-2);
    assert!((half.at.y - (start.at.y + half_way.target.y) / 2.).abs() < 1e-2);

    model.advance(0.4);
    let arrived = received(&model, 0.8);
    let landed = strand::ride(saved.point, 0., 0.8);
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
        "the tangent never reached the strand's own"
    );
}
