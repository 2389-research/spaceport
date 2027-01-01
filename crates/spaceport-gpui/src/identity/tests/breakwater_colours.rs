// ABOUTME: Pins Breakwater's Atlas volumeInk k = 26 inks: the light study's paper, dyed sun, deep ink, companion sea and contrast floors.
// ABOUTME: Headless: the readings are the shared model's and the ratios are the real painted pairs.
use super::*;

use super::breakwater::{TEXT_SIZE, breakwater_identity, hue_of, placed, reading_of};
use crate::identity::breakwater;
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
    // The Atlas `volumeInk` row for k = 26 is `#f4e9cd #14284a #e34b31
    // #29579d #6fb0ba` with dark = false: a light study in both themes.
    assert_eq!(breakwater::STUDY_PAPER, 0xF4E9CD);
    assert_eq!(breakwater::STUDY_INK, 0x14284A);
    assert_eq!(breakwater::STUDY_A, 0xE34B31);
    assert_eq!(breakwater::STUDY_B, 0x29579D);
    assert_eq!(breakwater::STUDY_Y, 0x6FB0BA);
    assert!(luminance(breakwater::STUDY_PAPER) > 0.5);
    assert!(!breakwater::study_is_dark());
    assert!(!breakwater::THEME_NUDGE_LIST.contains(&26));
    assert_eq!(breakwater::PAPER_DYE_SHARE, 0.18);
    assert_eq!(breakwater::INK_DYE_SHARE, 0.11);
    assert_eq!(breakwater::SOFT_SHARE, 0.52);
    assert_eq!(breakwater::A_SHARE, 0.14);
    assert_eq!(breakwater::B_SHARE, 0.22);
    assert_eq!(breakwater::MODE_STOCK_SHARE, 0.86);
    for theme in [&dark, &light] {
        let wash = Wash::of(
            0,
            ColorMode::Full,
            Field::Pale,
            Tint::Theme,
            theme.primary(),
        )
        .expect("a dye");
        let stocked = breakwater::stock(wash, ColorMode::Full, Field::Pale);
        assert_eq!(
            stocked.ground,
            palette::blend(breakwater::STUDY_PAPER, wash.mark, 0.18)
        );
        assert_eq!(stocked.stock, stocked.ground, "the plate is its own stock");
        assert!(luminance(stocked.ground) > 0.5);
    }
    // In Mono and Tinted the paper is the mapped dye mixed 86% to white.
    for mode in [ColorMode::Monochrome, ColorMode::Tinted] {
        let wash = Wash::of(0, mode, Field::Pale, Tint::Theme, light.primary()).expect("a dye");
        let stocked = breakwater::stock(wash, mode, Field::Pale);
        assert_eq!(stocked.ground, palette::blend(wash.mark, 0xffffff, 0.86));
    }
}

