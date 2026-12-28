//! Vector Hive's figure: the same instant always draws the same frame, the
//! figure keeps to the gap the rows leave, a gap too short for it keeps only the
//! floor, and a frame keeps to the layer's budget. The vectors are checked at
//! both ends: each leaves a cell that is open and lands in one that is.

use super::super::frame;
use super::*;
use crate::ambient::draw::{Draw, Frame, Part};
use crate::ambient::{FLOOR, LOOP, MAX_ALPHA};

/// The study's index in the review app's order.
const STUDY: usize = 11;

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

/// The frame the review app draws at the neutral control.
fn drawn(w: f32, h: f32, t: f32, bands: &[(f32, f32)]) -> Frame {
    frame(STUDY, w, h, t, bands, 0.5, false)
}

/// The floor every frame starts with: the whole panel, at the layer's own
/// faint constant.
fn floor(w: f32, h: f32) -> Draw {
    Draw::Quad {
        x: 0.,
        y: 0.,
        w,
        h,
        ink: Ink::Primary,
        alpha: FLOOR,
        part: Part::Floor,
    }
}

/// The gaps a frame may draw in, at the sizes and occupancies above.
fn gaps() -> impl Iterator<Item = (f32, f32, Vec<(f32, f32)>)> {
    SIZES
        .into_iter()
        .flat_map(|(w, h)| occupancies(h).into_iter().map(move |bands| (w, h, bands)))
}

#[test]
fn the_same_instant_draws_the_same_frame_and_the_loop_closes() {
    let bands = [(0., 126.), (307., 433.)];
    for t in [0., 1.25, 5.5, 11.9] {
        let once = drawn(240., 640., t, &bands);
        assert_eq!(once, drawn(240., 640., t, &bands));
        assert_eq!(once, drawn(240., 640., t + LOOP, &bands));
    }
}

#[test]
fn the_figure_turns_with_the_loop() {
    let opened = drawn(240., 640., 0., &[]);
    for t in [3., 6.9] {
        assert_ne!(opened, drawn(240., 640., t, &[]));
    }
}

#[test]
fn the_first_draw_is_always_the_full_panel_floor() {
    for (w, h, bands) in gaps() {
        let frame = drawn(w, h, 3., &bands);
        assert_eq!(frame.draws.first(), Some(&floor(w, h)), "{w}x{h} {bands:?}");
        if !frame.stage.animate {
            assert_eq!(frame.draws.len(), 1, "{w}x{h} {bands:?}");
        }
    }
}

