//! Switchyard's figure: the same instant always draws the same frame, the figure
//! keeps to the gap the rows leave, a gap too short for it keeps only the floor,
//! and a frame keeps to the layer's budget. The exchange is checked as one: the
//! half turn puts every packet where its new track begins, and no packet jumps.

use super::super::frame;
use super::*;
use crate::ambient::draw::{Draw, Frame, Part};
use crate::ambient::space::{dot, sub};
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

/// How far apart two points of the stage are.
fn apart(a: V3, b: V3) -> f32 {
    let off = sub(a, b);
    dot(off, off).sqrt()
}

/// A packet starts the loop in its own bank and ends it in the socket opposite,
/// on the other hand, for the table has turned it round.
#[test]
fn every_packet_changes_places_with_the_one_opposite() {
    let (began, ended) = (Yard::at(0., 0., 0.), Yard::at(1., 0., 0.));
    for bank in 0..BANKS.len() {
        for lane in lanes() {
            let (leg, home) = ended.packet(bank, lane);
            assert_eq!(leg, Leg::Leaving);
            let (_, opposite) = began.packet(1 - bank, -lane);
            let off = apart(home.at, opposite.at);
            assert!(off < 0.5, "{bank}/{lane} ends {off} from its socket");
        }
    }
}

/// Nothing jumps: not as a packet boards the table, rides it or leaves it.
#[test]
fn no_packet_jumps_between_two_ticks() {
    const TICKS: usize = 1440;
    for bank in 0..BANKS.len() {
        for lane in lanes() {
            for tick in 0..TICKS {
                let at = |tick: usize| {
                    let yard = Yard::at(tick as f32 / TICKS as f32, 0., 0.);
                    yard.packet(bank, lane).1.at
                };
                let moved = apart(at(tick), at(tick + 1));
                assert!(moved < 3., "{bank}/{lane} moved {moved} at {tick}");
            }
        }
    }
}

/// The table turns only while it is clear of its well, with every packet aboard.
#[test]
fn the_table_turns_only_with_every_packet_aboard() {
    let mut turning = 0;
    for tick in 0..720 {
        let t = tick as f32 / 720.;
        let off = turn(t).abs().min((turn(t) - PI).abs());
        if off < 0.12 {
            continue;
        }
        turning += 1;
        assert!(lift(t) > 0.9, "the table turns in its well at {t}");
        let yard = Yard::at(t, 0., 0.);
        for lane in lanes() {
            assert_eq!(yard.packet(0, lane).0, Leg::Aboard, "{lane} at {t}");
        }
    }
    assert!(turning > 80, "it turned for {turning} ticks");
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
