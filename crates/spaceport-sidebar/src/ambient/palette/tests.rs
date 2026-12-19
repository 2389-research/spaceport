#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use crate::ambient::study::{Scene, scene};
use core::prelude::v1::test;
use spaceport_settings::{Ambient, Theme};

/// Every study's four values as the handoff's `palette` tables carry them, read
/// from the review pages' own scripts: each row there is `[dark primary, light
/// primary, dark muted, light muted]`, named here in the order
/// `(study, name, dark primary, light primary, dark muted, light muted)`.
const HANDOFF: [(Study, &str, u32, u32, u32, u32); 73] = [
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
    (
        Study::DutyCycle(0),
        "Branchia",
        0x78ffdd,
        0x00433e,
        0xffa2ab,
        0x761736,
    ),
    (
        Study::DutyCycle(1),
        "Detent",
        0xffc66b,
        0x602900,
        0x85f3ff,
        0x004358,
    ),
    (
        Study::DutyCycle(2),
        "Caduceus",
        0xe2afff,
        0x541972,
        0x85f9ed,
        0x00433a,
    ),
    (
        Study::DutyCycle(4),
        "Sounding",
        0xa4ff96,
        0x154411,
        0x8bbfff,
        0x213575,
    ),
    (
        Study::DutyCycle(7),
        "Selvage",
        0x84ddff,
        0x004364,
        0xffad70,
        0x6a2d0b,
    ),
    (
        Study::DutyCycle(8),
        "Umbra",
        0xffac83,
        0x73280c,
        0xfff29a,
        0x523900,
    ),
    (
        Study::DutyCycle(9),
        "Assay",
        0xc6b0ff,
        0x491372,
        0x79faff,
        0x004354,
    ),
    (
        Study::FarReach(0),
        "Pelagia",
        0xa6bfff,
        0x283364,
        0x84ffde,
        0x004535,
    ),
    (
        Study::FarReach(1),
        "Tempest",
        0xffb780,
        0x642713,
        0xa2ecff,
        0x003e54,
    ),
    (
        Study::FarReach(2),
        "Snowpack",
        0x93e3ff,
        0x004160,
        0xffcf95,
        0x643000,
    ),
    (
        Study::FarReach(3),
        "Roost",
        0xffcb83,
        0x5e3000,
        0xd2acff,
        0x512470,
    ),
    (
        Study::FarReach(4),
        "Fenlight",
        0xb9ff88,
        0x294500,
        0xfff099,
        0x543a00,
    ),
    (
        Study::FarReach(5),
        "Hotwork",
        0xffab78,
        0x672700,
        0x91ebff,
        0x003a55,
    ),
    (
        Study::FarReach(6),
        "Brocade",
        0xffabbf,
        0x751a35,
        0x8cffee,
        0x00443c,
    ),
    (
        Study::FarReach(7),
        "Grist",
        0xffdf8f,
        0x5e3100,
        0xa3c6ff,
        0x233670,
    ),
    (
        Study::FarReach(8),
        "Rinse",
        0x8ffbec,
        0x00443e,
        0xffb0d1,
        0x701935,
    ),
    (
        Study::FarReach(9),
        "Resonance",
        0xe4a7ff,
        0x552169,
        0x8bfbff,
        0x00414c,
    ),
    (
        Study::FarReach(10),
        "Carillon",
        0xffda8a,
        0x603100,
        0x9bf5ff,
        0x003c4b,
    ),
    (
        Study::FarReach(11),
        "Stacks",
        0xa7ceff,
        0x233b67,
        0xffb38a,
        0x652900,
    ),
    (
        Study::FarReach(12),
        "Bunting",
        0xff99bc,
        0x701238,
        0xffe990,
        0x583900,
    ),
    (
        Study::FarReach(13),
        "Stillwater",
        0x84ffdf,
        0x004537,
        0xffab94,
        0x712319,
    ),
    (
        Study::FarReach(14),
        "Concourse",
        0xc4bdff,
        0x42296b,
        0xffd08a,
        0x633100,
    ),
    (
        Study::FarReach(15),
        "Regatta",
        0x97dcff,
        0x004063,
        0xffc592,
        0x652a00,
    ),
    (
        Study::FarReach(16),
        "Buoyancy",
        0xffae97,
        0x6e2317,
        0xabdeff,
        0x173b5a,
    ),
    (
        Study::FarReach(17),
        "Seine",
        0x86f8ff,
        0x004050,
        0xf6bbff,
        0x622063,
    ),
    (
        Study::FarReach(18),
        "Auger",
        0xffcc7c,
        0x603100,
        0x95e6ff,
        0x003d53,
    ),
    (
        Study::FarReach(19),
        "Pennon",
        0xffaabd,
        0x701639,
        0xa2ffec,
        0x004435,
    ),
    (
        Study::NightShift(0),
        "Rainfall",
        0x9bccff,
        0x00366a,
        0xffd682,
        0x5b3200,
    ),
    (
        Study::NightShift(1),
        "Nightline",
        0xffbe86,
        0x612507,
        0x93f3ff,
        0x003f4c,
    ),
    (
        Study::NightShift(2),
        "Shoal",
        0x7ef5e0,
        0x004535,
        0xffa0cf,
        0x722041,
    ),
    (
        Study::NightShift(3),
        "Dunnage",
        0x97ccff,
        0x003d73,
        0xffbb7b,
        0x602905,
    ),
    (
        Study::NightShift(4),
        "Landfall",
        0x88e1fc,
        0x003967,
        0xffee9c,
        0x593100,
    ),
    (
        Study::NightShift(5),
        "Muster",
        0xffe785,
        0x553500,
        0xa6beff,
        0x223976,
    ),
    (
        Study::NightShift(6),
        "Brood",
        0xffadcc,
        0x721943,
        0xbfff77,
        0x304305,
    ),
    (
        Study::NightShift(7),
        "Dispatch",
        0xffe0a0,
        0x5a3400,
        0xffa39d,
        0x732325,
    ),
    (
        Study::NightShift(8),
        "Orchard",
        0xb6fa92,
        0x174813,
        0xffa8c2,
        0x6b1734,
    ),
    (
        Study::NightShift(9),
        "Galley",
        0xffd389,
        0x613100,
        0x84f4da,
        0x00443c,
    ),
    (
        Study::Nearfield(0),
        "Keel",
        0xffbf6d,
        0x602900,
        0x7eeaff,
        0x003f57,
    ),
    (
        Study::Nearfield(1),
        "Sounder",
        0x69f5df,
        0x00483e,
        0xffd888,
        0x5d3200,
    ),
    (
        Study::Nearfield(2),
        "Cantor",
        0xe0aaff,
        0x542067,
        0x7bfff1,
        0x004438,
    ),
    (
        Study::Nearfield(3),
        "Flashover",
        0xa2baff,
        0x2a346a,
        0xff9e98,
        0x712324,
    ),
    (
        Study::Nearfield(4),
        "Transfer",
        0xff997b,
        0x6c2412,
        0xfff1ad,
        0x4f3700,
    ),
    (
        Study::Nearfield(5),
        "Chit",
        0xf7dd99,
        0x583900,
        0x9ee4fd,
        0x003b56,
    ),
    (
        Study::Nearfield(6),
        "Pinion",
        0xa6faa1,
        0x22461a,
        0xffbb80,
        0x632900,
    ),
    (
        Study::Nearfield(7),
        "Caldera",
        0xa1caff,
        0x1b365f,
        0xffa8dd,
        0x60234c,
    ),
    (
        Study::Nearfield(8),
        "Cascade",
        0xffb989,
        0x5e2b00,
        0x89f8ed,
        0x003e44,
    ),
    (
        Study::Nearfield(9),
        "Ward",
        0xfc8fae,
        0x692233,
        0xc4edff,
        0x003a52,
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
    // The Duty Cycle's three watch-count instruments are the Night Shift's, so
    // the list is the seven its own table has figures for, once each.
    let duty_cycle = studies(|study| matches!(study, Study::DutyCycle(_)));
    assert_eq!(
        duty_cycle,
        [0, 1, 2, 4, 7, 8, 9].map(Study::DutyCycle).to_vec()
    );
    // The Far Reach's twenty are all census-driven places, so every one of them
    // has its own row.
    let far_reach = studies(|study| matches!(study, Study::FarReach(_)));
    assert_eq!(
        far_reach,
        (0..FAR_REACH.len())
            .map(Study::FarReach)
            .collect::<Vec<_>>()
    );
    // The Night Shift's ten are all drawn, each from the fleet's census.
    let night_shift = studies(|study| matches!(study, Study::NightShift(_)));
    assert_eq!(
        night_shift,
        (0..NIGHT_SHIFT.len())
            .map(Study::NightShift)
            .collect::<Vec<_>>()
    );
    // The Nearfield's ten are all drawn too, each a machine the census works.
    let nearfield = studies(|study| matches!(study, Study::Nearfield(_)));
    assert_eq!(
        nearfield,
        (0..NEARFIELD.len())
            .map(Study::Nearfield)
            .collect::<Vec<_>>()
    );
    let listed = alien
        .iter()
        .chain(&exo)
        .chain(&duty_cycle)
        .chain(&far_reach)
        .chain(&night_shift)
        .chain(&nearfield)
        .count();
    assert_eq!(listed, 73, "the handoffs authored seventy-three studies");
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
    assert_eq!(palette.side(DARK_PANEL), Side::Dark);
    assert_eq!(palette.side(LIGHT_PANEL), Side::Light);
    let dark = contrast::luminance(DARK_PANEL);
    let light = contrast::luminance(LIGHT_PANEL);
    assert!(dark < light, "the handoff's dark panel is the darker one");
    assert_eq!(palette.side(0x000000), Side::Dark, "black is dark");
    assert_eq!(palette.side(0xffffff), Side::Light, "white is light");
    // The walk from black to white crosses the two sides once, so a panel is
    // never left undecided and no mid-grey takes a side out of order.
    let sides: Vec<Side> = (0..=16)
        .map(|step| palette.side(step * 0xff / 16 * 0x0001_0101))
        .collect();
    assert_eq!(sides.first(), Some(&Side::Dark));
    assert_eq!(sides.last(), Some(&Side::Light));
    assert_eq!(
        sides.windows(2).filter(|pair| pair[0] != pair[1]).count(),
        1,
        "the sides change once on the way from black to white"
    );
}

/// The side's own pair, as the handoff authored it.
fn authored(palette: Palette, side: Side) -> Pair {
    match side {
        Side::Dark => palette.dark,
        Side::Light => palette.light,
    }
}

/// A panel on either of the backgrounds the handoff drew on takes that side's
/// values exactly, because every authored ink already reaches 3:1 there: the
/// rescue has nothing to do on the panels the handoff itself used.
#[test]
fn a_panel_on_either_reference_side_draws_the_authored_values() {
    for (panel, side) in [(DARK_PANEL, Side::Dark), (LIGHT_PANEL, Side::Light)] {
        for (study, name, ..) in HANDOFF {
            let palette = of(study);
            let pair = authored(palette, side);
            assert_eq!(palette.of_panel(panel), pair, "{name} {side:?}");
            for ink in [pair.primary, pair.muted] {
                let ratio = contrast::ratio(ink, panel);
                assert!(ratio >= RESCUE, "{name} {side:?} {ink:06x} reads {ratio}");
            }
        }
    }
}

/// The rescue leaves the app's own themes alone: all two hundred and ninety-two
/// values the handoff authored are drawn as written on every theme the app
/// ships, so a theme that already reads keeps the handoff's colours rather than
/// a lifted ink that happens to be near them.
#[test]
fn every_authored_value_is_drawn_unchanged_on_every_builtin_theme() {
    assert_eq!(
        HANDOFF.len() * 4,
        292,
        "the handoffs authored two hundred and ninety-two values"
    );
    for name in Theme::BUILTIN_NAMES {
        let theme = Theme::builtin(name).unwrap_or_else(|| panic!("missing theme {name}"));
        let panel = theme.sidebar_background();
        for (study, study_name, ..) in HANDOFF {
            let palette = of(study);
            assert_eq!(
                palette.of_panel(panel),
                authored(palette, palette.side(panel)),
                "{name} draws {study_name} in a colour the handoff did not author"
            );
        }
    }
}

/// A panel far from both of the backgrounds the handoff drew on can leave an
/// authored ink short of the ratio a mark needs. The rescue lifts exactly the
/// inks that fall short — to the least movement that reads, keeping the hue —
/// and leaves the ones that already read as they are.
#[test]
fn a_panel_far_from_both_sides_lifts_the_inks_that_would_not_read() {
    // Mid grey: near neither of the handoff's two backgrounds.
    let panel = 0x808080;
    let dark = contrast::luminance(DARK_PANEL);
    let light = contrast::luminance(LIGHT_PANEL);
    let mid = contrast::luminance(panel);
    assert!(
        mid - dark > 0.1 && light - mid > 0.1,
        "{panel:06x} is not far from both sides"
    );
    let mut lifted = 0;
    for (study, name, ..) in HANDOFF {
        let palette = of(study);
        let pair = authored(palette, palette.side(panel));
        let drawn = palette.of_panel(panel);
        for (old, new) in [(pair.primary, drawn.primary), (pair.muted, drawn.muted)] {
            let ratio = contrast::ratio(new, panel);
            assert!(
                ratio >= RESCUE,
                "{name} {old:06x} -> {new:06x} reads {ratio}"
            );
            if contrast::ratio(old, panel) >= RESCUE {
                assert_eq!(new, old, "{name} moved an ink that already read");
                continue;
            }
            lifted += 1;
            assert_ne!(new, old, "{name} did not lift {old:06x}");
            // The least movement that reads, not a run at the pole.
            assert!(ratio < RESCUE + 0.5, "{name} {new:06x} reads {ratio}");
            // A hue either side of the circle's seam turns a fraction of a
            // degree, not most of a turn, so the movement is measured on it.
            let turn = (contrast::hue_degrees(new) - contrast::hue_degrees(old)).abs();
            assert!(
                turn.min(360. - turn) < 3.,
                "{name} {old:06x} -> {new:06x} turned {turn} degrees"
            );
        }
    }
    assert!(lifted > 0, "no ink fell short on mid grey");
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

/// The Nearfield's ten have their own table, in the handoff's order, and Ward's
/// row is the pair it authored: a dark `fc8fae` over `c4edff`, and a light
/// `692233` over `003a52`.
#[test]
fn the_nearfield_table_holds_the_handoffs_own_colours() {
    let ward = of(Study::Nearfield(9));
    assert_eq!(
        ward,
        Palette {
            dark: Pair {
                primary: 0xfc8fae,
                muted: 0xc4edff,
            },
            light: Pair {
                primary: 0x692233,
                muted: 0x003a52,
            },
        }
    );
    // The ten are listed once each, and no other family's study takes a Nearfield
    // row: the table is indexed by the handoff's own order.
    let nearfield: Vec<Study> = (0..NEARFIELD.len()).map(Study::Nearfield).collect();
    assert_eq!(nearfield.len(), 10);
    for (index, study) in nearfield.iter().enumerate() {
        assert_eq!(of(*study), NEARFIELD[index], "{study:?}");
    }
}

/// Ward's two inks clear 3:1 on the panels the handoff drew them for, read the way
/// its own `check.cjs` reads them: the ink composited at six tenths over a panel
/// washed a twentieth of the way toward it. Ward's own numbers are 3.503 on the
/// dark side and 3.265 on the light one.
#[test]
fn ward_s_primary_clears_three_to_one_on_both_panels() {
    let ward = Palette {
        dark: Pair {
            primary: 0xfc8fae,
            muted: 0xc4edff,
        },
        light: Pair {
            primary: 0x692233,
            muted: 0x003a52,
        },
    };
    for (panel, primary, want) in [
        (DARK_PANEL, ward.dark.primary, 3.503),
        (LIGHT_PANEL, ward.light.primary, 3.265),
    ] {
        let found = composited_ratio(primary, panel);
        assert!(
            (found - want).abs() < 0.001,
            "{found} on {panel:#08x} against the handoff's {want}"
        );
        assert!(found >= RESCUE, "{found} is under the 3:1 floor");
    }
}

/// The ratio `check.cjs` measures: the panel, then the panel washed a twentieth of
/// the way toward `ink`, against that wash composited six tenths of the way toward
/// it. Every shape a study draws sits over the floor, which is that wash, and the
/// handoff measures both sides with the 0.05 flare term on its luminance sum.
fn composited_ratio(ink: u32, panel: u32) -> f32 {
    let rgb = |color: u32| [16, 8, 0].map(|shift| ((color >> shift) & 0xff) as f32 / 255.);
    let mix = |a: [f32; 3], b: [f32; 3], share: f32| {
        [0, 1, 2].map(|i| a[i] * (1. - share) + b[i] * share)
    };
    let luminance = |rgb: [f32; 3]| {
        let weight = [0.2126, 0.7152, 0.0722];
        let linear = |channel: f32| {
            if channel <= 0.04045 {
                channel / 12.92
            } else {
                ((channel + 0.055) / 1.055).powf(2.4)
            }
        };
        0.05 + (0..3).map(|i| weight[i] * linear(rgb[i])).sum::<f32>()
    };
    let wash = mix(rgb(panel), rgb(ink), 0.05);
    let drawn = mix(wash, rgb(ink), 0.6);
    let ratio = luminance(wash) / luminance(drawn);
    ratio.max(1. / ratio)
}
