//! Which part of a frame each draw belongs to, and what
//! `[sidebar] ambient_ornaments` leaves of a scene's frame: every style keeps
//! its floor and its figure, `all` keeps the frame exactly as the study drew it,
//! and `none` drops every ornamental and nothing else.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use crate::ambient::draw::Part;
use core::prelude::v1::test;
use spaceport_settings::AmbientOrnaments;

/// The panels a style's frame is checked in: the sidebar's own width in a
/// window tall enough for a figure, and a short wide one.
const PANELS: [(f32, f32); 2] = [(232., 640.), (400., 420.)];

/// Every style that draws a scene, with the style itself for the message.
fn styled() -> impl Iterator<Item = Ambient> {
    Ambient::ALL
        .iter()
        .copied()
        .filter(|style| study::scene(*style).is_some())
}

/// The frame `style` makes in a `w` by `h` panel, with nothing of the panel
/// occupied and a cast for the three scenes that read the fleet.
fn drawn(style: Ambient, w: f32, h: f32) -> Frame {
    let scene = study::scene(style).expect("a style that draws a scene");
    study::frame(scene, w, h, 0., &[], &preview_fleet(scene))
}

/// Every frame opens with the floor over the whole panel and, once past it,
/// carries a figure: the two parts no setting drops.
#[test]
fn every_frame_opens_with_the_floor_and_carries_a_figure() {
    for style in styled() {
        for (w, h) in PANELS {
            let frame = drawn(style, w, h);
            let first = frame.draws.first().expect("a frame of a scene");
            assert_eq!(first.part(), Part::Floor, "{style:?} opens with");
            assert!(
                frame
                    .draws
                    .iter()
                    .skip(1)
                    .any(|draw| draw.part() == Part::Figure),
                "{style:?} in {w}x{h} drew no figure"
            );
        }
    }
}

/// With the ornamentals on, the frame is the one the study drew: the filter
/// takes nothing away, so every style's frame is byte-identical to the frame it
/// painted before the setting existed.
#[test]
fn all_keeps_the_frame_exactly_as_the_study_drew_it() {
    for style in styled() {
        for (w, h) in PANELS {
            let drawn = drawn(style, w, h);
            let mut kept = drawn.clone();
            kept.retain_parts(AmbientOrnaments::All);
            assert_eq!(kept, drawn, "{style:?} in {w}x{h}");
        }
    }
}

/// With the ornamentals off, no ornamental part survives in any style's frame,
/// and the floor and the figure are kept in the order they were drawn, so the
/// scene is its own shape on its own glow.
#[test]
fn none_drops_every_ornamental_and_keeps_the_floor_and_the_figure() {
    for style in styled() {
        for (w, h) in PANELS {
            let drawn = drawn(style, w, h);
            let mut kept = drawn.clone();
            kept.retain_parts(AmbientOrnaments::None);
            for draw in &kept.draws {
                assert!(
                    !Part::ORNAMENTALS.contains(&draw.part()),
                    "{style:?} in {w}x{h} kept a {:?}: {draw:?}",
                    draw.part()
                );
            }
            let figure: Vec<Draw> = drawn
                .draws
                .into_iter()
                .filter(|draw| !Part::ORNAMENTALS.contains(&draw.part()))
                .collect();
            assert_eq!(kept.draws, figure, "{style:?} in {w}x{h}");
            assert!(
                kept.draws.iter().any(|draw| draw.part() == Part::Figure),
                "{style:?} in {w}x{h} kept no figure"
            );
        }
    }
}

/// The floor and the figure are the two parts no setting drops, and every other
/// part of the vocabulary is ornamental.
#[test]
fn only_the_floor_and_the_figure_outlive_none() {
    for part in [Part::Floor, Part::Figure] {
        assert!(part.shows(AmbientOrnaments::All), "{part:?} is dropped");
        assert!(part.shows(AmbientOrnaments::None), "{part:?} is dropped");
        assert!(!Part::ORNAMENTALS.contains(&part), "{part:?} is ornamental");
    }
    for &part in Part::ORNAMENTALS {
        assert!(part.shows(AmbientOrnaments::All), "{part:?} is dropped");
        assert!(
            !part.shows(AmbientOrnaments::None),
            "{part:?} survived none"
        );
    }
}

/// A thumbnail is drawn under the setting in force: a study's preview carries
/// the ornamentals the config asks for, and the two settings are composed and
/// kept apart rather than sharing one frame.
#[test]
fn a_preview_draws_the_parts_the_config_asks_for() {
    for style in styled() {
        let all = preview_frame(style, AmbientOrnaments::All).expect("a preview");
        let none = preview_frame(style, AmbientOrnaments::None).expect("a preview");
        assert!(!Rc::ptr_eq(&all, &none), "{style:?} shared one preview");
        assert_eq!(
            preview_frame(style, AmbientOrnaments::None).map(|frame| frame.draws.clone()),
            Some(none.draws.clone()),
            "{style:?} composed its preview again"
        );
        assert!(
            none.draws
                .iter()
                .all(|draw| !Part::ORNAMENTALS.contains(&draw.part())),
            "{style:?} kept an ornamental without them"
        );
        // The decorative studies always draw an ornamental around their
        // figure. A fleet study's dressing is its own -- Snowpack keeps a
        // plate and a HUD while Brocade and Shoal draw their figures alone --
        // so a fleet study is not required to have drawn one.
        let Some(Scene::Study(_)) = study::scene(style) else {
            continue;
        };
        if all
            .draws
            .iter()
            .any(|draw| Part::ORNAMENTALS.contains(&draw.part()))
        {
            assert!(
                none.draws.len() < all.draws.len(),
                "{style:?} dropped no ornamental"
            );
        } else {
            assert_eq!(
                all.draws, none.draws,
                "{style:?} changed with no ornamental"
            );
        }
    }
}
