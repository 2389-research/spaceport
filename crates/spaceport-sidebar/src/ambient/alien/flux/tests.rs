//! Flux Stack's figure as the review app measures it: the same instant always
//! draws the same frame, the figure keeps to the gap the rows leave, a gap too
//! short for it keeps only the floor, and a frame keeps to the layer's budget.
//! The decks are checked as solids: shut they make one window, and none ever
//! passes through the next.

use super::super::{StageKind, frame};
use super::*;
use crate::ambient::draw::{Draw, Part};
use crate::ambient::stage::stage;
use crate::ambient::{FLOOR, LOOP, MAX_ALPHA};

/// The study's index in the review app's order.
const STUDY: usize = 5;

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

/// The point of the design: whenever the stack is shut, the breaks in all six
/// decks stand in one line before the viewer.
#[test]
fn the_shut_stack_has_one_window_through_every_deck() {
    let mut shut = 0;
    for step in 0..1200 {
        let stack = Stack::at(step as f32 / 1200., 0., 0.);
        if stack.window < 1. {
            continue;
        }
        shut += 1;
        for (deck, turn) in stack.turns.iter().enumerate() {
            let turned = (turn / TAU).abs();
            let off = (turned - turned.round()).abs();
            assert!(off < 1e-3, "deck {deck} is {off} of a turn out");
        }
        for pair in stack.heights.windows(2) {
            assert!((pair[1] - pair[0] - SHUT).abs() < 1e-3, "{pair:?}");
        }
    }
    assert!(shut > 250, "the stack was shut for {shut} steps");
}

/// No deck passes through the next, whatever the review control does to the
/// spacing, and every one stands clear of its neighbours once the stack opens.
#[test]
fn the_decks_never_pass_through_each_other() {
    for m in [-1., 0., 1.] {
        for step in 0..720 {
            let stack = Stack::at(step as f32 / 720., m, 0.);
            for pair in stack.heights.windows(2) {
                assert!(pair[1] - pair[0] > 2. * HALF_HEIGHT, "{pair:?} at {step}");
            }
        }
        let open = Stack::at(0., m, 0.);
        for pair in open.heights.windows(2) {
            assert!(pair[1] - pair[0] > SHUT + 15., "{pair:?}");
        }
    }
}

/// No deck jumps, across the loop's seam or as it lands and parts.
#[test]
fn no_deck_jumps_from_one_frame_to_the_next() {
    const FRAMES: usize = 720;
    for step in 0..FRAMES {
        let now = Stack::at(step as f32 / FRAMES as f32, 0., 0.);
        let next = Stack::at(((step + 1) % FRAMES) as f32 / FRAMES as f32, 0., 0.);
        for deck in 0..DECKS {
            let fell = (now.heights[deck] - next.heights[deck]).abs();
            assert!(fell < 4., "deck {deck} moved {fell} at {step}");
            // A whole turn is where it started.
            let spun = (now.turns[deck] - next.turns[deck]).cos().acos();
            assert!(spun < 0.05, "deck {deck} turned {spun} at {step}");
        }
        assert!((now.window - next.window).abs() < 0.06, "at {step}");
    }
}

/// A frame is rebuilt every tick, so what it may hold is bounded: the most
/// shapes and points in any panel the review app checks.
#[test]
fn a_frame_keeps_to_the_layers_budget() {
    const DRAWS: usize = 2_300;
    const POINTS: usize = 11_000;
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
