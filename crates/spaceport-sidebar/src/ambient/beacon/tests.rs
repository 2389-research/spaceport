//! What the blocked beacon promises: the frame an off layer makes while no
//! agent is blocked, one small lamp in the gap while one is, the same handful
//! of pixels whatever the panel's size, that lamp at its brightest in the frame
//! a reduced-motion hold keeps, and a frame that is a pure function of its
//! arguments.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;
use crate::ambient::{
    FLOOR, LOOP, MAX_ALPHA,
    draw::Draw,
    stage::{BEACON_QUIET_ROOM, BEACON_ROOM, StageKind},
};
use core::prelude::v1::test;

/// The panels the beacon is checked in: the sidebar at its own width, a little
/// wider, short and wide, tall and narrow, large, and two panes far wider than
/// any sidebar, where a mark drawn in scaled local units would grow.
const SIZES: [(f32, f32); 7] = [
    (232., 640.),
    (240., 640.),
    (320., 420.),
    (160., 900.),
    (400., 1200.),
    (600., 1200.),
    (900., 1200.),
];

/// The furthest the mark reaches from the middle of the gap, in panel pixels:
/// its outermost glow ring. The mark is laid out in panel pixels, so this bound
/// is the mark's own and not the panel's.
const REACH: f32 = 16.;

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

/// The opacity a draw shows.
fn alpha(draw: &Draw) -> f32 {
    match draw {
        Draw::Quad { alpha, .. } | Draw::Path { alpha, .. } => *alpha,
    }
}

/// The mark's own light in `frame`: every draw it makes added up, which is what
/// a glance finds brighter or dimmer through the breath.
fn light(frame: &Frame) -> f32 {
    mark(frame).map(alpha).sum()
}

/// The core stud's opacity in `frame`, or 0 when it draws no mark: the stud is
/// the one quad the mark makes.
fn core(frame: &Frame) -> f32 {
    mark(frame)
        .filter_map(|draw| match draw {
            Draw::Quad { alpha, .. } => Some(*alpha),
            Draw::Path { .. } => None,
        })
        .fold(0., f32::max)
}

/// The furthest any point of `frame`'s mark lies from the middle of the gap.
fn reach(frame: &Frame) -> f32 {
    let (middle_x, middle_y) = (frame.stage.x, frame.stage.y);
    mark(frame)
        .flat_map(|draw| match draw {
            Draw::Quad { x, y, w, h, .. } => vec![(*x, *y), (x + w, y + h)],
            Draw::Path { points, .. } => points.clone(),
        })
        .fold(0., |furthest, (x, y)| {
            furthest.max((x - middle_x).abs()).max((y - middle_y).abs())
        })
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
        // A panel with no room for a mark paints nothing at all, so a blocked
        // fleet never tints a panel it cannot light.
        if !drawn.stage.animate {
            assert_eq!(drawn.draws, Vec::new(), "{w}x{h} {bands:?}");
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
        let full = light(&held);
        // The core carries the ink at the layer's ceiling in every frame, so
        // the held frame is the one the eye reads: a lamp, not a wash.
        assert_eq!(core(&held), MAX_ALPHA, "{at}: the held core is dimmer");
        assert!(full > FLOOR, "{at}: the held mark only reached {full}");
        for step in 0..LOOP as usize * 8 {
            let later = frame(w, h, step as f32 / 8., &bands, 2);
            assert!(
                light(&later) <= full + 1e-6,
                "{at}: {} is brighter than the frame the hold keeps",
                step as f32 / 8.
            );
        }
    }
}

/// The mark breathes: a trough is dimmer than the frame a hold keeps, and the
/// mark never goes out — a blocked agent is never drawn as clear. The core stud
/// keeps the ink's own contrast through the breath and the glow carries it.
#[test]
fn the_mark_breathes_without_going_out() {
    for (w, h, bands) in panels() {
        let start = frame(w, h, 0., &bands, 1);
        if !start.stage.animate {
            continue;
        }
        let trough = frame(w, h, LOOP / (BREATHS * 2.), &bands, 1);
        assert_ne!(start, trough, "{w}x{h} {bands:?} never moves");
        assert!(
            light(&trough) < light(&start),
            "{w}x{h} {bands:?} is as bright at a trough"
        );
        assert!(light(&trough) > 0., "{w}x{h} {bands:?}: the mark went out");
        assert_eq!(core(&trough), core(&start), "{w}x{h} {bands:?}");
    }
}

