//! What every Nearfield frame promises whatever study is drawn on it: the same
//! arguments always draw the same frame, the loop closes, the floor comes first,
//! nothing a figure draws leaves the gap or breaks the opacity rule, an empty
//! fleet draws the floor alone, and the census reaches the figure however the
//! fleet's records were ordered.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;
use crate::ambient::draw::Draw;
use crate::ambient::fleet::Creature;
use crate::ambient::stage::StageKind;
use spaceport_client::protocol::AgentStatus;
use spaceport_settings::AmbientOrnaments;

/// The panels the handoff checks every study in: the sidebar at its own width, a
/// little wider, short and wide, tall and narrow, and large.
const SIZES: [(f32, f32); 5] = [
    (232., 640.),
    (240., 640.),
    (320., 420.),
    (160., 900.),
    (400., 1200.),
];

/// Every panel the handoff took its own peak counts over, from the `sizes` its
/// `counts.json` lists: a slim sidebar, a wide panel, and every step between.
const PEAK_SIZES: [(f32, f32); 18] = [
    (232., 640.),
    (232., 900.),
    (400., 780.),
    (900., 780.),
    (112., 782.),
    (108., 1600.),
    (232., 1600.),
    (120., 220.),
    (180., 430.),
    (232., 780.),
    (310., 360.),
    (399., 1080.),
    (400., 169.),
    (900., 169.),
    (900., 1080.),
    (900., 232.),
    (900., 312.),
    (900., 385.),
];

/// The occupied bands each size is tried with: none, one pinned block at the
/// top, two blocks with a gap between them, and the whole panel.
pub(super) fn occupancies(h: f32) -> [Vec<(f32, f32)>; 4] {
    let mid = (0.48 * h).round();
    [
        Vec::new(),
        vec![(0., 155.)],
        vec![(0., 126.), (mid, mid + 126.)],
        vec![(0., h)],
    ]
}

/// Every study the family has ported, in the handoff's order: the slots a later
/// slice still has to fill are not studies and draw nothing but the floor.
pub(super) fn ported() -> impl Iterator<Item = usize> {
    STUDIES
        .iter()
        .enumerate()
        .filter_map(|(index, study)| study.map(|_| index))
}

/// The agents a test draws, one per status: what a scene may read about each, and
/// nothing else.
pub(super) fn fleet(statuses: &[AgentStatus]) -> Fleet {
    Fleet::new(
        statuses
            .iter()
            .enumerate()
            .map(|(index, status)| Creature {
                endpoint: "local".into(),
                pane: format!("p{index}").into(),
                status: *status,
            })
            .collect(),
    )
}

/// A shift of `count` agents cycling the five states: the mixed fleet every
/// promise here is measured on, with something working and something blocked in
/// it wherever the count has room.
pub(super) fn shift(count: usize) -> Fleet {
    const CYCLE: [AgentStatus; 5] = [
        AgentStatus::Working,
        AgentStatus::Blocked,
        AgentStatus::Idle,
        AgentStatus::Done,
        AgentStatus::Unknown,
    ];
    fleet(
        &(0..count)
            .map(|index| CYCLE[index % CYCLE.len()])
            .collect::<Vec<_>>(),
    )
}

/// A fleet of `count` agents all standing in `status`.
pub(super) fn uniform(count: usize, status: AgentStatus) -> Fleet {
    fleet(&vec![status; count])
}

/// The frame study `i` draws in a `w` by `h` panel `seconds` into the loop over
/// `bands`, from [`shift`]'s own fleet unless one is given.
pub(super) fn shot(i: usize, w: f32, h: f32, seconds: f32, bands: &[(f32, f32)]) -> Frame {
    frame(i, w, h, seconds, bands, &shift(13))
}

/// Every ported study, at every size the handoff checks, in every occupancy.
pub(super) fn cases() -> impl Iterator<Item = (usize, f32, f32, Vec<(f32, f32)>)> {
    SIZES.into_iter().flat_map(|(w, h)| {
        occupancies(h)
            .into_iter()
            .flat_map(move |bands| ported().map(move |i| (i, w, h, bands.clone())))
    })
}

/// The largest of each of the handoff's own counts over the whole matrix, every
/// `step` phases of the loop: the command, quad, path, stroke, fill, vertex and
/// longest-path counts are maxima of their own, so a study that grew one of them
/// shows at once. The two command peaks split by the panel width the handoff's
/// own review app allows each: a sidebar-width panel and a wider one.
pub(super) struct Peaks {
    pub(super) commands: usize,
    pub(super) quads: usize,
    pub(super) paths: usize,
    pub(super) strokes: usize,
    pub(super) fills: usize,
    pub(super) vertices: usize,
    pub(super) longest: usize,
    pub(super) sidebar: usize,
    pub(super) wide: usize,
}

