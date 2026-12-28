//! Parallax's figure: the same instant always draws the same frame, the figure
//! keeps to the gap the rows leave, a gap too short for it keeps only the floor,
//! and a frame keeps to the layer's budget. The hall is checked for the one thing
//! it does: its gates line up, and only then does the cube go through them.

use super::super::{StageKind, frame};
use super::*;
use crate::ambient::draw::{Draw, Part};
use crate::ambient::{FLOOR, LOOP};

/// The study's index in the handoff's order.
const STUDY: usize = 3;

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

/// Every gate is square to the viewer and in line with the rest for as long as
/// the cube is in the hall, so it goes through them all.
#[test]
fn the_gates_are_in_line_while_the_cube_runs() {
    for step in 0..=40 {
        let t = RUNS.0 + (RUNS.1 - RUNS.0) * step as f32 / 40.;
        let hall = Hall::at(t, 0., 0.);
        for k in 0..GATES {
            let stand = hall.stand(hall.depth(k));
            let [x, y, _] = stand.place([0.; 3]);
            assert!(x.hypot(y) < 1., "gate {k} is off the line at {t}");
            let level = stand.aim([1., 0., 0.]);
            assert!(level[0] > 0.999, "gate {k} is wound at {t}: {level:?}");
        }
    }
}

/// While the hall is slack the camera's swing shows its depth: the far end
/// crosses the near one both ways.
#[test]
fn the_far_gates_slide_across_the_near_ones() {
    let lead = |t: f32| {
        let hall = Hall::at(t, 0., 0.);
        let x = |k: usize| hall.stand(hall.depth(k)).place([0.; 3])[0];
        x(GATES - 1) - x(1)
    };
    let leads: Vec<f32> = (0..24).map(|n| lead(n as f32 / 24.)).collect();
    assert!(leads.iter().any(|&lead| lead > 60.), "{leads:?}");
    assert!(leads.iter().any(|&lead| lead < -60.), "{leads:?}");
}

/// A gate moves a little each frame, over the loop's seam too, and has faded by
/// the time the next one takes its place in the count.
#[test]
fn no_gate_jumps_where_it_can_be_seen() {
    const FRAMES: usize = 720;
    for step in 0..FRAMES {
        let now = Hall::at(step as f32 / FRAMES as f32, 0., 0.);
        let next = Hall::at(((step + 1) % FRAMES) as f32 / FRAMES as f32, 0., 0.);
        let handed = fract(next.advance) < fract(now.advance);
        for k in 0..GATES - 1 {
            // A gate that has come a whole step answers to the next number down.
            let (a, b) = (now.depth(k + usize::from(handed)), next.depth(k));
            let corner = |hall: &Hall, depth: f32| hall.stand(depth).place([HALF, HALF, 0.]);
            let (from, to) = (corner(&now, a), corner(&next, b));
            let moved: f32 = (0..3).map(|n| (from[n] - to[n]).powi(2)).sum();
            assert!(moved.sqrt() < 5., "gate {k} moved {moved} at {step}");
        }
        if handed {
            assert!(
                Hall::shown(now.depth(0)) < 0.01,
                "a gate vanishes at {step}"
            );
            assert!(Hall::shown(next.depth(GATES - 1)) < 0.01, "one appears");
        }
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
