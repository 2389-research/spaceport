#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use crate::ambient::study::{Scene, scene};
use core::prelude::v1::test;
use spaceport_settings::{Ambient, Theme};

/// Every study's four values as the handoff's `palette` tables carry them, read
/// from the review pages' own scripts: each row there is `[dark primary, light
/// primary, dark muted, light muted]`, named here in the order
/// `(study, name, dark primary, light primary, dark muted, light muted)`.
const HANDOFF: [(Study, &str, u32, u32, u32, u32); 26] = [
    (
        Study::Alien(0),
        "Phase Lock",
        0x64fff0,
        0x006c77,
        0xffb272,
        0xaa4708,
    ),
    (
        Study::Alien(1),
        "Xenotype",
        0xbaf982,
        0x386614,
        0x65e8f5,
        0x006790,
    ),
    (
        Study::Alien(2),
        "Fold Engine",
        0xffad50,
        0xa44300,
        0xffede1,
        0x484651,
    ),
    (
        Study::Alien(3),
        "Rosetta",
        0xf8cd70,
        0x925300,
        0xff7966,
        0xaf2d30,
    ),
    (
        Study::Alien(4),
        "Intercept",
        0x86beff,
        0x1348a1,
        0xff8469,
        0xa12a14,
    ),
    (
        Study::Alien(5),
        "Flux Stack",
        0x7eeaff,
        0x0455a3,
        0xb99aff,
        0x6729a0,
    ),
    (
        Study::Alien(6),
        "Sideband",
        0xff80ad,
        0xa31b5d,
        0x7be8fe,
        0x006193,
    ),
    (
        Study::Alien(7),
        "Hypercage",
        0xc0a5ff,
        0x662ab3,
        0x84fff1,
        0x00716b,
    ),
    (
        Study::Alien(8),
        "Mind Map",
        0x60f7c1,
        0x036a50,
        0xffc984,
        0x985204,
    ),
    (
        Study::Alien(9),
        "Strata",
        0xff795c,
        0xa02e11,
        0xffde8d,
        0x705200,
    ),
    (
        Study::Exo(0),
        "Wayfinder",
        0x61fbe0,
        0x006257,
        0xffa34f,
        0x994012,
    ),
    (
        Study::Exo(1),
        "Vigil",
        0xffa755,
        0x994009,
        0x6defff,
        0x00678c,
    ),
    (
        Study::Exo(2),
        "Occultation",
        0xf5dc7e,
        0x885007,
        0xff7378,
        0xaa3037,
    ),
    (
        Study::Exo(3),
        "Parallax",
        0x94acff,
        0x3937a5,
        0xf581e5,
        0x902374,
    ),
    (
        Study::Exo(4),
        "Facsimile",
        0x9ef2ff,
        0x046487,
        0xff977a,
        0xa33824,
    ),
    (
        Study::Exo(5),
        "Splice",
        0xf49eff,
        0x7d268d,
        0x82ffe4,
        0x006459,
    ),
    (
        Study::Exo(6),
        "Colony",
        0xd1fc77,
        0x4e6a00,
        0x76deff,
        0x12608a,
    ),
    (
        Study::Exo(7),
        "Peristalsis",
        0xff7fa4,
        0xa11e57,
        0xffd883,
        0x815116,
    ),
    (
        Study::Exo(8),
        "Switchyard",
        0x65eaff,
        0x006f8f,
        0xff916c,
        0x9c421b,
    ),
    (
        Study::Exo(9),
        "Lexicon",
        0xffd871,
        0x8e5400,
        0xfb8661,
        0xa63919,
    ),
    (
        Study::Exo(10),
        "Cymatics",
        0xa796ff,
        0x4833af,
        0x6bffe1,
        0x027361,
    ),
    (
        Study::Exo(11),
        "Vector Hive",
        0xff9650,
        0x903701,
        0xffe691,
        0x675416,
    ),
    (
        Study::Exo(12),
        "Shipwright",
        0x86e1ff,
        0x02578b,
        0xffae56,
        0x98480e,
    ),
    (
        Study::Exo(13),
        "Flux Bridge",
        0xff7890,
        0xa51d3b,
        0x99e4ff,
        0x09608c,
    ),
    (
        Study::Exo(14),
        "Knot Lab",
        0x88ffc7,
        0x006a44,
        0xc09aff,
        0x743295,
    ),
    (
        Study::Exo(15),
        "Cleavage",
        0x8facff,
        0x3945a6,
        0xffb361,
        0x99421a,
    ),
];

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

