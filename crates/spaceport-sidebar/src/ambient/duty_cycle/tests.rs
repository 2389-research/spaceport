//! The Duty Cycle's figures as the handoff measures them: the same instant always
//! draws the same frame, the loop closes at twelve seconds, the figure keeps to
//! the gap the rows leave, a gap too short for one keeps only the floor, and each
//! study stays inside the counts `counts.json` records for it.

use super::*;
use crate::ambient::draw::Part;
use crate::ambient::{FLOOR, LOOP};

mod ornaments;

/// The seven studies this family ports, by the handoff's own index. Dunnage,
/// Muster and Brood are the three the Night Shift supersedes.
const PORTED: [usize; 7] = [0, 1, 2, 4, 7, 8, 9];

/// The panels the handoff checks every study in: the sidebar's two heights, a
/// wider panel, and one wide enough for the wings to unfold.
const SIZES: [(f32, f32); 4] = [(232., 640.), (232., 900.), (400., 780.), (900., 780.)];

/// The phases of the loop the handoff samples in its fixtures: every second and a
/// half from the start to ten and a half.
const PHASES: [f32; 8] = [0., 1.5, 3., 4.5, 6., 7.5, 9., 10.5];

/// The pixels the stage keeps clear either side of a band, which the handoff's
/// own band pairs leave out of the room they quote.
const PROTECT: f32 = 12.;

/// The occupied bands each size is tried with: none, one pair leaving a
/// ninety-six pixel gap, and one leaving the handoff's sixty.
fn occupancies(h: f32) -> [Vec<(f32, f32)>; 3] {
    let pair = |room: f32| {
        let edge = (h - room - 2. * PROTECT) / 2.;
        vec![(0., edge), (edge + room + 2. * PROTECT, h)]
    };
    [Vec::new(), pair(96.), pair(60.)]
}

/// Every panel, occupancy and phase the matrix covers.
fn matrix() -> impl Iterator<Item = (f32, f32, Vec<(f32, f32)>, f32)> {
    SIZES.into_iter().flat_map(|(w, h)| {
        occupancies(h).into_iter().flat_map(move |bands| {
            PHASES
                .into_iter()
                .map(move |seconds| (w, h, bands.clone(), seconds))
        })
    })
}

/// One study's maxima, from the `counts.json` the handoff ships beside the
/// frames: how many quads, paths and points the busiest frame draws, the two
/// together, and the longest single path.
#[derive(Debug)]
struct Counts {
    quads: usize,
    paths: usize,
    points: usize,
    total: usize,
    longest: usize,
}

/// The handoff's counts, in [`PORTED`]'s order.
const COUNTS: [Counts; 7] = [
    // Branchia
    Counts {
        quads: 606,
        paths: 197,
        points: 3535,
        total: 798,
        longest: 67,
    },
    // Detent
    Counts {
        quads: 510,
        paths: 177,
        points: 2150,
        total: 670,
        longest: 161,
    },
    // Caduceus
    Counts {
        quads: 989,
        paths: 104,
        points: 1156,
        total: 1084,
        longest: 161,
    },
    // Sounding
    Counts {
        quads: 506,
        paths: 143,
        points: 4877,
        total: 632,
        longest: 161,
    },
    // Selvage
    Counts {
        quads: 641,
        paths: 113,
        points: 4386,
        total: 737,
        longest: 161,
    },
    // Umbra
    Counts {
        quads: 573,
        paths: 735,
        points: 2276,
        total: 1296,
        longest: 73,
    },
    // Assay
    Counts {
        quads: 573,
        paths: 135,
        points: 599,
        total: 683,
        longest: 67,
    },
];

/// The same instant draws the same frame, and the frame twelve seconds later is
/// that frame again.
#[test]
fn the_same_instant_draws_the_same_frame_and_the_loop_closes() {
    for study in PORTED {
        let bands = [(0., 260.), (380., 640.)];
        for seconds in [0., 1.25, 5.5, 11.9] {
            let once = frame(study, 232., 640., seconds, &bands, 0.5, false);
            assert_eq!(once, frame(study, 232., 640., seconds, &bands, 0.5, false));
            assert_eq!(
                once,
                frame(study, 232., 640., seconds + LOOP, &bands, 0.5, false)
            );
        }
    }
}

