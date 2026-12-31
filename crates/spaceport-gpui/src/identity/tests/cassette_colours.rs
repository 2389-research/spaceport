// ABOUTME: Pins Cassette's inks (PRD §40): the pale stock, the deep and light inks, the reel faces and the lamps.
// ABOUTME: Headless: the readings are the shared model's and the ratios are the real painted pairs.
use super::*;

use super::cassette::{TEXT_SIZE, cassette_identity, placed, reading_of};
use crate::identity::cassette;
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
fn the_stock_and_inks_take_the_atlas_inks() {
    let dark = Theme::builtin("Default").expect("the default dark theme");
    let light = Theme::builtin("Catppuccin Latte").expect("the light theme");
    // Cassette is forced pale in both themes: the Atlas `newInk` k = 14 sets
    // `dark` false whichever theme is on (`[6,11,14]`).
    for theme in [&dark, &light] {
        let wash = Wash::of(
            0,
            ColorMode::Full,
            Field::Pale,
            Tint::Theme,
            theme.primary(),
        )
        .expect("a dye");
        let stocked = cassette::stock(wash, ColorMode::Full);
        assert_eq!(cassette::STOCK, 0xF9FBFC);
        assert_eq!(cassette::STOCK_SHARE, 0.16);
        assert_eq!(
            stocked.ground,
            palette::blend(cassette::STOCK, wash.mark, 0.16)
        );
        assert_eq!(
            stocked.stock, stocked.ground,
            "the reel box carries no other stock"
        );
        assert!(luminance(stocked.ground) > 0.5);
    }
    // In Mono and Tinted the pale stock is the mapped dye mixed 86% to white.
    for mode in [ColorMode::Monochrome, ColorMode::Tinted] {
        let wash = Wash::of(0, mode, Field::Pale, Tint::Theme, light.primary()).expect("a dye");
        let stocked = cassette::stock(wash, mode);
        assert_eq!(cassette::MODE_STOCK_SHARE, 0.86);
        assert_eq!(stocked.ground, palette::blend(wash.mark, 0xffffff, 0.86));
    }
    // The pinned fixture 01 in Full: dye #ED4816, the deep ink 68% toward black
    // and the light ink 77% toward white, both from the contrasted dye.
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &light);
    assert_eq!(reading.mark, 0xED4816);
    assert_eq!(cassette::DEEP_SHARE, 0.68);
    assert_eq!(cassette::LIGHT_SHARE, 0.77);
    assert_eq!(cassette::deep(reading), 0x4C1707);
    assert_eq!(
        cassette::deep(reading),
        palette::blend(reading.mark, 0x000000, 0.68)
    );
    assert_eq!(cassette::light(reading), 0xFBD5C9);
    assert_eq!(
        cassette::light(reading),
        palette::blend(reading.mark, 0xffffff, 0.77)
    );
    assert_eq!(cassette::BLACK, 0x000000);
    // The two reels' faces take the dye and the second ink.
    assert_eq!(cassette::reel_face(0, reading), reading.mark);
    assert_eq!(cassette::reel_face(1, reading), reading.contour);
    // The pale stock is the same whichever theme's words sit on it, while the
    // words answer each theme.
    let dark_reading = reading_of(0, ColorMode::Full, Tint::Theme, &dark);
    assert_eq!(dark_reading.ground, reading.ground);
    assert_eq!(dark_reading.mark, reading.mark);
    assert_ne!(dark_reading.text, reading.text);
    assert!(
        ratio(dark_reading.text, dark_reading.ground) >= palette::TEXT_CONTRAST,
        "the dark theme's words read on the pale stock"
    );
    assert!(luminance(dark_reading.ground) > 0.5);
}

