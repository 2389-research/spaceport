//! Occultation's figure as the handoff measures it: the same instant always draws the
//! same frame, the figure keeps to the gap the rows leave, a gap too short for
//! it keeps only the floor, and its peaks stay within the handoff's counts.

use super::super::{StageKind, frame};
use super::*;
use crate::ambient::draw::{Draw, Part};
use crate::ambient::{FLOOR, LOOP};

/// The study's index in the handoff's order.
const STUDY: usize = 2;

/// The panels the handoff checks every study in: the sidebar at its own width,
/// a little wider, short and wide, tall and narrow, and large.
const SIZES: [(f32, f32); 5] = [
    (232., 640.),
    (240., 640.),
    (320., 420.),
    (160., 900.),
    (400., 1200.),
];

/// The occupied bands each size is tried with: none, one pinned block at the
/// top, two blocks with a gap between them, and the whole panel.
fn occupancies(h: f32) -> [Vec<(f32, f32)>; 4] {
    let mid = (0.48 * h).round();
    [
        Vec::new(),
        vec![(0., 155.)],
        vec![(0., 126.), (mid, mid + 126.)],
        vec![(0., h)],
    ]
}

/// The panels, occupancies and phases the matrix covers, every `step` phases of
/// the loop: the whole ninety-six when `step` is one.
fn matrix(step: usize) -> impl Iterator<Item = (f32, f32, Vec<(f32, f32)>, usize)> {
    SIZES.into_iter().flat_map(move |(w, h)| {
        occupancies(h)
            .into_iter()
            .flat_map(move |bands| (0..96).step_by(step).map(move |k| (w, h, bands.clone(), k)))
    })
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
fn the_figure_turns_with_the_loop() {
    let opened = frame(STUDY, 240., 640., 0., &[], 0.5, false);
    for t in [3., 6.9] {
        assert_ne!(opened, frame(STUDY, 240., 640., t, &[], 0.5, false));
    }
}

#[test]
fn every_quad_keeps_to_the_gap_and_every_vertex_stays_on_the_panel() {
    for (w, h, bands, k) in matrix(12) {
        let drawn = frame(STUDY, w, h, k as f32 / 8., &bands, 0.5, false);
        let gap = drawn.stage;
        // The first draw is the floor, which covers the whole panel by design;
        // everything after it keeps to the gap.
        for draw in drawn.draws.iter().skip(1) {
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
                    // A study may leave the panel; the painter cuts it to the
                    // clip. A vertex this far out is a broken figure, not one at
                    // the edge.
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

#[test]
fn a_gap_too_short_for_a_figure_keeps_only_the_floor() {
    for room in [0., 20., 56.] {
        let bands = [(0., 640. - room - 12.)];
        let gap = frame(STUDY, 232., 640., 4., &bands, 0.5, false).stage;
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

/// The most this study draws in any frame the handoff measures.
const PEAK_COMMANDS: usize = 873;
const QUADS: usize = 507;
const PATHS: usize = 366;
const POINTS: usize = 1351;

/// The peak command count, quads, paths and path points every frame of the
/// matrix holds, over every `step` phases.
fn peaks(step: usize) -> (usize, usize, usize, usize) {
    let (mut peak, mut quads, mut paths, mut points) = (0, 0, 0, 0);
    for (w, h, bands, k) in matrix(step) {
        let drawn = frame(STUDY, w, h, k as f32 / 8., &bands, 0.5, false);
        let (mut strokes, mut vertices) = (0, 0);
        for draw in &drawn.draws {
            if let Draw::Path { points, .. } = draw {
                strokes += 1;
                vertices += points.len();
            }
        }
        peak = peak.max(drawn.draws.len());
        quads = quads.max(drawn.draws.len() - strokes);
        paths = paths.max(strokes);
        points = points.max(vertices);
    }
    (peak, quads, paths, points)
}

/// The handoff's counts, from the `counts.json` it ships beside the frames.
#[test]
fn the_peaks_stay_near_the_handoffs_own_counts() {
    let (peak, quads, paths, points) = peaks(8);
    let near = |found: usize, handoff: usize| {
        assert!(
            (found as f32 - handoff as f32).abs() <= handoff as f32 * 0.25,
            "{found} against the handoff's {handoff}"
        );
    };
    near(peak, PEAK_COMMANDS);
    near(quads, QUADS);
    near(paths, PATHS);
    near(points, POINTS);
}

/// The handoff's whole matrix, which the port matches frame for frame: the
/// counts are exact here, not merely near, so a drift shows at once. Slow
/// enough to be run by hand rather than on every edit.
#[test]
#[ignore = "the whole review matrix: every size, occupancy and phase"]
fn the_whole_matrix_holds_the_handoffs_own_counts() {
    assert_eq!(peaks(1), (PEAK_COMMANDS, QUADS, PATHS, POINTS));
}