impl Peaks {
    /// The peaks of study `i` over the handoff's own panels and fleets, every
    /// `step` phases of the loop.
    pub(super) fn of(i: usize, step: usize) -> Self {
        let mut peaks = Self {
            commands: 0,
            quads: 0,
            paths: 0,
            strokes: 0,
            fills: 0,
            vertices: 0,
            longest: 0,
            sidebar: 0,
            wide: 0,
        };
        let fleets = peak_fleets();
        for (w, h) in PEAK_SIZES {
            for bands in occupancies(h) {
                for fleet in &fleets {
                    for k in (0..96).step_by(step) {
                        let drawn = frame(i, w, h, k as f32 / 8., &bands, fleet);
                        let (mut quads, mut paths, mut strokes, mut fills, mut vertices) =
                            (0, 0, 0, 0, 0);
                        let mut longest = 0;
                        for draw in &drawn.draws {
                            match draw {
                                Draw::Quad { .. } => quads += 1,
                                Draw::Path { points, width, .. } => {
                                    paths += 1;
                                    vertices += points.len();
                                    longest = longest.max(points.len());
                                    if *width > 0. {
                                        strokes += 1;
                                    } else {
                                        fills += 1;
                                    }
                                }
                            }
                        }
                        let commands = drawn.draws.len();
                        peaks.commands = peaks.commands.max(commands);
                        // The handoff's own review app allows a frame at or under
                        // four hundred pixels three thousand commands and a wider
                        // one twice that, so the two peaks are held apart.
                        if w <= 400. {
                            peaks.sidebar = peaks.sidebar.max(commands);
                        } else {
                            peaks.wide = peaks.wide.max(commands);
                        }
                        peaks.quads = peaks.quads.max(quads);
                        peaks.paths = peaks.paths.max(paths);
                        peaks.strokes = peaks.strokes.max(strokes);
                        peaks.fills = peaks.fills.max(fills);
                        peaks.vertices = peaks.vertices.max(vertices);
                        peaks.longest = peaks.longest.max(longest);
                    }
                }
            }
        }
        peaks
    }
}

/// The fleets the handoff takes its peaks over: the fullest mixed shift and the
/// five rooms where every agent stands in one state. A room of forty blocked
/// agents draws the most marks of anything, which is why the maxima are not a
/// mixed fleet's.
pub(super) fn peak_fleets() -> [Fleet; 6] {
    [
        shift(40),
        uniform(40, AgentStatus::Blocked),
        uniform(40, AgentStatus::Working),
        uniform(40, AgentStatus::Idle),
        uniform(40, AgentStatus::Done),
        uniform(40, AgentStatus::Unknown),
    ]
}

#[test]
fn the_same_arguments_always_give_the_same_frame() {
    for (i, w, h, bands) in cases() {
        for seconds in [0., 1.25, 5.5, 11.9] {
            assert_eq!(
                shot(i, w, h, seconds, &bands),
                shot(i, w, h, seconds, &bands),
                "{i} {w}x{h}"
            );
        }
    }
}

/// Every motion a study makes is a whole number of turns in the loop, so the
/// frame twelve seconds later is the frame the panel opened on.
#[test]
fn the_loop_repeats_every_twelve_seconds() {
    for (i, w, h, bands) in cases() {
        for seconds in [0., 1.25, 5.5, 11.9] {
            assert_eq!(
                shot(i, w, h, seconds, &bands),
                shot(i, w, h, seconds + crate::ambient::LOOP, &bands),
                "{i} {w}x{h} at {seconds}"
            );
        }
    }
}

/// A whole loop still moves: the frame the reveal derives again is not the frame
/// the panel opened on.
#[test]
fn the_figure_turns_with_the_loop() {
    for i in ported() {
        let opened = shot(i, 240., 900., 0., &[]);
        for seconds in [3., 6.9] {
            assert_ne!(opened, shot(i, 240., 900., seconds, &[]), "{i}");
        }
    }
}

#[test]
fn the_floor_comes_first_and_a_panel_with_no_area_draws_nothing() {
    for (i, w, h, bands) in cases() {
        let drawn = shot(i, w, h, 4., &bands);
        assert_eq!(
            drawn.draws.first(),
            Some(&Draw::Quad {
                x: 0.,
                y: 0.,
                w,
                h,
                ink: Ink::Primary,
                alpha: crate::ambient::FLOOR,
                part: Part::Floor,
            }),
            "{i} {w}x{h} {bands:?}"
        );
        assert!(frame(i, 0., 640., 4., &bands, &shift(13)).draws.is_empty());
        assert!(frame(i, 232., 0., 4., &bands, &shift(13)).draws.is_empty());
    }
}

