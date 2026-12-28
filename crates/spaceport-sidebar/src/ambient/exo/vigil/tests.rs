//! Vigil's figure: the same instant always draws the same frame, the figure
//! keeps to the gap the rows leave, a gap too short for it keeps only the floor,
//! and a frame keeps to the layer's budget. The eye is checked for what it does:
//! it looks where the spark is, and its lids meet over it when it comes home.

use super::super::{StageKind, frame};
use super::*;
use crate::ambient::draw::{Draw, Part};
use crate::ambient::{FLOOR, LOOP};

/// The study's index in the handoff's order.
const STUDY: usize = 1;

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

/// The eye keeps watch: once a glance has landed, it looks to the side of the
/// head the spark is on.
#[test]
fn every_glance_lands_on_the_spark() {
    for n in 1..9 {
        let t = (n as f32 + DART) / GLANCES;
        let (looks, spark) = (gaze(t), path((n + 1) as f32 / GLANCES));
        for axis in [0, 1] {
            if spark[axis].abs() > 12. {
                assert!(looks[axis] * spark[axis] > 0., "glance {n} looks away");
            }
        }
    }
}

/// The lids meet with the spark at the pupil, and are open everywhere else.
#[test]
fn the_lids_meet_only_once_the_spark_is_home() {
    for step in 0..1200 {
        let t = step as f32 / 1200.;
        let eye = Eye::at(t, 0., 0.);
        let open = eye.lids.0 - eye.lids.1;
        assert!(open > -1e-3, "the lids cross at {t}");
        if open < 1e-3 {
            let [x, y, _] = path(t);
            assert!(x.hypot(y) < 1., "the lids shut on nothing at {t}");
        } else if !(SHUTS.0..OPENS.1).contains(&t) {
            assert!(open > 0.8, "the eye is only {open} open at {t}");
        }
    }
}

/// Nothing jumps, over the loop's seam or in a glance.
#[test]
fn the_eye_never_moves_further_in_a_frame_than_a_glance() {
    const FRAMES: usize = 720;
    for step in 0..FRAMES {
        let now = Eye::at(step as f32 / FRAMES as f32, 0., 0.);
        let next = Eye::at(((step + 1) % FRAMES) as f32 / FRAMES as f32, 0., 0.);
        let turned = dot(now.ball.facing(), next.ball.facing()).min(1.).acos();
        assert!(turned < 0.12, "the eye turned {turned} at {step}");
        assert!((now.pupil - next.pupil).abs() < 1., "the pupil at {step}");
        assert!((now.lids.0 - next.lids.0).abs() < 0.12, "a lid at {step}");
    }
}

/// A frame is rebuilt every tick, so what it may hold is bounded.
#[test]
fn a_frame_keeps_to_the_layers_budget() {
    for (w, h, bands, k) in matrix(4) {
        let drawn = frame(STUDY, w, h, k as f32 / 8., &bands, 0.5, false).draws;
        assert!(drawn.len() <= 1_900, "{w}x{h} {k}: {} draws", drawn.len());
    }
}
