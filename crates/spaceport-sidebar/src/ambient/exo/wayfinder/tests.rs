//! Wayfinder's figure: the same instant always draws the same frame, the figure
//! keeps to the gap the rows leave, a gap too short for it keeps only the floor,
//! and a frame keeps to the layer's budget. The compass is checked for what it
//! says: the needle points at each waypoint as its route lands, and never jumps.

use super::super::{StageKind, frame};
use super::*;
use crate::ambient::draw::{Draw, Part};
use crate::ambient::space::{cross, dot};
use crate::ambient::{FLOOR, LOOP};

/// The study's index in the handoff's order.
const STUDY: usize = 0;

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

/// The panels, occupancies and phases the matrix covers, every `step` phases of
/// the loop: the whole ninety-six when `step` is one.
fn matrix(step: usize) -> impl Iterator<Item = (f32, f32, Vec<(f32, f32)>, usize)> {
    SIZES.into_iter().flat_map(move |(w, h)| {
        occupancies(h)
            .into_iter()
            .flat_map(move |bands| (0..96).step_by(step).map(move |k| (w, h, bands.clone(), k)))
    })
}

#[test]
fn the_same_instant_draws_the_same_frame_and_the_loop_closes() {
    let bands = [(0., 126.), (307., 433.)];
    for t in [0., 1.25, 5.5, 11.9] {
        let once = frame(STUDY, 240., 640., t, &bands, 0.5, false);
        assert_eq!(once, frame(STUDY, 240., 640., t, &bands, 0.5, false));
        assert_eq!(once, frame(STUDY, 240., 640., t + LOOP, &bands, 0.5, false));
    }
}

#[test]
fn the_figure_turns_with_the_loop() {
    let opened = frame(STUDY, 240., 640., 0., &[], 0.5, false);
    for t in [3., 6.9] {
        assert_ne!(opened, frame(STUDY, 240., 640., t, &[], 0.5, false));
    }
}

#[test]
fn every_quad_keeps_to_the_gap_and_every_vertex_stays_on_the_panel() {
    for (w, h, bands, k) in matrix(12) {
        let drawn = frame(STUDY, w, h, k as f32 / 8., &bands, 0.5, false);
        let gap = drawn.stage;
        // The first draw is the floor, which covers the whole panel by design;
        // everything after it keeps to the gap.
        for draw in drawn.draws.iter().skip(1) {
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
                    // A study may leave the panel; the painter cuts it to the
                    // clip. A vertex this far out is a broken figure, not one at
                    // the edge.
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

#[test]
fn a_gap_too_short_for_a_figure_keeps_only_the_floor() {
    for room in [0., 20., 56.] {
        let bands = [(0., 640. - room - 12.)];
        let gap = frame(STUDY, 232., 640., 4., &bands, 0.5, false).stage;
        assert_eq!(gap.room, room);
        assert_eq!(gap.kind, StageKind::Quiet);
        let frame = frame(STUDY, 232., 640., 4., &bands, 0.5, false);
        assert_eq!(
            frame.draws,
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

/// The figure is a compass, so its needle has to be right: as a route lands,
/// the needle lies over the meridian its waypoint is on.
#[test]
fn the_needle_points_at_each_waypoint_as_its_route_lands() {
    for (leg, (_, lands)) in SWINGS.into_iter().enumerate() {
        let compass = Compass::at(lands, 0., 0.);
        let craft = compass.over(leg, 1.);
        let needle = compass.frame.aim(round(1., compass.bearing, 0.));
        let across = cross(compass.frame.facing(), needle);
        assert!(dot(craft, needle) > 0., "leg {leg} lands behind the needle");
        assert!(dot(craft, across).abs() < 0.05, "leg {leg} lands off it");
        // And on the side of the globe the viewer can see.
        assert!(craft[2] > 0., "leg {leg} lands out of sight at {craft:?}");
    }
}

/// The needle and the globe swing and turn without a jump, over the loop's seam
/// too: the two close on whole turns.
#[test]
fn nothing_on_the_compass_jumps_between_frames() {
    const FRAMES: usize = 720;
    for step in 0..FRAMES {
        let now = Compass::at(step as f32 / FRAMES as f32, 0., 0.);
        let next = Compass::at(((step + 1) % FRAMES) as f32 / FRAMES as f32, 0., 0.);
        for (a, b) in [
            (
                now.frame.aim(round(1., now.bearing, 0.)),
                next.frame.aim(round(1., next.bearing, 0.)),
            ),
            (now.globe.aim([1., 0., 0.]), next.globe.aim([1., 0., 0.])),
        ] {
            let moved = dot(a, b).clamp(-1., 1.).acos();
            assert!(moved < 0.16, "something moved {moved} at frame {step}");
        }
    }
}

/// A frame is rebuilt every tick, so what it may hold is bounded.
#[test]
fn a_frame_keeps_to_the_layers_budget() {
    for (w, h, bands, k) in matrix(4) {
        let drawn = frame(STUDY, w, h, k as f32 / 8., &bands, 0.5, false).draws;
        assert!(drawn.len() <= 1_900, "{w}x{h} {k}: {} draws", drawn.len());
    }
}
