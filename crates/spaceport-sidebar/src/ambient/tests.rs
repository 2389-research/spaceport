#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use core::prelude::v1::test;
use spaceport_settings::{Ambient, AmbientColours, AmbientOrnaments, Theme};

mod budget;
mod crowds;
mod ornaments;
mod painting;
mod parity;
mod reactive;

const INK: Ink = Ink {
    star: 0x827e91,
    accent: 0xd581ff,
    blocked: 0xf38ba8,
    working: 0xf9e2af,
    idle: 0xa6e3a1,
    done: 0x94e2d5,
    unknown: 0x6c7086,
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
    let fleet = Fleet::default();
    let ornaments = AmbientOrnaments::default();
    assert!(
        layer(
            Ambient::Off,
            ornaments,
            INK,
            fleet.clone(),
            &measured,
            None,
            None,
            None
        )
        .is_none()
    );
    assert!(
        layer(
            Ambient::Lock,
            ornaments,
            INK,
            fleet.clone(),
            &measured,
            None,
            None,
            None
        )
        .is_some()
    );
    assert!(
        layer(
            Ambient::Strata,
            ornaments,
            INK,
            fleet.clone(),
            &measured,
            None,
            None,
            None
        )
        .is_some()
    );
    assert!(
        layer(
            Ambient::Beacon,
            ornaments,
            INK,
            fleet.clone(),
            &measured,
            None,
            None,
            None
        )
        .is_some()
    );
    assert!(
        layer(
            Ambient::Garden,
            ornaments,
            INK,
            fleet.clone(),
            &measured,
            None,
            None,
            None
        )
        .is_some()
    );
    assert!(
        layer(
            Ambient::Weather,
            ornaments,
            INK,
            fleet,
            &measured,
            None,
            None,
            None
        )
        .is_some()
    );
}

/// A light theme, made of the handoff's own light tokens on a theme that needs
/// nothing installed.
fn light_theme() -> Theme {
    Theme {
        active: 0xe4e1d8,
        background: 0xf7f6f2,
        foreground: 0x23211d,
        muted: 0x8a847a,
        surface: 0xffffff,
        ..Theme::default()
    }
}

/// The setting's default scene inks are the theme's own, for every style: a
/// config that never names `ambient_colours` draws exactly what it drew before
/// the setting existed, the beacon included.
#[test]
fn every_style_draws_the_theme_s_inks_by_default() {
    for theme in [Theme::default(), light_theme()] {
        for &style in Ambient::ALL {
            assert_eq!(
                Ink::for_scene(&theme, study::scene(style), AmbientColours::default()),
                Ink::of(&theme),
                "{style:?} does not draw the theme's inks"
            );
            assert_eq!(
                Ink::for_scene(&theme, study::scene(style), AmbientColours::Theme),
                Ink::of(&theme),
                "{style:?} does not draw the theme's inks"
            );
        }
    }
}

/// With the study's own colours on, each study draws the pair the handoff
/// authored for the side its panel is on, and the two sides are the panel's:
/// the default theme takes the dark variant, a light theme the light one.
#[test]
fn a_study_draws_its_own_colours_when_asked() {
    for (theme, light) in [(Theme::default(), false), (light_theme(), true)] {
        for &style in Ambient::ALL {
            let Some(Scene::Study(study)) = study::scene(style) else {
                continue;
            };
            let authored = palette::of(study);
            let pair = if light { authored.light } else { authored.dark };
            let inks = Ink::for_scene(&theme, study::scene(style), AmbientColours::Own);
            assert_eq!(inks.accent, pair.primary, "{style:?} primary");
            assert_eq!(inks.star, pair.muted, "{style:?} muted");
            assert_eq!(
                inks.blocked,
                Ink::of(&theme).blocked,
                "{style:?} took a blocked ink that is not the theme's"
            );
            assert_ne!(
                inks,
                Ink::of(&theme),
                "{style:?} drew the theme's inks with its own colours on"
            );
        }
    }
}

