//! What each of the twenty Far Reach studies draws of its own about its figure,
//! and what `[sidebar] ambient_ornaments` leaves of a frame: `all` keeps every
//! shape the study drew, and `none` drops the family's atmosphere and the
//! study's dressing and keeps the floor and the figure.

use super::*;
use crate::ambient::draw::Part;

/// The part the family shares rather than any study's manifest owning it: the
/// haze the bench's `dust` lays over a room, which any scene may draw. A frame
/// holds it only where the study draws it, so a scene that lays a haze of its own
/// names the part in its row — Buoyancy's debris field is the same atmosphere,
/// drawn by the study.
const ATMOSPHERE: Part = Part::Atmosphere;

/// Each of the twenty studies in the handoff's order, with its name and the
/// ornamental parts it tags its own dressing with: the furniture it draws about
/// its figure rather than the figure itself. A row with no part lists a study
/// whose figure is its whole frame — of these, Brocade, Stillwater, Concourse and
/// Seine draw nothing else at all, while Pelagia, Regatta and Pennon lay the
/// family's atmosphere over theirs and so keep a row of nothing but their figure.
const MANIFEST: [(usize, &str, &[Part]); 20] = [
    (0, "Pelagia", &[]),
    (1, "Tempest", &[Part::Plate]),
    (2, "Snowpack", &[Part::Plate, Part::Hud]),
    (3, "Roost", &[Part::Plate]),
    (4, "Fenlight", &[Part::Plate]),
    (5, "Hotwork", &[Part::Plate, Part::Hud]),
    (6, "Brocade", &[]),
    (7, "Grist", &[Part::Plate, Part::Hud]),
    (8, "Rinse", &[Part::Plate, Part::Hud]),
    (9, "Resonance", &[Part::Plate, Part::Hud]),
    (10, "Carillon", &[Part::Atmosphere]),
    (11, "Stacks", &[Part::Plate, Part::Atmosphere]),
    (12, "Bunting", &[Part::Atmosphere]),
    (13, "Stillwater", &[]),
    (14, "Concourse", &[]),
    (15, "Regatta", &[]),
    (16, "Buoyancy", &[Part::Atmosphere, Part::Hud]),
    (17, "Seine", &[]),
    (18, "Auger", &[Part::Plate, Part::Hud]),
    (19, "Pennon", &[]),
];

/// The studies that tag nothing at all, neither dressing of their own nor the
/// family's atmosphere: Brocade, Stillwater, Concourse and Seine. Their whole
/// frame is the floor and the figure, so the ornament config leaves it standing.
const UNDRESSED: [usize; 4] = [6, 13, 14, 17];

/// The manifest names a study at each index the family ports, so a table that
/// lost a row or named one twice shows here rather than in a study no test
/// checks.
#[test]
fn the_manifest_names_every_study_the_family_ports() {
    let indices: Vec<usize> = MANIFEST.iter().map(|(i, _, _)| *i).collect();
    assert_eq!(indices, ported().collect::<Vec<usize>>());
}

/// Every draw of every study is named: the floor, the figure, the family's
/// atmosphere, or a part the study's own manifest lists. A study that drew its
/// dressing under a part of its own fails here, because the manifest is the only
/// place this family's furniture is named.
#[test]
fn every_draw_of_every_study_is_the_figure_the_atmosphere_or_a_named_part() {
    for (i, name, dressing) in MANIFEST {
        for (w, h) in SIZES {
            for bands in occupancies(h) {
                for draw in shot(i, w, h, 3., &bands).draws {
                    let part = draw.part();
                    assert!(
                        matches!(part, Part::Floor | Part::Figure)
                            || part == ATMOSPHERE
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
/// off the floor and the figure are what is left: the atmosphere and the study's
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
                // A scene that laid nothing about its figure — or a panel too
                // small for the dressing it tags — loses nothing to the config.
                if dressed(i, w, h, &bands) {
                    assert!(full.draws.len() > figure.len(), "{at}: no ornament to drop");
                } else {
                    assert_eq!(kept, full, "{at}: none took a shape away");
                }
            }
        }
    }
}

/// Whether a frame shows anything a study tagged about its figure: the frames the
/// rows crowd out keep their floor alone and are not dressed or undressed by the
/// study at all.
fn dressed(i: usize, w: f32, h: f32, bands: &[(f32, f32)]) -> bool {
    let full = shot(i, w, h, 3., bands);
    full.stage.animate
        && full
            .draws
            .iter()
            .any(|draw| !matches!(draw.part(), Part::Floor | Part::Figure))
}

/// A study with no tagged furniture never dresses a frame: Brocade, Stillwater,
/// Concourse and Seine draw their figure on the floor and nothing else at any
/// size, so turning the ornamentals off takes nothing away. Every other study
/// dresses at least one frame, which is what its manifest names. The list above is
/// held to the frames, so a study that lost or gained a tag shows here too.
#[test]
fn a_study_that_tags_no_furniture_never_dresses_a_frame() {
    for (i, name, _) in MANIFEST {
        let any = SIZES.into_iter().any(|(w, h)| {
            occupancies(h)
                .into_iter()
                .any(|bands| dressed(i, w, h, &bands))
        });
        assert_eq!(
            any,
            !UNDRESSED.contains(&i),
            "{name}: the undressed list moved"
        );
    }
}
