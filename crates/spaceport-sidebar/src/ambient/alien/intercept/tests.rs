//! Intercept's figure as the review app measures it: the same instant always
//! draws the same frame, the figure keeps to the gap the rows leave, a gap too
//! short for it keeps only the floor, and a frame keeps to the layer's budget.
//! The tracks are checked as tracks: all four end at one point, and none runs
//! through the world.

use super::super::{StageKind, frame};
use super::*;
use crate::ambient::draw::{Draw, Part};
use crate::ambient::space::dot;
use crate::ambient::stage::stage;
use crate::ambient::{FLOOR, LOOP, MAX_ALPHA};

/// The study's index in the review app's order.
const STUDY: usize = 4;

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
fn the_figure_turns_with_the_loop() {
    let opened = frame(STUDY, 240., 640., 0., &[], 0.5, false);
    for t in [3., 6.9] {
        assert_ne!(opened, frame(STUDY, 240., 640., t, &[], 0.5, false));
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
                            assert!(points.len() >= 2, "{w}x{h} {bands:?}: {draw:?}");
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

#[test]
fn nothing_shows_more_than_the_ambient_layers_ceiling() {
    for (w, h) in SIZES {
        for bands in occupancies(h) {
            for k in 0..8 {
                let frame = frame(STUDY, w, h, k as f32, &bands, 0.5, false);
                for draw in &frame.draws {
                    let alpha = match draw {
                        Draw::Quad { alpha, .. } | Draw::Path { alpha, .. } => *alpha,
                    };
                    assert!(
                        alpha > 0. && alpha <= MAX_ALPHA,
                        "{w}x{h} {bands:?}: {draw:?}"
                    );
                }
            }
        }
    }
}

/// How far apart two stage points are.
fn apart(a: V3, b: V3) -> f32 {
    let gap = sub(a, b);
    dot(gap, gap).sqrt()
}

/// The point of the design: four tracks from four places end at one, whatever
/// the review control does to their bends, and each dart starts on the ground.
#[test]
fn every_track_ends_where_the_burst_is() {
    assert!(apart(descent(1.), MEET) < 0.01);
    assert!(apart(descent(0.), MEET) > 200.);
    for bow in [0.5, 1., 1.5] {
        for n in 0..DARTS.len() {
            assert!(apart(climb(n, 1., bow), MEET) < 0.01, "dart {n}");
            let height = apart(climb(n, 0., bow), WORLD) - RADIUS;
            assert!(height.abs() < 0.01, "dart {n} starts {height} up");
        }
    }
}

/// The falling body is seen from late in one loop until it is met in the next,
/// and then not at all until the burst is over.
#[test]
fn the_body_falls_through_the_seam_and_is_gone_once_it_is_met() {
    let fallen = |t: f32| Sky::at(t, 0., 0.).fallen();
    let (before, after) = (fallen(0.999), fallen(0.001));
    assert!(before < after && before.is_some(), "{before:?} {after:?}");
    assert!(fallen(MEETS - 0.001).is_some_and(|gone| gone > 0.99));
    assert_eq!(fallen(MEETS + 0.001), None);
    assert_eq!(fallen(MEETS + BURNS), None);
}

/// No track goes under the ground it is meant to cross.
#[test]
fn no_track_runs_through_the_world() {
    for step in 0..=100 {
        let gone = step as f32 / 100.;
        assert!(apart(descent(gone), WORLD) > RADIUS, "falling at {gone}");
        for n in 0..DARTS.len() {
            let height = apart(climb(n, gone, 1.), WORLD) - RADIUS;
            assert!(height > -0.01, "dart {n} is {height} up at {gone}");
        }
    }
}

/// A frame is rebuilt every tick, so what it may hold is bounded: the most
/// shapes and points in any panel the review app checks.
#[test]
fn a_frame_keeps_to_the_layers_budget() {
    const DRAWS: usize = 1_900;
    const POINTS: usize = 8_000;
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
