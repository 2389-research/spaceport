//! Strata's figure as the review app measures it: the same instant always draws
//! the same frame, one height field lifts both the towers and the section
//! trace, the city keeps to the gap the rows leave, a gap too short for it
//! keeps only the floor, and a frame keeps to the layer's budget. The
//! block is checked as ground: it shuts without a gap, it opens without the
//! layers running into each other, and the drill reaches what is buried.

use super::super::{StageKind, frame};
use super::*;
use crate::ambient::draw::{Draw, Part};
use crate::ambient::stage::stage;
use crate::ambient::{FLOOR, LOOP, MAX_ALPHA};

/// The study's index in the review app's order.
const STUDY: usize = 9;

/// The panels the review app checks every study in: the sidebar at its own
/// width, a little wider, short and wide, tall and narrow, and large.
const SIZES: [(f32, f32); 5] = [
    (232., 640.),
    (240., 640.),
    (320., 420.),
    (160., 900.),
    (400., 1200.),
];

/// The occupied bands each size is tried with: none, one block at the top, two
/// blocks with a gap between them, and the whole panel.
fn occupancies(h: f32) -> [Vec<(f32, f32)>; 4] {
    let mid = (0.48 * h).round();
    [
        Vec::new(),
        vec![(0., 155.)],
        vec![(0., 126.), (mid, mid + 126.)],
        vec![(0., h)],
    ]
}

#[test]
fn the_same_instant_draws_the_same_frame_and_the_loop_closes() {
    let bands = [(0., 126.), (307., 433.)];
    for t in [0., 1.25, 5.5, 11.9] {
        let once = frame(STUDY, 240., 640., t, &bands, 0.5, false);
        assert_eq!(once, frame(STUDY, 240., 640., t, &bands, 0.5, false));
        assert_eq!(once, frame(STUDY, 240., 640., t + LOOP, &bands, 0.5, false));
    }
}

#[test]
fn the_front_sweeps_and_the_control_raises_the_field() {
    let panel = frame(STUDY, 240., 640., 0., &[], 0.5, false);
    for t in [3., 6.9] {
        assert_ne!(panel, frame(STUDY, 240., 640., t, &[], 0.5, false));
    }
    for control in [0., 1.] {
        assert_ne!(panel, frame(STUDY, 240., 640., 0., &[], control, false));
    }
}

