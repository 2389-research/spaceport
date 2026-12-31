//! Xenotype's figure as the review app measures it: the wings mirror about the
//! spine, the figure keeps to the gap the rows leave, a gap too short for it
//! keeps only the floor, and a frame keeps to the layer's budget. The cut is
//! checked as geometry: nothing is lost at it, and nothing is left across it.

use super::super::{StageKind, frame};
use super::*;
use crate::ambient::draw::{Draw, Part};
use crate::ambient::stage::stage;
use crate::ambient::{FLOOR, LOOP};

/// The study's index in the review app's order.
const STUDY: usize = 1;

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
fn the_scan_runs_and_the_control_moves_the_figure() {
    let panel = frame(STUDY, 240., 640., 0., &[], 0.5, false);
    assert_ne!(panel, frame(STUDY, 240., 640., 3., &[], 0.5, false));
    assert_ne!(panel, frame(STUDY, 240., 640., 0., &[], 0., false));
    assert_ne!(panel, frame(STUDY, 240., 640., 0., &[], 1., false));
}

#[test]
fn both_wings_mirror_around_the_common_spine() {
    for t in [0., 0.21, 0.5] {
        let specimen = Specimen::at(t, 0., 0., Whirl::default());
        for (wing, f, l) in [(0, 0.4, 0.2), (0, 0.9, 1.), (1, 0.6, 0.)] {
            let right = specimen.wing(1., wing, f, l);
            let left = specimen.wing(-1., wing, f, l);
            assert!((right[0] + left[0]).abs() < 1e-4, "{right:?} {left:?}");
            assert_eq!(right[1..], left[1..]);
        }
    }
}

/// The wings beat toward the viewer and away, not only across the panel.
#[test]
fn a_wing_tip_sweeps_through_depth() {
    let depths: Vec<f32> = (0..48)
        .map(|n| Specimen::at(n as f32 / 48., 0., 0., Whirl::default()).wing(1., 0, 1., 0.5)[2])
        .collect();
    let (near, far) = depths
        .iter()
        .fold((f32::MIN, f32::MAX), |(n, f), &z| (n.max(z), f.min(z)));
    assert!(near - far > 70., "{far} to {near}");
}

/// The size of a flat shape, by the triangles about its first corner.
fn area(corners: &[V3]) -> f32 {
    corners[1..]
        .windows(2)
        .map(|pair| {
            let across = cross(sub(pair[0], corners[0]), sub(pair[1], corners[0]));
            0.5 * dot(across, across).sqrt()
        })
        .sum()
}

#[test]
fn a_cut_parts_a_shape_and_loses_none_of_it() {
    let square = [[0., 0., 0.], [10., 0., 0.], [10., 10., 0.], [0., 10., 0.]];
    for (y, upper) in [(-5., 0.), (3., 30.), (10., 100.), (15., 100.)] {
        let above = keep(&square, y, Half::Upper);
        let below = keep(&square, y, Half::Lower);
        let size = |piece: &[V3]| if piece.len() > 2 { area(piece) } else { 0. };
        assert!((size(&above) - upper).abs() < 1e-3, "{y}: {above:?}");
        assert!((size(&above) + size(&below) - 100.).abs() < 1e-3, "{y}");
    }
}

/// Where the plane stands in the body, the two halves are held apart: no part of
/// the skin is left lying across the gap.
#[test]
fn the_halves_draw_back_from_the_plane() {
    let mut cuts = 0;
    for step in 0..60 {
        let specimen = Specimen::at(step as f32 / 60., 0., 0., Whirl::default());
        // Heights along the spine, read back from the stage.
        let spine = specimen.body.aim([0., 1., 0.]);
        for quad in specimen.body_cells() {
            for (half, piece) in specimen.cut(&quad) {
                for p in piece {
                    let off = dot(specimen.part(p, half), spine) - specimen.scan;
                    assert!(off * half.sign() > 0.95 * OPENING, "{off} on {half:?}");
                    cuts += usize::from(p[1] == specimen.scan);
                }
            }
        }
    }
    assert!(cuts > 100, "the plane met the skin {cuts} times");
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

/// A frame is rebuilt every tick, so what it may hold is bounded: the most
/// shapes and points in any panel the review app checks.
#[test]
fn a_frame_keeps_to_the_layers_budget() {
    const DRAWS: usize = 2_600;
    const POINTS: usize = 9_500;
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
