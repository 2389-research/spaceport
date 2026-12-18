//! What the blocked beacon promises: the frame an off layer makes while no
//! agent is blocked, one small bounded mark in the gap while one is, that mark
//! at its brightest in the frame a reduced-motion hold keeps, and a frame that
//! is a pure function of its arguments.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;
use crate::ambient::{
    FLOOR, LOOP, MAX_ALPHA,
    draw::Draw,
    stage::{QUIET_ROOM, StageKind},
};
use core::prelude::v1::test;

/// The panels the beacon is checked in: the sidebar at its own width, a little
/// wider, short and wide, tall and narrow, and large.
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

/// The blocked counts a frame is checked at: a clear fleet, one agent, and a
/// fleet far larger than any sidebar lists.
const COUNTS: [u32; 3] = [0, 1, 64];

/// Every size, in every occupancy.
fn panels() -> impl Iterator<Item = (f32, f32, Vec<(f32, f32)>)> {
    SIZES
        .into_iter()
        .flat_map(|(w, h)| occupancies(h).into_iter().map(move |bands| (w, h, bands)))
}

/// The mark's draws: everything after the floor, which is every draw the
/// beacon makes in the blocked ink.
fn mark(frame: &Frame) -> impl Iterator<Item = &Draw> {
    frame.draws.iter().skip(1)
}

/// The most the mark of `frame` shows, or 0 when it has no mark.
fn lit(frame: &Frame) -> f32 {
    mark(frame)
        .map(|draw| match draw {
            Draw::Quad { alpha, .. } | Draw::Path { alpha, .. } => *alpha,
        })
        .fold(0., f32::max)
}

/// Nothing blocked is the frame an off layer makes: no draws at all, not even
/// the floor, and a stage that never animates. The panel therefore reads as it
/// does with the ambient scene off.
#[test]
fn nothing_blocked_makes_the_frame_an_off_layer_makes() {
    for (w, h, bands) in panels() {
        let clear = frame(w, h, 3., &bands, 0);
        assert_eq!(clear.draws, Vec::new(), "{w}x{h} {bands:?}");
        assert_eq!(clear.stage.kind, StageKind::Off, "{w}x{h}");
        assert!(!clear.stage.animate, "{w}x{h}");
    }
}

/// Anything blocked lights one mark: the floor every study lays, and then the
/// mark alone, in the blocked ink and nothing else.
#[test]
fn any_blocked_agent_lights_one_mark_in_the_blocked_ink() {
    for (w, h, bands) in panels() {
        let drawn = frame(w, h, 0., &bands, 1);
        // A panel with no room for a mark keeps its floor alone, as a study's
        // figure does.
        if !drawn.stage.animate {
            assert_eq!(drawn.draws.len(), 1, "{w}x{h} {bands:?}");
            continue;
        }
        let mark: Vec<&Draw> = mark(&drawn).collect();
        assert!(!mark.is_empty(), "{w}x{h} {bands:?} lit no mark");
        for draw in mark {
            let ink = match draw {
                Draw::Quad { ink, .. } | Draw::Path { ink, .. } => *ink,
            };
            assert_eq!(ink, Ink::Blocked, "{w}x{h} {bands:?}: {draw:?}");
        }
    }
}

/// The count only asks whether anything is blocked: one agent and a fleet far
/// larger light the same one mark, so the scene cannot grow with the fleet.
#[test]
fn one_blocked_agent_and_sixty_four_light_the_same_mark() {
    for (w, h, bands) in panels() {
        for seconds in [0., 2.5, 7.75] {
            assert_eq!(
                frame(w, h, seconds, &bands, 1),
                frame(w, h, seconds, &bands, 64),
                "{w}x{h} {bands:?} at {seconds}"
            );
        }
    }
}

/// A reduced-motion hold keeps the loop's first frame, and that frame is the
/// mark at its brightest: a blocked agent still reads blocked with motion off.
#[test]
fn the_frame_a_reduced_motion_hold_keeps_is_the_full_mark() {
    for (w, h, bands) in panels() {
        let held = frame(w, h, 0., &bands, 2);
        if !held.stage.animate {
            continue;
        }
        let at = format!("{w}x{h} {bands:?}");
        let full = lit(&held);
        // A gap at full strength shows the mark as something the eye finds; a
        // narrower one fades it, exactly as a study fades its figure there.
        if held.stage.strength == 1. {
            assert!(
                full > FLOOR + 0.05,
                "{at}: the held mark only reached {full}"
            );
        }
        for step in 0..LOOP as usize * 8 {
            let later = frame(w, h, step as f32 / 8., &bands, 2);
            assert!(
                lit(&later) <= full + 1e-6,
                "{at}: {} is brighter than the frame the hold keeps",
                step as f32 / 8.
            );
        }
    }
}

/// The mark breathes: half a loop after the frame a hold keeps, the mark is
/// dimmer, and it never goes out — a blocked agent is never drawn as clear.
#[test]
fn the_mark_breathes_without_going_out() {
    for (w, h, bands) in panels() {
        let start = frame(w, h, 0., &bands, 1);
        if !start.stage.animate {
            continue;
        }
        let half = frame(w, h, LOOP / 2., &bands, 1);
        assert_ne!(start, half, "{w}x{h} {bands:?} never moves");
        assert!(
            lit(&half) < lit(&start),
            "{w}x{h} {bands:?} is as bright at half a loop"
        );
        assert!(lit(&half) > 0., "{w}x{h} {bands:?}: the mark went out");
    }
}

