//! Rosetta's figure as the review app measures it: the same instant always
//! draws the same frame, the figure keeps to the gap the rows leave, a gap too
//! short for it keeps only the floor, and a frame keeps to the layer's budget.
//! The beams are checked as the words they spell: in line for the eye and apart
//! in space while one is held, and scattered between two.

use super::super::{StageKind, frame};
use super::*;
use crate::ambient::draw::{Draw, Part};
use crate::ambient::stage::stage;
use crate::ambient::{FLOOR, LOOP, MAX_ALPHA};

/// The study's index in the review app's order.
const STUDY: usize = 3;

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

/// Where the camera sees a stage point.
fn seen(p: V3) -> [f32; 2] {
    let near = EYE / (EYE - p[2]);
    [p[0] * near, p[1] * near]
}

/// The point of the design: held, every beam's end is seen at its corner of the
/// word, and beams that share a corner are still apart in space.
#[test]
fn a_held_word_lines_up_for_the_eye_and_not_in_space() {
    for (word, strokes) in SCRIPT.iter().enumerate() {
        let heap = Heap::at((word as f32 + 0.5) / WORDS as f32, 0., 0.);
        assert_eq!((heap.word, heap.held), (word, 1.));
        let ends: Vec<([f32; 2], V3)> = (0..BEAMS)
            .flat_map(|beam| [0, 1].map(|end| (strokes[beam][end], heap.beams[beam][end])))
            .collect();
        let mut shared = 0;
        for (n, &([x, y], at)) in ends.iter().enumerate() {
            let eye = seen(at);
            let off = (eye[0] - x * HALF.0).hypot(eye[1] - y * HALF.1);
            assert!(
                off < 0.1,
                "word {word}: an end is seen {off} from its corner"
            );
            for &(corner, other) in &ends[n + 1..] {
                if corner == [x, y] {
                    shared += 1;
                    assert!(apart(at, other) > 0.5, "word {word}: two ends touch");
                }
            }
        }
        assert!(shared > 5, "word {word} has {shared} shared corners");
    }
}

/// Between two words the ends that spelt the last one are scattered.
#[test]
fn a_loose_heap_spells_nothing() {
    for (word, strokes) in SCRIPT.iter().enumerate() {
        let heap = Heap::at((word + 1) as f32 / WORDS as f32, 0., 0.);
        assert_eq!(heap.held, 0.);
        let strayed = (0..BEAMS)
            .filter(|&beam| {
                let [x, y] = strokes[beam][0];
                let eye = seen(heap.beams[beam][0]);
                (eye[0] - x * HALF.0).hypot(eye[1] - y * HALF.1) > 20.
            })
            .count();
        assert!(strayed > BEAMS / 2, "{strayed} ends strayed after {word}");
    }
}

/// No beam jumps, across the loop's seam or between two words.
#[test]
fn no_beam_jumps_from_one_frame_to_the_next() {
    const FRAMES: usize = 720;
    for step in 0..FRAMES {
        let now = Heap::at(step as f32 / FRAMES as f32, 0., 0.);
        let next = Heap::at(((step + 1) % FRAMES) as f32 / FRAMES as f32, 0., 0.);
        for (n, (a, b)) in now.beams.iter().zip(&next.beams).enumerate() {
            for end in 0..2 {
                let moved = apart(a[end], b[end]);
                assert!(moved < 12., "beam {n} moved {moved} at frame {step}");
            }
        }
    }
}

/// A frame is rebuilt every tick, so what it may hold is bounded: the most
/// shapes and points in any panel the review app checks.
#[test]
fn a_frame_keeps_to_the_layers_budget() {
    const DRAWS: usize = 1_400;
    const POINTS: usize = 6_500;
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
