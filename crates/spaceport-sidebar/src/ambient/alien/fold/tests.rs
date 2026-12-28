//! Fold Engine's figure as the review app measures it: it keeps to the gap the
//! rows leave, a gap too short for it keeps only the floor, and a frame keeps to
//! the layer's budget. The sheet is checked as a solid: shut it has no gap, the
//! route's two ends meet, and nothing in it jumps.

use super::super::{StageKind, frame};
use super::*;
use crate::ambient::draw::{Draw, Part};
use crate::ambient::space::dot;
use crate::ambient::stage::stage;
use crate::ambient::{FLOOR, LOOP};

/// The study's index in the review app's order.
const STUDY: usize = 2;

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

/// How far apart two stage points are.
fn apart(a: V3, b: V3) -> f32 {
    let gap = sub(a, b);
    dot(gap, gap).sqrt()
}

/// The corners of a cell, on the stage.
fn corners(cell: &Pose) -> [V3; SIDES] {
    core::array::from_fn(|k| cell.place(round(CORNER, STEP * (k as f32 + 0.5), 0.)))
}

/// The point of the design: the ends of the route are the width of the chart
/// apart while it is flat, and the same place once it is shut.
#[test]
fn folding_the_sheet_brings_the_ends_of_the_route_together() {
    let flat = Engine::at(0., 0., 0.);
    assert!(apart(flat.end(0, 0.), flat.end(1, 0.)) > 150.);
    for t in [SHUTS, 0.55, 0.69] {
        let shut = Engine::at(t, 0., 0.);
        let gap = apart(shut.end(0, 0.), shut.end(1, 0.));
        assert!(gap < 0.05, "the ends are {gap} apart at {t}");
    }
}

/// Shut, the sheet is a solid with no gap in it: every corner of every cell is
/// also a corner of two others, and every cell stands as far from the middle.
#[test]
fn the_shut_sheet_has_no_gap_in_it() {
    let shut = Engine::at(0.6, 0., 0.);
    let cells: Vec<Pose> = shut.cells.iter().flatten().copied().collect();
    for (n, cell) in cells.iter().enumerate() {
        let reach = apart(cell.place([0.; 3]), shut.middle);
        assert!((reach - 1.113_52 * SIDE).abs() < 0.05, "cell {n}: {reach}");
        for corner in corners(cell) {
            let met = cells
                .iter()
                .flat_map(corners)
                .filter(|&other| apart(corner, other) < 0.05)
                .count();
            assert_eq!(met, 3, "a corner of cell {n}");
        }
    }
}

/// No crease, no cell and no probe jumps, across the loop's seam or anywhere
/// else. The halves have changed places by then, so a cell is matched with the
/// one that stands where it did.
#[test]
fn nothing_jumps_from_one_frame_to_the_next() {
    const FRAMES: usize = 720;
    for step in 0..FRAMES {
        let now = Engine::at(step as f32 / FRAMES as f32, 0., 0.);
        let next = Engine::at(((step + 1) % FRAMES) as f32 / FRAMES as f32, 0., 0.);
        let swapped = usize::from(step + 1 == FRAMES);
        for half in 0..2 {
            for n in 0..CELLS {
                let (a, b) = (now.cells[half][n], next.cells[half ^ swapped][n]);
                let moved = apart(a.place([0.; 3]), b.place([0.; 3]));
                assert!(moved < 7., "cell {n} moved {moved} at frame {step}");
            }
        }
        let moved = apart(now.berth(), next.berth());
        assert!(moved < 9., "the probe moved {moved} at frame {step}");
    }
}

/// The review control still sets how deep the well is.
#[test]
fn the_control_deepens_the_well() {
    assert!(Engine::at(0., 1., 0.).pull > Engine::at(0., -1., 0.).pull);
}

/// A frame is rebuilt every tick, so what it may hold is bounded: the most
/// shapes and points in any panel the review app checks.
#[test]
fn a_frame_keeps_to_the_layers_budget() {
    const DRAWS: usize = 1_400;
    const POINTS: usize = 6_000;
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
