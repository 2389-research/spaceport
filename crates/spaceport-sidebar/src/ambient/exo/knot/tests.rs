//! Knot Lab's figure: the same instant always draws the same frame, the figure
//! keeps to the gap the rows leave, a gap too short for it keeps only the floor,
//! and a frame keeps to the layer's budget. The cable is checked as a solid: it
//! closes on itself, and no strand of it runs through another.

use super::super::frame;
use super::*;
use crate::ambient::draw::{Draw, Frame, Part};
use crate::ambient::stage::StageKind;
use crate::ambient::{FLOOR, LOOP, MAX_ALPHA};

/// The study's index in the review app's order.
const STUDY: usize = 14;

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

/// Everything a frame has to keep: the floor first, a quiet gap holding nothing
/// else, every shape inside the gap, paths that can paint and no draw over the
/// ceiling.
fn check(w: f32, h: f32, bands: &[(f32, f32)], k: usize, drawn: &Frame) {
    let at = format!("{w}x{h} {bands:?} k={k}");
    let floor = Draw::Quad {
        x: 0.,
        y: 0.,
        w,
        h,
        ink: Ink::Primary,
        alpha: FLOOR,
        part: Part::Floor,
    };
    assert_eq!(drawn.draws.first(), Some(&floor), "{at}");
    if !drawn.stage.animate {
        assert_eq!(drawn.draws.len(), 1, "{at}");
    }
    for draw in drawn.draws.iter().skip(1) {
        match draw {
            Draw::Quad {
                x,
                y,
                w: across,
                h: down,
                alpha,
                ..
            } => {
                assert!(*x >= 0. && *x + *across <= w + 0.001, "{at}: {draw:?}");
                assert!(*y >= drawn.stage.top, "{at}: {draw:?}");
                assert!(*y + *down <= drawn.stage.bottom + 0.001, "{at}: {draw:?}");
                assert!(*across > 0. && *down > 0., "{at}: {draw:?}");
                assert!(*alpha > 0. && *alpha <= MAX_ALPHA, "{at}: {draw:?}");
            }
            Draw::Path {
                points,
                width,
                alpha,
                ..
            } => {
                assert!(*width >= 0. && points.len() >= 2, "{at}: {draw:?}");
                assert!(*alpha > 0. && *alpha <= MAX_ALPHA, "{at}: {draw:?}");
                for (x, y) in points {
                    assert!(x.is_finite() && y.is_finite(), "{at}: {draw:?}");
                }
            }
        }
    }
}

#[test]
fn the_same_instant_draws_the_same_frame_and_the_loop_closes() {
    let bands = [(0., 126.), (307., 433.)];
    for t in [0., 1.25, 5.5, 11.9] {
        let once = frame(STUDY, 240., 640., t, &bands, 0.5, false);
        assert_eq!(once, frame(STUDY, 240., 640., t, &bands, 0.5, false), "{t}");
        assert_eq!(
            once,
            frame(STUDY, 240., 640., t + LOOP, &bands, 0.5, false),
            "{t}"
        );
    }
}

/// The cable turns in space as the loop runs, and the control sets the tube's
/// radius: that is what the review app's drag asks for.
#[test]
fn the_cable_turns_with_the_loop_and_the_control() {
    let still = frame(STUDY, 240., 640., 0., &[], 0.5, false);
    for t in [3., 6.9] {
        assert_ne!(still, frame(STUDY, 240., 640., t, &[], 0.5, false), "{t}");
    }
    assert_ne!(
        frame(STUDY, 240., 640., 1., &[], 0., false),
        frame(STUDY, 240., 640., 1., &[], 1., false)
    );
}

