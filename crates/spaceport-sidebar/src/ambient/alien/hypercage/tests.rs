//! Hypercage's figure as the review app measures it: the same instant always
//! draws the same frame, the cage keeps to the gap the rows leave, a gap too
//! short for it keeps only the floor, and a frame keeps to the layer's budget.
//! The cage is checked as one stiff thing in four dimensions: its struts never
//! stretch, its inmost room becomes its outside, and the stone stays shut in.

use super::super::{StageKind, frame};
use super::*;
use crate::ambient::draw::{Draw, Part};
use crate::ambient::stage::stage;
use crate::ambient::{FLOOR, LOOP, MAX_ALPHA};

/// The study's index in the review app's order.
const STUDY: usize = 7;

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
fn the_cage_turns_and_the_control_turns_the_fourth_axis() {
    let panel = frame(STUDY, 240., 640., 0., &[], 0.5, false);
    for t in [3., 6.9] {
        assert_ne!(panel, frame(STUDY, 240., 640., t, &[], 0.5, false));
    }
    for control in [0., 1.] {
        assert_ne!(panel, frame(STUDY, 240., 640., 0., &[], control, false));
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

/// How far apart two stage points are.
fn apart(a: V3, b: V3) -> f32 {
    let gap = sub(a, b);
    dot(gap, gap).sqrt()
}

/// The stone's room at one instant: how far its corners stand from their middle,
/// on average.
fn spread(cage: &Cage) -> f32 {
    let room: Vec<V3> = (0..CORNERS)
        .filter(|&n| in_room(n))
        .map(|n| cage.corners[n].at)
        .collect();
    let middle = scale(room.iter().fold([0.; 3], |sum, &p| add(sum, p)), 1. / 8.);
    room.iter().map(|&p| apart(p, middle)).sum::<f32>() / 8.
}

/// The cage is one stiff thing in four dimensions: turning it keeps every
/// strut as long as it was, however it is seen.
#[test]
fn turning_in_four_dimensions_bends_nothing() {
    assert_eq!(struts().count(), 32);
    for step in 0..60 {
        let t = step as f32 / 60.;
        for (from, to) in struts() {
            let (a, b) = (turned(corner(from), t, 0.4), turned(corner(to), t, 0.4));
            let long: f32 = a.iter().zip(&b).map(|(a, b)| (a - b).powi(2)).sum();
            assert!(
                (long.sqrt() - 2.).abs() < 1e-4,
                "{from}-{to} at {t}: {long}"
            );
        }
    }
}

/// The point of the design: the room starts inside every other corner of the
/// cage and is outside them all half a loop later.
#[test]
fn the_innermost_room_becomes_the_outside() {
    let reach = |t: f32, mine: bool| {
        let cage = Cage::at(t, 0., 0.);
        let far = (0..CORNERS)
            .filter(|&n| in_room(n) == mine)
            .map(|n| apart(cage.corners[n].at, MIDDLE));
        (far.clone().fold(f32::MAX, f32::min), far.fold(0., f32::max))
    };
    assert!(reach(0., true).1 < reach(0., false).0);
    assert!(reach(0.5, true).0 > reach(0.5, false).1);
    assert!(spread(&Cage::at(0.5, 0., 0.)) > 2. * spread(&Cage::at(0., 0., 0.)));
}

/// The stone is never let out: it stays nearer the middle of its room than any
/// corner of the room does.
#[test]
fn the_stone_never_leaves_its_room() {
    for step in 0..240 {
        let cage = Cage::at(step as f32 / 240., 0., 0.);
        let held = cage.held().at;
        for axis in 0..ROOM {
            // On every axis some corner of the room lies either side of it.
            let sides = |n: usize| cage.corners[n].at[axis] > held[axis];
            let over = (0..CORNERS).filter(|&n| in_room(n) && sides(n)).count();
            assert!((1..8).contains(&over), "out along {axis} at step {step}");
        }
    }
}

/// No corner jumps, across the loop's seam or anywhere else in it.
#[test]
fn no_corner_jumps_from_one_frame_to_the_next() {
    const FRAMES: usize = 720;
    for step in 0..FRAMES {
        let now = Cage::at(step as f32 / FRAMES as f32, 0., 0.);
        let next = Cage::at(((step + 1) % FRAMES) as f32 / FRAMES as f32, 0., 0.);
        for (n, (a, b)) in now.corners.iter().zip(&next.corners).enumerate() {
            let moved = apart(a.at, b.at);
            assert!(moved < 4., "corner {n} moved {moved} at {step}");
        }
    }
}

/// A frame is rebuilt every tick, so what it may hold is bounded: the most
/// shapes and points in any panel the review app checks.
#[test]
fn a_frame_keeps_to_the_layers_budget() {
    const DRAWS: usize = 1_700;
    const POINTS: usize = 6_000;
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
