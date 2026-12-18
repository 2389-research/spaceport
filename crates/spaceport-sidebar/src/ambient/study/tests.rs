use super::*;
use crate::ambient::{
    FLOOR, MAX_ALPHA,
    draw::{Draw, Ink},
};
use core::prelude::v1::test;

/// The alien instruments, in the review app's order, beside the styles that
/// select them.
fn alien() -> [Ambient; 10] {
    [
        Ambient::Lock,
        Ambient::Xenotype,
        Ambient::Fold,
        Ambient::Rosetta,
        Ambient::Intercept,
        Ambient::Flux,
        Ambient::Sideband,
        Ambient::Hypercage,
        Ambient::Mind,
        Ambient::Strata,
    ]
}

/// The Exo Array's sixteen, in the handoff's order, beside the styles that
/// select them.
fn exo() -> [Ambient; 16] {
    [
        Ambient::Wayfinder,
        Ambient::Vigil,
        Ambient::Occultation,
        Ambient::Parallax,
        Ambient::Facsimile,
        Ambient::Splice,
        Ambient::Colony,
        Ambient::Peristalsis,
        Ambient::Switchyard,
        Ambient::Lexicon,
        Ambient::Cymatics,
        Ambient::Hive,
        Ambient::Shipwright,
        Ambient::Bridge,
        Ambient::Knot,
        Ambient::Cleavage,
    ]
}

/// Every style that draws a study, with the scene it selects.
fn studies() -> impl Iterator<Item = (Ambient, Scene)> {
    alien()
        .into_iter()
        .enumerate()
        .map(|(i, style)| (style, Scene::Study(Study::Alien(i))))
        .chain(
            exo()
                .into_iter()
                .enumerate()
                .map(|(i, style)| (style, Scene::Study(Study::Exo(i)))),
        )
}

/// The rows the panel is cut into for the geometry below: a heading and two
/// lists, with the space below the second list left for the study. They are
/// merged as `Occupancy` hands them over, so the heading and the list above it
/// are one run.
const OCCUPIED: [(f32, f32); 2] = [(0., 300.), (320., 460.)];

#[test]
fn off_draws_nothing_and_every_other_style_draws_its_study() {
    assert_eq!(scene(Ambient::Off), None);
    for style in Ambient::ALL.iter().filter(|style| **style != Ambient::Off) {
        assert!(scene(*style).is_some(), "{style:?}");
    }
}

#[test]
fn every_style_selects_its_study_in_the_handoffs_order() {
    for (style, shown) in studies() {
        assert_eq!(scene(style), Some(shown), "{style:?}");
    }
    assert_eq!(scene(Ambient::Lock), Some(Scene::Study(Study::Alien(0))));
    assert_eq!(scene(Ambient::Strata), Some(Scene::Study(Study::Alien(9))));
    assert_eq!(scene(Ambient::Wayfinder), Some(Scene::Study(Study::Exo(0))));
    assert_eq!(scene(Ambient::Cleavage), Some(Scene::Study(Study::Exo(15))));
    assert_eq!(scene(Ambient::Beacon), Some(Scene::Beacon));
}

/// Only the beacon needs an agent blocked before it paints: with a clear fleet
/// it is the empty panel an off layer leaves, from the first frame on.
#[test]
fn only_the_beacon_needs_an_agent_blocked_to_paint() {
    assert!(!Scene::Beacon.paints(0));
    assert!(Scene::Beacon.paints(3));
    for (_, shown) in studies() {
        assert!(shown.paints(0), "{shown:?}");
    }
}

/// A study draws its floor first at every instant, and the floor is the same
/// shape whatever the loop has reached: the panel is lit before anything moves
/// over it.
#[test]
fn every_study_lays_its_floor_first_and_never_moves_it() {
    let floor = Draw::Quad {
        x: 0.,
        y: 0.,
        w: 232.,
        h: 640.,
        ink: Ink::Primary,
        alpha: FLOOR,
    };
    for (_, shown) in studies() {
        for step in 0..12 {
            let drawn = frame(shown, 232., 640., step as f32, &[], 0);
            assert_eq!(drawn.draws.first(), Some(&floor), "{shown:?} at {step}");
        }
    }
}

