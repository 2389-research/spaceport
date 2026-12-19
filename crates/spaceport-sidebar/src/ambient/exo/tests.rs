//! What every Exo Array frame promises whatever study is drawn on it: off and
//! an empty panel draw nothing, the floor comes first, a gap too short for a
//! figure keeps only that, and nothing a study adds leaves the panel, reaches
//! past the ambient ceiling or carries a shape that cannot be painted.

use super::*;
use crate::ambient::draw::{Draw, Part};

mod ornaments;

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

/// Every instrument in the handoff's order.
fn studies() -> impl Iterator<Item = usize> {
    0..INSTRUMENTS.len()
}

/// Every study, at every size the handoff checks, in every occupancy.
fn cases() -> impl Iterator<Item = (usize, f32, f32, Vec<(f32, f32)>)> {
    SIZES.into_iter().flat_map(|(w, h)| {
        occupancies(h)
            .into_iter()
            .flat_map(move |bands| studies().map(move |i| (i, w, h, bands.clone())))
    })
}

/// Everything a frame promises, for study `i` in a `w` by `h` panel over
/// `bands`, `seconds` into the loop: the floor first, the floor alone when the
/// gap is too short, and every mark one a study may paint.
fn check(i: usize, w: f32, h: f32, bands: &[(f32, f32)], seconds: f32) {
    let drawn = frame(i, w, h, seconds, bands, 0.5, false);
    let at = format!("{i} {w}x{h} {bands:?} at {seconds}");
    let floor = Draw::Quad {
        x: 0.,
        y: 0.,
        w,
        h,
        ink: Ink::Primary,
        alpha: crate::ambient::FLOOR,
        part: Part::Floor,
    };
    assert_eq!(drawn.draws.first(), Some(&floor), "{at}");
    if !drawn.stage.animate {
        assert_eq!(drawn.draws.len(), 1, "{at}");
        return;
    }
    // Every study but the floor is the shared readouts plus its own figure, so
    // an animating frame always holds more than the floor.
    assert!(drawn.draws.len() > 1, "{at}");
    for draw in drawn.draws.iter().skip(1) {
        let (alpha, points) = match draw {
            Draw::Quad {
                x,
                y,
                w: qw,
                h: qh,
                alpha,
                ..
            } => {
                let inside = *x >= 0. && *x + *qw <= w + 1e-3;
                let tall = *y >= drawn.stage.top - 1e-3 && *y + *qh <= drawn.stage.bottom + 1e-3;
                assert!(inside && tall, "{at}: {draw:?}");
                assert!(*qw > 0. && *qh > 0., "{at}: {draw:?}");
                (*alpha, None)
            }
            Draw::Path {
                points,
                width,
                alpha,
                ..
            } => {
                assert!(*width >= 0. && points.len() >= 2, "{at}: {draw:?}");
                (*alpha, Some(points))
            }
        };
        assert!(
            alpha > 0. && alpha <= crate::ambient::MAX_ALPHA,
            "{at}: {draw:?}"
        );
        for (x, y) in points.into_iter().flatten() {
            assert!(x.is_finite() && y.is_finite(), "{at}: {draw:?}");
        }
    }
}

#[test]
fn off_and_a_panel_with_no_area_draw_nothing() {
    for i in studies() {
        assert!(frame(i, 232., 640., 0., &[], 0.5, true).draws.is_empty());
        assert!(frame(i, 232., 0., 0., &[], 0.5, false).draws.is_empty());
        assert!(frame(i, 0., 640., 0., &[], 0.5, false).draws.is_empty());
        assert!(frame(i, -232., 640., 0., &[], 0.5, false).draws.is_empty());
    }
}

#[test]
fn the_same_arguments_always_give_the_same_frame() {
    for (i, w, h, bands) in cases() {
        for seconds in [0., 1.25, 5.5, 11.9] {
            let drawn = frame(i, w, h, seconds, &bands, 0.5, false);
            assert_eq!(drawn, frame(i, w, h, seconds, &bands, 0.5, false), "{i}");
        }
    }
}

#[test]
fn the_loop_repeats_every_twelve_seconds() {
    for (i, w, h, bands) in cases() {
        for seconds in [0., 1.25, 5.5, 11.9] {
            let drawn = frame(i, w, h, seconds, &bands, 0.5, false);
            let later = frame(i, w, h, seconds + crate::ambient::LOOP, &bands, 0.5, false);
            assert_eq!(drawn, later, "{i} {w}x{h} at {seconds}");
        }
    }
}