/// Every study's figure moves through the loop: no two of the handoff's phases
/// draw the same frame.
#[test]
fn each_figure_turns_with_the_loop() {
    for study in PORTED {
        let opened = frame(study, 232., 900., 0., &[], 0.5, false);
        for seconds in [3., 6.9] {
            assert_ne!(
                opened,
                frame(study, 232., 900., seconds, &[], 0.5, false),
                "study {study}"
            );
        }
    }
}

/// The first draw is the floor over the whole panel, and every draw after it
/// keeps to the gap the rows left.
#[test]
fn the_floor_comes_first_and_every_shape_keeps_to_the_gap() {
    for study in PORTED {
        for (w, h, bands, seconds) in matrix() {
            let drawn = frame(study, w, h, seconds, &bands, 0.5, false);
            assert_eq!(
                drawn.draws.first(),
                Some(&Draw::Quad {
                    x: 0.,
                    y: 0.,
                    w,
                    h,
                    ink: Ink::Primary,
                    alpha: FLOOR,
                    part: Part::Floor,
                }),
                "study {study} {w}x{h} {bands:?}"
            );
            let gap = drawn.stage;
            for draw in drawn.draws.iter().skip(1) {
                match draw {
                    Draw::Quad {
                        x,
                        y,
                        w: wide,
                        h: high,
                        ..
                    } => {
                        assert!(*x >= 0. && *y >= gap.top, "{study} {w}x{h}: {draw:?}");
                        assert!(
                            x + wide <= w + 0.001 && y + high <= gap.bottom + 0.001,
                            "{study} {w}x{h}: {draw:?}"
                        );
                    }
                    Draw::Path { points, .. } => {
                        // A study may reach past the panel; the painter cuts it to
                        // the clip. A vertex this far out is a broken figure, not
                        // one at the edge.
                        for (x, y) in points {
                            assert!(x.is_finite() && y.is_finite(), "{study} {w}x{h}: {draw:?}");
                            assert!(
                                *x > -w && *x < 2. * w && *y > -h && *y < 2. * h,
                                "{study} {w}x{h}: {draw:?}"
                            );
                        }
                    }
                }
            }
        }
    }
}

/// A gap too short for a figure keeps only the floor, whatever the study.
#[test]
fn a_gap_too_short_for_a_figure_keeps_only_the_floor() {
    for study in PORTED {
        for room in [0., 20., 56.] {
            let bands = [(0., 640. - room - PROTECT)];
            let drawn = frame(study, 232., 640., 4., &bands, 0.5, false);
            assert_eq!(drawn.stage.room, room);
            assert_eq!(drawn.stage.kind, StageKind::Quiet);
            assert_eq!(drawn.draws.len(), 1, "study {study} room {room}");
        }
    }
}

/// An off layer and a panel with no area draw nothing at all.
#[test]
fn an_off_layer_and_an_empty_panel_draw_nothing() {
    for study in PORTED {
        assert!(
            frame(study, 232., 640., 0., &[], 0.5, true)
                .draws
                .is_empty()
        );
        assert!(frame(study, 0., 640., 0., &[], 0.5, false).draws.is_empty());
        assert!(frame(study, 232., 0., 0., &[], 0.5, false).draws.is_empty());
    }
}

/// The empty band list and both of the handoff's protected gaps each leave a gap
/// the study draws its figure in, at every size.
#[test]
fn the_panels_own_gaps_and_a_crowded_one_both_draw_a_figure() {
    for study in PORTED {
        for (w, h, bands, seconds) in matrix() {
            let drawn = frame(study, w, h, seconds, &bands, 0.5, false);
            assert!(
                drawn.draws.len() > 1,
                "study {study} {w}x{h} {bands:?} drew only the floor"
            );
        }
    }
}