/// Every draw after the floor meets the gap the frame is cut to: a quad is
/// inside it outright, and a path reaches into it, so the painter's clip is the
/// only thing that ever removes a shape.
#[test]
fn no_draw_after_the_floor_is_drawn_only_under_a_row() {
    for (_, shown) in studies() {
        for step in 0..12 {
            let drawn = frame(shown, 232., 640., step as f32, &OCCUPIED, 0);
            let clip = drawn.clip();
            for draw in drawn.draws.iter().skip(1) {
                let (top, bottom, left, right) = bounds_of(draw);
                let at = format!("{shown:?} at {step}: {draw:?}");
                assert!(
                    left >= clip.x - 1e-3 && right <= clip.x + clip.w + 1e-3,
                    "{at}"
                );
                match draw {
                    // A quad is laid inside the gap, so it never needs the clip.
                    Draw::Quad { .. } => {
                        assert!(
                            top >= clip.y - 1e-3 && bottom <= clip.y + clip.h + 1e-3,
                            "{at}"
                        );
                    }
                    // A stroke or fill may pass out of the gap; it must still
                    // reach into it, or nothing of it is drawn at all.
                    Draw::Path { .. } => {
                        assert!(
                            bottom > clip.y && top < clip.y + clip.h,
                            "a draw outside the gap: {at}"
                        );
                    }
                }
            }
        }
    }
}

/// A quiet panel keeps the floor alone, and the gap it reports is the room the
/// rows left rather than the whole panel.
#[test]
fn a_panel_with_no_room_for_a_figure_keeps_only_the_floor() {
    for (_, shown) in studies() {
        let crowded = frame(shown, 232., 640., 3., &[(0., 640.)], 0);
        assert_eq!(crowded.draws.len(), 1, "{shown:?}");
        assert!(!crowded.stage.animate, "{shown:?}");
        let short = frame(shown, 232., 40., 3., &[], 0);
        assert_eq!(short.draws.len(), 1, "{shown:?}");
    }
}

/// The gap is the space under the rows, and the clip follows it: a study fills
/// the empty part of the panel without reaching the rows above it.
#[test]
fn the_gap_is_the_open_space_under_the_rows() {
    for (style, shown) in studies() {
        let drawn = frame(shown, 232., 640., 3., &OCCUPIED, 0);
        assert_eq!(drawn.stage.top, 472., "{style:?}");
        assert_eq!(drawn.stage.bottom, 640., "{style:?}");
        assert_eq!(drawn.clip().y, 472., "{style:?}");
        assert_eq!(drawn.clip().h, 168., "{style:?}");
        assert!(drawn.draws.len() > 1, "{style:?}");
    }
}

/// A study keeps the gap the ambient layer last drew it in while a roomier run
/// is no more than a tie away, takes the roomiest run once the rows free a
/// clearly taller one, and takes the rows' own gap once they reach the one it
/// held.
#[test]
fn a_study_keeps_the_gap_it_drew_in_only_while_it_is_still_in_contention() {
    for (style, shown) in studies() {
        // The row under the held 392..572 moved up four pixels to 580,
        // leaving the held run 180 tall against a roomiest one of 176: the
        // held gap is still the roomier one, so the study stays where it is.
        let held = frame_retaining(
            shown,
            232.,
            640.,
            3.,
            &[(0., 380.), (580., 640.)],
            0,
            Some((392., 572.)),
        );
        assert_eq!(
            (held.stage.top, held.stage.bottom),
            (392., 572.),
            "{style:?}"
        );
        // The rows collapsed, leaving 212..640 at 428 tall: more than twice the
        // held 472..640, so the study takes the run the rows freed.
        let freed = frame_retaining(shown, 232., 640., 3., &[(0., 200.)], 0, Some((472., 640.)));
        assert_eq!(
            (freed.stage.top, freed.stage.bottom),
            (212., 640.),
            "{style:?}"
        );
        // A row now ends inside the held gap, so the study moves to 512..640.
        let reached = frame_retaining(shown, 232., 640., 3., &[(0., 500.)], 0, Some((472., 640.)));
        assert_eq!(
            (reached.stage.top, reached.stage.bottom),
            (512., 640.),
            "{style:?}"
        );
    }
}

/// A study in open space reads brighter than the floor, so the effect is
/// something the eye finds rather than a wash over the panel.
#[test]
fn a_study_in_open_space_reads_above_the_floor() {
    for (style, shown) in studies() {
        let drawn = frame(shown, 232., 640., 0., &OCCUPIED, 0);
        let bright = drawn
            .draws
            .iter()
            .map(|draw| match draw {
                Draw::Quad { alpha, .. } | Draw::Path { alpha, .. } => *alpha,
            })
            .fold(0., f32::max);
        assert!(bright > FLOOR + 0.05, "{style:?} only reached {bright}");
        assert!(bright <= MAX_ALPHA, "{style:?} reached {bright}");
    }
}

/// The left, right, top and bottom of `draw`'s own points.
fn bounds_of(draw: &Draw) -> (f32, f32, f32, f32) {
    match draw {
        Draw::Quad { x, y, w, h, .. } => (*y, y + h, *x, x + w),
        Draw::Path { points, .. } => {
            let mut bounds = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
            for &(x, y) in points {
                bounds = (
                    bounds.0.min(y),
                    bounds.1.max(y),
                    bounds.2.min(x),
                    bounds.3.max(x),
                );
            }
            bounds
        }
    }
}
