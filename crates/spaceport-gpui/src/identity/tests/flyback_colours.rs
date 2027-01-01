// ABOUTME: Pins Flyback's inks (PRD §47): the dark stock, the dyed and gold accents, the sweep hand and every mode's contrast.
// ABOUTME: Headless: the readings are the shared model's and the ratios are the real painted pairs.
use super::*;

use super::flyback::{TEXT_SIZE, flyback_identity, placed, reading_of};
use crate::identity::flyback;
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
fn the_dark_stock_takes_the_volume_paper() {
    let dark = Theme::builtin("Default").expect("the default dark theme");
    let light = Theme::builtin("Catppuccin Latte").expect("the light theme");
    // Flyback is forced dark in both themes: the Atlas `volumeInk` for k = 21
    // reads `lum(#101d29) < .32`.
    for theme in [&dark, &light] {
        let wash = Wash::of(
            0,
            ColorMode::Full,
            Field::Deep,
            Tint::Theme,
            theme.primary(),
        )
        .expect("a dye");
        let stocked = flyback::stock(wash, ColorMode::Full, Field::Deep);
        assert_eq!(stocked.ground, flyback::paper(0xED4816));
        assert_eq!(stocked.stock, stocked.ground);
        let reading = Reading::of(Some(stocked), Field::Deep, theme);
        assert_eq!(reading.mark, 0xED4816);
        assert!(luminance(reading.ground) < 0.1, "{:06x}", reading.ground);
    }
    // The dark stock is the same whichever theme's words sit on it, while the
    // words answer each theme.
    let dark_reading = reading_of(0, ColorMode::Full, Tint::Theme, &dark);
    let light_reading = reading_of(0, ColorMode::Full, Tint::Theme, &light);
    assert_eq!(dark_reading.ground, light_reading.ground);
    assert_eq!(dark_reading.mark, light_reading.mark);
    assert_ne!(dark_reading.text, light_reading.text);
    assert!(
        ratio(dark_reading.text, dark_reading.ground) >= palette::TEXT_CONTRAST,
        "the dark theme's words read on the dark stock"
    );
    assert!(
        ratio(light_reading.text, light_reading.ground) >= palette::TEXT_CONTRAST,
        "the light theme's words read on the dark stock"
    );
    // In Mono and Tinted the stock is the shared model's mapped deep ground.
    for mode in [ColorMode::Monochrome, ColorMode::Tinted] {
        let wash = Wash::of(0, mode, Field::Deep, Tint::Theme, light.primary()).expect("a dye");
        let stocked = flyback::stock(wash, mode, Field::Deep);
        assert_eq!(stocked.ground, wash.ground);
    }
}

#[test]
fn the_inks_follow_the_volume_ink_model() {
    // The pinned fixture 01 in Full: dye #ED4816, the study's paper 28% of the
    // way to the dye, the ink 11% toward the dye.
    let theme = Theme::builtin("Default").expect("the default theme");
    let hue = flyback::hue(Tint::Theme, &theme);
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &theme);
    assert_eq!(reading.mark, 0xED4816);
    assert_eq!(reading.ground, flyback::paper(0xED4816));
    assert_eq!(flyback::STUDY_PAPER, 0x101D29);
    assert_eq!(flyback::STUDY_INK, 0xFFF4D8);
    assert_eq!(flyback::PAPER_DYE_SHARE, 0.28);
    assert_eq!(flyback::INK_DYE_SHARE, 0.11);
    assert_eq!(
        flyback::ink(reading, ColorMode::Full, hue),
        palette::blend(flyback::STUDY_INK, 0xED4816, 0.11)
    );
    assert_eq!(
        flyback::soft(reading),
        palette::blend(reading.mark, 0xffffff, 0.52)
    );
    assert_eq!(
        flyback::dye_ink(reading, ColorMode::Full, hue),
        palette::blend(flyback::soft(reading), flyback::STUDY_A, 0.14)
    );
    assert_eq!(
        flyback::accent_ink(reading, ColorMode::Full, hue),
        palette::blend(reading.contour, flyback::STUDY_Y, 0.45)
    );
    assert_eq!(flyback::deep(reading), reading.ground);
    assert_eq!(
        flyback::light(reading, ColorMode::Full, hue),
        flyback::ink(reading, ColorMode::Full, hue)
    );
}

