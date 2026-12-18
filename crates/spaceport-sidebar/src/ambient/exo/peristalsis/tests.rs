//! Peristalsis's figure as the review app measures it: the same instant always
//! draws the same frame, the figure keeps to the gap the rows leave, a gap too
//! short for it keeps only the floor, and its peaks stay near the handoff's.
//!
//! Every case is one of the checks `check.cjs` makes of the plated chain and
//! its nerve cords, read here against the native frame rather than the
//! browser's.

use super::super::{StageKind, frame};
use super::*;
use crate::ambient::draw::{Draw, Part};
use crate::ambient::stage::stage;
use crate::ambient::{FLOOR, LOOP, MAX_ALPHA};

/// The study's index in the review app's order.
const STUDY: usize = 7;

/// The peaks `counts.json` records for this study over the review app's whole
/// matrix, at the neutral control: its most commands, of which the quads and
/// the paths, and the most path vertices in any one frame.
const PEAK_COMMANDS: usize = 820;
const PEAK_QUADS: usize = 608;
const PEAK_PATHS: usize = 212;
const PEAK_POINTS: usize = 1932;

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

/// One frame of the study's figure in the panel and gap the bands leave.
fn studied(w: f32, h: f32, seconds: f32, bands: &[(f32, f32)]) -> crate::ambient::draw::Frame {
    frame(STUDY, w, h, seconds, bands, 0.5, false)
}

#[test]
fn the_same_instant_draws_the_same_frame_and_the_loop_closes() {
    let bands = [(0., 126.), (307., 433.)];
    for t in [0., 1.25, 5.5, 11.9] {
        let once = studied(240., 640., t, &bands);
        assert_eq!(once, studied(240., 640., t, &bands));
        assert_eq!(once, studied(240., 640., t + LOOP, &bands));
    }
}

#[test]
fn the_figure_turns_with_the_loop() {
    let opened = studied(240., 640., 0., &[]);
    for t in [3., 6.9] {
        assert_ne!(opened, studied(240., 640., t, &[]));
    }
}

#[test]
fn every_quad_keeps_to_the_gap_and_every_vertex_stays_on_the_panel() {
    for (w, h) in SIZES {
        for bands in occupancies(h) {
            let gap = stage(STUDY, w, h, &bands, false);
            for k in 0..8 {
                let frame = studied(w, h, k as f32, &bands);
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
        assert_eq!(
            studied(232., 640., 4., &bands).draws,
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

/// Nothing the study draws opens past the ambient layer's ceiling, and a panel
/// it does not animate in keeps the floor alone.
#[test]
fn nothing_opens_past_the_ambient_ceiling() {
    for (w, h) in SIZES {
        for bands in occupancies(h) {
            for k in 0..8 {
                let frame = studied(w, h, k as f32, &bands);
                for draw in &frame.draws {
                    let alpha = match draw {
                        Draw::Quad { alpha, .. } | Draw::Path { alpha, .. } => *alpha,
                    };
                    assert!(
                        (0. ..=MAX_ALPHA).contains(&alpha),
                        "{w}x{h} {bands:?}: {draw:?}"
                    );
                }
                if !frame.stage.animate {
                    assert_eq!(frame.draws.len(), 1, "{w}x{h} {bands:?}");
                }
            }
        }
    }
}

/// Every path the study draws is a line or an area the painter can close: at
/// least two finite points.
#[test]
fn every_path_carries_two_finite_points() {
    for (w, h) in SIZES {
        for bands in occupancies(h) {
            for k in 0..8 {
                for draw in &studied(w, h, k as f32, &bands).draws {
                    if let Draw::Path { points, .. } = draw {
                        assert!(points.len() >= 2, "{w}x{h}: {draw:?}");
                    }
                }
            }
        }
    }
}

/// The first draw is always the floor over the whole panel, before the figure.
#[test]
fn the_floor_comes_first() {
    for (w, h) in SIZES {
        for bands in occupancies(h) {
            for k in [0., 4., 6.] {
                let frame = studied(w, h, k, &bands);
                assert_eq!(
                    frame.draws[0],
                    Draw::Quad {
                        x: 0.,
                        y: 0.,
                        w,
                        h,
                        ink: Ink::Primary,
                        alpha: FLOOR,
                        part: Part::Floor,
                    },
                    "{w}x{h} {bands:?} at {k}"
                );
            }
        }
    }
}

#[test]
fn the_peaks_stay_near_the_handoffs_own_counts() {
    let (mut peak, mut quads, mut paths, mut points) = (0, 0, 0, 0);
    for (w, h) in SIZES {
        for bands in occupancies(h) {
            for k in 0..96 {
                let frame = studied(w, h, k as f32 / 8., &bands);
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
    // A screen, not a proof: an exact port lands on these, and a figure that
    // has drifted past a percent is drawing something the handoff does not.
    let near = |found: usize, handoff: usize| {
        assert!(
            (found as f32 - handoff as f32).abs() <= handoff as f32 * 0.01,
            "{found} against the handoff's {handoff}"
        );
    };
    near(peak, PEAK_COMMANDS);
    near(quads, PEAK_QUADS);
    near(paths, PEAK_PATHS);
    near(points, PEAK_POINTS);
}

/// The whole review matrix -- every size, occupancy and phase of the loop --
/// keeps its figure inside the gap and under the ceiling. Slow enough to run on
/// request rather than with every `cargo test`.
#[test]
#[ignore = "the review app's full 5x4x96 matrix"]
fn the_full_review_matrix_stays_inside_its_bounds() {
    for (w, h) in SIZES {
        for bands in occupancies(h) {
            let gap = stage(STUDY, w, h, &bands, false);
            if !gap.animate {
                continue;
            }
            for (lo, hi) in &bands {
                assert!(
                    gap.bottom <= *lo - 12. || gap.top >= hi + 12.,
                    "{w}x{h} {bands:?} gave {gap:?}"
                );
            }
            for k in 0..96 {
                let frame = studied(w, h, k as f32 / 8., &bands);
                assert!(!frame.draws.is_empty(), "{w}x{h} {bands:?}");
                for draw in frame.draws.iter().skip(1) {
                    match draw {
                        Draw::Quad {
                            x,
                            y,
                            w: wide,
                            h: high,
                            ..
                        } => {
                            assert!(
                                *x >= 0.
                                    && *y >= gap.top
                                    && x + wide <= w + 0.001
                                    && y + high <= gap.bottom + 0.001,
                                "{w}x{h} {bands:?} at {k}: {draw:?}"
                            );
                        }
                        Draw::Path { points, .. } => {
                            for (x, y) in points {
                                assert!(x.is_finite() && y.is_finite(), "{draw:?}");
                            }
                        }
                    }
                }
            }
        }
    }
}