#[test]
fn every_quad_keeps_to_the_gap_and_every_vertex_stays_on_the_panel() {
    for (w, h) in SIZES {
        for bands in occupancies(h) {
            let gap = stage(STUDY, w, h, &bands, false);
            for k in 0..8 {
                let frame = frame(STUDY, w, h, k as f32, &bands, 0.5, false);
                // The first draw is the floor, which covers the whole panel by
                // design; everything after it keeps to the gap.
                for draw in frame.draws.iter().skip(1) {
                    match draw {
                        Draw::Quad {
                            x,
                            y,
                            w: wide,
                            h: high,
                            ..
                        } => {
                            assert!(*x >= 0. && *y >= gap.top, "{w}x{h} {bands:?}: {draw:?}");
                            assert!(
                                x + wide <= w + 0.001 && y + high <= gap.bottom + 0.001,
                                "{w}x{h} {bands:?}: {draw:?}"
                            );
                        }
                        Draw::Path { points, .. } => {
                            // A study may leave the panel; the painter cuts it to
                            // the clip. A vertex this far out is a broken figure,
                            // not one at the edge.
                            for (x, y) in points {
                                assert!(x.is_finite() && y.is_finite(), "{draw:?}");
                                assert!(
                                    *x > -w && *x < 2. * w && *y > -h && *y < 2. * h,
                                    "{w}x{h} {bands:?}: {draw:?}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The floor comes first over the whole panel, nothing shows more than the
/// ambient layer's ceiling, and every path carries two finite points and a
/// width: nothing downstream has to guard against a shape that cannot paint.
#[test]
fn the_floor_comes_first_and_every_mark_keeps_the_ceiling() {
    for (w, h) in SIZES {
        for bands in occupancies(h) {
            for k in (0..96).step_by(8) {
                let frame = frame(STUDY, w, h, k as f32 / 8., &bands, 0.5, false);
                let floor = Draw::Quad {
                    x: 0.,
                    y: 0.,
                    w,
                    h,
                    ink: Ink::Primary,
                    alpha: FLOOR,
                    part: Part::Floor,
                };
                assert_eq!(frame.draws.first(), Some(&floor), "{w}x{h} {bands:?}");
                for draw in &frame.draws {
                    let (alpha, width, points) = match draw {
                        Draw::Quad { alpha, .. } => (*alpha, 0., None),
                        Draw::Path {
                            alpha,
                            width,
                            points,
                            ..
                        } => (*alpha, *width, Some(points)),
                    };
                    assert!(alpha > 0. && alpha <= MAX_ALPHA, "{w}x{h}: {draw:?}");
                    if let Some(points) = points {
                        assert!(width >= 0., "{draw:?}");
                        assert!(points.len() >= 2, "{draw:?}");
                        for (x, y) in points {
                            assert!(x.is_finite() && y.is_finite(), "{draw:?}");
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn a_gap_too_short_for_a_figure_keeps_only_the_floor() {
    for room in [0., 20., 56.] {
        let bands = [(0., 640. - room - 12.)];
        let gap = stage(STUDY, 232., 640., &bands, false);
        assert_eq!(gap.room, room);
        assert_eq!(gap.kind, StageKind::Quiet);
        let frame = frame(STUDY, 232., 640., 4., &bands, 0.5, false);
        assert_eq!(
            frame.draws,
            vec![Draw::Quad {
                x: 0.,
                y: 0.,
                w: 232.,
                h: 640.,
                ink: Ink::Primary,
                alpha: FLOOR,
                part: Part::Floor,
            }]
        );
    }
}

/// Every place the ground is sampled for these checks, across it and into it.
fn places() -> impl Iterator<Item = (f32, f32)> {
    (-8..=8).flat_map(|i| (-8..=8).map(move |j| (WIDE * i as f32 / 8., DEEP * j as f32 / 8.)))
}

/// How far below the block's middle a point stands, in the block's own frame.
fn depth(ground: &Ground, p: V3) -> f32 {
    crate::ambient::space::dot(
        sub(p, ground.pose.place([0.; 3])),
        ground.pose.aim([0., 1., 0.]),
    )
}

/// Shut, each layer lies exactly on the next, and every one has some thickness
/// everywhere, whatever the gain of the relief.
#[test]
fn the_shut_block_has_no_gaps_and_no_layer_wears_through() {
    for m in [-1., 0., 1.] {
        let ground = Ground::at(0., m, 0.);
        for (x, z) in places() {
            for layer in 0..LAYERS {
                let top = ground.surface(layer, layer, x, z);
                let foot = ground.surface(layer + 1, layer, x, z);
                let thick = depth(&ground, foot) - depth(&ground, top);
                assert!(thick > 1., "layer {layer} is {thick} thick at {x},{z}");
                if layer + 1 < LAYERS {
                    assert_eq!(foot, ground.surface(layer + 1, layer + 1, x, z));
                }
            }
        }
    }
}

/// The layers never pass through each other on the way out or back, and the
/// gap over the stone is the widest once they are apart.
#[test]
fn the_layers_part_in_order_and_widest_over_the_stone() {
    let gap = |t: f32, layer: usize| {
        let ground = Ground::at(t, 0., 0.);
        ground.moved(layer + 1)[1] - ground.moved(layer)[1]
    };
    for step in 0..=120 {
        for layer in 0..LAYERS - 1 {
            assert!(gap(step as f32 / 120., layer) >= 0.);
        }
    }
    let widest = gap(0.6, LAYERS - 2);
    assert!(widest > STONE, "{widest}");
    assert!((0..LAYERS - 2).all(|layer| gap(0.6, layer) < widest));
}

/// The survey is over before the block opens, the drill goes down only once it
/// is open, and the stone lights only once the drill is down.
#[test]
fn the_dig_happens_in_order() {
    for step in 0..=240 {
        let ground = Ground::at(step as f32 / 240., 0., 0.);
        assert!(ground.sheet().is_none() || ground.open < 0.01);
        assert!(ground.bore == 0. || ground.open > 0.95);
        assert!(ground.found() < 0.5 || ground.open > 0.4);
    }
    assert!(Ground::at(0.5, 0., 0.).found() == 0.);
    assert!(Ground::at(0.62, 0., 0.).bore > 0.99 && Ground::at(0.62, 0., 0.).found() > 0.99);
}

/// The gain lifts the hill and the towers on it together.
#[test]
fn the_control_raises_the_ground_and_the_city() {
    let hill = |m: f32| {
        let ground = Ground::at(0., m, 0.);
        let level = [
            ground.pose.place([0., EDGES[0], 0.]),
            ground.surface(0, 0, 0., 0.),
        ];
        (
            depth(&ground, level[0]) - depth(&ground, level[1]),
            ground.gain,
        )
    };
    assert!(hill(1.).0 > hill(0.).0 && hill(0.).0 > hill(-1.).0);
    assert!(hill(-1.).1 > 0.4);
}

/// A frame is rebuilt every tick, so what it may hold is bounded: the most
/// shapes and points in any panel the review app checks.
#[test]
fn a_frame_keeps_to_the_layers_budget() {
    const DRAWS: usize = 1_900;
    const POINTS: usize = 7_500;
    let (mut most, mut longest) = (0, 0);
    for (w, h) in SIZES {
        for bands in occupancies(h) {
            for k in 0..96 {
                let frame = frame(STUDY, w, h, k as f32 / 8., &bands, 0.5, false);
                let points: usize = frame
                    .draws
                    .iter()
                    .map(|draw| match draw {
                        Draw::Path { points, .. } => points.len(),
                        Draw::Quad { .. } => 0,
                    })
                    .sum();
                most = most.max(frame.draws.len());
                longest = longest.max(points);
            }
        }
    }
    assert!(most <= DRAWS, "{most} draws");
    assert!(longest <= POINTS, "{longest} points");
}
