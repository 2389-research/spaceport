//! Phase Lock's figure as the review app measures it: the same instant always
//! draws the same frame, the figure keeps to the gap the rows leave, a gap too
//! short for it keeps only the floor, and a frame keeps to the layer's budget.
//! The rotors are checked as solids: apart while they hunt, one plane once they
//! are caught, and never moved by a jump.

use super::super::{StageKind, frame};
use super::*;
use crate::ambient::draw::{Draw, Part};
use crate::ambient::space::{V3, dot};
use crate::ambient::stage::stage;
use crate::ambient::{FLOOR, LOOP};

/// The study's index in the review app's order.
const STUDY: usize = 0;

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
    for (w, h) in SIZES {
        for bands in occupancies(h) {
            let gap = stage(STUDY, w, h, &bands, false);
            for k in 0..8 {
                let frame = frame(STUDY, w, h, k as f32, &bands, 0.5, false);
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

/// The angle between two directions, in radians.
fn between(a: V3, b: V3) -> f32 {
    dot(a, b).clamp(-1., 1.).acos()
}

/// A lock is what the figure is about: every rotor lies in the frame's plane,
/// its key at the bearing, for as long as the bolts are through.
#[test]
fn the_bolts_go_through_only_while_every_rotor_is_in_line() {
    let mut bolted = 0;
    for step in 0..1200 {
        let t = step as f32 / 1200.;
        let vault = Vault::at(t, 0., 0.);
        if vault.bolted < 0.35 {
            continue;
        }
        bolted += 1;
        for rotor in &vault.rotors {
            for axis in [[1., 0., 0.], [0., 0., 1.]] {
                let off = between(rotor.aim(axis), vault.frame.aim(axis));
                assert!(off < 0.02, "a rotor is {off} out at {t}");
            }
        }
    }
    assert!(bolted > 200, "the bolts were through for {bolted} steps");
}

#[test]
fn the_rotors_hunt_in_planes_of_their_own() {
    let vault = Vault::at(0.15, 0., 0.);
    for (j, rotor) in vault.rotors.iter().enumerate() {
        let off = between(rotor.facing(), vault.frame.facing());
        assert!(off > 0.3, "rotor {j} is {off} from the frame");
        for other in &vault.rotors[j + 1..] {
            let apart = between(rotor.facing(), other.facing());
            assert!(apart > 0.3, "rotor {j} is {apart} from another");
        }
    }
}

/// No rotor jumps, across the loop's seam or anywhere else in it.
#[test]
fn no_rotor_moves_further_in_a_frame_than_a_fast_turn() {
    const FRAMES: usize = 720;
    for step in 0..FRAMES {
        let (now, next) = (
            Vault::at(step as f32 / FRAMES as f32, 0., 0.),
            Vault::at(((step + 1) % FRAMES) as f32 / FRAMES as f32, 0., 0.),
        );
        for (j, (a, b)) in now.rotors.iter().zip(&next.rotors).enumerate() {
            for axis in [[1., 0., 0.], [0., 0., 1.]] {
                let moved = between(a.aim(axis), b.aim(axis));
                assert!(moved < 0.16, "rotor {j} moved {moved} at frame {step}");
            }
        }
    }
}

/// A frame is rebuilt every tick, so what it may hold is bounded: the most
/// shapes and points in any panel the review app checks.
#[test]
fn a_frame_keeps_to_the_layers_budget() {
    const DRAWS: usize = 1_700;
    const POINTS: usize = 6_500;
    let (mut most, mut longest) = (0, 0);
    for (w, h) in SIZES {
        for bands in occupancies(h) {
            for k in 0..96 {
                let frame = frame(STUDY, w, h, k as f32 / 8., &bands, 0.5, false);
                let points: usize = frame
                    .draws
                    .iter()
                    .map(|draw| match draw {
                        Draw::Path { points, .. } => points.len(),
                        Draw::Quad { .. } => 0,
                    })
                    .sum();
                most = most.max(frame.draws.len());
                longest = longest.max(points);
            }
        }
    }
    assert!(most <= DRAWS, "{most} draws");
    assert!(longest <= POINTS, "{longest} points");
}
