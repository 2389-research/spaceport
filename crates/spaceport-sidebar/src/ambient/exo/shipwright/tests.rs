//! Shipwright's figure: the same instant always draws the same frame, the figure
//! keeps to the gap the rows leave, a gap too short for it keeps only the floor,
//! and a frame keeps to the layer's budget. The craft is checked as a build: its
//! parts are home before it lights its engines, and none of them jumps.

use super::super::frame;
use super::*;
use crate::ambient::draw::{Draw, Frame, Part};
use crate::ambient::stage::StageKind;
use crate::ambient::{FLOOR, LOOP, MAX_ALPHA};

/// The study's index in the review app's order.
const STUDY: usize = 12;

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

/// The parts pull apart as the loop runs, and the control sets how far they go:
/// separation is what the review app's drag asks for.
#[test]
fn the_parts_separate_with_the_loop_and_the_control() {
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

/// Every piece is home and still while the engines burn: a craft that lit them
/// with a wing off would be another story.
#[test]
fn the_engines_burn_only_on_a_whole_craft() {
    let mut burning = 0;
    for tick in 0..720 {
        let t = tick as f32 / 720.;
        if burn(t) < 0.05 {
            continue;
        }
        burning += 1;
        for (n, piece) in PIECES.iter().enumerate() {
            let home = home(t, n);
            assert!(home > 0.999, "{piece:?} is only {home} home at {t}");
        }
    }
    assert!(burning > 150, "they burned for {burning} ticks");
}

/// No piece jumps along its guide, and each is back where it began when the
/// loop closes.
#[test]
fn no_piece_jumps_and_each_ends_where_it_began() {
    const TICKS: usize = 1440;
    for (n, piece) in PIECES.iter().enumerate() {
        assert_eq!(home(0., n), 0., "{piece:?} starts off its guide");
        assert!(home(1., n) < 1e-6, "{piece:?} is not off at the end");
        for tick in 0..TICKS {
            let at = |tick: usize| home(tick as f32 / TICKS as f32, n);
            let moved = (at(tick + 1) - at(tick)).abs();
            assert!(moved < 0.05, "{piece:?} moved {moved} at {tick}");
        }
    }
}
