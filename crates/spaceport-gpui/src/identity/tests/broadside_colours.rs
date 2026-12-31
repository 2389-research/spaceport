// ABOUTME: Pins Broadside's inks (PRD §43): the pale printed stock, the deep ink, the disc ink and the white wedge.
// ABOUTME: Headless: the readings are the shared model's and the ratios are the real painted pairs.
use super::*;

use super::broadside::{TEXT_SIZE, broadside_identity, placed, reading_of};
use crate::identity::broadside;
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
fn the_stock_and_inks_take_the_broadside_inks() {
    let dark = Theme::builtin("Default").expect("the default dark theme");
    let light = Theme::builtin("Catppuccin Latte").expect("the light theme");
    // Broadside is always pale in both themes: the printed sheet stands on the
    // #f9fbfc stock with 16% of the dye in Full colour, so the dark ink shards
    // read against it.
    for theme in [&dark, &light] {
        let wash = Wash::of(
            0,
            ColorMode::Full,
            Field::Pale,
            Tint::Theme,
            theme.primary(),
        )
        .expect("a dye");
        let stocked = broadside::stock(wash, ColorMode::Full);
        assert_eq!(broadside::STOCK, 0xF9FBFC);
        assert_eq!(broadside::STOCK_SHARE, 0.16);
        assert_eq!(
            stocked.ground,
            palette::blend(broadside::STOCK, wash.mark, 0.16)
        );
        assert_eq!(
            stocked.stock, stocked.ground,
            "the shard box carries no other stock"
        );
        assert!(luminance(stocked.ground) > 0.5);
    }
    // In Mono and Tinted the pale stock is the mapped dye mixed 86% to white.
    for mode in [ColorMode::Monochrome, ColorMode::Tinted] {
        let wash = Wash::of(0, mode, Field::Pale, Tint::Theme, light.primary()).expect("a dye");
        let stocked = broadside::stock(wash, mode);
        assert_eq!(broadside::MODE_STOCK_SHARE, 0.86);
        assert_eq!(stocked.ground, palette::blend(wash.mark, 0xffffff, 0.86));
    }
    // The pinned fixture 01 in Full: dye #ED4816, the dark ink 68% toward
    // black from the contrasted dye, the white wedge still white over the dye
    // and the ordinal held to the text floor inside the disc.
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &light);
    assert_eq!(reading.mark, 0xED4816);
    assert_eq!(broadside::DEEP_SHARE, 0.68);
    assert_eq!(broadside::deep(reading), 0x4C1707);
    assert_eq!(
        broadside::deep(reading),
        palette::blend(reading.mark, 0x000000, 0.68)
    );
    assert_eq!(broadside::wedge_ink(reading), broadside::WHITE);
    assert!(ratio(broadside::wedge_ink(reading), reading.mark) >= palette::GRAPHIC_CONTRAST);
    let disc = broadside::disc_ink(reading);
    assert!(
        ratio(disc, reading.mark) >= palette::TEXT_CONTRAST,
        "the ordinal's ink {disc:06x} on the disc ({:.2})",
        ratio(disc, reading.mark)
    );
    assert_ne!(disc, reading.mark);
    // The pale stock is the same whichever theme's words sit on it, while the
    // words answer each theme.
    let dark_reading = reading_of(0, ColorMode::Full, Tint::Theme, &dark);
    assert_eq!(dark_reading.ground, reading.ground);
    assert_eq!(dark_reading.mark, reading.mark);
    assert_ne!(dark_reading.text, reading.text);
    assert!(
        ratio(dark_reading.text, dark_reading.ground) >= palette::TEXT_CONTRAST,
        "the dark theme's words read on the printed stock"
    );
    assert!(luminance(dark_reading.ground) > 0.5);
}

/// The contrast floors one reading must clear on its pale printed plate: the
/// words, the dye, the second ink and the dark ink over the plate, the ordinal
/// over the dyed disc, the moving white wedge over the dyed diagonal, the edge
/// against both the plate and the page, the pale polarity, and — in Mono —
/// that every ink the dye derives is a neutral value.
fn check_reading(reading: Reading, mode: ColorMode, theme: &Theme, label: &str) {
    let deep = broadside::deep(reading);
    assert!(
        ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: text on the plate"
    );
    assert!(
        ratio(reading.muted, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: muted text on the plate"
    );
    // The disc and the main diagonal take the dye; the cross diagonal the
    // second ink; the shards the dark ink: all over the printed stock.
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
    assert!(
        ratio(deep, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: the dark ink ({deep:06x}) on the plate ({:.2})",
        ratio(deep, reading.ground)
    );
    // The ordinal is printed inside the dyed disc, and the separate white wedge
    // travels the dyed main diagonal.
    let disc = broadside::disc_ink(reading);
    assert!(
        ratio(disc, reading.mark) >= palette::TEXT_CONTRAST,
        "{label}: the ordinal ({disc:06x}) on the dyed disc ({:06x}, {:.2})",
        reading.mark,
        ratio(disc, reading.mark)
    );
    let wedge = broadside::wedge_ink(reading);
    assert!(
        ratio(wedge, reading.mark) >= palette::GRAPHIC_CONTRAST,
        "{label}: the white wedge ({wedge:06x}) on the dyed diagonal ({:06x}, {:.2})",
        reading.mark,
        ratio(wedge, reading.mark)
    );
    // The plate's edge is the boundary between the printed plate and the page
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
        disc,
        wedge,
    ] {
        assert!(spread(colour) <= 1, "{label}: {colour:06x} carries a hue");
    }
}

#[test]
fn broadside_inks_hold_their_contrast_in_every_mode_on_both_themes() {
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
            // white, so distinct dyes can share a painted colour there; every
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
fn the_production_reading_keeps_broadside_on_its_pale_stock() {
    let config = crate::config::Config::default();
    let placement = placed(&broadside_identity("Sidebar rewrite"), Density::Expanded);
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
            let deep = broadside::deep(reading);
            assert!(
                ratio(deep, reading.ground) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the dark ink reads on the stock"
            );
            assert!(
                ratio(broadside::disc_ink(reading), reading.mark) >= palette::TEXT_CONTRAST,
                "{name} {mode:?}: the ordinal reads inside the dyed disc"
            );
            assert!(
                ratio(broadside::wedge_ink(reading), reading.mark) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the white wedge reads on the dyed diagonal"
            );
            assert!(
                ratio(reading.mark, reading.ground) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the dye reads on the stock"
            );
            assert!(
                ratio(reading.contour, reading.ground) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the cross diagonal reads on the stock"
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
