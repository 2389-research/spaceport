//! Deep Packet's branch roots: the late-fibre sample a saved point quantizes to,
//! the wire's own direction the mark carries, and the arrival that brings it there.

use super::*;
use crate::about::Scene;
use crate::about::model::{branch, receipt, root};
use crate::about::render::packet;
use crate::about::render::vector::Pos;

/// The points a switch out of another scene carries into Deep Packet: one over the
/// late fibres of each side of the nameplate and one in the shutter's opening, so
/// the march is exercised across the fan.
fn anchors() -> Vec<Sample> {
    [
        (0.55, 0.45, 0),
        (0.45, 0.3, 1),
        (0.72, 0.62, 2),
        (0.5, 0.85, 3),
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

/// The one receipt a model carrying the one saved point draws on Deep Packet.
fn received(model: &Model, clock: f32) -> Receipt {
    model
        .receipts(Scene::DeepPacket, clock)
        .iter()
        .next()
        .copied()
        .expect("the switch carried a receipt")
}

/// A model that carried `saved` into Deep Packet from Outer Track — the scene the
/// reader leaves for it, since an open starts on Deep Packet itself.
fn committed(saved: Sample) -> Model {
    let mut model = generative();
    model.advance(0.5);
    model.present(&[saved]);
    model.leave(Scene::OuterTrack);
    model
}

/// A mark anchors to the nearest sample of the four bundles' late fibres: the
/// bundle and route parameter it picked are inside the late stretch, and no sample
/// of the march stands nearer the point it was saved at.
#[test]
fn a_mark_anchors_to_the_nearest_late_fibre_sample() {
    let (first, last) = branch::LATE;
    for saved in anchors() {
        let placed = receipt::saved(saved.point);
        let (channel, f) = root::near(saved.point, 0.);
        assert!(
            channel < usize::from(branch::BUNDLES),
            "the mark picked a bundle past the four"
        );
        assert!(
            (first..=last).contains(&f),
            "the mark anchored at {f}, off the late stretch"
        );
        let there = packet::trace(f, channel, 0., 0.);
        let near = (there.x - placed.x).hypot(there.y - placed.y);
        for other in 0..usize::from(branch::BUNDLES) {
            for step in 0..=48 {
                let g = first + (last - first) * step as f32 / 48.;
                let at = packet::trace(g, other, 0., 0.);
                let apart = (at.x - placed.x).hypot(at.y - placed.y);
                assert!(
                    apart >= near - 1e-3,
                    "bundle {other} at {g} stands nearer the point than {channel} at {f}"
                );
            }
        }
        assert_eq!(
            root::ride(saved.point, 0., 0.).target,
            Pos {
                x: there.x,
                y: there.y
            },
            "the mark does not anchor on the sample it picked"
        );
    }
}

/// The root keeps the sample it picked as the routes move — the pick is made at the
/// second the batch was born and the place is that sample read again at the clock
/// now — and the direction it carries is the wire's own, read off the route itself.
#[test]
fn a_mark_keeps_its_root_as_the_routes_move() {
    let saved = anchors()[2];
    let picked = root::near(saved.point, 0.);
    for clock in [0.01, 1., 25.] {
        let ride = root::ride(saved.point, 0., clock);
        let there = packet::trace(picked.1, picked.0, 0., clock);
        assert_eq!(
            ride.target,
            Pos {
                x: there.x,
                y: there.y
            },
            "clock {clock} put the root off its fibre"
        );
        let ahead = packet::trace(picked.1 + 0.02, picked.0, 0., clock);
        let along = (ahead.y - there.y).atan2(ahead.x - there.x);
        assert!(
            receipt::shortest(ride.tangent - along).abs() < 1e-4,
            "clock {clock} turned the root off the wire's own direction"
        );
    }
}

/// A mark leaves where it was saved, eases onto its fibre along `u²(3 − 2u)` and
/// turns onto the wire's own direction by the arrival.
#[test]
fn a_mark_eases_from_where_it_was_saved_onto_its_root() {
    let saved = anchors()[1];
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
    assert!(
        !start.behind,
        "Deep Packet draws its roots over its own fibres"
    );

    model.advance(0.8);
    let arrived = received(&model, 0.8);
    let landed = root::ride(saved.point, 0., 0.8);
    assert!(
        (arrived.at.x - landed.target.x).abs() < 1e-2
            && (arrived.at.y - landed.target.y).abs() < 1e-2,
        "the mark has not arrived at ({}, {})",
        landed.target.x,
        landed.target.y
    );
    assert!(
        receipt::shortest(arrived.tangent - landed.tangent).abs() < 0.05,
        "the tangent never reached the wire's own direction"
    );
}

/// The routes ripple with the clock, so the nearest sample a mark would pick at the
/// clock now is not always the one it picked at the commit: a mark is held to the
/// sample it picked at the commit and read there, not re-picked as the routes move.
#[test]
fn a_mark_holds_the_root_it_picked_at_the_commit_when_the_clock_would_pick_another() {
    let mut witness = None;
    'search: for across in 0..48 {
        for down in 0..24 {
            let at = Point {
                x: 0.04 + 0.02 * across as f32,
                y: 0.2 + 0.025 * down as f32,
            };
            let born = root::near(at, 0.);
            for clock in [1., 3., 7., 13., 25.] {
                if root::near(at, clock) != born {
                    witness = Some((at, clock, born));
                    break 'search;
                }
            }
        }
    }
    let (at, clock, born) = witness.expect("the routes never moved a pick in the whole grid");
    let other = root::near(at, clock);
    let held = packet::trace(born.1, born.0, 0., clock);
    let missed = packet::trace(other.1, other.0, 0., clock);
    assert!(
        (missed.x - held.x).hypot(missed.y - held.y) > 1e-3,
        "the clock's own pick stands where the commit's pick does"
    );
    assert_eq!(
        root::ride(at, 0., clock).target,
        Pos {
            x: held.x,
            y: held.y
        },
        "the mark was re-picked at the clock instead of held to the one it picked"
    );
}