/// A gap of [`QUIET_ROOM`] or less has no figure in it: the frame keeps the
/// floor alone.
#[test]
fn a_gap_too_short_for_a_figure_keeps_only_the_floor() {
    for room in [0., 20., 56.] {
        let bands = [(0., 640. - room - 12.)];
        let drawn = frame(STUDY, 232., 640., 4., &bands, 0.5, false);
        assert_eq!(drawn.stage.kind, StageKind::Quiet, "{room}");
        assert_eq!(
            drawn.draws,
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

#[test]
fn every_shape_keeps_to_the_gap_the_rows_leave() {
    for (w, h) in SIZES {
        for bands in occupancies(h) {
            for k in (0..96).step_by(8) {
                let drawn = frame(STUDY, w, h, k as f32 / 8., &bands, 0.5, false);
                check(w, h, &bands, k, &drawn);
            }
        }
    }
}

/// The whole matrix the handoff checks — five sizes, four occupancies and the
/// loop's ninety-six phases — behind a flag, because it is the slow one.
#[test]
#[ignore = "the full 5x4x96 matrix: run with --ignored"]
fn every_size_occupancy_and_phase_keeps_the_frame_sound() {
    for (w, h) in SIZES {
        for bands in occupancies(h) {
            for k in 0..96 {
                let drawn = frame(STUDY, w, h, k as f32 / 8., &bands, 0.5, false);
                check(w, h, &bands, k, &drawn);
                if k % 24 == 0 {
                    let again = frame(STUDY, w, h, k as f32 / 8., &bands, 0.5, false);
                    assert_eq!(drawn, again, "{w}x{h} {bands:?} k={k}");
                }
            }
        }
    }
}

/// A frame is rebuilt every tick, so what it may hold is bounded.
#[test]
fn a_frame_keeps_to_the_layers_budget() {
    for (w, h) in SIZES {
        for bands in occupancies(h) {
            for k in 0..48 {
                let drawn = frame(STUDY, w, h, k as f32 / 4., &bands, 0.5, false);
                let count = drawn.draws.len();
                assert!(count <= 2_200, "{w}x{h} at {k}: {count} draws");
            }
        }
    }
}

/// How far apart two points are.
fn apart(a: V3, b: V3) -> f32 {
    let off = sub(a, b);
    dot(off, off).sqrt()
}

/// The strands press together when the knot is tight and never run through each
/// other: any two places on the cable that are not neighbours along it stand at
/// least its two radii apart.
#[test]
fn no_strand_runs_through_another() {
    const STEPS: usize = 180;
    let mut closest = f32::MAX;
    for (tick, m) in (0..240).flat_map(|tick| [(tick, 0.), (tick, 1.)]) {
        let knot = Knot::at(tick as f32 / 240., m, 0.);
        let at = |n: usize| TAU * n as f32 / STEPS as f32;
        let points: Vec<V3> = (0..STEPS).map(|n| knot.curve(at(n))).collect();
        for n in 0..STEPS {
            for other in n + 1..STEPS {
                let between = (other - n).min(n + STEPS - other);
                if between < STEPS / 6 {
                    continue;
                }
                let room = apart(points[n], points[other]) - 2. * knot.thick;
                closest = closest.min(room);
                assert!(room > -0.4, "strands overlap by {room} at {tick}");
            }
        }
    }
    assert!(closest < 2.5, "the strands never touch: {closest} is left");
}

/// The cable closes on itself, and comes back to where it was with the loop.
#[test]
fn the_cable_closes_and_the_loop_has_no_seam() {
    let (began, ended) = (Knot::at(0., 0., 0.), Knot::at(1., 0., 0.));
    assert!(apart(began.curve(0.), began.curve(TAU)) < 0.01);
    assert!((began.thick - ended.thick).abs() < 0.05);
    for step in 0..40 {
        let a = TAU * step as f32 / 40.;
        let [flat, up] = began.across(a);
        assert!(dot(flat, up).abs() < 1e-3, "the ring at {a} is skewed");
        let off = apart(
            began.pose.place(began.curve(a)),
            ended.pose.place(ended.curve(a)),
        );
        assert!(off < 0.2, "the cable is {off} out at {a}");
    }
}
