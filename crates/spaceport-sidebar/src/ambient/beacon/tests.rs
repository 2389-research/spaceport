//! What the blocked beacon promises: the frame an off layer makes while no
//! agent is blocked, one lit lamp in the gap while one is, a lighthouse under it
//! where the gap has room for one, that lamp at its brightest in the frame a
//! reduced-motion hold keeps, and a frame that is a pure function of its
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

/// The ink a draw is in.
fn ink(draw: &Draw) -> Ink {
    match draw {
        Draw::Quad { ink, .. } | Draw::Path { ink, .. } => *ink,
    }
}

/// The rings of the lamp's glow: the round shapes in the blocked ink. The beams
/// are cut in four-cornered pieces, and their light on the sea in shorter ones.
fn glow(frame: &Frame) -> impl Iterator<Item = &Draw> {
    frame.draws.iter().filter(|draw| {
        ink(draw) == Ink::Blocked && matches!(draw, Draw::Path { points, .. } if points.len() > 6)
    })
}

/// The opacity a draw shows.
fn alpha(draw: &Draw) -> f32 {
    match draw {
        Draw::Quad { alpha, .. } | Draw::Path { alpha, .. } => *alpha,
    }
}

/// The lamp's own light in `frame`: its glow added up, which is what a glance
/// finds brighter or dimmer through the breath.
fn light(frame: &Frame) -> f32 {
    glow(frame).map(alpha).sum()
}

/// The brightest square stud in the blocked ink, which is the lamp's bulb, as
/// its opacity and its box; or none when the frame lights no lamp.
fn bulb(frame: &Frame) -> Option<(f32, [f32; 4])> {
    frame
        .draws
        .iter()
        .filter_map(|draw| match draw {
            Draw::Quad {
                x,
                y,
                w,
                h,
                alpha,
                ink: Ink::Blocked,
                ..
            } => Some((*alpha, [*x, *y, *w, *h])),
            _ => None,
        })
        .max_by(|a, b| a.0.total_cmp(&b.0))
}

/// The bulb's opacity in `frame`, or 0 when it lights no lamp.
fn core(frame: &Frame) -> f32 {
    bulb(frame).map_or(0., |(alpha, _)| alpha)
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

/// Anything blocked lights the lamp, and red is the only status the scene ever
/// shows: everything else in it is in the theme's own two inks.
#[test]
fn any_blocked_agent_lights_the_lamp_in_the_blocked_ink() {
    for (w, h, bands) in panels() {
        let drawn = frame(w, h, 0., &bands, 1);
        // A panel with no room for a mark paints nothing at all, so a blocked
        // fleet never tints a panel it cannot light.
        if !drawn.stage.animate {
            assert_eq!(drawn.draws, Vec::new(), "{w}x{h} {bands:?}");
            continue;
        }
        assert!(bulb(&drawn).is_some(), "{w}x{h} {bands:?} lit no lamp");
        assert!(glow(&drawn).count() > 0, "{w}x{h} {bands:?} has no glow");
        for draw in &drawn.draws {
            assert!(
                matches!(ink(draw), Ink::Blocked | Ink::Primary | Ink::Muted),
                "{w}x{h} {bands:?}: {draw:?}"
            );
        }
    }
}

/// The lighthouse stands wherever the gap has room for it, and a shorter gap
/// keeps the lamp alone.
#[test]
fn a_short_gap_keeps_the_lamp_without_the_lighthouse() {
    let at = |room: f32| frame(232., 640., 0., &[(0., 640. - room - 12.)], 1);
    let scenery = |drawn: &Frame| {
        let scenery = drawn.draws.iter().skip(1);
        scenery.filter(|draw| ink(draw) != Ink::Blocked).count()
    };
    let (short, tall) = (at(STANDING - 1.), at(STANDING));
    assert_eq!(
        (short.stage.room, tall.stage.room),
        (STANDING - 1., STANDING)
    );
    assert_eq!(scenery(&short), 0);
    assert!(scenery(&tall) > 100);
    assert_eq!((core(&short), core(&tall)), (MAX_ALPHA, MAX_ALPHA));
}

/// The two beams go round: a quarter of a turn on, the red falls somewhere else,
/// and half a turn on each stands where the other did.
#[test]
fn the_beams_sweep_round_the_tower() {
    let reach = |seconds: f32| {
        let drawn = frame(232., 640., seconds, &[], 1);
        let points = drawn.draws.iter().filter_map(|draw| match draw {
            Draw::Path { points, .. } if ink(draw) == Ink::Blocked && points.len() == 4 => {
                Some(points.clone())
            }
            _ => None,
        });
        let (left, right) = points
            .flatten()
            .fold((f32::MAX, f32::MIN), |(l, r), (x, _)| (l.min(x), r.max(x)));
        right - left
    };
    let turn = LOOP / 2.;
    assert!(
        (reach(0.) - reach(turn / 8.)).abs() > 1.,
        "the beams stand still"
    );
    assert_ne!(
        frame(232., 640., 0., &[], 1),
        frame(232., 640., turn / 4., &[], 1)
    );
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

/// The mark breathes several times a loop rather than once: four peaks to the
/// twelve seconds, so a glance lands on the lamp near its light instead of
/// waiting out one slow swell.
#[test]
fn the_lamp_breathes_as_often_as_a_beam_passes() {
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

/// The bulb always shows: whatever the panel's size, it is inside the gap the
/// frame is cut to and wide enough to find at a glance.
#[test]
fn the_bulb_stays_inside_the_gap() {
    for (w, h, bands) in panels() {
        for step in 0..12 {
            let drawn = frame(w, h, step as f32, &bands, 1);
            let Some((_, [x, y, wide, high])) = bulb(&drawn) else {
                assert!(!drawn.stage.animate, "{w}x{h} {bands:?} has no bulb");
                continue;
            };
            let at = format!("{w}x{h} {bands:?} at {step}: ({x}, {y})");
            assert!(wide >= 2. && high >= 2., "{at} is {wide} by {high}");
            assert!(x >= 0. && x + wide <= w, "{at}");
            assert!(
                y >= drawn.stage.top && y + high <= drawn.stage.bottom,
                "{at}"
            );
        }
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
/// finite and with an area. The painter cuts the sea and the beams to the gap.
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
                for draw in &drawn.draws {
                    let points = match draw {
                        Draw::Quad {
                            x, y, w: qw, h: qh, ..
                        } => {
                            assert!(*qw > 0. && *qh > 0., "{at}: {draw:?}");
                            vec![(*x, *y), (x + qw, y + qh)]
                        }
                        Draw::Path { points, .. } => points.clone(),
                    };
                    assert!(
                        points.iter().all(|(x, y)| x.is_finite() && y.is_finite()),
                        "{at}: {draw:?}"
                    );
                }
            }
        }
    }
}

/// The scene costs the same however large the fleet, and stays under the review app's ceiling at a sidebar's width and at a wide one.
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
