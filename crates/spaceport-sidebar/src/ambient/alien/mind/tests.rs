//! Mind Map's figure as the review app measures it: the same instant always
//! draws the same frame, an impulse travels out through the branches, the
//! circuit keeps to the gap the rows leave, a gap too short for it keeps only
//! the floor, and a frame keeps to the layer's budget. The circuit is checked
//! as a thing grown inside the glass: every tip ends under the folds, and the
//! thought goes from the stem to the core to the tips and back.

use super::super::{StageKind, frame};
use super::*;
use crate::ambient::draw::{Draw, Part};
use crate::ambient::stage::stage;
use crate::ambient::{FLOOR, LOOP, MAX_ALPHA};

/// The study's index in the review app's order.
const STUDY: usize = 8;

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
fn the_impulse_travels_and_the_control_recruits_the_branches() {
    let panel = frame(STUDY, 240., 640., 0., &[], 0.5, false);
    for t in [3., 6.9] {
        assert_ne!(panel, frame(STUDY, 240., 640., t, &[], 0.5, false));
    }
    // A wider recruitment lights the thought more strongly wherever it is.
    let lit = |m: f32| Mind::at(0.2, m, 0.).lit(LIMB);
    assert!(lit(1.) > lit(0.) && lit(0.) > lit(-1.) && lit(-1.) > 0.);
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

/// When in the loop, between two instants, the thought is brightest at `way`.
fn brightest(way: f32, from: f32, to: f32) -> f32 {
    const STEPS: usize = 600;
    let at = |n: usize| from + (to - from) * n as f32 / STEPS as f32;
    (0..=STEPS)
        .map(|n| (at(n), Mind::at(at(n), 0., 0.).lit(way)))
        .fold(
            (from, 0.),
            |best, now| if now.1 > best.1 { now } else { best },
        )
        .0
}

/// The point of the design: one thought climbs the stem, forks from the core to
/// the cortex, breaks over the folds, and goes home by the same road.
#[test]
fn the_thought_goes_out_to_the_cortex_and_home_again() {
    let road = [0.5 * STEM, STEM, LIMB, FORK, 1.];
    let out = road.map(|way| brightest(way, 0., 0.5));
    let back = road.map(|way| brightest(way, 0.55, 1.));
    assert!(out.is_sorted_by(|a, b| a < b), "{out:?}");
    assert!(back.is_sorted_by(|a, b| a > b), "{back:?}");
    let washed = |t: f32| Mind::at(t, 0., 0.).washed(0.5);
    assert!(washed(out[2]) == 0. && washed(out[4] + 0.06) > 0.4);
    assert!(washed(back[4]) == 0.);
}

/// The circuit is inside the brain at every moment: each tip lies under the
/// folds of its own half, near enough to light them.
#[test]
fn every_tip_ends_just_under_the_folds() {
    for t in [0., 0.3, 0.5, 0.8] {
        for half in &Mind::at(t, 0., 0.).halves {
            let tips = half
                .limbs
                .iter()
                .flat_map(|limb| limb.forks)
                .flat_map(|(_, tips)| tips);
            for tip in tips {
                let near = (0..=ALONG)
                    .flat_map(|i| (0..=ROUND).map(move |j| (i, j)))
                    .map(|(i, j)| {
                        let (u, v) = (i as f32 / ALONG as f32, j as f32 / ROUND as f32);
                        let gap = sub(half.pose.place(fold(half.side, u, v, 1.)), tip);
                        dot(gap, gap).sqrt()
                    })
                    .fold(f32::MAX, f32::min);
                assert!((1. ..16.).contains(&near), "{near} under the folds at {t}");
            }
        }
    }
}

/// The halves are shut as the loop closes and stand apart while the thought is
/// in the cortex.
#[test]
fn the_halves_part_round_the_thought_and_close_again() {
    let parted = |t: f32| {
        let mind = Mind::at(t, 0., 0.);
        let gap = sub(
            mind.halves[0].pose.place([0.; 3]),
            mind.halves[1].pose.place([0.; 3]),
        );
        dot(gap, gap).sqrt()
    };
    assert!(parted(0.) < 0.01 && parted(0.98) < 0.01);
    assert!(parted(0.4) > 30. && parted(0.7) > 30.);
}

/// A frame is rebuilt every tick, so what it may hold is bounded: the most
/// shapes and points in any panel the review app checks.
#[test]
fn a_frame_keeps_to_the_layers_budget() {
    const DRAWS: usize = 2_500;
    const POINTS: usize = 9_700;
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
