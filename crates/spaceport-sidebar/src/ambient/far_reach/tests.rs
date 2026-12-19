//! What every Far Reach frame promises whatever study is drawn on it: the same
//! arguments always draw the same frame, the loop closes, the floor comes first,
//! nothing a figure draws leaves the panel or the gap, an empty fleet draws the
//! floor alone, and the census reaches the figure however the fleet's records
//! were ordered.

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

/// The agents a test draws, one per status: what a scene may read about each,
/// and nothing else.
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
            .map(|i| CYCLE[i % CYCLE.len()])
            .collect::<Vec<_>>(),
    )
}

/// The frame study `i` draws in a `w` by `h` panel `seconds` into the loop over
/// `bands`, from [`shift`]'s own fleet unless one is given.
pub(super) fn shot(i: usize, w: f32, h: f32, seconds: f32, bands: &[(f32, f32)]) -> Frame {
    frame(i, w, h, seconds, bands, &shift(13))
}

/// Every ported study, at every size the handoff checks, in every occupancy.
fn cases() -> impl Iterator<Item = (usize, f32, f32, Vec<(f32, f32)>)> {
    SIZES.into_iter().flat_map(|(w, h)| {
        occupancies(h)
            .into_iter()
            .flat_map(move |bands| ported().map(move |i| (i, w, h, bands.clone())))
    })
}

/// The largest of each of the handoff's own counts over the whole matrix, every
/// `step` phases of the loop: the command, quad, path and point counts are
/// maxima of their own, so a study that grew one of them shows at once.
pub(super) struct Peaks {
    pub(super) commands: usize,
    pub(super) quads: usize,
    pub(super) paths: usize,
    pub(super) points: usize,
}

impl Peaks {
    /// This frame family's peaks held against the `handoff`'s own, which are its
    /// `counts.json`'s `total`, `quads`, `paths` and `vertices`. A quarter either
    /// way: the handoff's maxima are taken over a wider matrix of fleets than a
    /// test can walk, so the counts are near rather than equal.
    pub(super) fn held_to(&self, handoff: [usize; 4]) {
        for (found, named, count) in [
            (self.commands, "commands", handoff[0]),
            (self.quads, "quads", handoff[1]),
            (self.paths, "paths", handoff[2]),
            (self.points, "points", handoff[3]),
        ] {
            let slack = count as f32 * 0.25;
            assert!(
                (found as f32 - count as f32).abs() <= slack,
                "{found} {named} against the handoff's {count}"
            );
        }
    }
}

/// The fleets the handoff takes its peaks over: the fullest mixed shift, and the
/// five rooms where every agent stands in one state. A room of forty blocked
/// agents draws the most marks of anything, which is why the maxima are not a
/// mixed fleet's.
fn peak_fleets() -> Vec<Fleet> {
    let mut fleets = vec![shift(40)];
    for status in [
        AgentStatus::Blocked,
        AgentStatus::Working,
        AgentStatus::Idle,
        AgentStatus::Done,
        AgentStatus::Unknown,
    ] {
        fleets.push(fleet(&[status; 40]));
    }
    fleets
}

