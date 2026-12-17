//! Fold Engine's figure as the review app measures it: the sink's depth follows
//! the control, the mesh fills the gap the rows leave, a gap too short for it
//! keeps only the floor, and its peaks stay near the handoff's.

use super::super::{commands, layout, Command, StageKind};
use super::*;
use crate::ambient::LOOP;

/// The study's index in the review app's order.
const STUDY: usize = 2;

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
    let rows = [(0., 126.), (307., 433.)];
    for t in [0., 1.25, 5.5, 11.9] {
        let frame = commands(STUDY, 240., 640., t, &rows, 0.5, false);
        assert_eq!(frame, commands(STUDY, 240., 640., t, &rows, 0.5, false));
        assert_eq!(
            frame,
            commands(STUDY, 240., 640., t + LOOP, &rows, 0.5, false)
        );
    }
}

#[test]
fn the_probe_falls_and_the_control_deepens_the_well() {
    let panel = commands(STUDY, 240., 640., 0., &[], 0.5, false);
    assert_ne!(panel, commands(STUDY, 240., 640., 3., &[], 0.5, false));
    // A stronger pull holds the surface lower at the well's middle, and the
    // probe's fall is drawn down the panel, so its y grows with the control.
    assert!(warp(0., 1., 0., 0.).1 > warp(0., -1., 0., 0.).1);
}

#[test]
fn the_well_is_deepest_at_its_middle() {
    let middle = warp(0., 0.5, 0., 0.).1;
    for (a, b) in [(1., 0.), (0., 1.), (-1., 1.)] {
        assert!(middle > warp(0., 0.5, a, b).1, "({a}, {b})");
    }
}

#[test]
fn every_quad_keeps_to_the_gap_and_every_vertex_stays_on_the_panel() {
    for (w, h) in SIZES {
        for rows in occupancies(h) {
            let stage = layout(STUDY, w, h, &rows, false);
            for k in 0..8 {
                let frame = commands(STUDY, w, h, k as f32, &rows, 0.5, false);
                // The first command is the floor, which covers the whole
                // panel by design; everything after it keeps to the gap.
                for command in frame.iter().skip(1) {
                    match command {
                        Command::Quad {
                            x,
                            y,
                            w: wide,
                            h: high,
                            ..
                        } => {
                            assert!(*x >= 0. && *y >= stage.top, "{w}x{h} {rows:?}: {command:?}");
                            assert!(
                                x + wide <= w + 0.001 && y + high <= stage.bottom + 0.001,
                                "{w}x{h} {rows:?}: {command:?}"
                            );
                        }
                        Command::Stroke { p, .. } | Command::Fill { p, .. } => {
                            // A study may leave the panel; the painter clips it.
                            // A vertex this far out is a broken projection, not
                            // a mesh edge.
                            for (x, y) in p {
                                assert!(x.is_finite() && y.is_finite(), "{command:?}");
                                assert!(
                                    *x > -w && *x < 2. * w && *y > -h && *y < 2. * h,
                                    "{w}x{h} {rows:?}: {command:?}"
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
        let rows = [(0., 640. - room - 12.)];
        let stage = layout(STUDY, 232., 640., &rows, false);
        assert_eq!(stage.room, room);
        assert_eq!(stage.kind, StageKind::Quiet);
        let frame = commands(STUDY, 232., 640., 4., &rows, 0.5, false);
        assert_eq!(
            frame,
            vec![Command::Quad {
                x: 0.,
                y: 0.,
                w: 232.,
                h: 640.,
                c: Ink::Primary,
                a: crate::ambient::FLOOR,
            }]
        );
    }
}

#[test]
fn the_peaks_stay_near_the_handoffs_own_counts() {
    // `counts.json` in the handoff, at the neutral setting: the most this
    // study draws in any of the review app's frames.
    const PEAK_COMMANDS: usize = 744;
    const QUADS: usize = 577;
    const PATHS: usize = 167;
    const POINTS: usize = 4143;

    let (mut peak, mut quads, mut paths, mut points) = (0, 0, 0, 0);
    for (w, h) in SIZES {
        for rows in occupancies(h) {
            for k in 0..96 {
                let frame = commands(STUDY, w, h, k as f32 / 8., &rows, 0.5, false);
                let (mut drawn, mut vertices) = (0, 0);
                for command in &frame {
                    if let Command::Stroke { p, .. } | Command::Fill { p, .. } = command {
                        drawn += 1;
                        vertices += p.len();
                    }
                }
                peak = peak.max(frame.len());
                quads = quads.max(frame.len() - drawn);
                paths = paths.max(drawn);
                points = points.max(vertices);
            }
        }
    }
    let near = |found: usize, handoff: usize| {
        assert!(
            (found as f32 - handoff as f32).abs() <= handoff as f32 * 0.25,
            "{found} against the handoff's {handoff}"
        );
    };
    near(peak, PEAK_COMMANDS);
    near(quads, QUADS);
    near(paths, PATHS);
    near(points, POINTS);
}
