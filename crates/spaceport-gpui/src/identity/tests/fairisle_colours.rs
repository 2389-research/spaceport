// ABOUTME: Pins Fair Isle's Atlas volumeInk k = 29 inks: the dark study's paper, held light ink and accent, ghost alpha and contrast floors.
// ABOUTME: Headless: the readings are the shared model's and the ratios are the real painted pairs.
use super::*;

use super::fairisle::{TEXT_SIZE, fairisle_identity, hue_of, placed, reading_of};
use crate::identity::fairisle;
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
    // The Atlas `volumeInk` row for k = 29 is `#8a1e32 #fff1d9 #f6bb7d
    // #71c8c3 #f2e7cb` with dark = true: a dark study in both themes.
    assert_eq!(fairisle::STUDY_PAPER, 0x8A1E32);
    assert_eq!(fairisle::STUDY_INK, 0xFFF1D9);
    assert_eq!(fairisle::STUDY_A, 0xF6BB7D);
    assert_eq!(fairisle::STUDY_B, 0x71C8C3);
    assert_eq!(fairisle::STUDY_Y, 0xF2E7CB);
    assert!(luminance(fairisle::STUDY_PAPER) < 0.32);
    assert!(fairisle::study_is_dark());
    assert!(!fairisle::THEME_NUDGE_LIST.contains(&29));
    assert_eq!(fairisle::PAPER_DYE_SHARE, 0.28);
    assert_eq!(fairisle::INK_DYE_SHARE, 0.11);
    assert_eq!(fairisle::SOFT_SHARE, 0.52);
    assert_eq!(fairisle::A_SHARE, 0.14);
    assert_eq!(fairisle::B_SHARE, 0.22);
    assert_eq!(fairisle::Y_SHARE, 0.45);
    assert_eq!(fairisle::GHOST_ALPHA, 0x12);
    for theme in [&dark, &light] {
        let wash = Wash::of(
            0,
            ColorMode::Full,
            Field::Deep,
            Tint::Theme,
            theme.primary(),
        )
        .expect("a dye");
        let stocked = fairisle::stock(wash, ColorMode::Full, Field::Deep);
        assert_eq!(
            stocked.ground,
            palette::blend(fairisle::STUDY_PAPER, wash.mark, 0.28)
        );
        assert_eq!(stocked.stock, stocked.ground, "the plate is its own stock");
        assert!(luminance(stocked.ground) < 0.32);
    }
    // In Mono and Tinted the plate keeps the shared model's mapped deep ground.
    for mode in [ColorMode::Monochrome, ColorMode::Tinted] {
        let wash = Wash::of(0, mode, Field::Deep, Tint::Theme, light.primary()).expect("a dye");
        let stocked = fairisle::stock(wash, mode, Field::Deep);
        assert_eq!(stocked.ground, wash.ground);
        assert_eq!(stocked.stock, wash.ground);
    }
}

/// The raw Atlas stops for the pinned Full reading: the dye, the light ink,
/// the soft ink, the accent, the companion and the derived `y` stop.
fn check_raw_inks(reading: Reading) {
    assert_eq!(reading.mark, 0xED4816);
    assert_eq!(
        fairisle::ink(reading, ColorMode::Full, 0),
        palette::blend(fairisle::STUDY_INK, reading.mark, 0.11)
    );
    assert_eq!(
        fairisle::accent_ink(reading, ColorMode::Full, 0),
        palette::blend(fairisle::soft(reading), fairisle::STUDY_A, 0.14)
    );
    assert_eq!(
        fairisle::soft(reading),
        palette::blend(reading.mark, 0xffffff, 0.52)
    );
    assert_eq!(
        fairisle::companion_ink(reading, ColorMode::Full, 0),
        palette::blend(reading.mark, fairisle::STUDY_B, 0.22)
    );
    assert_eq!(
        fairisle::accent_y(reading, ColorMode::Full, 0),
        palette::blend(reading.contour, fairisle::STUDY_Y, 0.45)
    );
    // The deep ink `D` is the study's paper on the dark stock: the reading's
    // own ground, the colour the border's `P` stitches paint.
    assert_eq!(fairisle::deep(reading), reading.ground);
}

/// AX-02 holds the painted light ink and accent to the graphic floor.
fn check_held_floors(reading: Reading) {
    for (name, raw, held) in [
        (
            "light",
            fairisle::ink(reading, ColorMode::Full, 0),
            fairisle::light_ink(reading, ColorMode::Full, 0),
        ),
        (
            "star",
            fairisle::accent_ink(reading, ColorMode::Full, 0),
            fairisle::star_ink(reading, ColorMode::Full, 0),
        ),
    ] {
        assert_eq!(
            held,
            fairisle::held(raw, reading, palette::GRAPHIC_CONTRAST),
            "{name}"
        );
        assert!(
            ratio(held, reading.ground) >= palette::GRAPHIC_CONTRAST,
            "{name}: {held:06x} on {:06x} is {:.2}",
            reading.ground,
            ratio(held, reading.ground)
        );
    }
}

/// The ghost stitch is the light ink at the Atlas's `F + '12'` alpha, built as
/// the `rrggbbaa` value GPUI's `rgba()` paints.
fn check_ghost_alpha(reading: Reading) {
    assert_eq!(fairisle::paint_with_alpha(0xED4816, 0x29), 0xED48_1629);
    assert_eq!(fairisle::paint_with_alpha(0x00F0_FAFF, 0xbf), 0xF0FA_FFBF);
    assert_eq!(fairisle::paint_with_alpha(0xED4816, 0xff), 0xED48_16FF);
    let light_ink = fairisle::light_ink(reading, ColorMode::Full, 0);
    let ghost = fairisle::ghost_ink(light_ink);
    assert_eq!(ghost, (light_ink << 8) | 0x12);
    assert_eq!(ghost & 0xff, fairisle::GHOST_ALPHA);
}