/// The peaks of study `i` over the handoff's own panels and fleets, every `step`
/// phases of the loop.
pub(super) fn peaks(i: usize, step: usize) -> Peaks {
    let mut peaks = Peaks {
        commands: 0,
        quads: 0,
        paths: 0,
        points: 0,
    };
    let fleets = peak_fleets();
    for (w, h) in PEAK_SIZES {
        for bands in occupancies(h) {
            for fleet in &fleets {
                for k in (0..96).step_by(step) {
                    let drawn = frame(i, w, h, k as f32 / 8., &bands, fleet);
                    let (mut strokes, mut vertices, mut quads) = (0, 0, 0);
                    for draw in &drawn.draws {
                        match draw {
                            Draw::Quad { .. } => quads += 1,
                            Draw::Path { points, .. } => {
                                strokes += 1;
                                vertices += points.len();
                            }
                        }
                    }
                    peaks.commands = peaks.commands.max(drawn.draws.len());
                    peaks.quads = peaks.quads.max(quads);
                    peaks.paths = peaks.paths.max(strokes);
                    peaks.points = peaks.points.max(vertices);
                }
            }
        }
    }
    peaks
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

/// A whole loop still moves: the frame a reveal derives again is not the frame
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

#[test]
fn every_quad_keeps_to_the_gap_and_every_vertex_stays_on_the_panel() {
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
                        for (x, y) in points {
                            // A Far Reach figure is laid out in the gap's own
                            // units and drawn past its edges — a drift's slope
                            // or a wire's ends run into the margins — and the
                            // painter cuts the frame to the gap afterwards. A
                            // vertex this far out is a broken figure rather than
                            // one at the edge.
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

/// The two gaps the handoff measures a figure in past the quiet room: a shallow
/// one it is drawn into at a low strength, and a roomy one. Both draw, and both
/// are the handoff's own, because a scene that gave up at 60 pixels would leave
/// the shallowest sidebar empty.
#[test]
fn a_gap_past_the_quiet_room_draws_the_figure() {
    for i in ported() {
        for room in [60., 96.] {
            let bands = [(0., 640. - room - 12.)];
            let drawn = shot(i, 232., 640., 4., &bands);
            assert_eq!(drawn.stage.room, room, "{i}");
            assert!(drawn.stage.animate, "{i}");
            assert!(
                drawn.stage.strength > 0. && drawn.stage.strength < 1.,
                "{i}"
            );
            assert!(drawn.draws.len() > 1, "{i}");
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

/// The census is invariant under the order the daemon's records arrive in, so a
/// fleet whose rows were shuffled draws the same frame: no mark stands for a
/// particular agent.
#[test]
fn the_frame_is_the_same_whatever_order_the_records_arrive_in() {
    for i in ported() {
        let statuses = [
            AgentStatus::Blocked,
            AgentStatus::Working,
            AgentStatus::Unknown,
            AgentStatus::Idle,
            AgentStatus::Working,
            AgentStatus::Done,
            AgentStatus::Blocked,
            AgentStatus::Idle,
        ];
        let mut shuffled = statuses;
        shuffled.reverse();
        shuffled.swap(1, 5);
        for seconds in [0., 6.] {
            assert_eq!(
                frame(i, 240., 640., seconds, &[], &fleet(&statuses)),
                frame(i, 240., 640., seconds, &[], &fleet(&shuffled)),
                "{i} at {seconds}"
            );
        }
    }
}

/// The fleet reaches the figure: a blocked agent draws a mark a room with none
/// blocked does not, so the scene answers to the rows rather than only to the
/// loop.
#[test]
fn a_blocked_agent_changes_the_figure() {
    for i in ported() {
        let busy = fleet(&[
            AgentStatus::Working,
            AgentStatus::Working,
            AgentStatus::Idle,
            AgentStatus::Done,
        ]);
        let mut blocked = busy.agents().to_vec();
        blocked[2].status = AgentStatus::Blocked;
        let before = frame(i, 240., 640., 3., &[], &busy);
        let after = frame(i, 240., 640., 3., &[], &Fleet::new(blocked));
        assert_ne!(before, after, "{i}");
    }
}

/// A fuller fleet draws a brighter figure: the load lifts the glow a faint
/// structural mark is drawn at, which is what makes a busy room read as busy.
#[test]
fn a_harder_shift_draws_a_brighter_structure() {
    for i in ported() {
        let dim = frame(i, 240., 640., 3., &[], &shift(1));
        let busy = frame(i, 240., 640., 3., &[], &shift(40));
        // The brightest mark saturates in both rooms, so the light the whole
        // figure draws is what tells them apart.
        let light = |drawn: &Frame| {
            drawn
                .draws
                .iter()
                .skip(1)
                .map(|draw| match draw {
                    Draw::Quad { alpha, .. } | Draw::Path { alpha, .. } => *alpha,
                })
                .sum::<f32>()
        };
        assert!(
            light(&busy) > light(&dim),
            "{i}: {} against {}",
            light(&busy),
            light(&dim)
        );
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
    assert!(ported().count() > 0);
    for i in ported() {
        assert!(
            SPANS[i] > 110.,
            "{i}: the reclaim's ramp divides by zero there"
        );
    }
}

/// The Workshop studies, at the handoff's own indices 5 to 9: the department
/// this slice ports, between the Habitats behind them and the Commons ahead.
const WORKSHOP: [usize; 5] = [5, 6, 7, 8, 9];

/// Each Workshop study sits at its handoff index and is composed for the span
/// `palette.json` gives it. The five draw five different figures, so a table
/// that pointed two indices at one study shows here, and each study's own tests
/// pin the counts only that study's index draws.
#[test]
fn the_workshop_studies_are_at_the_handoffs_own_indices() {
    for (index, span) in [(5, 252.), (6, 244.), (7, 256.), (8, 240.), (9, 250.)] {
        assert!(STUDIES[index].is_some(), "{index}");
        assert_eq!(SPANS[index], span, "{index}");
    }
    for (a, first) in WORKSHOP.iter().enumerate() {
        for second in &WORKSHOP[a + 1..] {
            assert_ne!(
                shot(*first, 240., 900., 3., &[]),
                shot(*second, 240., 900., 3., &[]),
                "{first} and {second} drew one figure"
            );
        }
    }
}

/// Every Workshop study draws in the shortest gap the handoff draws a figure in,
/// and its furniture is the only thing the ornament config drops: the floor and
/// the figure stay, whatever the study. Brocade (index 6) draws no tagged
/// furniture in the handoff at all, so ornaments off leaves its whole frame.
#[test]
fn ornaments_off_keeps_the_floor_and_the_figure() {
    for i in WORKSHOP {
        let mut drawn = shot(i, 240., 900., 3., &[]);
        let furniture = drawn
            .draws
            .iter()
            .any(|draw| draw.part() != Part::Figure && draw.part() != Part::Floor);
        if i == 6 {
            let full = shot(i, 240., 900., 3., &[]);
            drawn.retain_parts(AmbientOrnaments::None);
            assert_eq!(drawn, full, "{i}: brocade tags no furniture in the handoff");
            continue;
        }
        assert!(furniture, "{i}: no ornament to drop");
        drawn.retain_parts(AmbientOrnaments::None);
        assert_eq!(
            drawn.draws.first().map(Draw::part),
            Some(Part::Floor),
            "{i}"
        );
        assert!(
            drawn.draws.len() > 1,
            "{i}: the figure went with the furniture"
        );
        for draw in &drawn.draws {
            assert!(
                matches!(draw.part(), Part::Floor | Part::Figure),
                "{i}: {:?} survived ornaments off",
                draw.part()
            );
        }
    }
}

/// The load runs from a still room to a fully busy one, and every working count
/// between draws a figure: what the load changes is the handoff's own — the glow
/// a faint structural mark takes and the sway a phase crosses — and never the
/// opacity ceiling or the panel's bounds.
#[test]
fn every_working_count_draws_a_bounded_frame() {
    for i in WORKSHOP {
        for working in 0..=40 {
            let mut agents = vec![AgentStatus::Idle; 40];
            for agent in &mut agents[..working] {
                *agent = AgentStatus::Working;
            }
            let drawn = frame(i, 240., 640., 3., &[], &fleet(&agents));
            assert!(drawn.draws.len() > 1, "{i} at {working} working");
            for draw in drawn.draws.iter().skip(1) {
                let alpha = match draw {
                    Draw::Quad { alpha, .. } | Draw::Path { alpha, .. } => *alpha,
                };
                assert!(
                    alpha > 0. && alpha <= crate::ambient::MAX_ALPHA,
                    "{i} at {working} working: {draw:?}"
                );
            }
        }
    }
}

/// A panel with no area, and a gap a few pixels tall: the studies divide by the
/// room and the width, and a caller's arithmetic must never panic there.
#[test]
fn a_tiny_panel_or_gap_draws_without_panicking() {
    for i in WORKSHOP {
        for (w, h) in [
            (0., 0.),
            (1., 1.),
            (2., 640.),
            (232., 57.),
            (232., 58.),
            (4., 4.),
        ] {
            for seconds in [0., 7.3] {
                let drawn = frame(i, w, h, seconds, &[], &shift(13));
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

/// The Exterior studies, at the handoff's own indices 15 to 19: the department
/// this slice ports, each with the span `palette.json` gives it and the
/// ornamental parts the handoff's own `part(...)` tags draw on it. Seine draws
/// no tagged furniture at all, so ornaments off leaves its whole frame.
const EXTERIOR: [(usize, f32, &[Part]); 5] = [
    (15, 264., &[Part::Atmosphere]),
    (16, 254., &[Part::Atmosphere, Part::Hud]),
    (17, 250., &[]),
    (18, 262., &[Part::Plate, Part::Hud]),
    (19, 256., &[Part::Atmosphere]),
];

/// Each Exterior study sits at its handoff index and is composed for the span
/// `palette.json` gives it. The five draw five different figures, so a table
/// that pointed two indices at one study shows here, and each study's own tests
/// pin the counts only that study's index draws.
#[test]
fn the_exterior_studies_are_at_the_handoffs_own_indices() {
    for (index, span, _) in EXTERIOR {
        assert!(STUDIES[index].is_some(), "{index}");
        assert_eq!(SPANS[index], span, "{index}");
    }
    for (a, (first, _, _)) in EXTERIOR.iter().enumerate() {
        for (second, _, _) in &EXTERIOR[a + 1..] {
            assert_ne!(
                shot(*first, 240., 900., 3., &[]),
                shot(*second, 240., 900., 3., &[]),
                "{first} and {second} drew one figure"
            );
        }
    }
}

/// Ornaments off keeps the floor and the figure and drops exactly the parts the
/// handoff tagged: an Exterior study's haze, bed or readout goes, and the shape
/// the study is about stays whatever the config says.
#[test]
fn ornaments_off_drops_each_exterior_studys_tagged_furniture() {
    for (i, _, furniture) in EXTERIOR {
        let full = shot(i, 240., 900., 3., &[]);
        let mut drawn = full.clone();
        if furniture.is_empty() {
            drawn.retain_parts(AmbientOrnaments::None);
            assert_eq!(drawn, full, "{i}: the handoff tags no furniture here");
            continue;
        }
        for part in furniture {
            assert!(
                full.draws.iter().any(|draw| draw.part() == *part),
                "{i}: nothing drawn as {part:?}"
            );
        }
        // Nothing else is tagged: a study carries the parts the handoff tags on
        // it and no more, so the config drops no shape the figure is about.
        for draw in &full.draws {
            let part = draw.part();
            assert!(
                matches!(part, Part::Floor | Part::Figure) || furniture.contains(&part),
                "{i}: {part:?} tagged and not the handoff's"
            );
        }
        drawn.retain_parts(AmbientOrnaments::None);
        assert_eq!(
            drawn.draws.first().map(Draw::part),
            Some(Part::Floor),
            "{i}"
        );
        assert!(
            drawn.draws.len() > 1,
            "{i}: the figure went with the furniture"
        );
        for draw in &drawn.draws {
            assert!(
                matches!(draw.part(), Part::Floor | Part::Figure),
                "{i}: {:?} survived ornaments off",
                draw.part()
            );
        }
    }
}

/// The load runs from a still room to a fully busy one, and every working count
/// between draws a figure: what the load changes is the handoff's own — the glow
/// a faint structural mark takes and the sway a phase crosses — and never the
/// opacity ceiling or the panel's bounds.
#[test]
fn every_exterior_working_count_draws_a_bounded_frame() {
    for (i, _, _) in EXTERIOR {
        for working in 0..=40 {
            let mut agents = vec![AgentStatus::Idle; 40];
            for agent in &mut agents[..working] {
                *agent = AgentStatus::Working;
            }
            let drawn = frame(i, 240., 640., 3., &[], &fleet(&agents));
            assert!(drawn.draws.len() > 1, "{i} at {working} working");
            for draw in drawn.draws.iter().skip(1) {
                let alpha = match draw {
                    Draw::Quad { alpha, .. } | Draw::Path { alpha, .. } => *alpha,
                };
                assert!(
                    alpha > 0. && alpha <= crate::ambient::MAX_ALPHA,
                    "{i} at {working} working: {draw:?}"
                );
            }
        }
    }
}

/// The Commons studies, at the handoff's own indices 10 to 14: the department
/// this slice ports, between the Workshop behind them and the Exterior ahead.
const COMMONS: [usize; 5] = [10, 11, 12, 13, 14];

/// The Commons studies the handoff tags furniture on, with the tag it draws
/// that furniture under: a carillon's strap ticks, a stack's shelf brackets and
/// a bunting's line clips. Stillwater and Concourse draw their dressing
/// untagged, so ornaments off leaves their whole frame as the handoff drew it.
const TAGGED: [(usize, &str); 3] = [(10, "ticks"), (11, "brackets"), (12, "blocks")];

/// Each Commons study sits at its handoff index and is composed for the span
/// `palette.json` gives it. The five draw five different figures, so a table
/// that pointed two indices at one study shows here, and each study's own tests
/// pin the counts only that study's index draws.
#[test]
fn the_commons_studies_are_at_the_handoffs_own_indices() {
    for (index, span) in [(10, 264.), (11, 252.), (12, 242.), (13, 242.), (14, 248.)] {
        assert!(STUDIES[index].is_some(), "{index}");
        assert_eq!(SPANS[index], span, "{index}");
    }
    for (a, first) in COMMONS.iter().enumerate() {
        for second in &COMMONS[a + 1..] {
            assert_ne!(
                shot(*first, 240., 900., 3., &[]),
                shot(*second, 240., 900., 3., &[]),
                "{first} and {second} drew one figure"
            );
        }
    }
}

/// The Commons studies' furniture is the only thing the ornament config drops:
/// the floor and the figure stay, whatever the study. Only the three the handoff
/// tags carry any, and a study the handoff draws untagged keeps its whole frame.
#[test]
fn commons_ornaments_off_keeps_the_floor_and_the_figure() {
    for i in COMMONS {
        let full = shot(i, 240., 900., 3., &[]);
        let mut drawn = full.clone();
        drawn.retain_parts(AmbientOrnaments::None);
        if !TAGGED.iter().any(|(tagged, _)| *tagged == i) {
            assert_eq!(drawn, full, "{i}: the handoff tags no furniture here");
            continue;
        }
        let furniture = full
            .draws
            .iter()
            .any(|draw| !matches!(draw.part(), Part::Floor | Part::Figure));
        assert!(furniture, "{i}: no ornament to drop");
        assert_eq!(
            drawn.draws.first().map(Draw::part),
            Some(Part::Floor),
            "{i}"
        );
        assert!(
            drawn.draws.len() > 1,
            "{i}: the figure went with the furniture"
        );
        for draw in &drawn.draws {
            assert!(
                matches!(draw.part(), Part::Floor | Part::Figure),
                "{i}: {:?} survived ornaments off",
                draw.part()
            );
        }
    }
}

/// The load runs from a still room to a fully busy one, and every working count
/// between draws a figure: what the load changes is the handoff's own — the glow
/// a faint structural mark takes and the sway a phase crosses — and never the
/// opacity ceiling or the panel's bounds.
#[test]
fn every_working_count_draws_a_bounded_commons_frame() {
    for i in COMMONS {
        for working in 0..=40 {
            let mut agents = vec![AgentStatus::Idle; 40];
            for agent in &mut agents[..working] {
                *agent = AgentStatus::Working;
            }
            let drawn = frame(i, 240., 640., 3., &[], &fleet(&agents));
            assert!(drawn.draws.len() > 1, "{i} at {working} working");
            for draw in drawn.draws.iter().skip(1) {
                let alpha = match draw {
                    Draw::Quad { alpha, .. } | Draw::Path { alpha, .. } => *alpha,
                };
                assert!(
                    alpha > 0. && alpha <= crate::ambient::MAX_ALPHA,
                    "{i} at {working} working: {draw:?}"
                );
            }
        }
    }
}

/// A panel with no area, and a gap a few pixels tall: the studies divide by the
/// room and the width, and a caller's arithmetic must never panic there.
#[test]
fn a_tiny_panel_or_gap_draws_a_finite_frame() {
    for i in [10, 11, 12, 13, 14, 15, 16, 17, 18, 19] {
        for (w, h) in [
            (0., 0.),
            (1., 1.),
            (2., 640.),
            (232., 57.),
            (232., 58.),
            (4., 4.),
        ] {
            for seconds in [0., 7.3] {
                let drawn = frame(i, w, h, seconds, &[], &shift(13));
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

/// The parity harness's own export: `SPACEPORT_FAR_REACH_CASES` names a file of
/// one JSON input per line, and `SPACEPORT_FAR_REACH_DUMP` the file each input's
/// ordered draws are written to, for the handoff's own `core.js` to be compared
/// against frame by frame. Ignored because it writes a file and reads inputs it
/// does not own; what the family promises by itself is the rest of this module.
#[test]
#[ignore]
fn the_frames_export_for_the_handoffs_comparator() {
    let (Some(cases), Some(dump)) = (
        std::env::var_os("SPACEPORT_FAR_REACH_CASES"),
        std::env::var_os("SPACEPORT_FAR_REACH_DUMP"),
    ) else {
        return;
    };
    let cases = std::fs::read_to_string(cases).unwrap();
    let mut written = String::new();
    for line in cases.lines().filter(|line| !line.trim().is_empty()) {
        let case: serde_json::Value = serde_json::from_str(line).unwrap();
        let i = case["i"].as_u64().unwrap() as usize;
        let w = case["w"].as_f64().unwrap() as f32;
        let h = case["h"].as_f64().unwrap() as f32;
        let seconds = case["seconds"].as_f64().unwrap() as f32;
        let bands = case["bands"]
            .as_array()
            .unwrap()
            .iter()
            .map(|band| {
                let band = band.as_array().unwrap();
                (
                    band[0].as_f64().unwrap() as f32,
                    band[1].as_f64().unwrap() as f32,
                )
            })
            .collect::<Vec<_>>();
        let statuses = case["fleet"]
            .as_array()
            .unwrap()
            .iter()
            .map(|status| named(status.as_str().unwrap()))
            .collect::<Vec<AgentStatus>>();
        let drawn = frame(i, w, h, seconds, &bands, &fleet(&statuses));
        let draws = drawn.draws.iter().map(exported).collect::<Vec<_>>();
        let names = statuses.iter().map(|status| status_name(*status));
        written.push_str(
            &serde_json::json!({
                "input": { "i": i, "w": w, "h": h, "seconds": seconds,
                    "bands": bands, "fleet": names.collect::<Vec<&str>>() },
                "draws": draws,
            })
            .to_string(),
        );
        written.push('\n');
    }
    std::fs::write(dump, written).unwrap();
}

/// One draw as the handoff's comparator reads it: the primitive, its ink, its
/// opacity and its own geometry, in the order the study drew it.
fn exported(draw: &Draw) -> serde_json::Value {
    match draw {
        Draw::Quad {
            x,
            y,
            w,
            h,
            ink,
            alpha,
            ..
        } => serde_json::json!({
            "type": "quad", "x": x, "y": y, "w": w, "h": h,
            "alpha": alpha, "ink": ink_name(*ink),
        }),
        Draw::Path {
            points,
            width,
            ink,
            alpha,
            ..
        } => serde_json::json!({
            "type": "path", "points": points, "width": width,
            "alpha": alpha, "ink": ink_name(*ink),
        }),
    }
}

/// The name `core.js` draws an ink under.
fn ink_name(ink: Ink) -> &'static str {
    match ink {
        Ink::Primary => "Primary",
        Ink::Muted => "Muted",
        Ink::Blocked => "blocked",
        Ink::Working => "working",
        Ink::Idle => "idle",
        Ink::Done => "done",
        Ink::Unknown => "unknown",
    }
}

/// The status `core.js` reads under `name`: the census counts by these, so a
/// case that names one the handoff does not know is the harness's error.
fn named(name: &str) -> AgentStatus {
    match name {
        "blocked" => AgentStatus::Blocked,
        "working" => AgentStatus::Working,
        "idle" => AgentStatus::Idle,
        "done" => AgentStatus::Done,
        _ => AgentStatus::Unknown,
    }
}

/// The name `core.js` counts `status` under.
fn status_name(status: AgentStatus) -> &'static str {
    match status {
        AgentStatus::Blocked => "blocked",
        AgentStatus::Working => "working",
        AgentStatus::Idle => "idle",
        AgentStatus::Done => "done",
        AgentStatus::Unknown => "unknown",
    }
}