#[test]
fn every_study_carries_the_handoff_s_own_colours() {
    for (study, name, dark_primary, light_primary, dark_muted, light_muted) in HANDOFF {
        assert_eq!(
            of(study),
            Palette {
                dark: Pair {
                    primary: dark_primary,
                    muted: dark_muted,
                },
                light: Pair {
                    primary: light_primary,
                    muted: light_muted,
                },
            },
            "{name} does not draw the handoff's colours"
        );
    }
}

/// The table holds every study the sidebar offers, once each, in its family's
/// own index order, so a row is that study's own colours.
#[test]
fn the_table_holds_every_study_once() {
    let studies = |family: fn(&Study) -> bool| -> Vec<Study> {
        HANDOFF
            .iter()
            .filter(|(study, ..)| family(study))
            .map(|(study, ..)| *study)
            .collect()
    };
    let alien = studies(|study| matches!(study, Study::Alien(_)));
    let exo = studies(|study| matches!(study, Study::Exo(_)));
    assert_eq!(
        alien,
        (0..ALIEN.len()).map(Study::Alien).collect::<Vec<_>>()
    );
    assert_eq!(exo, (0..EXO.len()).map(Study::Exo).collect::<Vec<_>>());
    let listed = alien.iter().chain(&exo).count();
    assert_eq!(listed, 26, "the handoff authored twenty-six studies");
    let offered = Ambient::ALL
        .iter()
        .filter(|style| matches!(scene(**style), Some(Scene::Study(_))))
        .count();
    assert_eq!(listed, offered, "every study the sidebar offers is listed");
}

/// A palette is a duotone: a side's two inks are different hues, so no study is
/// drawn in one colour under both names.
#[test]
fn every_study_s_two_inks_differ() {
    for (study, name, ..) in HANDOFF {
        let palette = of(study);
        assert_ne!(palette.dark.primary, palette.dark.muted, "{name} dark");
        assert_ne!(palette.light.primary, palette.light.muted, "{name} light");
    }
}

/// The side is the panel's: the background the handoff drew each variant on
/// takes that variant back, and every panel between them takes the nearer side.
#[test]
fn the_side_is_the_one_authored_for_the_panel_s_own_light() {
    let palette = of(Study::Alien(9));
    assert_eq!(palette.of_panel(DARK_PANEL), palette.dark);
    assert_eq!(palette.of_panel(LIGHT_PANEL), palette.light);
    let dark = contrast::luminance(DARK_PANEL);
    let light = contrast::luminance(LIGHT_PANEL);
    assert!(dark < light, "the handoff's dark panel is the darker one");
    assert_eq!(palette.of_panel(0x000000), palette.dark, "black is dark");
    assert_eq!(palette.of_panel(0xffffff), palette.light, "white is light");
    // The walk from black to white crosses the two sides once, so a panel is
    // never left undecided and no mid-grey takes a side out of order.
    let sides: Vec<Pair> = (0..=16)
        .map(|step| palette.of_panel(step * 0xff / 16 * 0x0001_0101))
        .collect();
    assert_eq!(sides.first(), Some(&palette.dark));
    assert_eq!(sides.last(), Some(&palette.light));
    assert_eq!(
        sides.windows(2).filter(|pair| pair[0] != pair[1]).count(),
        1,
        "the sides change once on the way from black to white"
    );
}

/// The app's own themes pick the side this way: the built-in dark sidebar takes
/// the handoff's dark variant, and a light theme takes its light one.
#[test]
fn the_themes_take_the_side_their_panel_was_drawn_for() {
    let strata = of(Study::Alien(9));
    assert_eq!(
        strata.of_panel(Theme::default().sidebar_background()),
        Pair {
            primary: 0xff795c,
            muted: 0xffde8d,
        }
    );
    assert_eq!(
        strata.of_panel(light_theme().sidebar_background()),
        Pair {
            primary: 0xa02e11,
            muted: 0x705200,
        }
    );
}