/// Mono and Tinted map the fixed stops before mixing, so a monochrome plate
/// carries no hue and a tinted one keeps the tint's ramp.
fn check_mode_stops(hue: u32) {
    for stop in [
        fairisle::STUDY_INK,
        fairisle::STUDY_A,
        fairisle::STUDY_B,
        fairisle::STUDY_Y,
    ] {
        assert_eq!(
            fairisle::mode_stop(stop, ColorMode::Monochrome, hue),
            palette::neutral(stop)
        );
        assert_eq!(
            fairisle::mode_stop(stop, ColorMode::Tinted, hue),
            palette::tinted(stop, hue)
        );
    }
}

/// k = 29 is not in the Atlas theme-nudge list, so the paper and the art inks
/// are the same whichever theme's words sit on it.
fn check_theme_neutrality(dark: &Theme, light: &Theme, hue: u32) {
    let dark_reading = reading_of(0, ColorMode::Full, Tint::Theme, dark);
    let light_reading = reading_of(0, ColorMode::Full, Tint::Theme, light);
    assert_eq!(dark_reading.ground, light_reading.ground);
    assert_eq!(dark_reading.mark, light_reading.mark);
    assert_eq!(
        fairisle::light_ink(dark_reading, ColorMode::Full, hue),
        fairisle::light_ink(light_reading, ColorMode::Full, hue)
    );
    assert_eq!(
        fairisle::star_ink(dark_reading, ColorMode::Full, hue),
        fairisle::star_ink(light_reading, ColorMode::Full, hue)
    );
    assert_ne!(dark_reading.text, light_reading.text);
    assert!(
        ratio(dark_reading.text, dark_reading.ground) >= palette::TEXT_CONTRAST,
        "the dark theme's words read on the paper"
    );
    assert!(luminance(dark_reading.ground) < 0.32);
}

#[test]
fn the_inks_take_the_volume_ink_and_follow_the_colour_mode() {
    let dark = Theme::builtin("Default").expect("the default dark theme");
    let light = Theme::builtin("Catppuccin Latte").expect("the light theme");
    // The pinned fixture 01 in Full: dye #ED4816, the Atlas ink
    // mix(#fff1d9, dye, .11), the accent mix(soft, #f6bb7d, .14), the
    // companion mix(dye, #71c8c3, .22) and the derived y stop.
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &light);
    check_raw_inks(reading);
    check_held_floors(reading);
    check_ghost_alpha(reading);
    let hue = hue_of(Tint::Theme, &light);
    check_mode_stops(hue);
    check_theme_neutrality(&dark, &light, hue);
}

/// The contrast floors one reading must clear on its dark dyed paper: the
/// words, the dye and second ink over the paper, the painted light ink and
/// accent over the paper, the edge against the plate and the page, the dark
/// polarity, and — in Mono — that every ink the plate derives is neutral.
fn check_reading(
    reading: Reading,
    mode: ColorMode,
    theme: &Theme,
    tint: Tint,
    dark_page: bool,
    label: &str,
) {
    let hue = hue_of(tint, theme);
    let light = fairisle::light_ink(reading, mode, hue);
    let star = fairisle::star_ink(reading, mode, hue);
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
        ("the light ink", light),
        ("the accent", star),
    ] {
        assert!(
            ratio(colour, reading.ground) >= palette::GRAPHIC_CONTRAST,
            "{label}: {name} ({colour:06x}) on the paper ({:06x}, {:.2})",
            reading.ground,
            ratio(colour, reading.ground)
        );
    }
    assert!(
        luminance(reading.ground) < 0.32,
        "{label}: the dark dyed paper on {:.3} luminance",
        luminance(reading.ground)
    );
    check_edge(reading, theme, dark_page, label);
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
        light,
        star,
    ] {
        assert!(spread(colour) <= 1, "{label}: {colour:06x} carries a hue");
    }
}

/// The plate's edge is the boundary between the dark paper and the page behind
/// it. A dark plate on a pale page cannot take one pole that clears both sides,
/// so the edge answers the page on a pale page and both sides on a dark one.
fn check_edge(reading: Reading, theme: &Theme, dark_page: bool, label: &str) {
    assert!(
        ratio(reading.edge, reading.ground) >= palette::GRAPHIC_CONTRAST
            || ratio(reading.edge, theme.background) >= palette::GRAPHIC_CONTRAST,
        "{label}: the edge lines neither the plate nor the page"
    );
    if dark_page {
        assert!(
            ratio(reading.edge, reading.ground) >= palette::GRAPHIC_CONTRAST,
            "{label}: the edge on the plate's ground"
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

#[test]
fn fairisle_inks_hold_their_contrast_in_every_mode_on_both_themes() {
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
        let dark_page = luminance(theme.background) < luminance(theme.foreground);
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
                    check_reading(reading, mode, theme, *tint, dark_page, &label);
                }
            }
        }
    }
}

#[test]
fn the_production_reading_keeps_fairisle_on_its_dark_stock() {
    let config = crate::config::Config::default();
    let placement = placed(&fairisle_identity("Sidebar rewrite"), Density::Expanded);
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
        let dark_page = luminance(theme.background) < luminance(theme.foreground);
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
                dark_page,
                &format!("{name} {mode:?}"),
            );
            assert!(
                ratio(fairisle::star_ink(reading, mode, hue), reading.ground)
                    >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the accent reads on the paper"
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
