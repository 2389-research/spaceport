// ABOUTME: Pins Gold Seam's Atlas volumeInk k = 28 inks: the dark study's stock, dyed repair accent, light ink and contrast floors.
// ABOUTME: Headless: the readings are the shared model's and the ratios are the real painted pairs.
use super::*;

use super::goldseam::{TEXT_SIZE, goldseam_identity, hue_of, placed, reading_of};
use crate::identity::goldseam;
use display::Density;
use palette::{Field, Reading, Wash};
use spaceport_settings::contrast::{luminance, ratio};
use spaceport_settings::{ColorMode, Theme, Tint};

/// The three channels of `colour`, for the neutral checks.
fn spread(colour: u32) -> u32 {
    let (red, green, blue) = (colour >> 16 & 255, colour >> 8 & 255, colour & 255);
    red.max(green).max(blue) - red.min(green).min(blue)
}

#[test]
fn the_paper_takes_the_atlas_volume_ink() {
    let dark = Theme::builtin("Default").expect("the default dark theme");
    let light = Theme::builtin("Catppuccin Latte").expect("the light theme");
    // The Atlas `volumeInk` row for k = 28 is `#163531 #fff7de #ffd370
    // #c1ede5 #bb8948` with dark = true: a dark study in both themes.
    assert_eq!(goldseam::STUDY_PAPER, 0x163531);
    assert_eq!(goldseam::STUDY_INK, 0xFFF7DE);
    assert_eq!(goldseam::STUDY_A, 0xFFD370);
    assert_eq!(goldseam::STUDY_B, 0xC1EDE5);
    assert_eq!(goldseam::STUDY_Y, 0xBB8948);
    assert!(luminance(goldseam::STUDY_PAPER) < 0.32);
    assert!(goldseam::study_is_dark());
    assert!(!goldseam::THEME_NUDGE_LIST.contains(&28));
    assert_eq!(goldseam::PAPER_DYE_SHARE, 0.28);
    assert_eq!(goldseam::INK_DYE_SHARE, 0.11);
    assert_eq!(goldseam::SOFT_SHARE, 0.52);
    assert_eq!(goldseam::A_SHARE, 0.14);
    assert_eq!(goldseam::B_SHARE, 0.22);
    assert_eq!(goldseam::Y_SHARE, 0.45);
    for theme in [&dark, &light] {
        let wash = Wash::of(
            0,
            ColorMode::Full,
            Field::Deep,
            Tint::Theme,
            theme.primary(),
        )
        .expect("a dye");
        let stocked = goldseam::stock(wash, ColorMode::Full, Field::Deep);
        assert_eq!(
            stocked.ground,
            palette::blend(goldseam::STUDY_PAPER, wash.mark, 0.28)
        );
        assert_eq!(stocked.stock, stocked.ground, "the plate is its own stock");
        assert!(luminance(stocked.ground) < 0.32);
    }
    // In Mono and Tinted the plate keeps the shared model's mapped deep ground.
    for mode in [ColorMode::Monochrome, ColorMode::Tinted] {
        for theme in [&dark, &light] {
            let wash = Wash::of(0, mode, Field::Deep, Tint::Theme, theme.primary()).expect("a dye");
            let stocked = goldseam::stock(wash, mode, Field::Deep);
            assert_eq!(stocked.ground, wash.ground);
            assert!(luminance(stocked.ground) < 0.32);
        }
    }
}

