// ABOUTME: Pins Palace's Atlas volumeInk k = 32 inks: the dark study's paper, held marquee and accent, luminance gate and contrast floors.
// ABOUTME: Headless: the readings are the shared model's and the ratios are the real painted pairs.
use super::*;

use super::palace::{TEXT_SIZE, hue_of, palace_identity, placed, reading_of};
use crate::identity::palace;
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
    // The Atlas `volumeInk` row for k = 32 is `#211c27 #f8e6b7 #ebc06d
    // #8de2cf #d29158` with dark = true: a dark study in both themes.
    assert_eq!(palace::STUDY_PAPER, 0x211C27);
    assert_eq!(palace::STUDY_INK, 0xF8E6B7);
    assert_eq!(palace::STUDY_A, 0xEBC06D);
    assert_eq!(palace::STUDY_B, 0x8DE2CF);
    assert_eq!(palace::STUDY_Y, 0xD29158);
    assert!(luminance(palace::STUDY_PAPER) < 0.32);
    assert!(palace::study_is_dark());
    assert!(!palace::THEME_NUDGE_LIST.contains(&32));
    assert_eq!(palace::PAPER_DYE_SHARE, 0.28);
    assert_eq!(palace::INK_DYE_SHARE, 0.11);
    assert_eq!(palace::SOFT_SHARE, 0.52);
    assert_eq!(palace::A_SHARE, 0.14);
    assert_eq!(palace::B_SHARE, 0.22);
    assert_eq!(palace::Y_SHARE, 0.45);
    assert_eq!(palace::ACCENT_LUMINANCE_GATE, 0.26);
    for theme in [&dark, &light] {
        let wash = Wash::of(
            0,
            ColorMode::Full,
            Field::Deep,
            Tint::Theme,
            theme.primary(),
        )
        .expect("a dye");
        let stocked = palace::stock(wash, ColorMode::Full, Field::Deep);
        assert_eq!(
            stocked.ground,
            palette::blend(palace::STUDY_PAPER, wash.mark, 0.28)
        );
        assert_eq!(stocked.stock, stocked.ground, "the plate is its own stock");
        assert!(luminance(stocked.ground) < 0.32);
    }
    // In Mono and Tinted the plate keeps the shared model's mapped deep ground.
    for mode in [ColorMode::Monochrome, ColorMode::Tinted] {
        let wash = Wash::of(0, mode, Field::Deep, Tint::Theme, light.primary()).expect("a dye");
        let stocked = palace::stock(wash, mode, Field::Deep);
        assert_eq!(stocked.ground, wash.ground);
        assert_eq!(stocked.stock, wash.ground);
    }
}

/// The raw Atlas stops for the pinned Full reading: the dye, the light ink,
/// the soft ink, the accent, the companion and the derived `y` stop.
fn check_raw_inks(reading: Reading) {
    assert_eq!(reading.mark, 0xED4816);
    assert_eq!(
        palace::ink(reading, ColorMode::Full, 0),
        palette::blend(palace::STUDY_INK, reading.mark, 0.11)
    );
    assert_eq!(
        palace::accent_ink(reading, ColorMode::Full, 0),
        palette::blend(palace::soft(reading), palace::STUDY_A, 0.14)
    );
    assert_eq!(
        palace::soft(reading),
        palette::blend(reading.mark, 0xffffff, 0.52)
    );
    assert_eq!(
        palace::companion_ink(reading, ColorMode::Full, 0),
        palette::blend(reading.mark, palace::STUDY_B, 0.22)
    );
    assert_eq!(
        palace::accent_y(reading, ColorMode::Full, 0),
        palette::blend(reading.contour, palace::STUDY_Y, 0.45)
    );
    // The deep ink `D` is the study's paper on the dark stock: the reading's
    // own ground, the colour the folded tab's `P` crossbands paint.
    assert_eq!(palace::deep(reading), reading.ground);
}

/// The Atlas `col = lum(A) > .26 ? A : F` gate picks the accent over the
/// threshold and the ink under it, on the raw mapped stops.
fn check_luminance_gate() {
    let ink = 0x123456;
    assert_eq!(palace::marquee_colour(0xffffff, ink), 0xffffff);
    assert_eq!(palace::marquee_colour(0x999999, ink), 0x999999);
    assert_eq!(palace::marquee_colour(0x767676, ink), ink);
    assert_eq!(palace::marquee_colour(0x211c27, ink), ink);
    assert!(luminance(0x999999) > palace::ACCENT_LUMINANCE_GATE);
    assert!(luminance(0x767676) <= palace::ACCENT_LUMINANCE_GATE);
}

