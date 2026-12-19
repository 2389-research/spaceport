//! The Commons studies: handoff indices 10 to 14.

use super::*;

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