/// Every draw after the floor keeps to the panel and the gap, holds an opacity
/// the rows can read over, and no fill is a broader wash than a quarter.
#[test]
fn every_draw_keeps_to_the_gap_and_under_the_opacity_rule() {
    for (i, w, h, bands) in cases() {
        for seconds in [0., 2.5, 7.] {
            let drawn = shot(i, w, h, seconds, &bands);
            let gap = drawn.stage;
            // The floor covers the whole panel by design; everything after it
            // keeps to the gap, and the painter cuts what reaches past it.
            for draw in drawn.draws.iter().skip(1) {
                match draw {
                    Draw::Quad {
                        x,
                        y,
                        w: wide,
                        h: high,
                        alpha,
                        ..
                    } => {
                        assert!(*x >= 0. && *y >= gap.top - 0.001, "{i}: {draw:?}");
                        assert!(
                            x + wide <= w + 0.001 && y + high <= gap.bottom + 0.001,
                            "{i}: {draw:?}"
                        );
                        assert!(*wide > 0. && *high > 0., "{i}: {draw:?}");
                        assert!(*alpha > 0. && *alpha <= crate::ambient::MAX_ALPHA);
                    }
                    Draw::Path {
                        points,
                        width,
                        alpha,
                        ..
                    } => {
                        assert!(*width >= 0. && points.len() >= 2, "{i}: {draw:?}");
                        assert!(
                            *alpha > 0. && *alpha <= crate::ambient::MAX_ALPHA,
                            "{i}: {draw:?}"
                        );
                        assert!(
                            *width > 0. || *alpha <= crate::ambient::MAX_ALPHA * 0.25 / 0.6,
                            "{i}: a fill wider than a quarter: {draw:?}"
                        );
                        for (x, y) in points {
                            // A figure is laid out in the gap's own units and
                            // drawn past its edges — a bow, a rail, a scale runs
                            // into the margins — and the painter cuts the frame
                            // to the gap afterwards. A vertex this far out is a
                            // broken figure rather than one at the edge.
                            assert!(x.is_finite() && y.is_finite(), "{i}: {draw:?}");
                            assert!(
                                *x > -4. * w && *x < 4. * w && *y > -4. * h && *y < 4. * h,
                                "{i} {w}x{h} {bands:?} at {seconds}: {draw:?}"
                            );
                        }
                    }
                }
            }
        }
    }
}

/// A gap at or under the quiet room keeps only the floor: there is no figure to
/// draw.
#[test]
fn a_gap_too_short_for_a_figure_keeps_only_the_floor() {
    for i in ported() {
        for room in [0., 20., 56.] {
            let bands = [(0., 640. - room - 12.)];
            let drawn = shot(i, 232., 640., 4., &bands);
            assert_eq!(drawn.stage.room, room, "{i}");
            assert_eq!(drawn.stage.kind, StageKind::Quiet, "{i}");
            assert_eq!(drawn.draws.len(), 1, "{i}");
        }
    }
}

/// The three gaps the handoff draws a figure in past the quiet room: a shallow
/// one it is drawn into at a low strength, and the full-strength room. Each
/// draws, because a scene that gave up at 60 pixels would leave the shallowest
/// sidebar empty.
#[test]
fn a_gap_past_the_quiet_room_draws_the_figure() {
    for i in ported() {
        for room in [60., 96., 169.] {
            let bands = [(0., 640. - room - 12.)];
            let drawn = shot(i, 232., 640., 4., &bands);
            assert_eq!(drawn.stage.room, room, "{i}");
            assert!(drawn.stage.animate, "{i}");
            assert!(drawn.draws.len() > 1, "{i} at {room}");
            if room < 169. {
                assert!(
                    drawn.stage.strength > 0. && drawn.stage.strength < 1.,
                    "{i} at {room}"
                );
            }
        }
    }
}

/// An empty fleet is an empty room: the floor and nothing else, whatever the
/// study.
#[test]
fn an_empty_fleet_draws_the_floor_alone() {
    for (i, w, h, bands) in cases() {
        for seconds in [0., 5.5] {
            let drawn = frame(i, w, h, seconds, &bands, &Fleet::default());
            assert_eq!(drawn.draws.len(), 1, "{i} {w}x{h} at {seconds}");
            assert_eq!(drawn.draws[0].part(), Part::Floor, "{i}");
        }
    }
}

/// A filled room draws: the marks are the fleet's, so a study with nobody in it
/// put nothing on the panel and a study with a shift in it does.
#[test]
fn a_shift_fills_the_room_and_no_fleet_leaves_it_bare() {
    for i in ported() {
        for count in [1, 13, 40] {
            let drawn = frame(i, 240., 900., 3., &[], &shift(count));
            assert!(drawn.draws.len() > 1, "{i} at {count}");
        }
    }
}

