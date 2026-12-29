//! Cleavage's figure: the same instant always draws the same frame, the figure
//! keeps to the gap the rows leave, a gap too short for it keeps only the floor,
//! and a frame keeps to the layer's budget. The cut is checked as a cut: the
//! pieces make up the whole crystal, and they come back to where they were.

use super::super::frame;
use super::*;
use crate::ambient::draw::{Draw, Frame, Part};
use crate::ambient::stage::StageKind;
use crate::ambient::{FLOOR, LOOP, MAX_ALPHA};

/// The study's index in the review app's order.
const STUDY: usize = 15;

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

/// The cut rises and falls as the loop runs, and the control sets the height:
/// that is what the review app's drag asks for.
#[test]
fn the_cut_rises_with_the_loop_and_the_control() {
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

/// A frame is rebuilt every tick, so what it may hold is bounded.
#[test]
fn a_frame_keeps_to_the_layers_budget() {
    for (w, h) in SIZES {
        for bands in occupancies(h) {
            for k in 0..48 {
                let drawn = frame(STUDY, w, h, k as f32 / 4., &bands, 0.5, false);
                let count = drawn.draws.len();
                assert!(count <= 2_200, "{w}x{h} at {k}: {count} draws");
            }
        }
    }
}

/// Six times the volume of the solid that `faces` and `cap` close.
fn volume(faces: &[Vec<V3>], cap: &[V3]) -> f32 {
    let all: Vec<&[V3]> = faces.iter().map(Vec::as_slice).chain([cap]).collect();
    let corners: Vec<V3> = all.iter().flat_map(|face| face.iter().copied()).collect();
    let core = centre(&corners);
    let cone = |face: &&[V3]| -> f32 {
        (1..face.len().max(2) - 1)
            .map(|n| {
                let [a, b, c] = [face[0], face[n], face[n + 1]].map(|p| sub(p, core));
                dot(a, cross(b, c)).abs()
            })
            .sum()
    };
    all.iter().map(cone).sum()
}

/// The two pieces are the whole crystal and no more, wherever it is cut.
#[test]
fn the_pieces_make_up_the_whole_crystal() {
    let whole = volume(&faces().collect::<Vec<_>>(), &[]);
    for m in [-1., 0., 1.] {
        let crystal = Crystal::at(0.2, m, 0.);
        let rim = crystal.section(0.);
        assert!(rim.len() > 4, "the cut at {m} has {} corners", rim.len());
        let halves = [Half::Lid, Half::Foot].map(|half| volume(&crystal.piece(half), &rim));
        let sum = halves[0] + halves[1];
        assert!((sum / whole - 1.).abs() < 1e-3, "{sum} of {whole} at {m}");
        assert!(halves.iter().all(|half| *half > 0.25 * whole), "{halves:?}");
    }
}

/// The lid swings up off the foot: no corner of it goes down through the cut.
#[test]
fn the_lid_never_swings_through_the_foot() {
    for tick in 0..360 {
        let crystal = Crystal::at(tick as f32 / 360., 0., 0.);
        let looks = crystal.foot.aim(crystal.normal);
        let cut = crystal.foot.place(crystal.middle);
        for corner in crystal.piece(Half::Lid).into_iter().flatten() {
            let above = dot(sub(crystal.lid.place(corner), cut), looks);
            assert!(above > -0.5, "a corner is {above} above the cut at {tick}");
        }
    }
}

/// The halves are together again before the loop closes, and the crystal is
/// where it began.
#[test]
fn the_pieces_come_back_to_where_they_were() {
    let far = |a: V3, b: V3| {
        let off = sub(a, b);
        dot(off, off).sqrt()
    };
    let (began, ended) = (Crystal::at(0., 0., 0.), Crystal::at(1., 0., 0.));
    for corner in faces().flatten() {
        assert!(far(began.lid.place(corner), began.foot.place(corner)) < 0.01);
        assert!(far(ended.lid.place(corner), ended.foot.place(corner)) < 0.01);
        assert!(far(began.foot.place(corner), ended.foot.place(corner)) < 0.05);
    }
}
