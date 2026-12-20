//! Bad Sector's check banks: the block a saved point quantizes to, the place it
//! lands as the bank sways, and the arrival that brings it there.

use super::*;
use crate::about::Scene;
use crate::about::model::{check, receipt};
use crate::about::render::sector;
use crate::about::render::vector::Pos;

/// The points a switch out of Deep Packet carries, spread over the art with a
/// direction of their own — the kit's own anchors and a few the banks do not
/// already keep a block at.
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

/// The art's own place of a saved point, in the units the banks are drawn in.
fn place(at: Point) -> Pos {
    receipt::saved(at)
}

/// How far apart two points of the art are.
fn apart(one: Pos, other: Pos) -> f32 {
    (one.x - other.x).hypot(one.y - other.y)
}

/// The middle of the block `column` draws at `step` out from its top, which is
/// where a mark lands on it.
fn block(side: f32, column: usize, step: i32, clock: f32) -> Pos {
    sector::block_centre(sector::bank(side, column, step, clock))
}

/// The one receipt a model carrying the one saved point draws on Bad Sector.
fn received(model: &Model, clock: f32) -> Receipt {
    model
        .receipts(Scene::BadSector, clock)
        .iter()
        .next()
        .copied()
        .expect("the switch carried a receipt")
}

/// A model that carried `saved` out of Deep Packet into Bad Sector.
fn committed(saved: Sample) -> Model {
    let mut model = generative();
    model.advance(0.5);
    model.present(&[saved]);
    model.leave(Scene::DeepPacket);
    model
}

/// A mark lands on the nearest block either check bank draws, read through the
/// scene's own evaluator and its own scatter rather than through a copy of either.
#[test]
fn a_mark_quantizes_to_the_nearest_block_of_a_check_bank() {
    for born in [0., 1.3, 4.7] {
        for saved in anchors() {
            let (side, column, step) = check::nearest(saved.point, born);
            assert!(column < sector::BANKS, "a mark picked a column past the 27");
            assert!(
                sector::banked(column, step),
                "a mark landed on a block the bank leaves out"
            );
            let landed = block(side, column, step, born);
            assert_eq!(
                check::ride(saved.point, born, born).target,
                landed,
                "the mark does not land on the block it quantized to"
            );
            let here = place(saved.point);
            let near = apart(here, landed);
            for other in [-1., 1.] {
                for drawn in 0..sector::BANKS {
                    for at in sector::BANK_BLOCKS {
                        if !sector::banked(drawn, at) {
                            continue;
                        }
                        let candidate = block(other, drawn, at, born);
                        assert!(
                            apart(here, candidate) >= near - 1e-2,
                            "a block nearer than the one the mark picked"
                        );
                    }
                }
            }
        }
    }
}

/// The mark keeps its block as the bank sways: the one it quantized to is the same
/// on every frame, and the place it lands at is that block's own at the scene's
/// clock now, so it sways with the column instead of standing still beside it.
#[test]
fn a_mark_sways_with_the_column_it_landed_on() {
    let saved = anchors()[3];
    let born = 0.;
    let picked = check::nearest(saved.point, born);
    let mut last = check::ride(saved.point, born, 0.).target;
    for step in 1..=6 {
        let clock = 0.4 * step as f32;
        assert_eq!(
            check::nearest(saved.point, born),
            picked,
            "the mark changed block with the clock"
        );
        let ride = check::ride(saved.point, born, clock);
        assert_eq!(
            ride.target,
            block(picked.0, picked.1, picked.2, clock),
            "the mark left the column it landed on"
        );
        assert_ne!(ride.target, last, "the mark stood still as the bank moved");
        last = ride.target;
    }
}

/// The block is picked at the second the batch was born — a selection resets both
/// clocks — and no later clock re-picks it: when the receiving scene's clock jumps
/// the mark keeps its block and only sways with it.
#[test]
fn a_jumped_clock_keeps_the_mark_on_the_block_it_picked_at_the_commit() {
    let saved = anchors()[3];
    let mut model = committed(saved);
    model.advance(1.);
    let (side, column, step) = check::nearest(saved.point, 0.);
    for clock in [0.01, 1., 25.] {
        assert_eq!(
            received(&model, clock).at,
            block(side, column, step, clock),
            "clock {clock} re-picked the block instead of swaying the one picked"
        );
    }
}

/// A mark eases from where it was saved onto its block along `u²(3 − 2u)`: it is
/// where it was saved at the switch, half way at half the arrival and on the block
/// at the arrival, and its tangent starts where the source's geometry ran and ends
/// down the column.
#[test]
fn a_mark_eases_from_where_it_was_saved_onto_its_block() {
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
        "the banks draw their residue over their own art"
    );

    model.advance(0.4);
    let half = received(&model, 0.4);
    let half_way = check::ride(saved.point, 0., 0.4);
    assert!((half.at.x - (start.at.x + half_way.target.x) / 2.).abs() < 1e-2);
    assert!((half.at.y - (start.at.y + half_way.target.y) / 2.).abs() < 1e-2);

    model.advance(0.4);
    let arrived = received(&model, 0.8);
    let landed = check::ride(saved.point, 0., 0.8);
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
        "the tangent never reached the column's own"
    );
}
