// ABOUTME: Pins International's inks (PRD §42): the pale stock, the Atlas red, the dye block, reversed ink and bar.
// ABOUTME: Headless: the readings are the shared model's and the ratios are the real painted pairs.
use super::*;

use super::international::{TEXT_SIZE, hue_of, international_identity, placed, reading_of};
use crate::identity::international;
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
fn the_stock_takes_the_atlas_paper_and_the_dark_theme_nudge() {
    let dark = Theme::builtin("Default").expect("the default dark theme");
    let light = Theme::builtin("Catppuccin Latte").expect("the light theme");
    // International is forced pale in both themes: the Atlas `volumeInk` for
    // k = 16 sets `dark = lum(#faf9f1) < .32`, false whichever theme is on,
    // and nudges the paper 6.2% toward black on the dark theme because 16 is
    // in `[15,16,20,24,30]`.
    assert_eq!(international::PAPER, 0xFAF9F1);
    assert_eq!(international::PAPER_SHARE, 0.18);
    assert_eq!(international::THEME_NUDGE, 0.062);
    for theme in [&dark, &light] {
        let wash = Wash::of(
            0,
            ColorMode::Full,
            Field::Pale,
            Tint::Theme,
            theme.primary(),
        )
        .expect("a dye");
        let light_stock = international::stock(wash, ColorMode::Full, false);
        let dark_stock = international::stock(wash, ColorMode::Full, true);
        assert_eq!(
            light_stock.ground,
            palette::blend(international::PAPER, wash.mark, 0.18)
        );
        assert_eq!(
            dark_stock.ground,
            palette::blend(light_stock.ground, 0x000000, 0.062)
        );
        assert_eq!(
            light_stock.stock, light_stock.ground,
            "the folded tab carries no other stock"
        );
        let is_dark = crate::caption::dark(theme);
        let stocked = international::stock(wash, ColorMode::Full, is_dark);
        assert_eq!(
            stocked.ground,
            if is_dark {
                dark_stock.ground
            } else {
                light_stock.ground
            }
        );
        assert!(luminance(stocked.ground) > 0.5);
    }
    // In Mono and Tinted the pale stock is the mapped dye mixed 86% to white,
    // then the dark theme's 6.2% nudge.
    for mode in [ColorMode::Monochrome, ColorMode::Tinted] {
        let wash = Wash::of(0, mode, Field::Pale, Tint::Theme, light.primary()).expect("a dye");
        let stocked = international::stock(wash, mode, false);
        assert_eq!(international::MODE_STOCK_SHARE, 0.86);
        assert_eq!(stocked.ground, palette::blend(wash.mark, 0xffffff, 0.86));
        let dark_stocked = international::stock(wash, mode, true);
        assert_eq!(
            dark_stocked.ground,
            palette::blend(stocked.ground, 0x000000, 0.062)
        );
    }
}

#[test]
fn the_inks_take_the_atlas_tokens_and_reverse_by_luminance() {
    let dark = Theme::builtin("Default").expect("the default dark theme");
    let light = Theme::builtin("Catppuccin Latte").expect("the light theme");
    // The pinned fixture 01 in Full: dye #ED4816, the Atlas `ink`
    // `mix(#111111, dye, .11)` and the block base `mix(dye, #e83621, .14)`.
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &light);
    assert_eq!(reading.mark, 0xED4816);
    assert_eq!(international::INK, 0x111111);
    assert_eq!(international::INK_SHARE, 0.11);
    assert_eq!(
        international::ink(reading),
        palette::blend(0x111111, reading.mark, 0.11)
    );
    assert_eq!(international::ink(reading), 0x291712);
    assert_eq!(international::ACCENT, 0xE83621);
    assert_eq!(international::ACCENT_SHARE, 0.14);
    let hue = hue_of(Tint::Theme, &light);
    assert_eq!(
        international::block_base(reading, ColorMode::Full, hue),
        palette::blend(reading.mark, 0xE83621, 0.14)
    );
    assert_eq!(
        international::block_base(reading, ColorMode::Full, hue),
        0xEC4518
    );
    // The pale stock is the same whichever theme's words sit on it, while the
    // words answer each theme.
    let dark_reading = reading_of(0, ColorMode::Full, Tint::Theme, &dark);
    assert_eq!(dark_reading.mark, reading.mark);
    assert_ne!(dark_reading.text, reading.text);
    assert!(
        ratio(dark_reading.text, dark_reading.ground) >= palette::TEXT_CONTRAST,
        "the dark theme's words read on the pale stock"
    );
    assert!(luminance(dark_reading.ground) > 0.5);
    // The reversed ink polarity is the Atlas `safe`: #121317 above .32 and
    // #ffffff at or below it.
    assert_eq!(international::DARK_INK, 0x121317);
    assert_eq!(international::SAFE_LIGHT_ABOVE, 0.32);
    for (backing, want) in [
        (0x000000u32, 0xffffffu32),
        (0xffffffu32, 0x121317u32),
        (0x808080u32, 0xffffffu32),
        (0xC0C0C0u32, 0x121317u32),
    ] {
        assert_eq!(international::reversed_ink(backing), want, "{backing:06x}");
    }
}

