//! Hypercage's figure as the review app measures it: the same instant always
//! draws the same frame, the cage keeps to the gap the rows leave, a gap too
//! short for it keeps only the floor, and its peaks stay on the handoff's.

use super::super::{StageKind, frame};
use super::*;
use crate::ambient::draw::{Draw, Part};
use crate::ambient::stage::stage;
use crate::ambient::{FLOOR, LOOP, MAX_ALPHA};

/// The study's index in the review app's order.
const STUDY: usize = 7;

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
fn the_cage_turns_and_the_control_turns_the_fourth_axis() {
    let panel = frame(STUDY, 240., 640., 0., &[], 0.5, false);
    for t in [3., 6.9] {
        assert_ne!(panel, frame(STUDY, 240., 640., t, &[], 0.5, false));
    }
    for control in [0., 1.] {
        assert_ne!(panel, frame(STUDY, 240., 640., 0., &[], control, false));
    }
}

/// The projection is a cage at every phase: sixteen vertices, each its own
/// point and each in front of the camera, so no corner of the fourth axis' cell
/// falls on another.
#[test]
fn the_projection_gives_sixteen_vertices_of_their_own() {
    for q in [0., 1.7, 4.4] {
        for m in [-1., 1.] {
            let nodes: Vec<[f32; 3]> = (0..VERTICES).map(|j| project(j, q, m)).collect();
            for (j, node) in nodes.iter().enumerate() {
                assert!(node.iter().all(|v| v.is_finite()), "{q} {m} {node:?}");
                // The camera's own distance: the vertices sit in front of it.
                assert!(node[2] > 10., "{q} {m} {j}: {node:?}");
                for other in &nodes[j + 1..] {
                    let gap = (node[0] - other[0]).abs() + (node[1] - other[1]).abs();
                    assert!(gap > 1., "{q} {m} {j}: {node:?} against {other:?}");
                }
            }
        }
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

/// The whole matrix the review app counted, which takes a moment: run it with
/// `--ignored` when the cage's shape changes.
#[test]
#[ignore = "1920 frames of the cage; run it when the figure changes"]
fn the_peaks_stay_within_the_handoffs_own_counts() {
    // `counts.json` in the handoff, at the neutral setting: the most this
    // study draws in any of the review app's frames.
    const PEAK_COMMANDS: usize = 784;
    const QUADS: usize = 459;
    const PATHS: usize = 325;
    const POINTS: usize = 2777;

    let (mut peak, mut quads, mut paths, mut points) = (0, 0, 0, 0);
    for (w, h) in SIZES {
        for bands in occupancies(h) {
            for k in 0..96 {
                let frame = frame(STUDY, w, h, k as f32 / 8., &bands, 0.5, false);
                let (mut drawn, mut vertices) = (0, 0);
                for draw in &frame.draws {
                    if let Draw::Path { points, .. } = draw {
                        drawn += 1;
                        vertices += points.len();
                    }
                }
                peak = peak.max(frame.draws.len());
                quads = quads.max(frame.draws.len() - drawn);
                paths = paths.max(drawn);
                points = points.max(vertices);
            }
        }
    }
    let near = |found: usize, handoff: usize| {
        assert!(
            (found as f32 - handoff as f32).abs() <= handoff as f32 * 0.02,
            "{found} against the handoff's {handoff}"
        );
    };
    near(peak, PEAK_COMMANDS);
    near(quads, QUADS);
    near(paths, PATHS);
    near(points, POINTS);
}