#[test]
fn every_animate_stage_keeps_twelve_pixels_off_its_bands() {
    for (i, w, h, bands) in cases() {
        let stage = shot(i, w, h, 0., &bands).stage;
        if !stage.animate {
            continue;
        }
        for (lo, hi) in &bands {
            assert!(
                stage.bottom <= lo - 12. || stage.top >= hi + 12.,
                "{i} {w}x{h} {bands:?} gave {stage:?}"
            );
        }
    }
}

/// An index past the family's span table is not a study: the stage lays out at
/// the first span rather than panicking on a caller's arithmetic, and a slot a
/// later slice has still to fill draws the floor alone.
#[test]
fn an_index_past_the_span_table_lays_out_at_the_first_one() {
    let first = shot(0, 232., 640., 3., &[]).stage;
    for i in [SPANS.len(), SPANS.len() + 1, 64] {
        let past = shot(i, 232., 640., 3., &[]);
        assert_eq!(past.stage.span, first.span, "{i}");
        assert_eq!(past.stage.room, first.room, "{i}");
        assert_eq!(past.draws.len(), 1, "{i}");
    }
}

/// Every study the handoff drew is named in the table, and every study named in
/// the table is one the family has a span for.
#[test]
fn the_table_holds_one_slot_per_study_the_handoff_drew() {
    assert_eq!(STUDIES.len(), SPANS.len());
    assert_eq!(STUDIES.len(), REVEALS.len());
    assert!(ported().count() > 0);
    for i in ported() {
        assert!(
            SPANS[i] > 110.,
            "{i}: the reclaim's ramp divides by zero there"
        );
    }
}

/// Each study the family has ported sits at the handoff's own index and is
/// composed for the span its `palette.json` names, with its reveal on the loop's
/// own second: a table that pointed a slot at another study would show here.
#[test]
fn every_ported_study_sits_at_the_handoffs_own_index() {
    // Keel, Chit, Pinion, Cascade and Ward, with each one's span and `at`.
    for (i, span, at) in [
        (0, 246., 4.5),
        (5, 254., 6.),
        (6, 246., 4.),
        (8, 238., 5.),
        (9, 248., 6.5),
    ] {
        assert!(STUDIES[i].is_some(), "{i} has no figure");
        assert_eq!(SPANS[i], span, "{i}'s own span");
        assert_eq!(REVEALS[i], at, "{i}'s own reveal");
        assert!(
            shot(i, 240., 900., 3., &[]).draws.len() > 1,
            "{i} drew only its floor"
        );
    }
}

/// Ornaments off keeps the floor and the whole figure of every study, in the order
/// it was drawn, and drops nothing but the haze round it.
#[test]
fn ornaments_off_keeps_the_floor_and_the_figure() {
    for i in ported() {
        let drawn = shot(i, 240., 900., 3., &[]);
        let mut kept = drawn.clone();
        kept.retain_parts(AmbientOrnaments::None);
        let (figure, haze): (Vec<_>, Vec<_>) = drawn
            .draws
            .into_iter()
            .partition(|draw| matches!(draw.part(), Part::Floor | Part::Figure));
        assert_eq!(kept.draws, figure, "{i}");
        let tagged = haze.iter().all(|draw| draw.part() == Part::Atmosphere);
        assert!(tagged, "{i} dropped more than its haze");
    }
}

/// A panel with no area, and a gap a few pixels tall: the studies divide by the
/// room and the width, and a caller's arithmetic must never panic there.
#[test]
fn a_tiny_panel_or_gap_draws_without_panicking() {
    for i in ported() {
        for (w, h) in [
            (0., 0.),
            (1., 1.),
            (2., 640.),
            (232., 57.),
            (232., 58.),
            (4., 4.),
        ] {
            for seconds in [0., 7.3] {
                let drawn = frame(i, w, h, seconds, &[], &shift(40));
                // A panel with no area draws nothing at all, by design.
                assert_eq!(drawn.draws.is_empty(), w <= 0. || h <= 0., "{i} {w}x{h}");
                for draw in &drawn.draws {
                    match draw {
                        Draw::Quad {
                            x,
                            y,
                            w: wide,
                            h: high,
                            ..
                        } => {
                            assert!(x.is_finite() && y.is_finite(), "{i} {w}x{h}");
                            assert!(wide.is_finite() && high.is_finite(), "{i} {w}x{h}");
                        }
                        Draw::Path { points, width, .. } => {
                            assert!(width.is_finite(), "{i} {w}x{h}");
                            assert!(
                                points.iter().all(|(x, y)| x.is_finite() && y.is_finite()),
                                "{i} {w}x{h}"
                            );
                        }
                    }
                }
            }
        }
    }
}

mod census;
pub(super) mod solid;
pub(super) mod support;
