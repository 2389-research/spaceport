#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use core::prelude::v1::test;
use spaceport_settings::Ambient;

const INK: Ink = Ink {
    star: 0x827e91,
    accent: 0xd581ff,
    blocked: 0xf38ba8,
};

#[test]
fn the_scene_reads_its_time_from_the_animation() {
    assert_eq!(time(0.), 0.);
    assert!((time(0.5) - LOOP / 2.).abs() < 1e-6);
    assert!((time(1.) - LOOP).abs() < 1e-6);
}

#[test]
fn off_builds_no_layer_and_a_study_builds_one() {
    let measured = Occupancy::new();
    assert!(layer(Ambient::Off, INK, 0, &measured).is_none());
    assert!(layer(Ambient::Lock, INK, 0, &measured).is_some());
    assert!(layer(Ambient::Strata, INK, 0, &measured).is_some());
    assert!(layer(Ambient::Beacon, INK, 0, &measured).is_some());
}

/// A preview is the style's own first frame at the size a study draws at full
/// strength, so a thumbnail shows the scene rather than the floor a panel as
/// short as the thumbnail itself would leave.
#[test]
fn every_study_has_a_preview_of_its_own_first_frame() {
    for &style in Ambient::ALL {
        let Some(scene) = study::scene(style) else {
            assert!(
                preview_frame(style).is_none(),
                "{style:?} has no scene frame"
            );
            continue;
        };
        let frame = preview_frame(style).unwrap_or_else(|| panic!("{style:?} has no preview"));
        assert_eq!(
            frame.draws,
            study::frame(
                scene,
                PREVIEW_WIDTH,
                PREVIEW_HEIGHT,
                0.,
                &[],
                PREVIEW_BLOCKED
            )
            .draws,
            "{style:?} is its frame at the loop's start"
        );
        assert_eq!(
            frame.stage.strength, 1.,
            "{style:?} is drawn at full strength"
        );
        assert!(
            frame.stage.animate && frame.draws.len() > 1,
            "{style:?} drew its floor alone"
        );
    }
}

/// The preview box is 2:1, like the boxes every thumbnail is drawn in, so
/// scaling a frame into one of them distorts nothing.
#[test]
fn the_preview_box_is_two_to_one() {
    assert_eq!(PREVIEW_WIDTH, PREVIEW_HEIGHT * 2.);
    assert_eq!(PREVIEW_HEIGHT, stage::FULL_ROOM);
}

/// A style's frame is composed once and shared from then on: the settings
/// window draws a thumbnail for every style on each of its redraws.
#[test]
fn a_preview_is_composed_once() {
    let first = preview_frame(Ambient::Strata).expect("a study");
    let second = preview_frame(Ambient::Strata).expect("a study");
    assert!(Rc::ptr_eq(&first, &second), "the frame was composed again");
}
