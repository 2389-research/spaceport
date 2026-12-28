//! What each of the sixteen studies draws of its own about its figure, and what
//! `[sidebar] ambient_ornaments` leaves of a frame: `all` keeps every shape the
//! study drew, and `none` drops the shared preamble and the study's dressing and
//! keeps the floor and the figure.

use super::*;
use spaceport_settings::AmbientOrnaments;

/// The parts every study's frame holds before the study draws, tagged by the
/// Exo Array's own preamble in [`readouts`](crate::ambient::exo::readouts): the
/// config drops these from every frame whichever study is drawn on it.
const PREAMBLE: [Part; 6] = [
    Part::EdgeCues,
    Part::Backlight,
    Part::EdgeRows,
    Part::Bus,
    Part::Channels,
    Part::Margins,
];

/// Each of the sixteen studies in the handoff's order, with its name and the
/// ornamental parts it tags its own dressing with: the furniture it draws about
/// its figure rather than the figure itself. A row with no part lists a study
/// whose whole frame is its figure.
const MANIFEST: [(usize, &str, &[Part]); 16] = [
    (0, "Wayfinder", &[Part::Plate, Part::Hud, Part::Atmosphere]),
    (1, "Vigil", &[Part::Plate, Part::Atmosphere]),
    (2, "Occultation", &[Part::Hud, Part::Atmosphere]),
    (3, "Parallax", &[Part::Hud, Part::Atmosphere]),
    (4, "Facsimile", &[Part::Plate, Part::Atmosphere]),
    (5, "Splice", &[Part::Atmosphere]),
    (6, "Colony", &[Part::Plate, Part::Atmosphere]),
    (7, "Peristalsis", &[Part::Atmosphere]),
    (8, "Switchyard", &[Part::Plate, Part::Hud, Part::Atmosphere]),
    (9, "Lexicon", &[Part::Plate, Part::Hud, Part::Atmosphere]),
    (10, "Cymatics", &[Part::Hud, Part::Atmosphere]),
    (11, "Vector Hive", &[Part::Hud, Part::Atmosphere]),
    (
        12,
        "Shipwright",
        &[Part::Plate, Part::Hud, Part::Atmosphere],
    ),
    (13, "Flux Bridge", &[Part::Atmosphere]),
    (14, "Knot Lab", &[Part::Hud, Part::Atmosphere]),
    (15, "Cleavage", &[Part::Plate, Part::Hud, Part::Atmosphere]),
];

/// The frame study `i` draws in a `w` by `h` panel `seconds` into the loop, with
/// the sidebar's rows leaving `bands` and the review control at its middle.
fn shot(i: usize, w: f32, h: f32, seconds: f32, bands: &[(f32, f32)]) -> Frame {
    frame(i, w, h, seconds, bands, 0.5, false)
}

/// The manifest names a study at each index the handoff draws, so a table that
/// lost a row or named one twice shows here rather than in a study no test
/// checks.
#[test]
fn the_manifest_names_every_study_the_handoff_draws() {
    let indices: Vec<usize> = MANIFEST.iter().map(|(i, _, _)| *i).collect();
    assert_eq!(indices, studies().collect::<Vec<usize>>());
}

/// Every draw of every study is named: the floor, the figure, a part of the
/// shared preamble, or a part the study's own manifest lists. A study that drew
/// its dressing under a part of its own fails here, because the manifest is the
/// only place this family's furniture is named.
#[test]
fn every_draw_of_every_study_is_the_figure_the_preamble_or_a_named_part() {
    for (i, name, dressing) in MANIFEST {
        for (w, h) in SIZES {
            for bands in occupancies(h) {
                for draw in shot(i, w, h, 3., &bands).draws {
                    let part = draw.part();
                    assert!(
                        matches!(part, Part::Floor | Part::Figure)
                            || PREAMBLE.contains(&part)
                            || dressing.contains(&part),
                        "{name} in {w}x{h}: {part:?} is neither the figure nor a part the manifest names"
                    );
                }
            }
        }
    }
}

/// Each part a study's manifest names is one the study actually draws, so a tag
/// moved off a shape or a stale manifest shows here rather than in a frame no
/// test looks at.
#[test]
fn every_part_a_study_names_is_one_it_draws() {
    for (i, name, dressing) in MANIFEST {
        for &part in dressing {
            let drawn = SIZES.into_iter().any(|(w, h)| {
                occupancies(h).into_iter().any(|bands| {
                    shot(i, w, h, 3., &bands)
                        .draws
                        .iter()
                        .any(|draw| draw.part() == part)
                })
            });
            assert!(drawn, "{name} names {part:?} and never draws it");
        }
    }
}

/// With the ornamentals on the frame is the one the study drew, and with them
/// off the floor and the figure are what is left: the preamble and the study's
/// own dressing go, the figure stays non-empty, and the drawing keeps the order
/// the study made it in.
#[test]
fn ornaments_none_keeps_the_floor_and_the_figure_and_all_keeps_the_whole_frame() {
    for (i, name, _) in MANIFEST {
        for (w, h) in SIZES {
            for bands in occupancies(h) {
                let at = format!("{name} in {w}x{h} {bands:?}");
                let full = shot(i, w, h, 3., &bands);
                let mut everything = full.clone();
                everything.retain_parts(AmbientOrnaments::All);
                assert_eq!(everything, full, "{at}: all took a shape away");
                let mut kept = full.clone();
                kept.retain_parts(AmbientOrnaments::None);
                // A panel the rows fill has no room for a figure, and keeps its
                // floor alone whatever the config says.
                if !full.stage.animate {
                    assert_eq!(kept.draws.len(), 1, "{at}: no floor to keep");
                    continue;
                }
                assert_eq!(
                    kept.draws.first().map(Draw::part),
                    Some(Part::Floor),
                    "{at}: the floor did not come first"
                );
                assert!(kept.draws.len() > 1, "{at}: the figure went with it");
                let figure: Vec<Draw> = full
                    .draws
                    .iter()
                    .filter(|draw| matches!(draw.part(), Part::Floor | Part::Figure))
                    .cloned()
                    .collect();
                assert_eq!(kept.draws, figure, "{at}: none changed the figure");
                assert!(full.draws.len() > figure.len(), "{at}: no ornament to drop");
            }
        }
    }
}
