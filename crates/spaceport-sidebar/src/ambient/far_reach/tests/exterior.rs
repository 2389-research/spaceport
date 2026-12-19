//! The Exterior studies: handoff indices 15 to 19.

use super::*;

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