/// The busiest frame of the matrix, counted as the handoff counts it: the floor
/// alone first, then the quads, the paths and their points, and the longest path.
fn peaks(study: usize) -> Counts {
    let mut peak = Counts {
        quads: 0,
        paths: 0,
        points: 0,
        total: 0,
        longest: 0,
    };
    for (w, h, bands, seconds) in matrix() {
        let drawn = frame(study, w, h, seconds, &bands, 0.5, false);
        let (mut quads, mut paths, mut points) = (0, 0, 0);
        for draw in &drawn.draws {
            match draw {
                Draw::Quad { .. } => quads += 1,
                Draw::Path { points: at, .. } => {
                    paths += 1;
                    points += at.len();
                    peak.longest = peak.longest.max(at.len());
                }
            }
        }
        peak.quads = peak.quads.max(quads);
        peak.paths = peak.paths.max(paths);
        peak.points = peak.points.max(points);
        peak.total = peak.total.max(drawn.draws.len());
    }
    peak
}

/// Every frame stays inside the handoff's counts, which are the maxima over the
/// sweep it measured rather than a budget to spend: a figure that outgrows one
/// has gained a shape it never drew.
#[test]
fn every_frame_stays_within_the_handoffs_counts() {
    for (study, counts) in PORTED.into_iter().zip(COUNTS) {
        let found = peaks(study);
        assert!(found.total <= counts.total, "study {study}: {found:?}");
        assert!(found.quads <= counts.quads, "study {study}: {found:?}");
        assert!(found.paths <= counts.paths, "study {study}: {found:?}");
        assert!(found.points <= counts.points, "study {study}: {found:?}");
        assert!(found.longest <= counts.longest, "study {study}: {found:?}");
        // And the panel is still filled: a study that lost most of its shapes
        // passes any ceiling on its own.
        assert!(
            found.total * 4 >= counts.total * 3,
            "study {study} drew {found:?}, against the handoff's {counts:?}"
        );
    }
}

/// The margins are the family's one ornament and the figures are the study's own:
/// a config that asks for no ornaments keeps the floor and every study's figure,
/// and loses the readouts the handoff draws round it.
#[test]
fn the_margins_are_an_ornament_and_the_figure_is_not() {
    for study in PORTED {
        let bands = [(0., 260.), (380., 640.)];
        let mut drawn = frame(study, 232., 640., 4., &bands, 0.5, false);
        let margins = drawn
            .draws
            .iter()
            .filter(|draw| draw.part() == Part::Margins)
            .count();
        assert!(margins > 0, "study {study} drew no margins at all");
        drawn.retain_parts(spaceport_settings::AmbientOrnaments::None);
        assert_eq!(drawn.draws[0].part(), Part::Floor);
        assert!(
            drawn.draws.iter().all(|draw| draw.part() != Part::Margins),
            "study {study} kept a margin"
        );
        assert!(drawn.draws.len() > 1, "study {study} kept no figure");
    }
}

/// A study's own dressing is ornament and its figure is not: turning the
/// ornamentals off leaves the floor and the figure, and nothing else.
#[test]
fn a_study_keeps_its_figure_and_its_own_dressing_is_ornament() {
    for study in PORTED {
        let mut drawn = frame(study, 900., 900., 4., &[], 0.5, false);
        let figure = drawn
            .draws
            .iter()
            .filter(|draw| draw.part() == Part::Figure)
            .count();
        assert!(figure > 0, "study {study} has no figure");
        assert!(
            drawn
                .draws
                .iter()
                .any(|draw| matches!(draw.part(), Part::Plate | Part::Hud)),
            "study {study} has no dressing of its own"
        );
        drawn.retain_parts(spaceport_settings::AmbientOrnaments::None);
        assert_eq!(drawn.draws.len(), figure + 1, "study {study}");
        assert!(
            drawn
                .draws
                .iter()
                .all(|draw| matches!(draw.part(), Part::Floor | Part::Figure)),
            "study {study} kept an ornament"
        );
    }
}