/// The scene is a function of its arguments, and its loop closes: the same
/// instant and a whole turn later give the same frame.
#[test]
fn the_same_arguments_give_the_same_frame_and_the_loop_closes() {
    for (w, h, bands) in panels() {
        for blocked in COUNTS {
            for seconds in [0., 1.25, 5.5, 11.9] {
                let drawn = frame(w, h, seconds, &bands, blocked);
                assert_eq!(drawn, frame(w, h, seconds, &bands, blocked));
                assert_eq!(drawn, frame(w, h, seconds + LOOP, &bands, blocked));
            }
        }
    }
}

#[test]
fn off_and_a_panel_with_no_area_draw_nothing() {
    assert!(frame(232., 640., 0., &[], 1).draws.len() > 1);
    assert!(frame(232., 0., 0., &[], 1).draws.is_empty());
    assert!(frame(0., 640., 0., &[], 1).draws.is_empty());
    assert!(frame(-232., 640., 0., &[], 1).draws.is_empty());
}

/// A gap at or under the quiet room keeps only the floor: there is no room for
/// a mark, as there is none for a study's figure.
#[test]
fn a_gap_too_short_for_a_mark_keeps_only_the_floor() {
    for room in [0., 20., QUIET_ROOM] {
        let bands = [(0., 640. - room - 12.)];
        let drawn = frame(232., 640., 4., &bands, 3);
        assert_eq!(drawn.stage.room, room);
        assert_eq!(drawn.stage.kind, StageKind::Quiet);
        assert_eq!(drawn.draws.len(), 1);
    }
}

/// The mark is one small bounded element: every point of it lies in the gap and
/// close to the middle of it, at every panel size, so the scene never reaches a
/// row and never draws a field.
#[test]
fn the_mark_stays_small_and_inside_the_gap() {
    /// The furthest the mark reaches from the middle of the gap, in pixels: its
    /// own radius and the outermost glow of the lamp, at the widest scale.
    const REACH: f32 = 40.;
    for (w, h, bands) in panels() {
        let drawn = frame(w, h, 3., &bands, 1);
        if !drawn.stage.animate {
            continue;
        }
        let at = format!("{w}x{h} {bands:?}");
        let clip = drawn.clip();
        let (middle_x, middle_y) = (drawn.stage.x, drawn.stage.y);
        for draw in mark(&drawn) {
            let points = match draw {
                Draw::Quad { x, y, w, h, .. } => vec![(*x, *y), (x + w, y + h)],
                Draw::Path { points, .. } => points.clone(),
            };
            for (x, y) in points {
                assert!(x.is_finite() && y.is_finite(), "{at}: {draw:?}");
                assert!(
                    (x - middle_x).abs() <= REACH && (y - middle_y).abs() <= REACH,
                    "{at}: ({x}, {y}) is not a small mark at ({middle_x}, {middle_y})"
                );
                assert!(y >= clip.y && y <= clip.y + clip.h, "{at}: {draw:?}");
            }
        }
    }
}

/// Every draw is a shape the painter may paint: under the ambient ceiling,
/// finite, and clear of the rows the sidebar measured.
#[test]
fn every_draw_stays_inside_the_ambient_ceiling() {
    for (w, h, bands) in panels() {
        for blocked in COUNTS {
            for k in (0..96).step_by(6) {
                let drawn = frame(w, h, k as f32 / 8., &bands, blocked);
                let at = format!("{w}x{h} {bands:?} at {}", k as f32 / 8.);
                for draw in &drawn.draws {
                    let alpha = match draw {
                        Draw::Quad {
                            x, w: qw, alpha, ..
                        } => {
                            assert!(*x >= 0. && *x + *qw <= w + 1e-3, "{at}: {draw:?}");
                            *alpha
                        }
                        Draw::Path { alpha, .. } => *alpha,
                    };
                    assert!(alpha > 0. && alpha <= MAX_ALPHA, "{at}: {draw:?}");
                }
                // The floor is the whole panel; the mark is cut to the gap.
                for draw in mark(&drawn) {
                    let points = match draw {
                        Draw::Quad {
                            x, y, w: qw, h: qh, ..
                        } => {
                            assert!(*qw > 0. && *qh > 0., "{at}: {draw:?}");
                            vec![(*x, *y), (x + qw, y + qh)]
                        }
                        Draw::Path { points, .. } => points.clone(),
                    };
                    for (x, y) in points {
                        assert!(x.is_finite() && y.is_finite(), "{at}: {draw:?}");
                        assert!(
                            y >= drawn.stage.top - 1e-3 && y <= drawn.stage.bottom + 1e-3,
                            "{at}: {draw:?}"
                        );
                    }
                }
            }
        }
    }
}

/// One mark costs six draws however large the fleet, so the scene stays far
/// under the review app's ceiling at a sidebar's width and at a wide one.
#[test]
fn a_frame_stays_within_the_review_apps_draw_count() {
    for (w, h, bands) in panels() {
        let ceiling = if w < 400. { 3000 } else { 6000 };
        for blocked in COUNTS {
            for k in (0..96).step_by(4) {
                let drawn = frame(w, h, k as f32 / 8., &bands, blocked);
                assert!(
                    drawn.draws.len() < ceiling,
                    "{w}x{h} {bands:?} at {} drew {} shapes",
                    k as f32 / 8.,
                    drawn.draws.len()
                );
            }
        }
    }
}