/// AX-02 holds the painted ink `F`, the chosen `col` and the folded accent to
/// the graphic floor.
fn check_held_floors(reading: Reading) {
    let hue = 0;
    let accent = palace::accent_ink(reading, ColorMode::Full, hue);
    let ink = palace::ink(reading, ColorMode::Full, hue);
    for (name, raw, held) in [
        (
            "light",
            ink,
            palace::light_ink(reading, ColorMode::Full, hue),
        ),
        (
            "marquee",
            palace::marquee_colour(accent, ink),
            palace::marquee_ink(reading, ColorMode::Full, hue),
        ),
        (
            "mini",
            accent,
            palace::mini_ink(reading, ColorMode::Full, hue),
        ),
    ] {
        assert_eq!(
            held,
            palace::held(raw, reading, palette::GRAPHIC_CONTRAST),
            "{name}"
        );
        assert!(
            ratio(held, reading.ground) >= palette::GRAPHIC_CONTRAST,
            "{name}: {held:06x} on {:06x} is {:.2}",
            reading.ground,
            ratio(held, reading.ground)
        );
    }
    // The pinned Full accent clears the gate: the marquee paints the dyed
    // accent, as the Atlas chooses it.
    assert!(luminance(accent) > palace::ACCENT_LUMINANCE_GATE);
    assert_eq!(
        palace::marquee_ink(reading, ColorMode::Full, hue),
        palace::held(accent, reading, palette::GRAPHIC_CONTRAST)
    );
}

/// Mono and Tinted map the fixed stops before mixing, so a monochrome plate
/// carries no hue and a tinted one keeps the tint's ramp.
fn check_mode_stops(hue: u32) {
    for stop in [
        palace::STUDY_INK,
        palace::STUDY_A,
        palace::STUDY_B,
        palace::STUDY_Y,
    ] {
        assert_eq!(
            palace::mode_stop(stop, ColorMode::Monochrome, hue),
            palette::neutral(stop)
        );
        assert_eq!(
            palace::mode_stop(stop, ColorMode::Tinted, hue),
            palette::tinted(stop, hue)
        );
    }
}

/// k = 32 is not in the Atlas theme-nudge list, so the paper and the art inks
/// are the same whichever theme's words sit on it.
fn check_theme_neutrality(dark: &Theme, light: &Theme, hue: u32) {
    let dark_reading = reading_of(0, ColorMode::Full, Tint::Theme, dark);
    let light_reading = reading_of(0, ColorMode::Full, Tint::Theme, light);
    assert_eq!(dark_reading.ground, light_reading.ground);
    assert_eq!(dark_reading.mark, light_reading.mark);
    assert_eq!(
        palace::marquee_ink(dark_reading, ColorMode::Full, hue),
        palace::marquee_ink(light_reading, ColorMode::Full, hue)
    );
    assert_eq!(
        palace::mini_ink(dark_reading, ColorMode::Full, hue),
        palace::mini_ink(light_reading, ColorMode::Full, hue)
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
    // mix(#f8e6b7, dye, .11), the accent mix(soft, #ebc06d, .14), the
    // companion mix(dye, #8de2cf, .22) and the derived y stop.
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &light);
    check_raw_inks(reading);
    check_luminance_gate();
    check_held_floors(reading);
    let hue = hue_of(Tint::Theme, &light);
    check_mode_stops(hue);
    check_theme_neutrality(&dark, &light, hue);
}

/// The contrast floors one reading must clear on its dark dyed paper: the
/// words, the dye and second ink over the paper, the painted ink, marquee and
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
    let light = palace::light_ink(reading, mode, hue);
    let marquee = palace::marquee_ink(reading, mode, hue);
    let accent = palace::mini_ink(reading, mode, hue);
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
        ("the marquee", marquee),
        ("the accent", accent),
    ] {
        assert!(
            ratio(colour, reading.ground) >= palette::GRAPHIC_CONTRAST,
            "{label}: {name} ({colour:06x}) on the paper ({:06x}, {:.2})",
            reading.ground,
            ratio(colour, reading.ground)
        );
    }
    assert_eq!(
        marquee,
        palace::held(
            palace::marquee_colour(
                palace::accent_ink(reading, mode, hue),
                palace::ink(reading, mode, hue)
            ),
            reading,
            palette::GRAPHIC_CONTRAST
        ),
        "{label}: the marquee follows the luminance gate"
    );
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
        marquee,
        accent,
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
fn palace_inks_hold_their_contrast_in_every_mode_on_both_themes() {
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
fn the_production_reading_keeps_palace_on_its_dark_stock() {
    let config = crate::config::Config::default();
    let placement = placed(&palace_identity("Sidebar rewrite"), Density::Expanded);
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
                ratio(palace::marquee_ink(reading, mode, hue), reading.ground)
                    >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the marquee reads on the paper"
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
