use super::*;

/// A panel's own pixels, allowing for the float arithmetic in between.
const TOLERANCE: f32 = 1e-3;

/// Every study, at every size the review app checks, in every occupancy.
fn cases() -> impl Iterator<Item = (usize, f32, f32, Vec<(f32, f32)>)> {
    SIZES.into_iter().flat_map(|(w, h)| {
        occupancies(h)
            .into_iter()
            .flat_map(move |rows| studies().map(move |i| (i, w, h, rows.clone())))
    })
}

#[test]
fn the_same_arguments_always_give_the_same_commands() {
    for (i, w, h, rows) in cases() {
        for time in [0., 1.25, 5.5, 11.9] {
            let frame = commands(i, w, h, time, &rows, 0.5, false);
            assert_eq!(
                frame,
                commands(i, w, h, time, &rows, 0.5, false),
                "{i} {w}x{h} at {time}"
            );
        }
    }
}

#[test]
fn the_loop_repeats_every_twelve_seconds() {
    for (i, w, h, rows) in cases() {
        for time in [0., 1.25, 5.5, 11.9] {
            let frame = commands(i, w, h, time, &rows, 0.5, false);
            let later = commands(i, w, h, time + 12., &rows, 0.5, false);
            assert_eq!(frame, later, "{i} {w}x{h} at {time}");
        }
    }
}

/// The loop closes without a seam and still moves in between: the frame a
/// reveal derives again is the frame the animation had reached.
#[test]
fn the_loop_moves_and_closes() {
    for i in studies() {
        let start = commands(i, 240., 900., 0., &[], 0.5, false);
        assert_ne!(start, commands(i, 240., 900., 3., &[], 0.5, false), "{i}");
        assert_eq!(start, commands(i, 240., 900., 12., &[], 0.5, false), "{i}");
    }
}

#[test]
fn off_and_a_panel_with_no_area_draw_nothing() {
    assert_eq!(commands(0, 232., 640., 0., &[], 0.5, true), Vec::new());
    assert_eq!(commands(0, 232., 0., 0., &[], 0.5, false), Vec::new());
    assert_eq!(commands(0, 0., 640., 0., &[], 0.5, false), Vec::new());
    assert_eq!(commands(0, -232., 640., 0., &[], 0.5, false), Vec::new());
}

/// Whatever else a frame holds, it starts over the whole panel with the floor
/// that keeps the rows' contrast, and a panel too short for a figure holds that
/// alone.
#[test]
fn the_first_command_is_always_the_full_panel_floor() {
    for (i, w, h, rows) in cases() {
        let animate = layout(i, w, h, &rows, false).animate;
        for k in (0..96).step_by(8) {
            let frame = commands(i, w, h, k as f32 / 8., &rows, 0.5, false);
            let floor = Command::Quad {
                x: 0.,
                y: 0.,
                w,
                h,
                c: Ink::Primary,
                a: crate::ambient::FLOOR,
            };
            assert_eq!(frame.first(), Some(&floor), "{i} {w}x{h} {rows:?}");
            if !animate {
                assert_eq!(frame.len(), 1, "{i} {w}x{h} {rows:?}");
            }
        }
    }
}

/// Every quad is inside the panel, and every quad after the floor is inside the
/// gap: the renderer never has to drop a shape of its own accord.
#[test]
fn no_quad_leaves_the_panel_or_the_gap() {
    for (i, w, h, rows) in cases() {
        let stage = layout(i, w, h, &rows, false);
        for k in (0..96).step_by(8) {
            for command in commands(i, w, h, k as f32 / 8., &rows, 0.5, false)
                .iter()
                .skip(1)
            {
                let Command::Quad {
                    x, y, w: qw, h: qh, ..
                } = command
                else {
                    continue;
                };
                let at = format!("{i} {w}x{h} {rows:?} k={k}: {command:?}");
                assert!(*x >= 0. && *x + *qw <= w + TOLERANCE, "{at}");
                assert!(*y >= stage.top - TOLERANCE, "{at}");
                assert!(*y + *qh <= stage.bottom + TOLERANCE, "{at}");
                assert!(*qw > 0. && *qh > 0., "{at}");
            }
        }
    }
}

/// Nothing shows more than the ambient layer's ceiling, and nothing shows
/// nothing: every mark in a frame is one the rows can be read over.
#[test]
fn no_command_shows_more_than_the_ceiling() {
    let cap = crate::ambient::MAX_ALPHA;
    for (i, w, h, rows) in cases() {
        for k in (0..96).step_by(8) {
            for command in &commands(i, w, h, k as f32 / 8., &rows, 0.5, false) {
                let a = match command {
                    Command::Quad { a, .. }
                    | Command::Stroke { a, .. }
                    | Command::Fill { a, .. } => *a,
                };
                assert!(a > 0. && a <= cap, "{i} {w}x{h}: {command:?}");
            }
        }
    }
}

/// A stroke has a width and two points to join, and every point of a path is a
/// number: nothing downstream has to guard against a shape that cannot paint.
#[test]
fn every_path_is_finite_and_wide_enough_to_paint() {
    for (i, w, h, rows) in cases() {
        for command in &commands(i, w, h, 3., &rows, 0.5, false) {
            let points = match command {
                Command::Quad { .. } => continue,
                Command::Stroke { d, p, .. } => {
                    assert!(*d >= 0., "{i} {w}x{h}: {command:?}");
                    p
                }
                Command::Fill { p, .. } => p,
            };
            assert!(points.len() >= 2, "{i} {w}x{h}: {command:?}");
            for (x, y) in points {
                assert!(x.is_finite() && y.is_finite(), "{i} {w}x{h}: {command:?}");
            }
        }
    }
}

/// The control is the only knob the review app has, and it reaches the frame:
/// the same study drawn at either end of it is a different figure.
#[test]
fn the_control_changes_the_frame() {
    for i in studies() {
        let low = commands(i, 240., 900., 1., &[], 0., false);
        let high = commands(i, 240., 900., 1., &[], 1., false);
        assert_ne!(low, high, "{i}");
    }
}