#[test]
fn the_inks_take_the_volume_ink_and_follow_the_colour_mode() {
    let dark = Theme::builtin("Default").expect("the default dark theme");
    let light = Theme::builtin("Catppuccin Latte").expect("the light theme");
    // The pinned fixture 01 in Full: dye #ED4816, the Atlas ink mix(#fff7de,
    // dye, .11) and the repair accent mix(soft, #ffd370, .14).
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &light);
    assert_eq!(reading.mark, 0xED4816);
    assert_eq!(
        goldseam::ink(reading, ColorMode::Full, 0),
        palette::blend(goldseam::STUDY_INK, reading.mark, 0.11)
    );
    assert_eq!(
        goldseam::soft(reading),
        palette::blend(reading.mark, 0xffffff, 0.52)
    );
    assert_eq!(
        goldseam::repair_dye(reading, ColorMode::Full, 0),
        palette::blend(goldseam::soft(reading), goldseam::STUDY_A, 0.14)
    );
    assert_eq!(
        goldseam::companion_ink(reading, ColorMode::Full, 0),
        palette::blend(reading.mark, goldseam::STUDY_B, 0.22)
    );
    assert_eq!(
        goldseam::accent_y(reading, ColorMode::Full, 0),
        palette::blend(reading.contour, goldseam::STUDY_Y, 0.45)
    );
    // On the dark stock the Atlas's `L` and `F` are the same ink.
    assert_eq!(
        goldseam::light(reading, ColorMode::Full, 0),
        goldseam::ink(reading, ColorMode::Full, 0)
    );
    assert_eq!(goldseam::deep(reading), reading.ground);
    // AX-02 holds the painted inks to the graphic floor over the plate.
    for (name, raw, held) in [
        (
            "repair",
            goldseam::repair_dye(reading, ColorMode::Full, 0),
            goldseam::repair_ink(reading, ColorMode::Full, 0),
        ),
        (
            "light",
            goldseam::light(reading, ColorMode::Full, 0),
            goldseam::light_ink(reading, ColorMode::Full, 0),
        ),
    ] {
        assert_eq!(
            held,
            goldseam::held(raw, reading, palette::GRAPHIC_CONTRAST),
            "{name}"
        );
        assert!(
            ratio(held, reading.ground) >= palette::GRAPHIC_CONTRAST,
            "{name}: {held:06x} on {:06x} is {:.2}",
            reading.ground,
            ratio(held, reading.ground)
        );
    }
    // Mono and Tinted map the fixed stops before mixing, so a monochrome plate
    // carries no hue and a tinted one keeps the tint's ramp.
    let hue = hue_of(Tint::Theme, &light);
    for stop in [
        goldseam::STUDY_INK,
        goldseam::STUDY_A,
        goldseam::STUDY_B,
        goldseam::STUDY_Y,
    ] {
        assert_eq!(
            goldseam::mode_stop(stop, ColorMode::Monochrome, hue),
            palette::neutral(stop)
        );
        assert_eq!(
            goldseam::mode_stop(stop, ColorMode::Tinted, hue),
            palette::tinted(stop, hue)
        );
    }
    let dark_hue = hue_of(Tint::Theme, &dark);
    // k = 28 is not in the Atlas theme-nudge list, so the stock and the art
    // inks are the same whichever theme's words sit on it.
    let dark_reading = reading_of(0, ColorMode::Full, Tint::Theme, &dark);
    assert_eq!(dark_reading.ground, reading.ground);
    assert_eq!(dark_reading.mark, reading.mark);
    assert_eq!(
        goldseam::repair_ink(dark_reading, ColorMode::Full, dark_hue),
        goldseam::repair_ink(reading, ColorMode::Full, hue)
    );
    assert_eq!(
        goldseam::light_ink(dark_reading, ColorMode::Full, dark_hue),
        goldseam::light_ink(reading, ColorMode::Full, hue)
    );
    assert_ne!(dark_reading.text, reading.text);
    assert!(
        ratio(dark_reading.text, dark_reading.ground) >= palette::TEXT_CONTRAST,
        "the dark theme's words read on the plate"
    );
    assert!(luminance(dark_reading.ground) < 0.32);
}

/// The plate's edge is the boundary between the dark stock and the page behind
/// it. A dark plate on a pale page cannot take one pole that clears both sides,
/// so the edge answers the page on a pale page and both sides on a dark one.
fn check_edge(reading: Reading, theme: &Theme, label: &str) {
    let dark_page = luminance(theme.background) < luminance(theme.foreground);
    assert!(
        ratio(reading.edge, reading.ground) >= palette::GRAPHIC_CONTRAST
            || ratio(reading.edge, theme.background) >= palette::GRAPHIC_CONTRAST,
        "{label}: the edge lines neither the plate nor the page"
    );
    if dark_page {
        assert!(
            ratio(reading.edge, reading.ground) >= palette::GRAPHIC_CONTRAST,
            "{label}: the edge on the plate ({:06x} on {:06x}, {:.2})",
            reading.edge,
            reading.ground,
            ratio(reading.edge, reading.ground)
        );
        assert!(
            ratio(reading.edge, theme.background) >= palette::GRAPHIC_CONTRAST,
            "{label}: the edge on the page ({:06x} on {:06x}, {:.2})",
            reading.edge,
            theme.background,
            ratio(reading.edge, theme.background)
        );
    } else {
        assert!(
            ratio(reading.ground, theme.background) >= palette::GRAPHIC_CONTRAST
                || ratio(reading.edge, theme.background) >= palette::GRAPHIC_CONTRAST,
            "{label}: nothing separates the plate from a pale page"
        );
    }
}

