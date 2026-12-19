//! What every Night Shift frame promises, whatever study drew it: the loop
//! repeats, the same instant draws the same frame, a short gap or an empty fleet
//! keeps the floor alone, and the dressing a config turns off is the dressing
//! and nothing else.

use super::*;
use spaceport_settings::AmbientOrnaments;

/// Shoal's place in the handoff's order: it names no ornament group of its own,
/// so it is the one study a bare config leaves exactly as it is in every panel.
const SHOAL: usize = 2;

#[test]
fn a_panel_with_no_area_draws_nothing() {
    for i in studies() {
        let fleet = mixed(13);
        assert!(frame(i, 232., 0., 0., &[], &fleet).draws.is_empty());
        assert!(frame(i, 0., 640., 0., &[], &fleet).draws.is_empty());
        assert!(frame(i, -232., 640., 0., &[], &fleet).draws.is_empty());
    }
}

#[test]
fn the_same_arguments_always_give_the_same_frame() {
    for (i, w, h, bands, fleet) in cases() {
        for seconds in [0., 1.25, 5.5, 11.9] {
            let drawn = frame(i, w, h, seconds, &bands, &fleet);
            assert_eq!(drawn, frame(i, w, h, seconds, &bands, &fleet), "{i}");
        }
    }
}

/// Every motion a study makes is a whole number of turns in the loop, so the
/// frame twelve seconds later is the frame the panel opened on.
#[test]
fn the_loop_repeats_every_twelve_seconds() {
    for (i, w, h, bands, fleet) in cases() {
        for seconds in [0., 1.25, 5.5, 11.9] {
            let drawn = frame(i, w, h, seconds, &bands, &fleet);
            let later = frame(i, w, h, seconds + LOOP, &bands, &fleet);
            assert_eq!(drawn, later, "{i} {w}x{h} at {seconds}");
        }
    }
}

/// A whole loop still moves: the frame three seconds in is not the frame the
/// panel opened on.
#[test]
fn the_figure_turns_with_the_loop() {
    let fleet = mixed(13);
    for i in studies() {
        let opened = frame(i, 240., 900., 0., &[], &fleet);
        assert_ne!(opened, frame(i, 240., 900., 3., &[], &fleet), "{i}");
    }
}

/// A gap at or under the quiet room keeps only the floor: there is no figure
/// the fleet can be drawn in.
#[test]
fn a_gap_too_short_for_a_figure_keeps_only_the_floor() {
    let fleet = mixed(13);
    for i in studies() {
        for room in [0., 20., 56.] {
            let bands = [(0., 640. - room - 12.)];
            let drawn = frame(i, 232., 640., 4., &bands, &fleet);
            assert_eq!(drawn.stage.room, room, "{i}");
            assert_eq!(drawn.stage.kind, StageKind::Quiet, "{i}");
            assert_eq!(drawn.draws.len(), 1, "{i}");
        }
    }
}

#[test]
fn every_sampled_frame_keeps_the_shared_contract() {
    for (i, w, h, bands, fleet) in cases() {
        for k in (0..96).step_by(12) {
            check(i, w, h, &bands, k as f32 / 8., &fleet);
        }
    }
}

/// The handoff's whole matrix: every study at every size, occupancy, fleet and
/// phase. Slow enough to be run by hand rather than on every edit.
#[test]
#[ignore = "the whole review matrix: seven studies at ninety-six phases"]
fn the_whole_review_matrix_keeps_the_shared_contract() {
    for (i, w, h, bands) in cases().map(|(i, w, h, bands, _)| (i, w, h, bands)) {
        for status in STATES {
            let fleet = uniform(40, status);
            for k in 0..96 {
                check(i, w, h, &bands, k as f32 / 8., &fleet);
            }
        }
    }
}

/// A panel the study has full room in shows something bright: a figure drawn at
/// full strength is meant to read at a glance, not as one more wash.
#[test]
fn a_full_strength_frame_shows_something_bright() {
    let fleet = mixed(13);
    for (i, w, h, bands, _) in cases() {
        for k in (0..96).step_by(8) {
            let drawn = frame(i, w, h, k as f32 / 8., &bands, &fleet);
            if drawn.stage.strength < 1. {
                continue;
            }
            let bright = drawn
                .draws
                .iter()
                .map(|draw| match draw {
                    Draw::Quad { alpha, .. } | Draw::Path { alpha, .. } => *alpha,
                })
                .fold(0., f32::max);
            assert!(bright > 0.4, "{i} {w}x{h} {bands:?} k={k}: {bright}");
        }
    }
}

/// A frame is a bounded number of draws, even in the largest panel the handoff
/// checks: the panel is rebuilt every tick, so a study whose draw count grew
/// with the panel would cost frames.
#[test]
fn a_frame_stays_within_the_handoffs_draw_count() {
    let fleet = mixed(40);
    for (i, w, h, bands, _) in cases() {
        let ceiling = if w >= 400. { 6000 } else { 3000 };
        for k in (0..96).step_by(8) {
            let drawn = frame(i, w, h, k as f32 / 8., &bands, &fleet);
            assert!(
                drawn.draws.len() < ceiling,
                "{i} {w}x{h} {bands:?} at {k}: {} draws",
                drawn.draws.len()
            );
        }
    }
}

/// An index past the Night Shift's span table is not a study: the stage lays out
/// at the first span rather than panicking on a caller's arithmetic, and the
/// frame it makes is the floor and nothing else.
#[test]
fn an_index_past_the_span_table_lays_out_at_the_first_one() {
    let fleet = mixed(13);
    let first = frame(0, 232., 640., 3., &[], &fleet).stage;
    for i in [PROGRAMS.len(), PROGRAMS.len() + 1, 64] {
        let past = frame(i, 232., 640., 3., &[], &fleet);
        assert_eq!(past.stage.span, first.span, "{i}");
        assert_eq!(past.stage.scale_x, first.scale_x, "{i}");
        assert_eq!(past.stage.scale_y, first.scale_y, "{i}");
        assert_eq!(past.stage.room, first.room, "{i}");
        assert!(past.stage.animate, "{i}");
        assert_eq!(past.draws.len(), 1, "{i}");
    }
}

/// `[sidebar] ambient_ornaments = "none"` drops the dressing a study names and
/// keeps its floor and its figure: every mark that stands for an agent stays.
#[test]
fn the_dressing_a_bare_config_drops_is_the_dressing_alone() {
    let mut dropped: Vec<usize> = Vec::new();
    for (i, w, h, bands, fleet) in cases() {
        let drawn = frame(i, w, h, 3., &bands, &fleet);
        let mut bare = drawn.clone();
        bare.retain_parts(AmbientOrnaments::None);
        for part in bare.draws.iter().map(Draw::part) {
            assert!(
                matches!(part, Part::Floor | Part::Figure),
                "{i} kept {part:?}"
            );
        }
        assert_eq!(bare.draws.first(), drawn.draws.first(), "{i}");
        assert!(bare.draws.len() <= drawn.draws.len(), "{i}");
        if bare.draws.len() < drawn.draws.len() && !dropped.contains(&i) {
            dropped.push(i);
        }
    }
    dropped.sort_unstable();
    // A study names the groups of the figure it drew, so one whose panel draws a
    // figure with no group of its own — Brood's linked incubators name none — is
    // left exactly as it is in that panel; Shoal names none in any of them.
    let named: Vec<usize> = studies().filter(|i| *i != SHOAL).collect();
    assert_eq!(dropped, named);
}