/// The contrast floors one reading must clear on its forced-pale plate: the
/// words, the tab's Atlas ink, the dye block off the stock, the reversed
/// ordinal and rules matrix on the block, the registration bar and its
/// knockout, the edge against both the plate and the page, the pale polarity,
/// and — in Mono — that every ink the dye derives is a neutral value.
fn check_reading(reading: Reading, mode: ColorMode, theme: &Theme, hue: u32, label: &str) {
    let ink = international::ink(reading);
    let base = international::block_base(reading, mode, hue);
    let block = international::block(reading, mode, hue);
    assert!(
        ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: text on the plate"
    );
    assert!(
        ratio(reading.muted, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: muted text on the plate"
    );
    // The folded tab's rules take the Atlas ink over the stock.
    assert!(
        ratio(ink, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: the tab matrix ink ({ink:06x}) on the plate ({:.2})",
        ratio(ink, reading.ground)
    );
    // The dye block stands off the stock at the graphic floor.
    assert!(
        ratio(block.face, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: the dye block ({:06x}) on the plate ({:06x}, {:.2})",
        block.face,
        reading.ground,
        ratio(block.face, reading.ground)
    );
    // The reversed ordinal and the rules matrix on the block hold the text
    // floor (PRD §42: "Darken the block before setting its reversed type").
    assert!(
        ratio(block.ink, block.face) >= palette::TEXT_CONTRAST,
        "{label}: the reversed type ({:06x}) on the block ({:06x}, {:.2})",
        block.ink,
        block.face,
        ratio(block.ink, block.face)
    );
    // The registration bar is the plate's text ink and the narrow knockout is
    // the plate's own stock: both clear the graphic floor, and the bar clears
    // the text floor too.
    assert!(
        ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: the registration bar on the stock"
    );
    assert!(
        ratio(reading.ground, reading.text) >= palette::GRAPHIC_CONTRAST,
        "{label}: the knockout through the registration bar"
    );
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
        ink,
        base,
        block.face,
        block.ink,
    ] {
        assert!(spread(colour) <= 1, "{label}: {colour:06x} carries a hue");
    }
}

#[test]
fn international_inks_hold_their_contrast_in_every_mode_on_both_themes() {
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
            // distinctness proof in `international_cases.rs` excludes it, and
            // every floor still holds.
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
                let hue = hue_of(*tint, theme);
                for dye in 0..20u8 {
                    let reading = reading_of(dye, mode, *tint, theme);
                    let label = format!("{mode:?} {tint:?} dye {dye}");
                    check_reading(reading, mode, theme, hue, &label);
                }
            }
        }
    }
}

#[test]
fn the_production_reading_keeps_international_on_its_pale_stock() {
    let config = crate::config::Config::default();
    let placement = placed(
        &international_identity("Sidebar rewrite"),
        Density::Expanded,
    );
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
                "{name} {mode:?}: the production reading is the forced pale stock"
            );
            let block = international::block(reading, mode, hue);
            assert!(
                ratio(block.face, reading.ground) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the dye block reads on the stock"
            );
            assert!(
                ratio(block.ink, block.face) >= palette::TEXT_CONTRAST,
                "{name} {mode:?}: the reversed ordinal reads on the block"
            );
            assert!(
                ratio(international::ink(reading), reading.ground) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the tab rules read on the stock"
            );
            assert!(
                ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
                "{name} {mode:?}: the registration bar reads on the stock"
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