/// The contrast floors one reading must clear on its dark dyed stock: the
/// words, the dye, the second ink and the painted repair and light inks over
/// the plate, the edge against both the plate and the page, the dark polarity,
/// and — in Mono — that every ink the plate derives is neutral.
fn check_reading(reading: Reading, mode: ColorMode, theme: &Theme, tint: Tint, label: &str) {
    let hue = hue_of(tint, theme);
    let repair = goldseam::repair_ink(reading, mode, hue);
    let light_ink = goldseam::light_ink(reading, mode, hue);
    assert!(
        ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: text on the plate"
    );
    assert!(
        ratio(reading.muted, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: muted text on the plate"
    );
    for (name, colour) in [
        ("the dye", reading.mark),
        ("the second ink", reading.contour),
        ("the repair ink", repair),
        ("the light ink", light_ink),
    ] {
        assert!(
            ratio(colour, reading.ground) >= palette::GRAPHIC_CONTRAST,
            "{label}: {name} ({colour:06x}) on the plate ({:06x}, {:.2})",
            reading.ground,
            ratio(colour, reading.ground)
        );
    }
    check_edge(reading, theme, label);
    assert!(
        luminance(reading.ground) < 0.32,
        "{label}: the dark dyed stock on {:.3} luminance",
        luminance(reading.ground)
    );
    if mode != ColorMode::Monochrome {
        return;
    }
    // The theme's own text keeps its hue; every ink the plate derives is neutral.
    for colour in [
        reading.ground,
        reading.stock,
        reading.mark,
        reading.edge,
        reading.contour,
        repair,
        light_ink,
    ] {
        assert!(spread(colour) <= 1, "{label}: {colour:06x} carries a hue");
    }
}

#[test]
fn goldseam_inks_hold_their_contrast_in_every_mode_on_both_themes() {
    let themes = [
        Theme::builtin("Default").expect("the default theme"),
        Theme::builtin("Catppuccin Latte").expect("a light built-in theme"),
    ];
    assert_ne!(
        crate::caption::dark(&themes[0]),
        crate::caption::dark(&themes[1]),
        "one dark theme and one light one"
    );
    for theme in &themes {
        for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
            let tints: &[Tint] = match mode {
                ColorMode::Tinted => &[
                    Tint::Theme,
                    Tint::Custom(0x000000),
                    Tint::Custom(0xffffff),
                    Tint::Custom(0x4544EE),
                ],
                _ => &[Tint::Theme],
            };
            for tint in tints {
                for dye in 0..20u8 {
                    let reading = reading_of(dye, mode, *tint, theme);
                    let label = format!("{mode:?} {tint:?} dye {dye}");
                    check_reading(reading, mode, theme, *tint, &label);
                }
            }
        }
    }
}

#[test]
fn the_production_reading_keeps_gold_seam_on_its_dark_stock() {
    let config = crate::config::Config::default();
    let placement = placed(&goldseam_identity("Sidebar rewrite"), Density::Expanded);
    let dye = placement
        .display
        .commit
        .art
        .inputs
        .expect("the fixture holds a dye")
        .dye;
    for name in ["Default", "Catppuccin Latte"] {
        let theme = Theme::builtin(name).expect(name);
        let hue = hue_of(Tint::Theme, &theme);
        for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
            let ink = paint::Ink {
                color_mode: mode,
                mono: &config.terminal,
                project: &config.sidebar,
                text_size: TEXT_SIZE,
                theme: &theme,
                opaque: false,
                tint: Tint::Theme,
                animates: false,
            };
            let reading = paint::reading(&placement, &ink);
            assert_eq!(
                reading,
                reading_of(dye, mode, Tint::Theme, &theme),
                "{name} {mode:?}: the production reading is the dark study"
            );
            check_reading(
                reading,
                mode,
                &theme,
                Tint::Theme,
                &format!("{name} {mode:?}"),
            );
            assert!(
                ratio(goldseam::repair_ink(reading, mode, hue), reading.ground)
                    >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the repairs read on the plate"
            );
        }
        // With no accepted slot the plate keeps the theme's fallback surface
        // and its words still read.
        let mut empty = placement.clone();
        empty.display.commit.slot = None;
        let ink = paint::Ink {
            color_mode: ColorMode::Full,
            mono: &config.terminal,
            project: &config.sidebar,
            text_size: TEXT_SIZE,
            theme: &theme,
            opaque: false,
            tint: Tint::Theme,
            animates: false,
        };
        let bare = paint::reading(&empty, &ink);
        assert!(
            ratio(bare.text, bare.ground) >= palette::TEXT_CONTRAST,
            "{name}: the empty plate's words still read"
        );
    }
}
