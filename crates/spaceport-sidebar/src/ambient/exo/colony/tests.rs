//! Colony's figure: the same instant always draws the same frame, the figure
//! keeps to the gap the rows leave, a gap too short for it keeps only the floor,
//! and a frame keeps to the layer's budget. The colony is checked as one: its
//! cells share out the whole dish, and the one that has divided is the one the
//! loop began with.

use super::super::{StageKind, frame};
use super::*;
use crate::ambient::draw::{Draw, Part};
use crate::ambient::stage::stage;
use crate::ambient::{FLOOR, LOOP, MAX_ALPHA};

/// The study's index in the review app's order.
const STUDY: usize = 6;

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

/// One frame of the study's figure in the panel and gap the bands leave.
fn studied(w: f32, h: f32, seconds: f32, bands: &[(f32, f32)]) -> crate::ambient::draw::Frame {
    frame(STUDY, w, h, seconds, bands, 0.5, false)
}

#[test]
fn the_same_instant_draws_the_same_frame_and_the_loop_closes() {
    let bands = [(0., 126.), (307., 433.)];
    for t in [0., 1.25, 5.5, 11.9] {
        let once = studied(240., 640., t, &bands);
        assert_eq!(once, studied(240., 640., t, &bands));
        assert_eq!(once, studied(240., 640., t + LOOP, &bands));
    }
}

#[test]
fn the_figure_turns_with_the_loop() {
    let opened = studied(240., 640., 0., &[]);
    for t in [3., 6.9] {
        assert_ne!(opened, studied(240., 640., t, &[]));
    }
}

#[test]
fn every_quad_keeps_to_the_gap_and_every_vertex_stays_on_the_panel() {
    for (w, h) in SIZES {
        for bands in occupancies(h) {
            let gap = stage(STUDY, w, h, &bands, false);
            for k in 0..8 {
                let frame = studied(w, h, k as f32, &bands);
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

#[test]
fn a_gap_too_short_for_a_figure_keeps_only_the_floor() {
    for room in [0., 20., 56.] {
        let bands = [(0., 640. - room - 12.)];
        let gap = stage(STUDY, 232., 640., &bands, false);
        assert_eq!(gap.room, room);
        assert_eq!(gap.kind, StageKind::Quiet);
        assert_eq!(
            studied(232., 640., 4., &bands).draws,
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

/// Nothing the study draws opens past the ambient layer's ceiling, and a panel
/// it does not animate in keeps the floor alone.
#[test]
fn nothing_opens_past_the_ambient_ceiling() {
    for (w, h) in SIZES {
        for bands in occupancies(h) {
            for k in 0..8 {
                let frame = studied(w, h, k as f32, &bands);
                for draw in &frame.draws {
                    let alpha = match draw {
                        Draw::Quad { alpha, .. } | Draw::Path { alpha, .. } => *alpha,
                    };
                    assert!(
                        (0. ..=MAX_ALPHA).contains(&alpha),
                        "{w}x{h} {bands:?}: {draw:?}"
                    );
                }
                if !frame.stage.animate {
                    assert_eq!(frame.draws.len(), 1, "{w}x{h} {bands:?}");
                }
            }
        }
    }
}

/// Every path the study draws is a line or an area the painter can close: at
/// least two finite points.
#[test]
fn every_path_carries_two_finite_points() {
    for (w, h) in SIZES {
        for bands in occupancies(h) {
            for k in 0..8 {
                for draw in &studied(w, h, k as f32, &bands).draws {
                    if let Draw::Path { points, .. } = draw {
                        assert!(points.len() >= 2, "{w}x{h}: {draw:?}");
                    }
                }
            }
        }
    }
}

/// The first draw is always the floor over the whole panel, before the figure.
#[test]
fn the_floor_comes_first() {
    for (w, h) in SIZES {
        for bands in occupancies(h) {
            for k in [0., 4., 6.] {
                let frame = studied(w, h, k, &bands);
                assert_eq!(
                    frame.draws[0],
                    Draw::Quad {
                        x: 0.,
                        y: 0.,
                        w,
                        h,
                        ink: Ink::Primary,
                        alpha: FLOOR,
                        part: Part::Floor,
                    },
                    "{w}x{h} {bands:?} at {k}"
                );
            }
        }
    }
}

/// The area a cell's ground covers.
fn area(ground: &[(f32, f32)]) -> f32 {
    let next = |n: usize| ground[(n + 1) % ground.len()];
    let twice: f32 = (0..ground.len())
        .map(|n| ground[n].0 * next(n).1 - next(n).0 * ground[n].1)
        .sum();
    twice.abs() / 2.
}

/// The cells leave no ground over and claim none twice, through the division
/// and wherever the review control is.
#[test]
fn the_cells_share_out_the_whole_dish() {
    let dish: Vec<(f32, f32)> = (0..EDGE).map(|n| rim(n, 1.)).collect();
    let whole = area(&dish);
    for step in 0..120 {
        for m in [-1., 0., 1.] {
            let colony = Colony::at(step as f32 / 120., m, 0.);
            let held: f32 = colony.cells().iter().map(|cell| area(&cell.ground)).sum();
            let off = (held - whole).abs() / whole;
            assert!(off < 0.002, "{off} of the dish is lost at {step} with {m}");
        }
    }
}

/// Every cell ends the loop in the next one's place, holding what that one held,
/// and the last has been crowded out: the colony has no seam.
#[test]
fn each_cell_ends_where_the_next_began() {
    let (began, ended) = (Colony::at(0., 0., 0.), Colony::at(1., 0., 0.));
    assert_eq!(began.nuclei.len(), CELLS);
    assert_eq!(ended.nuclei.len(), CELLS + 1);
    for (n, (a, b)) in began.nuclei.iter().zip(&ended.nuclei).enumerate() {
        let off = (a.at.0 - b.at.0).hypot(a.at.1 - b.at.1);
        assert!(off < 0.02, "place {n} is {off} off");
        assert!((a.queen - b.queen).abs() < 1e-3, "place {n} changes rank");
        let taller = (began.height(a) - ended.height(b)).abs();
        assert!(taller < 0.02, "place {n} is {taller} off its height");
        let gained = area(&began.ground(n)) - area(&ended.ground(n));
        assert!(gained.abs() < 1., "place {n} gains {gained}");
    }
    assert!(
        ended.ground(CELLS).is_empty(),
        "the last cell is still there"
    );
}

/// The queen really divides: for a while two of her stand side by side.
#[test]
fn two_queens_stand_apart_in_the_middle_of_a_division() {
    let colony = Colony::at(0.5, 0., 0.);
    let queens: Vec<Cell> = colony
        .cells()
        .into_iter()
        .filter(|c| c.nucleus.queen > 0.6)
        .collect();
    assert_eq!(queens.len(), 2);
    let (a, b) = (queens[0].nucleus.at, queens[1].nucleus.at);
    assert!((a.0 - b.0).hypot(a.1 - b.1) > 30., "{a:?} and {b:?}");
}

/// A frame is rebuilt every tick, so what it may hold is bounded.
#[test]
fn a_frame_keeps_to_the_layers_budget() {
    for (w, h) in SIZES {
        for bands in occupancies(h) {
            for k in 0..48 {
                let drawn = studied(w, h, k as f32 / 4., &bands).draws.len();
                assert!(drawn <= 2_000, "{w}x{h} at {k}: {drawn} draws");
            }
        }
    }
}
