//! Flux Bridge's figure as the review app measures it: the same instant always
//! draws the same frame, the field keeps to the gap the rows leave, a gap too
//! short for a figure keeps only the floor, and its peaks stay near the
//! handoff's.

use super::super::frame;
use super::*;
use crate::ambient::draw::{Draw, Frame, Part};
use crate::ambient::stage::StageKind;
use crate::ambient::{FLOOR, LOOP, MAX_ALPHA};

/// The study's index in the review app's order.
const STUDY: usize = 13;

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

/// Everything a frame has to keep: the floor first, a quiet gap holding nothing
/// else, every shape inside the gap, paths that can paint and no draw over the
/// ceiling.
fn check(w: f32, h: f32, bands: &[(f32, f32)], k: usize, drawn: &Frame) {
    let at = format!("{w}x{h} {bands:?} k={k}");
    let floor = Draw::Quad {
        x: 0.,
        y: 0.,
        w,
        h,
        ink: Ink::Primary,
        alpha: FLOOR,
        part: Part::Floor,
    };
    assert_eq!(drawn.draws.first(), Some(&floor), "{at}");
    if !drawn.stage.animate {
        assert_eq!(drawn.draws.len(), 1, "{at}");
    }
    for draw in drawn.draws.iter().skip(1) {
        match draw {
            Draw::Quad {
                x,
                y,
                w: across,
                h: down,
                alpha,
                ..
            } => {
                assert!(*x >= 0. && *x + *across <= w + 0.001, "{at}: {draw:?}");
                assert!(*y >= drawn.stage.top, "{at}: {draw:?}");
                assert!(*y + *down <= drawn.stage.bottom + 0.001, "{at}: {draw:?}");
                assert!(*across > 0. && *down > 0., "{at}: {draw:?}");
                assert!(*alpha > 0. && *alpha <= MAX_ALPHA, "{at}: {draw:?}");
            }
            Draw::Path {
                points,
                width,
                alpha,
                ..
            } => {
                assert!(*width >= 0. && points.len() >= 2, "{at}: {draw:?}");
                assert!(*alpha > 0. && *alpha <= MAX_ALPHA, "{at}: {draw:?}");
                for (x, y) in points {
                    assert!(x.is_finite() && y.is_finite(), "{at}: {draw:?}");
                }
            }
        }
    }
}

/// The draws this study's own figure makes, without the readouts every study
/// shares.
fn figure(w: f32, seconds: f32, drawn: &Frame) -> Vec<Draw> {
    let mut draws = Vec::new();
    let mut g = G::new(STUDY, w, seconds, 0.5, drawn.stage, &mut draws);
    plot(&mut g);
    draws
}

#[test]
fn the_same_instant_draws_the_same_frame_and_the_loop_closes() {
    let bands = [(0., 126.), (307., 433.)];
    for t in [0., 1.25, 5.5, 11.9] {
        let once = frame(STUDY, 240., 640., t, &bands, 0.5, false);
        assert_eq!(once, frame(STUDY, 240., 640., t, &bands, 0.5, false), "{t}");
        assert_eq!(
            once,
            frame(STUDY, 240., 640., t + LOOP, &bands, 0.5, false),
            "{t}"
        );
    }
}

/// The poles move apart and the charges run along their lines as the loop
/// runs, and the control sets the spacing: that is what the review app's drag
/// asks for.
#[test]
fn the_poles_spread_with_the_loop_and_the_control() {
    let still = frame(STUDY, 240., 640., 0., &[], 0.5, false);
    for t in [3., 6.9] {
        assert_ne!(still, frame(STUDY, 240., 640., t, &[], 0.5, false), "{t}");
    }
    assert_ne!(
        frame(STUDY, 240., 640., 1., &[], 0., false),
        frame(STUDY, 240., 640., 1., &[], 1., false)
    );
}

/// A gap of [`QUIET_ROOM`] or less has no figure in it: the frame keeps the
/// floor alone.
#[test]
fn a_gap_too_short_for_a_figure_keeps_only_the_floor() {
    for room in [0., 20., 56.] {
        let bands = [(0., 640. - room - 12.)];
        let drawn = frame(STUDY, 232., 640., 4., &bands, 0.5, false);
        assert_eq!(drawn.stage.kind, StageKind::Quiet, "{room}");
        assert_eq!(
            drawn.draws,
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

#[test]
fn every_shape_keeps_to_the_gap_the_rows_leave() {
    for (w, h) in SIZES {
        for bands in occupancies(h) {
            for k in (0..96).step_by(8) {
                let drawn = frame(STUDY, w, h, k as f32 / 8., &bands, 0.5, false);
                check(w, h, &bands, k, &drawn);
            }
        }
    }
}

/// The handoff's `counts.json` at the neutral setting, readouts included: the
/// most any of the review app's frames draws. The shared channels are
/// re-derived here rather than copied from `core.js`, so a quarter either way is
/// what "near" means.
#[test]
fn the_peaks_stay_near_the_handoffs_own_counts() {
    const PEAK_COMMANDS: usize = 662;
    const QUADS: usize = 521;
    const POINTS: usize = 3378;
    /// The paths the handoff's own commands make for this study alone: the
    /// shared readouts would swamp a peak this small.
    const STUDY_PATHS: usize = 103;

    let (mut peak, mut quads, mut points, mut paths) = (0, 0, 0, 0);
    for (w, h) in SIZES {
        for bands in occupancies(h) {
            for k in 0..96 {
                let seconds = k as f32 / 8.;
                let drawn = frame(STUDY, w, h, seconds, &bands, 0.5, false);
                let (mut stroked, mut vertices) = (0, 0);
                for draw in &drawn.draws {
                    if let Draw::Path { points, .. } = draw {
                        stroked += 1;
                        vertices += points.len();
                    }
                }
                let own = figure(w, seconds, &drawn);
                peak = peak.max(drawn.draws.len());
                quads = quads.max(drawn.draws.len() - stroked);
                points = points.max(vertices);
                paths = paths.max(
                    own.iter()
                        .filter(|draw| matches!(draw, Draw::Path { .. }))
                        .count(),
                );
            }
        }
    }
    let near = |found: usize, handoff: usize| {
        assert!(
            (found as f32 - handoff as f32).abs() <= handoff as f32 * 0.25,
            "{found} against the handoff's {handoff}"
        );
    };
    near(peak, PEAK_COMMANDS);
    near(quads, QUADS);
    near(points, POINTS);
    near(paths, STUDY_PATHS);
}

/// The whole matrix the handoff checks — five sizes, four occupancies and the
/// loop's ninety-six phases — behind a flag, because it is the slow one.
#[test]
#[ignore = "the full 5x4x96 matrix: run with --ignored"]
fn every_size_occupancy_and_phase_keeps_the_frame_sound() {
    for (w, h) in SIZES {
        for bands in occupancies(h) {
            for k in 0..96 {
                let drawn = frame(STUDY, w, h, k as f32 / 8., &bands, 0.5, false);
                check(w, h, &bands, k, &drawn);
                if k % 24 == 0 {
                    let again = frame(STUDY, w, h, k as f32 / 8., &bands, 0.5, false);
                    assert_eq!(drawn, again, "{w}x{h} {bands:?} k={k}");
                }
            }
        }
    }
}