/// The mark breathes several times a loop rather than once: three peaks to the
/// twelve seconds, so a glance lands on the lamp near its light instead of
/// waiting out one slow swell.
#[test]
fn the_mark_breathes_three_times_a_loop() {
    let at = |seconds: f32| light(&frame(232., 640., seconds, &[], 1));
    let cycle = LOOP / BREATHS;
    let peak = at(0.);
    for breath in 0..BREATHS as usize {
        let start = breath as f32 * cycle;
        assert!(
            (at(start) - peak).abs() < 1e-4,
            "breath {breath} starts at {start} dimmer than the hold's frame"
        );
        assert!(
            at(start + cycle / 2.) < at(start),
            "breath {breath} never troughs"
        );
    }
}

/// A gap as tall as the lamp's own glow lights the mark at full strength
/// whatever the panel's width, and a shorter one fades it rather than clipping
/// a bright piece of it.
#[test]
fn a_gap_the_glow_spans_lights_the_mark_at_full_strength() {
    let at = |w: f32, room: f32| {
        let bands = [(0., 640. - room - 12.)];
        frame(w, 640., 0., &bands, 1)
    };
    assert_eq!(at(232., BEACON_ROOM).stage.strength, 1.);
    assert_eq!(at(232., 400.).stage.strength, 1.);
    let short = at(232., 20.);
    assert!(short.stage.animate);
    assert!(
        short.stage.strength > 0. && short.stage.strength < 1.,
        "a 20px gap drew at {}",
        short.stage.strength
    );
    assert!(light(&short) < light(&at(232., BEACON_ROOM)));
}

/// A gap with no room for the lamp paints nothing at all: no mark and no floor,
/// so a blocked agent on a panel the mark cannot light leaves the panel exactly
/// as the style does when it is off.
#[test]
fn a_gap_too_short_for_a_mark_paints_nothing() {
    for room in [0., 6., BEACON_QUIET_ROOM] {
        let bands = [(0., 640. - room - 12.)];
        let drawn = frame(232., 640., 4., &bands, 3);
        assert_eq!(drawn.stage.room, room);
        assert_eq!(drawn.stage.kind, StageKind::Quiet);
        assert_eq!(drawn.draws, Vec::new(), "{room}px of gap");
    }
}

/// The mark is one small bounded element: every point of it lies in the gap and
/// within [`REACH`] of the middle of it, at every panel size, so the scene never
/// reaches a row and never draws a field.
#[test]
fn the_mark_stays_small_and_inside_the_gap() {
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
                    (x - middle_x).abs() <= REACH + 1e-3 && (y - middle_y).abs() <= REACH + 1e-3,
                    "{at}: ({x}, {y}) is not a small mark at ({middle_x}, {middle_y})"
                );
                assert!(
                    y >= clip.y - 1e-3 && y <= clip.y + clip.h + 1e-3,
                    "{at}: {draw:?}"
                );
            }
        }
    }
}

/// The mark keeps its own pixels however wide the panel: a lamp is not a figure
/// composed for a span, so a wide sidebar draws the same handful of pixels a
/// narrow one does.
#[test]
fn a_wider_panel_draws_the_same_lamp() {
    for (w, h, bands) in panels() {
        let drawn = frame(w, h, 0., &bands, 1);
        // A gap shorter than the glow draws it out to the gap's own edge, so
        // only a roomy gap shows the whole lamp.
        if !drawn.stage.animate || drawn.stage.room < BEACON_ROOM {
            continue;
        }
        assert!(
            (reach(&drawn) - REACH).abs() < 1e-3,
            "{w}x{h} {bands:?} drew a mark reaching {}",
            reach(&drawn)
        );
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