/// The Nearfield has its scenes before it has a style, so Ward's colours are
/// asked for by scene: its own authored pair on the side its panel is on while the
/// config asks for it, and the theme's pair while it does not. Both paint, and a
/// scene with no study still keeps the theme's.
#[test]
fn ward_draws_its_own_colours_or_the_themes() {
    let ward = Some(Scene::Study(Study::Nearfield(9)));
    for theme in [Theme::default(), light_theme()] {
        let own = Ink::for_scene(&theme, ward, AmbientColours::Own);
        let themed = Ink::for_scene(&theme, ward, AmbientColours::Theme);
        assert_eq!(themed, Ink::of(&theme), "Ward took an ink of its own");
        assert_ne!(own, themed, "Ward's own colours are the theme's");
        let authored = palette::of(Study::Nearfield(9)).of_panel(theme.sidebar_background());
        assert_eq!(own.accent, authored.primary, "Ward's primary");
        assert_eq!(own.star, authored.muted, "Ward's muted");
        assert_eq!(own.blocked, themed.blocked, "Ward's blocked is the theme's");
    }
}

/// The styles with no study keep the theme's inks when the study's own colours
/// are on: the beacon's red is the fleet's own state rather than an instrument
/// the handoff drew, the weather's nodes are the fleet's own states too, and
/// off draws no scene at all.
#[test]
fn the_styles_without_a_study_keep_the_theme_s_inks() {
    let theme = Theme::default();
    for style in [
        Ambient::Off,
        Ambient::Beacon,
        Ambient::Garden,
        Ambient::Weather,
    ] {
        assert_eq!(
            Ink::for_scene(&theme, study::scene(style), AmbientColours::Own),
            Ink::of(&theme),
            "{style:?} took a study's colours"
        );
    }
}

/// A preview is the style's own first frame at the size a study draws at full
/// strength, so a thumbnail shows the scene rather than the floor a panel as
/// short as the thumbnail itself would leave.
#[test]
fn every_study_has_a_preview_of_its_own_first_frame() {
    for &style in Ambient::ALL {
        let Some(scene) = study::scene(style) else {
            assert!(
                preview_frame(style, AmbientOrnaments::All).is_none(),
                "{style:?} has no scene frame"
            );
            continue;
        };
        let frame = preview_frame(style, AmbientOrnaments::All)
            .unwrap_or_else(|| panic!("{style:?} has no preview"));
        assert_eq!(
            frame.draws,
            study::frame(
                scene,
                PREVIEW_WIDTH,
                PREVIEW_HEIGHT,
                0.,
                &[],
                &preview_fleet(scene)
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

/// The preview box is the sidebar panel's own proportions — the stage's
/// composed width, and taller than every study's span — so a study's preview
/// scales the same across as down and a thumbnail is the figure the rows get
/// rather than a 2:1 one stretched sideways.
#[test]
fn the_preview_box_is_the_sidebar_panel_s_proportions() {
    const {
        assert!(PREVIEW_HEIGHT >= stage::FULL_ROOM, "a study's full room");
        assert!(PREVIEW_WIDTH < PREVIEW_HEIGHT, "a tall panel");
    }
    assert_eq!(PREVIEW_WIDTH, stage::BASE_WIDTH);
    assert_eq!(PREVIEW_ASPECT, PREVIEW_WIDTH / PREVIEW_HEIGHT);
    for &style in Ambient::ALL {
        let Some(frame) = preview_frame(style, AmbientOrnaments::All) else {
            continue;
        };
        assert_eq!(
            frame.stage.scale_x, frame.stage.scale_y,
            "{style:?} composes at one scale both ways"
        );
    }
}

/// A style's frame is composed once and shared from then on: the settings
/// window draws a thumbnail for every style on each of its redraws.
#[test]
fn a_preview_is_composed_once() {
    let first = preview_frame(Ambient::Strata, AmbientOrnaments::All).expect("a study");
    let second = preview_frame(Ambient::Strata, AmbientOrnaments::All).expect("a study");
    assert!(Rc::ptr_eq(&first, &second), "the frame was composed again");
}
