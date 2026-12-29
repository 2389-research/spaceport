//! Peristalsis's figure: the same instant always draws the same frame, the
//! figure keeps to the gap the rows leave, a gap too short for it keeps only the
//! floor, and a frame keeps to the layer's budget. The swallow is checked as
//! one: the lump only ever goes down, the clench stays behind it, and the wall
//! never cuts into it.

use super::super::{StageKind, frame};
use super::*;
use crate::ambient::draw::{Draw, Part};
use crate::ambient::stage::stage;
use crate::ambient::{FLOOR, LOOP, MAX_ALPHA};

/// The study's index in the review app's order.
const STUDY: usize = 7;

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

/// One frame of the study's figure in the panel and gap the bands leave.
fn studied(w: f32, h: f32, seconds: f32, bands: &[(f32, f32)]) -> crate::ambient::draw::Frame {
    frame(STUDY, w, h, seconds, bands, 0.5, false)
}

#[test]
fn the_same_instant_draws_the_same_frame_and_the_loop_closes() {
    let bands = [(0., 126.), (307., 433.)];
    for t in [0., 1.25, 5.5, 11.9] {
        let once = studied(240., 640., t, &bands);
        assert_eq!(once, studied(240., 640., t, &bands));
        assert_eq!(once, studied(240., 640., t + LOOP, &bands));
    }
}

#[test]
fn the_figure_turns_with_the_loop() {
    let opened = studied(240., 640., 0., &[]);
    for t in [3., 6.9] {
        assert_ne!(opened, studied(240., 640., t, &[]));
    }
}

#[test]
fn every_quad_keeps_to_the_gap_and_every_vertex_stays_on_the_panel() {
    for (w, h) in SIZES {
        for bands in occupancies(h) {
            let gap = stage(STUDY, w, h, &bands, false);
            for k in 0..8 {
                let frame = studied(w, h, k as f32, &bands);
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
        assert_eq!(
            studied(232., 640., 4., &bands).draws,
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

/// Nothing the study draws opens past the ambient layer's ceiling, and a panel
/// it does not animate in keeps the floor alone.
#[test]
fn nothing_opens_past_the_ambient_ceiling() {
    for (w, h) in SIZES {
        for bands in occupancies(h) {
            for k in 0..8 {
                let frame = studied(w, h, k as f32, &bands);
                for draw in &frame.draws {
                    let alpha = match draw {
                        Draw::Quad { alpha, .. } | Draw::Path { alpha, .. } => *alpha,
                    };
                    assert!(
                        (0. ..=MAX_ALPHA).contains(&alpha),
                        "{w}x{h} {bands:?}: {draw:?}"
                    );
                }
                if !frame.stage.animate {
                    assert_eq!(frame.draws.len(), 1, "{w}x{h} {bands:?}");
                }
            }
        }
    }
}

/// Every path the study draws is a line or an area the painter can close: at
/// least two finite points.
#[test]
fn every_path_carries_two_finite_points() {
    for (w, h) in SIZES {
        for bands in occupancies(h) {
            for k in 0..8 {
                for draw in &studied(w, h, k as f32, &bands).draws {
                    if let Draw::Path { points, .. } = draw {
                        assert!(points.len() >= 2, "{w}x{h}: {draw:?}");
                    }
                }
            }
        }
    }
}

/// The first draw is always the floor over the whole panel, before the figure.
#[test]
fn the_floor_comes_first() {
    for (w, h) in SIZES {
        for bands in occupancies(h) {
            for k in [0., 4., 6.] {
                let frame = studied(w, h, k, &bands);
                assert_eq!(
                    frame.draws[0],
                    Draw::Quad {
                        x: 0.,
                        y: 0.,
                        w,
                        h,
                        ink: Ink::Primary,
                        alpha: FLOOR,
                        part: Part::Floor,
                    },
                    "{w}x{h} {bands:?} at {k}"
                );
            }
        }
    }
}

/// The lump goes down in surges, but never back up.
#[test]
fn the_lump_only_goes_down() {
    let mut last = descent(0.);
    for step in 1..=600 {
        let now = descent(step as f32 / 600.);
        assert!(now >= last - 1e-5, "back from {last} to {now} at {step}");
        last = now;
    }
    assert!(descent(0.) < 0. && descent(1.) > 1.);
}

/// The wall is tightest behind the lump and stands clear of it all round.
#[test]
fn the_clench_follows_the_lump_and_never_cuts_into_it() {
    let mut passed = 0;
    for step in 0..240 {
        let gullet = Gullet::at(step as f32 / 240., 0., 0.);
        if !(0.35..0.95).contains(&gullet.lump) {
            continue;
        }
        passed += 1;
        let behind = gullet.clench(gullet.lump - BEHIND);
        assert!(behind > 0.6, "slack behind the lump at {step}: {behind}");
        assert!(gullet.clench(gullet.lump) < 0.2, "gripped at {step}");
        let middle = gullet.middle(gullet.lump);
        for n in 0..SIDES {
            let p = TAU * n as f32 / SIDES as f32;
            let [x, y, _] = gullet.wall(gullet.lump, p, 1.);
            let room = (x - middle[0]).hypot(y - middle[1]);
            assert!(room > LUMP, "the wall is {room} from the middle at {step}");
        }
    }
    assert!(passed > 40, "the lump was in the tube for {passed} steps");
}

/// The tube has let go by the end of the loop, so the wall it ends with is the
/// one it began with.
#[test]
fn the_wall_ends_as_it_began() {
    let (began, ended) = (Gullet::at(0., 0., 0.), Gullet::at(1., 0., 0.));
    for ring in 0..=RINGS {
        for n in 0..SIDES {
            let (down, p) = (ring as f32 / RINGS as f32, TAU * n as f32 / SIDES as f32);
            let (a, b) = (began.wall(down, p, 1.), ended.wall(down, p, 1.));
            let off = (0..3).map(|k| (a[k] - b[k]).abs()).fold(0., f32::max);
            assert!(off < 0.05, "ring {ring} side {n} is {off} off");
        }
    }
}

/// A frame is rebuilt every tick, so what it may hold is bounded.
#[test]
fn a_frame_keeps_to_the_layers_budget() {
    for (w, h) in SIZES {
        for bands in occupancies(h) {
            for k in 0..48 {
                let drawn = studied(w, h, k as f32 / 4., &bands).draws.len();
                assert!(drawn <= 2_000, "{w}x{h} at {k}: {drawn} draws");
            }
        }
    }
}