#[test]
fn every_quad_keeps_to_the_gap_and_every_vertex_stays_on_the_panel() {
    for (w, h, bands) in gaps() {
        for k in 0..8 {
            let frame = drawn(w, h, k as f32, &bands);
            let gap = frame.stage;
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

#[test]
fn no_draw_shows_more_than_the_ceiling() {
    for (w, h, bands) in gaps() {
        for draw in drawn(w, h, 5., &bands).draws.iter().skip(1) {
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

#[test]
fn every_path_is_finite_and_wide_enough_to_paint() {
    for (w, h, bands) in gaps() {
        for draw in drawn(w, h, 3., &bands).draws.iter().skip(1) {
            let Draw::Path { points, width, .. } = draw else {
                continue;
            };
            assert!(*width >= 0., "{w}x{h} {bands:?}: {draw:?}");
            assert!(points.len() >= 2, "{w}x{h} {bands:?}: {draw:?}");
            for (x, y) in points {
                assert!(
                    x.is_finite() && y.is_finite(),
                    "{w}x{h} {bands:?}: {draw:?}"
                );
            }
        }
    }
}

#[test]
fn a_gap_too_short_for_a_figure_keeps_only_the_floor() {
    for room in [0., 20., 56.] {
        let bands = [(0., 640. - room - 12.)];
        let frame = drawn(232., 640., 4., &bands);
        assert_eq!(frame.stage.room, room);
        assert!(!frame.stage.animate);
        assert_eq!(frame.draws, vec![floor(232., 640.)]);
    }
}

/// Every phase of the loop, at every size and occupancy the review app checks,
/// holds the rules the single frames above pin: the sweep a release runs whole.
#[test]
#[ignore = "the whole review matrix: run before shipping a study"]
fn the_whole_matrix_holds_every_rule() {
    for (w, h, bands) in gaps() {
        for k in 0..96 {
            let frame = drawn(w, h, k as f32 / 8., &bands);
            let gap = frame.stage;
            assert_eq!(frame.draws.first(), Some(&floor(w, h)), "{w}x{h} {bands:?}");
            if !gap.animate {
                assert_eq!(frame.draws.len(), 1, "{w}x{h} {bands:?} at k={k}");
                continue;
            }
            for draw in frame.draws.iter().skip(1) {
                match draw {
                    Draw::Quad {
                        x,
                        y,
                        w: wide,
                        h: high,
                        alpha,
                        ..
                    } => {
                        assert!(*x >= 0. && *y >= gap.top, "{w}x{h} {bands:?}: {draw:?}");
                        assert!(
                            x + wide <= w + 0.001 && y + high <= gap.bottom + 0.001,
                            "{w}x{h} {bands:?}: {draw:?}"
                        );
                        assert!(*alpha > 0. && *alpha <= MAX_ALPHA, "{draw:?}");
                    }
                    Draw::Path {
                        points,
                        width,
                        alpha,
                        ..
                    } => {
                        assert!(*width >= 0., "{draw:?}");
                        assert!(points.len() >= 2, "{draw:?}");
                        assert!(*alpha > 0. && *alpha <= MAX_ALPHA, "{draw:?}");
                        for (x, y) in points {
                            assert!(x.is_finite() && y.is_finite(), "{draw:?}");
                            assert!(*x > -w && *x < 2. * w && *y > -h && *y < 2. * h, "{draw:?}");
                        }
                    }
                }
            }
        }
    }
}

/// A frame is rebuilt every tick, so what it may hold is bounded.
#[test]
fn a_frame_keeps_to_the_layers_budget() {
    for (w, h, bands) in gaps() {
        for k in 0..48 {
            let count = drawn(w, h, k as f32 / 4., &bands).draws.len();
            assert!(count <= 2_200, "{w}x{h} at {k}: {count} draws");
        }
    }
}

/// Two opposite cells hear both calls together, so a vector leaves a cell that
/// is wide open and finds the opposite one open when it comes back.
#[test]
fn every_vector_leaves_and_lands_through_an_open_cell() {
    let mut flown = 0;
    for m in [-1., 0., 1.] {
        for cell in docks() {
            let (leaves, lands) = Hive::at(0., m, 0.).passes(cell);
            assert!(lands - leaves > 0.2, "{cell:?} flies {leaves} to {lands}");
            for (t, door) in [(leaves, cell), (lands, (-cell.0, -cell.1))] {
                let open: f32 = Hive::at(t, m, 0.).heard(door).iter().sum();
                assert!(open > 0.75, "{door:?} is {open} open at {t} with {m}");
            }
            flown += 1;
        }
    }
    assert!(flown > 24, "{flown} vectors flew");
}

/// A vector comes out of its own cell and ends in the opposite one, and the
/// comb has a cell there.
#[test]
fn a_vector_ends_in_the_cell_opposite_its_own() {
    let hive = Hive::at(0.3, 0., 0.);
    for (n, cell) in docks().enumerate() {
        let opposite = (-cell.0, -cell.1);
        assert!(docks().any(|other| {
            (other.0 - opposite.0).abs() < 1e-3 && (other.1 - opposite.1).abs() < 1e-3
        }));
        for (f, door) in [(0., cell), (1., opposite)] {
            let off = sub(hive.flight(n, cell, f), hive.wall(door, -3.));
            assert!(dot(off, off) < 1., "{cell:?} is {off:?} out at {f}");
        }
    }
}