/// A whole loop still moves: the frame a reveal derives again is not the frame
/// the panel opened on.
#[test]
fn the_figure_turns_with_the_loop() {
    for i in studies() {
        let start = frame(i, 240., 900., 0., &[], 0.5, false);
        assert_ne!(start, frame(i, 240., 900., 3., &[], 0.5, false), "{i}");
    }
}

/// The control is the only knob the handoff has, and it reaches every study.
#[test]
fn the_control_changes_the_frame() {
    for i in studies() {
        let low = frame(i, 240., 900., 1., &[], 0., false);
        let high = frame(i, 240., 900., 1., &[], 1., false);
        assert_ne!(low, high, "{i}");
    }
}

/// A gap at or under the quiet room keeps only the floor: there is no figure to
/// draw and no readout to fill.
#[test]
fn a_gap_too_short_for_a_figure_keeps_only_the_floor() {
    for i in studies() {
        for room in [0., 20., 56.] {
            let bands = [(0., 640. - room - 12.)];
            let drawn = frame(i, 232., 640., 4., &bands, 0.5, false);
            assert_eq!(drawn.stage.room, room, "{i}");
            assert_eq!(drawn.stage.kind, StageKind::Quiet, "{i}");
            assert_eq!(drawn.draws.len(), 1, "{i}");
        }
    }
}

#[test]
fn every_animate_stage_keeps_twelve_pixels_off_its_bands() {
    for (i, w, h, bands) in cases() {
        let stage = frame(i, w, h, 0., &bands, 0.5, false).stage;
        if !stage.animate {
            continue;
        }
        for (lo, hi) in &bands {
            assert!(
                stage.bottom <= lo - 12. || stage.top >= hi + 12.,
                "{i} {w}x{h} {bands:?} gave {stage:?}"
            );
        }
    }
}

#[test]
fn every_sampled_frame_keeps_the_shared_contract() {
    for (i, w, h, bands) in cases() {
        for k in (0..96).step_by(12) {
            check(i, w, h, &bands, k as f32 / 8.);
        }
    }
}

/// The handoff's whole matrix: every study at every size, occupancy and phase.
/// Slow enough to be run by hand rather than on every edit.
#[test]
#[ignore = "the whole review matrix: sixteen studies at ninety-six phases"]
fn the_whole_review_matrix_keeps_the_shared_contract() {
    for (i, w, h, bands) in cases() {
        for k in 0..96 {
            check(i, w, h, &bands, k as f32 / 8.);
        }
    }
}

/// A panel the study has full room in shows something bright: a figure drawn at
/// full strength is meant to read at a glance, not as one more wash.
#[test]
fn a_full_strength_frame_shows_something_bright() {
    for (i, w, h, bands) in cases() {
        for k in (0..96).step_by(8) {
            let drawn = frame(i, w, h, k as f32 / 8., &bands, 0.5, false);
            if drawn.stage.strength < 1. {
                continue;
            }
            let bright = drawn
                .draws
                .iter()
                .map(|draw| match draw {
                    Draw::Quad { alpha, .. } | Draw::Path { alpha, .. } => *alpha,
                })
                .fold(0., f32::max);
            assert!(bright > 0.4, "{i} {w}x{h} {bands:?} k={k}: {bright}");
        }
    }
}

/// A frame is a bounded number of draws, even in the largest panel the handoff
/// checks: the panel is rebuilt every tick, so a study whose draw count grew
/// with the panel would cost frames.
#[test]
fn a_frame_stays_within_the_handoffs_draw_count() {
    for (i, w, h, bands) in cases() {
        let ceiling = if w >= 400. { 6000 } else { 3000 };
        for k in (0..96).step_by(8) {
            let drawn = frame(i, w, h, k as f32 / 8., &bands, 0.5, false);
            assert!(
                drawn.draws.len() < ceiling,
                "{i} {w}x{h} {bands:?} at {k}: {} draws",
                drawn.draws.len()
            );
        }
    }
}

/// An index past the Exo Array's span table is not a study: the stage lays out
/// at the first span rather than panicking on a caller's arithmetic, and a frame
/// asks for such a stage before it guards the study itself.
#[test]
fn an_index_past_the_span_table_lays_out_at_the_first_one() {
    let first = frame(0, 232., 640., 3., &[], 0.5, false).stage;
    for i in [studies().count(), studies().count() + 1, 64] {
        let past = frame(i, 232., 640., 3., &[], 0.5, false);
        assert_eq!(past.stage.span, first.span, "{i}");
        assert_eq!(past.stage.scale_x, first.scale_x, "{i}");
        assert_eq!(past.stage.scale_y, first.scale_y, "{i}");
        assert_eq!(past.stage.room, first.room, "{i}");
        assert!(past.stage.animate, "{i}");
        assert!(past.draws.len() > 1, "{i}");
    }
}
