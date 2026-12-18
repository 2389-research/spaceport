use super::*;

/// A panel's own pixels, allowing for the float arithmetic in between.
const TOLERANCE: f32 = 1e-3;

/// Every study, at every size the review app checks, in every occupancy.
fn cases() -> impl Iterator<Item = (usize, f32, f32, Vec<(f32, f32)>)> {
    SIZES.into_iter().flat_map(|(w, h)| {
        occupancies(h)
            .into_iter()
            .flat_map(move |bands| studies().map(move |i| (i, w, h, bands.clone())))
    })
}

/// The draws of study `i` in a `w` by `h` panel `seconds` into the loop, at the
/// neutral control.
fn draws(i: usize, w: f32, h: f32, seconds: f32, bands: &[(f32, f32)]) -> Vec<Draw> {
    frame(i, w, h, seconds, bands, 0.5, false).draws
}

#[test]
fn the_same_arguments_always_give_the_same_frame() {
    for (i, w, h, bands) in cases() {
        for seconds in [0., 1.25, 5.5, 11.9] {
            let drawn = frame(i, w, h, seconds, &bands, 0.5, false);
            let again = frame(i, w, h, seconds, &bands, 0.5, false);
            assert_eq!(drawn, again, "{i} {w}x{h} at {seconds}");
        }
    }
}

#[test]
fn the_loop_repeats_every_twelve_seconds() {
    for (i, w, h, bands) in cases() {
        for seconds in [0., 1.25, 5.5, 11.9] {
            let drawn = frame(i, w, h, seconds, &bands, 0.5, false);
            let later = frame(i, w, h, seconds + 12., &bands, 0.5, false);
            assert_eq!(drawn, later, "{i} {w}x{h} at {seconds}");
        }
    }
}

/// The loop closes without a seam and still moves in between: the frame a
/// reveal derives again is the frame the animation had reached.
#[test]
fn the_loop_moves_and_closes() {
    for i in studies() {
        let start = frame(i, 240., 900., 0., &[], 0.5, false);
        assert_ne!(start, frame(i, 240., 900., 3., &[], 0.5, false), "{i}");
        assert_eq!(start, frame(i, 240., 900., 12., &[], 0.5, false), "{i}");
    }
}

#[test]
fn off_and_a_panel_with_no_area_draw_nothing() {
    assert!(frame(0, 232., 640., 0., &[], 0.5, true).draws.is_empty());
    assert!(frame(0, 232., 0., 0., &[], 0.5, false).draws.is_empty());
    assert!(frame(0, 0., 640., 0., &[], 0.5, false).draws.is_empty());
    assert!(frame(0, -232., 640., 0., &[], 0.5, false).draws.is_empty());
}

/// Whatever else a frame holds, it starts over the whole panel with the floor
/// that keeps the rows' contrast, and a panel too short for a figure holds that
/// alone.
#[test]
fn the_first_draw_is_always_the_full_panel_floor() {
    for (i, w, h, bands) in cases() {
        let animate = stage::stage(i, w, h, &bands, false).animate;
        for k in (0..96).step_by(8) {
            let drawn = frame(i, w, h, k as f32 / 8., &bands, 0.5, false);
            let floor = Draw::Quad {
                x: 0.,
                y: 0.,
                w,
                h,
                ink: Ink::Primary,
                alpha: crate::ambient::FLOOR,
                part: Part::Floor,
            };
            assert_eq!(drawn.draws.first(), Some(&floor), "{i} {w}x{h} {bands:?}");
            if !animate {
                assert_eq!(drawn.draws.len(), 1, "{i} {w}x{h} {bands:?}");
            }
        }
    }
}