#[test]
fn the_volume_stops_map_into_each_colour_mode() {
    let theme = Theme::builtin("Default").expect("the default theme");
    let hue = flyback::hue(Tint::Theme, &theme);
    // Every study stop maps into Mono neutrally and Tinted on the tint's ramp.
    for colour in [
        flyback::STUDY_PAPER,
        flyback::STUDY_INK,
        flyback::STUDY_A,
        flyback::STUDY_B,
        flyback::STUDY_Y,
    ] {
        let mono = flyback::mode_stop(colour, ColorMode::Monochrome, hue);
        assert!(spread(mono) <= 1, "{colour:06x} in Mono is {mono:06x}");
        assert_eq!(mono, palette::neutral(colour));
        assert_eq!(
            flyback::mode_stop(colour, ColorMode::Tinted, hue),
            palette::tinted(colour, hue)
        );
    }
    assert_eq!(flyback::mode_stop(0x123456, ColorMode::Full, hue), 0x123456);
}

/// The contrast floors one reading must clear on its dark stock: the words, the
/// dye and the second ink over the ground, the study's ink (the major ticks,
/// the subdial rings, the centre stub and the fixed hand), the dyed accent (the
/// subdial faces), the gold accent (the minor ticks, the rings, the rule and
/// the folded rim) and the sweep hand, the edge against the plate and the page,
/// the deep polarity, and — in Mono — that every ink the drawing derives is a
/// neutral value.
fn check_reading(
    reading: Reading,
    mode: ColorMode,
    tint: Tint,
    theme: &Theme,
    dark_page: bool,
    label: &str,
) {
    let hue = flyback::hue(tint, theme);
    let ink = flyback::ink(reading, mode, hue);
    let dye = flyback::dye_ink(reading, mode, hue);
    let accent = flyback::accent_ink(reading, mode, hue);
    let sweep = flyback::sweep_ink(reading, mode, hue);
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
        ("the study's ink", ink),
        ("the dyed accent", dye),
        ("the gold accent", accent),
        ("the sweep hand", sweep),
    ] {
        assert!(
            ratio(colour, reading.ground) >= palette::GRAPHIC_CONTRAST,
            "{label}: {name} ({colour:06x}) on the stock ({:06x}, {:.2})",
            reading.ground,
            ratio(colour, reading.ground)
        );
    }
    // The subdial's paper stub and the sweep pin stand in the stock over the
    // subdial faces and the hub; the rims and the fixed hand stay clear of
    // them.
    assert!(
        ratio(reading.ground, dye) >= palette::GRAPHIC_CONTRAST,
        "{label}: the subdial paper stub over the dyed face"
    );
    assert!(
        ratio(ink, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: the fixed hand over the stock"
    );
    assert!(
        ratio(accent, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: the folded rim over the stock"
    );
    // The plate is dark in both themes.
    assert!(
        luminance(reading.ground) < 0.1,
        "{label}: the dark stock on {:.3} luminance",
        luminance(reading.ground)
    );
    check_edge(reading, theme, dark_page, label);
    if mode != ColorMode::Monochrome {
        return;
    }
    // The theme's own text keeps its hue; every ink the study derives is
    // neutral.
    for colour in [
        reading.ground,
        reading.stock,
        reading.mark,
        reading.contour,
        ink,
        dye,
        accent,
        sweep,
    ] {
        assert!(spread(colour) <= 1, "{label}: {colour:06x} carries a hue");
    }
}

/// The plate's edge is the boundary between the dark stock and the page behind
/// it. A dark plate on a pale page cannot take one pole that clears both sides
/// (Orrery's exception), so the edge answers the page on a pale page and both
/// sides on a dark one.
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
fn flyback_inks_hold_their_contrast_in_every_mode_on_both_themes() {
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
            // The extreme white tint collapses the shared model's stops to
            // white, so distinct dyes can share a painted colour there; the
            // distinctness proof in `flyback_cases.rs` excludes it, and every
            // floor still holds.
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
                    check_reading(reading, mode, *tint, theme, dark_page, &label);
                }
            }
        }
    }
}

#[test]
fn the_production_reading_keeps_flyback_on_its_dark_stock() {
    let config = crate::config::Config::default();
    let placement = placed(&flyback_identity("Sidebar rewrite"), Density::Expanded);
    let inputs = placement
        .display
        .commit
        .art
        .inputs
        .expect("the fixture holds a dye");
    let dye = inputs.dye;
    for name in ["Default", "Catppuccin Latte"] {
        let theme = Theme::builtin(name).expect(name);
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
                "{name} {mode:?}: the production reading is the dark study stock"
            );
            let hue = flyback::hue(Tint::Theme, &theme);
            assert!(
                ratio(flyback::dye_ink(reading, mode, hue), reading.ground)
                    >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the dyed accent reads on the stock"
            );
            assert!(
                ratio(flyback::accent_ink(reading, mode, hue), reading.ground)
                    >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the gold accent reads on the stock"
            );
            assert!(
                ratio(flyback::ink(reading, mode, hue), reading.ground)
                    >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the study's ink reads on the stock"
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
