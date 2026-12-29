//! Cymatics' figure: the same instant always draws the same frame, the figure
//! keeps to the gap the rows leave, a gap too short for it keeps only the floor,
//! and a frame keeps to the layer's budget. The drop is checked as one body: the
//! beads break from its tips and land on them, and its skin has no seam.

use super::super::frame;
use super::*;
use crate::ambient::draw::{Draw, Frame, Part};
use crate::ambient::{FLOOR, LOOP, MAX_ALPHA};

/// The study's index in the review app's order.
const STUDY: usize = 10;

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

/// How far apart two points of the stage are.
fn apart(a: V3, b: V3) -> f32 {
    let off = sub(a, b);
    dot(off, off).sqrt()
}

/// A bead breaks from the tip of a lobe and lands on one: at both ends of its
/// flight it stands at the skin.
#[test]
fn the_beads_leave_and_land_on_the_tips_of_the_star() {
    for (t, gone) in [(LEAVES, 0.), (LANDS, 1.)] {
        let drop = Drop::at(t, 0., 0.);
        for lobe in 0..LOBES {
            let (at, _) = drop.bead(lobe, gone);
            let tip = drop.skin(PI / 2., drop.bearing(lobe, gone));
            let off = apart(at, tip);
            assert!(off < 6., "bead {lobe} is {off} from its tip at {t}");
        }
    }
}

/// The drop has turned by one lobe when the loop closes, so its skin is the
/// skin it began with, wherever the review control is.
#[test]
fn the_skin_has_no_seam_where_the_loop_closes() {
    for m in [-1., 0., 1.] {
        let (began, ended) = (Drop::at(0., m, 0.), Drop::at(1., m, 0.));
        for step in 0..40 {
            let about = TAU * step as f32 / 40.;
            let was = began.skin(1.3, about + TAU / LOBES as f32);
            let off = apart(was, ended.skin(1.3, about));
            assert!(off < 0.05, "the skin is {off} out at {about} with {m}");
        }
    }
}