/// The contrast floors one reading must clear on its pale plate: the words, the
/// dye and the second ink over the plate, the deep ink over the plate (the
/// window strip, the inner window, the hub discs and the folded outer disc),
/// the light ink over the deep ink (the rims, the unlit lamps and the folded
/// tab's face), the edge against both the plate and the page, the pale
/// polarity, and — in Mono — that every ink the dye derives is a neutral value.
///
/// The reel details take the Atlas's own inks over the faces (deep teeth and
/// hub, light rims, the `C` 3 bar, the `C` 2 hub rim): for a dark dye even
/// black is 2.88:1 on its own dye (dye 13) and for a bright one the light rim
/// is 2.85:1 (dye 00), so those pairs are the Atlas's and the readings carry
/// the plate's own floors.
fn check_reading(reading: Reading, mode: ColorMode, theme: &Theme, label: &str) {
    let deep = cassette::deep(reading);
    let light = cassette::light(reading);
    assert!(
        ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: text on the plate"
    );
    assert!(
        ratio(reading.muted, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: muted text on the plate"
    );
    // The first stripe, the lit lamp and the left reel's face stand in the dye;
    // the second stripe in the second ink: both over the stock.
    assert!(
        ratio(reading.mark, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: the dye ({:06x}) on the plate ({:.2})",
        reading.mark,
        ratio(reading.mark, reading.ground)
    );
    assert!(
        ratio(reading.contour, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: the second ink ({:06x}) on the plate ({:.2})",
        reading.contour,
        ratio(reading.contour, reading.ground)
    );
    // The window strip, the recess's inner window, the reels' outer discs and
    // the hub discs stand in the deep ink over the plate.
    assert!(
        ratio(deep, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: the deep ink ({deep:06x}) on the plate ({:.2})",
        ratio(deep, reading.ground)
    );
    // The rims, the unlit lamps and the folded tab's face stand in the light
    // ink over the deep ink, and the lit lamp's ink is held to the floor over
    // the deep strip it stands on.
    assert!(
        ratio(light, deep) >= palette::GRAPHIC_CONTRAST,
        "{label}: the light ink ({light:06x}) on the deep ink ({deep:06x}, {:.2})",
        ratio(light, deep)
    );
    let lit = cassette::lamp_lit(reading);
    assert!(
        ratio(lit, deep) >= palette::GRAPHIC_CONTRAST,
        "{label}: the lit lamp ({lit:06x}) on the deep strip ({deep:06x}, {:.2})",
        ratio(lit, deep)
    );
    assert_ne!(
        lit, light,
        "{label}: the lit lamp is its own ink, not the unlit lamps' light ink"
    );
    // The two reel inks are the dye and the second ink; an extreme custom tint
    // may collapse the whole ramp (as the Tinted white collapsing the stock
    // does), so distinctness is pinned in Full colour in `cassette_cases.rs`.
    assert_eq!(cassette::reel_face(0, reading), reading.mark);
    assert_eq!(cassette::reel_face(1, reading), reading.contour);
    let left = cassette::reel_face(0, reading);
    let right = cassette::reel_face(1, reading);
    // The plate's edge is the boundary between the pale plate and the page
    // behind it and answers both sides at the graphic floor in either theme.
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
    // The stock is pale in both themes.
    assert!(
        luminance(reading.ground) > 0.5,
        "{label}: the off-white stock on {:.3} luminance",
        luminance(reading.ground)
    );
    if mode != ColorMode::Monochrome {
        return;
    }
    // The theme's own text keeps its hue; every ink the dye derives is neutral.
    for colour in [
        reading.ground,
        reading.stock,
        reading.mark,
        reading.edge,
        reading.contour,
        deep,
        light,
        lit,
        left,
        right,
    ] {
        assert!(spread(colour) <= 1, "{label}: {colour:06x} carries a hue");
    }
}

#[test]
fn cassette_inks_hold_their_contrast_in_every_mode_on_both_themes() {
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
            // The extreme white tint collapses the shared model's pale stops to
            // white, so distinct dyes can share a painted colour there; the
            // distinctness proof in `cassette_cases.rs` excludes it, and every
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
                    check_reading(reading, mode, theme, &label);
                }
            }
        }
    }
}

#[test]
fn the_production_reading_keeps_cassette_on_its_pale_stock() {
    let config = crate::config::Config::default();
    let placement = placed(&cassette_identity("Sidebar rewrite"), Density::Expanded);
    let dye = placement
        .display
        .commit
        .art
        .inputs
        .expect("the fixture holds a dye")
        .dye;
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
                "{name} {mode:?}: the production reading is the forced pale stock"
            );
            let deep = cassette::deep(reading);
            let light = cassette::light(reading);
            assert!(
                ratio(deep, reading.ground) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the deep ink reads on the stock"
            );
            assert!(
                ratio(light, deep) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the light ink reads on the deep ink"
            );
            assert!(
                ratio(reading.mark, reading.ground) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the dye reads on the stock"
            );
            assert!(
                ratio(reading.contour, reading.ground) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the second ink reads on the stock"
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