/// Every quad is inside the panel, and every quad after the floor is inside the
/// gap: the renderer never has to drop a shape of its own accord.
#[test]
fn no_quad_leaves_the_panel_or_the_gap() {
    for (i, w, h, bands) in cases() {
        let stage = stage::stage(i, w, h, &bands, false);
        for k in (0..96).step_by(8) {
            for draw in draws(i, w, h, k as f32 / 8., &bands).iter().skip(1) {
                let Draw::Quad {
                    x, y, w: qw, h: qh, ..
                } = draw
                else {
                    continue;
                };
                let at = format!("{i} {w}x{h} {bands:?} k={k}: {draw:?}");
                assert!(*x >= 0. && *x + *qw <= w + TOLERANCE, "{at}");
                assert!(*y >= stage.top - TOLERANCE, "{at}");
                assert!(*y + *qh <= stage.bottom + TOLERANCE, "{at}");
                assert!(*qw > 0. && *qh > 0., "{at}");
            }
        }
    }
}

/// The clip a frame reports is the gap across the whole panel: the rectangle the
/// painter cuts everything but the floor to.
#[test]
fn the_clip_is_the_gap_across_the_whole_panel() {
    for (i, w, h, bands) in cases() {
        let drawn = frame(i, w, h, 3., &bands, 0.5, false);
        let clip = drawn.clip();
        assert_eq!(clip.x, 0., "{i} {w}x{h} {bands:?}");
        assert_eq!(clip.y, drawn.stage.top, "{i} {w}x{h} {bands:?}");
        assert_eq!(clip.w, w, "{i} {w}x{h} {bands:?}");
        assert_eq!(clip.h, drawn.stage.room, "{i} {w}x{h} {bands:?}");
    }
}

/// Nothing shows more than the ambient layer's ceiling, and nothing shows
/// nothing: every mark in a frame is one the rows can be read over.
#[test]
fn no_draw_shows_more_than_the_ceiling() {
    for (i, w, h, bands) in cases() {
        for k in (0..96).step_by(8) {
            for draw in &draws(i, w, h, k as f32 / 8., &bands) {
                let alpha = match draw {
                    Draw::Quad { alpha, .. } | Draw::Path { alpha, .. } => *alpha,
                };
                assert!(
                    alpha > 0. && alpha <= crate::ambient::MAX_ALPHA,
                    "{i} {w}x{h}: {draw:?}"
                );
            }
        }
    }
}

/// A stroke carries a width and two points to join, a fill a width of zero, and
/// every point of a path is a number: nothing downstream has to guard against a
/// shape that cannot paint.
#[test]
fn every_path_is_finite_and_wide_enough_to_paint() {
    for (i, w, h, bands) in cases() {
        for draw in &draws(i, w, h, 3., &bands) {
            let Draw::Path { points, width, .. } = draw else {
                continue;
            };
            assert!(*width >= 0., "{i} {w}x{h}: {draw:?}");
            assert!(points.len() >= 2, "{i} {w}x{h}: {draw:?}");
            for (x, y) in points {
                assert!(x.is_finite() && y.is_finite(), "{i} {w}x{h}: {draw:?}");
            }
        }
    }
}

/// The control is the only knob the review app has, and it reaches the frame:
/// the same study drawn at either end of it is a different figure.
#[test]
fn the_control_changes_the_frame() {
    for i in studies() {
        let low = frame(i, 240., 900., 1., &[], 0., false);
        let high = frame(i, 240., 900., 1., &[], 1., false);
        assert_ne!(low, high, "{i}");
    }
}

/// A panel the study has full room in shows something bright: a figure drawn at
/// full strength is meant to read at a glance, not as one more wash. A study
/// still to be ported draws the shared readouts alone, which stay under the bar
/// in a crowded gap, so the check follows `INSTRUMENTS`.
#[test]
fn a_full_strength_frame_shows_something_bright() {
    for (i, w, h, bands) in cases() {
        if INSTRUMENTS[i].is_none() {
            continue;
        }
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

/// A frame is a bounded number of draws, even in the largest panel the review
/// app checks: the panel is rebuilt every tick, so a study whose draw count grew
/// with the panel would cost frames.
#[test]
fn a_frame_stays_within_the_review_apps_draw_count() {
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