#[test]
fn the_inks_take_the_volume_ink_and_follow_the_colour_mode() {
    let dark = Theme::builtin("Default").expect("the default dark theme");
    let light = Theme::builtin("Catppuccin Latte").expect("the light theme");
    // The pinned fixture 01 in Full: dye #ED4816, the Atlas ink
    // mix(#14284a, dye, .11), the sun mix(dye, #e34b31, .14) and the
    // companion mix(soft, #29579d, .22).
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &light);
    assert_eq!(reading.mark, 0xED4816);
    assert_eq!(breakwater::STUDY_INK, 0x14284A);
    assert_eq!(
        breakwater::study_ink(reading, ColorMode::Full, 0),
        palette::blend(breakwater::STUDY_INK, reading.mark, 0.11)
    );
    assert_eq!(
        breakwater::accent_ink(reading, ColorMode::Full, 0),
        palette::blend(reading.mark, breakwater::STUDY_A, 0.14)
    );
    assert_eq!(
        breakwater::soft(reading),
        palette::blend(reading.mark, 0xffffff, 0.52)
    );
    assert_eq!(
        breakwater::companion_ink(reading, ColorMode::Full, 0),
        palette::blend(breakwater::soft(reading), breakwater::STUDY_B, 0.22)
    );
    assert_eq!(
        breakwater::accent_y(reading, ColorMode::Full, 0),
        palette::blend(reading.contour, breakwater::STUDY_Y, 0.45)
    );
    // AX-02 holds the painted inks to the graphic floor over the paper. The
    // raw Atlas sun and companion fail on this light paper, so the held
    // values are the ones the plate paints.
    for (name, raw, held) in [
        (
            "deep",
            breakwater::study_ink(reading, ColorMode::Full, 0),
            breakwater::deep_ink(reading, ColorMode::Full, 0),
        ),
        (
            "sun",
            breakwater::accent_ink(reading, ColorMode::Full, 0),
            breakwater::sun_ink(reading, ColorMode::Full, 0),
        ),
        (
            "sea",
            breakwater::companion_ink(reading, ColorMode::Full, 0),
            breakwater::sea_ink(reading, ColorMode::Full, 0),
        ),
    ] {
        assert_eq!(
            held,
            breakwater::held(raw, reading, palette::GRAPHIC_CONTRAST),
            "{name}"
        );
        assert!(
            ratio(held, reading.ground) >= palette::GRAPHIC_CONTRAST,
            "{name}: {held:06x} on {:06x} is {:.2}",
            reading.ground,
            ratio(held, reading.ground)
        );
    }
    // Mono and Tinted map the fixed stops before mixing, so a monochrome
    // plate carries no hue and a tinted one keeps the tint's ramp.
    let hue = hue_of(Tint::Theme, &light);
    for stop in [
        breakwater::STUDY_INK,
        breakwater::STUDY_A,
        breakwater::STUDY_B,
        breakwater::STUDY_Y,
    ] {
        assert_eq!(
            breakwater::mode_stop(stop, ColorMode::Monochrome, hue),
            palette::neutral(stop)
        );
        assert_eq!(
            breakwater::mode_stop(stop, ColorMode::Tinted, hue),
            palette::tinted(stop, hue)
        );
    }
    let dark_hue = hue_of(Tint::Theme, &dark);
    // k = 26 is not in the Atlas theme-nudge list, so the paper and the art
    // inks are the same whichever theme's words sit on it.
    let dark_reading = reading_of(0, ColorMode::Full, Tint::Theme, &dark);
    assert_eq!(dark_reading.ground, reading.ground);
    assert_eq!(dark_reading.mark, reading.mark);
    assert_eq!(
        breakwater::deep_ink(dark_reading, ColorMode::Full, dark_hue),
        breakwater::deep_ink(reading, ColorMode::Full, hue)
    );
    assert_eq!(
        breakwater::sun_ink(dark_reading, ColorMode::Full, dark_hue),
        breakwater::sun_ink(reading, ColorMode::Full, hue)
    );
    assert_eq!(
        breakwater::sea_ink(dark_reading, ColorMode::Full, dark_hue),
        breakwater::sea_ink(reading, ColorMode::Full, hue)
    );
    assert_ne!(dark_reading.text, reading.text);
    assert!(
        ratio(dark_reading.text, dark_reading.ground) >= palette::TEXT_CONTRAST,
        "the dark theme's words read on the paper"
    );
    assert!(luminance(dark_reading.ground) > 0.5);
}

/// The contrast floors one reading must clear on its lightly dyed paper: the
/// words, the dye and second ink over the paper, the painted deep, sun and sea
/// inks over the paper, the edge against both the plate and the page, the pale
/// polarity, and — in Mono — that every ink the plate derives is neutral.
fn check_reading(reading: Reading, mode: ColorMode, theme: &Theme, tint: Tint, label: &str) {
    let hue = hue_of(tint, theme);
    let deep = breakwater::deep_ink(reading, mode, hue);
    let sun = breakwater::sun_ink(reading, mode, hue);
    let sea = breakwater::sea_ink(reading, mode, hue);
    assert!(
        ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: text on the paper"
    );
    assert!(
        ratio(reading.muted, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: muted text on the paper"
    );
    for (name, colour) in [
        ("the dye", reading.mark),
        ("the second ink", reading.contour),
        ("the deep ink", deep),
        ("the sun", sun),
        ("the companion sea", sea),
    ] {
        assert!(
            ratio(colour, reading.ground) >= palette::GRAPHIC_CONTRAST,
            "{label}: {name} ({colour:06x}) on the paper ({:06x}, {:.2})",
            reading.ground,
            ratio(colour, reading.ground)
        );
    }
    assert!(
        ratio(reading.edge, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: the edge on the paper ({:06x} on {:06x}, {:.2})",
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
    assert!(
        luminance(reading.ground) > 0.5,
        "{label}: the lightly dyed paper on {:.3} luminance",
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
        deep,
        sun,
        sea,
    ] {
        assert!(spread(colour) <= 1, "{label}: {colour:06x} carries a hue");
    }
}

#[test]
fn breakwater_inks_hold_their_contrast_in_every_mode_on_both_themes() {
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
fn the_production_reading_keeps_breakwater_on_its_light_stock() {
    let config = crate::config::Config::default();
    let placement = placed(&breakwater_identity("Sidebar rewrite"), Density::Expanded);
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
                "{name} {mode:?}: the production reading is the light study"
            );
            check_reading(
                reading,
                mode,
                &theme,
                Tint::Theme,
                &format!("{name} {mode:?}"),
            );
            assert!(
                ratio(breakwater::sun_ink(reading, mode, hue), reading.ground)
                    >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the sun reads on the paper"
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
