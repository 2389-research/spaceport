// ABOUTME: Pins Ex Libris's inks (PRD §36): the book paper, the engraving, the surround and every mode's contrast.
// ABOUTME: Headless: the readings are the shared model's and the ratios are the real painted pairs.
use super::*;

use super::exlibris::{TEXT_SIZE, exlibris_identity, field, placed, reading_of};
use crate::identity::exlibris;
use display::Density;
use palette::{Field, Reading};
use spaceport_settings::contrast::{luminance, ratio};
use spaceport_settings::{ColorMode, Theme, Tint};

/// The three channels of `colour`, for the neutral checks.
fn spread(colour: u32) -> u32 {
    let (red, green, blue) = (colour >> 16 & 255, colour >> 8 & 255, colour & 255);
    red.max(green).max(blue) - red.min(green).min(blue)
}

#[test]
fn the_book_paper_and_engraving_take_the_atlas_inks() {
    let dark = Theme::builtin("Default").expect("the default dark theme");
    let light = Theme::builtin("Catppuccin Latte").expect("the light theme");
    assert_eq!(field(&dark), Field::Deep);
    assert_eq!(field(&light), Field::Pale);
    // The Atlas stock for this treatment: book paper #faf1db with 16% of the
    // dye in Full on the pale field; the shared 74% black ground on the deep
    // one.
    let wash = palette::Wash::of(
        0,
        ColorMode::Full,
        Field::Pale,
        Tint::Theme,
        light.primary(),
    )
    .expect("a dye");
    let stocked = exlibris::stock(wash, ColorMode::Full, Field::Pale);
    assert_eq!(exlibris::BOOK_PAPER, 0xFAF1DB);
    assert_eq!(exlibris::STOCK_SHARE, 0.16);
    assert_eq!(
        stocked.ground,
        palette::blend(exlibris::BOOK_PAPER, wash.mark, 0.16)
    );
    assert_eq!(
        stocked.stock, stocked.ground,
        "the seal box carries no other stock"
    );
    let deep_wash = palette::Wash::of(0, ColorMode::Full, Field::Deep, Tint::Theme, dark.primary())
        .expect("a dye");
    let deep = exlibris::stock(deep_wash, ColorMode::Full, Field::Deep);
    assert_eq!(deep.ground, palette::blend(0xED4816, 0x000000, 0.74));
    assert_eq!(deep.ground, 0x3E1306);
    // In Mono and Tinted the pale stock is the mapped dye mixed 86% to white.
    for mode in [ColorMode::Monochrome, ColorMode::Tinted] {
        let wash =
            palette::Wash::of(0, mode, Field::Pale, Tint::Theme, light.primary()).expect("a dye");
        let stocked = exlibris::stock(wash, mode, Field::Pale);
        assert_eq!(stocked.ground, palette::blend(wash.mark, 0xffffff, 0.86));
    }
    // The pinned fixture 01 in Full: dye #ED4816, the soft ink #F6A78F on the
    // deep plate and the contrasting ink #FEF4F0 over it.
    let deep_reading = reading_of(0, ColorMode::Full, Tint::Theme, &dark);
    assert_eq!(deep_reading.mark, 0xED4816);
    assert_eq!(deep_reading.ground, 0x3E1306);
    assert_eq!(exlibris::SOFT_SHARE, 0.52);
    assert_eq!(exlibris::soft(deep_reading), 0xF6A78F);
    assert_eq!(
        exlibris::engraving(deep_reading, Field::Deep),
        palette::blend(0xED4816, 0xffffff, 0.52)
    );
    assert_eq!(exlibris::PALE_SHARE, 0.87);
    assert_eq!(
        exlibris::surround_ink(deep_reading, Field::Deep),
        palette::blend(exlibris::soft(deep_reading), 0xffffff, 0.87)
    );
    assert_eq!(exlibris::surround_ink(deep_reading, Field::Deep), 0xFEF4F0);
    // On book paper the engraving ink is the reading's dye and the contrasting
    // ink is 84% of it toward black.
    let pale_reading = reading_of(0, ColorMode::Full, Tint::Theme, &light);
    assert_eq!(exlibris::DEEP_SHARE, 0.84);
    assert_eq!(
        exlibris::engraving(pale_reading, Field::Pale),
        pale_reading.mark
    );
    assert_eq!(
        exlibris::surround_ink(pale_reading, Field::Pale),
        palette::blend(pale_reading.mark, 0x000000, 0.84)
    );
    assert!(luminance(pale_reading.ground) > 0.5);
    // The hairline frame and the ellipses share the engraving ink and clear
    // the graphic floor over the paper.
    assert!(
        ratio(
            exlibris::engraving(pale_reading, Field::Pale),
            pale_reading.ground
        ) >= 3.
    );
    assert!(
        ratio(
            exlibris::surround_ink(pale_reading, Field::Pale),
            pale_reading.ground
        ) >= 3.
    );
}

/// The contrast floors one reading must clear on its plate: the words, the
/// engraving ink and the contrasting surround ink over the ground, the ground
/// knocked out of the dyed disc, the edge against both the plate and the page,
/// the paper's polarity, and — in Mono — that every ink the dye derives is a
/// neutral value.
fn check_reading(reading: Reading, mode: ColorMode, theme: &Theme, label: &str) {
    let field = field(theme);
    let engraving = exlibris::engraving(reading, field);
    let surround = exlibris::surround_ink(reading, field);
    assert!(
        ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: text on the plate"
    );
    assert!(
        ratio(reading.muted, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: muted text on the plate"
    );
    assert!(
        ratio(engraving, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: engraving ({engraving:06x}) on ground {:06x} ({:.2})",
        reading.ground,
        ratio(engraving, reading.ground)
    );
    assert!(
        ratio(surround, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: surround/rim ({surround:06x}) on ground {:06x} ({:.2})",
        reading.ground,
        ratio(surround, reading.ground)
    );
    // The rosette and the ring are the plate's ground knocked out of the dyed
    // disc: the opening clears the engraved disc.
    assert!(
        ratio(reading.ground, engraving) >= palette::GRAPHIC_CONTRAST,
        "{label}: the knocked-out rosette and ring"
    );
    // The plate's edge is the boundary between the plate and the page behind
    // it and answers both sides at the graphic floor.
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
    // The plate keeps the interface's polarity: book paper is light and the
    // deep ground dark, in every mode.
    match field {
        Field::Pale => assert!(
            luminance(reading.ground) > 0.5,
            "{label}: the book paper on {:.3} luminance",
            luminance(reading.ground)
        ),
        Field::Deep => assert!(
            luminance(reading.ground) < 0.1,
            "{label}: the deep ground on {:.3} luminance",
            luminance(reading.ground)
        ),
    }
    if mode != ColorMode::Monochrome {
        return;
    }
    // The theme's own text keeps its hue; every ink the dye derives is neutral.
    for colour in [
        reading.ground,
        reading.stock,
        reading.mark,
        engraving,
        surround,
        reading.edge,
    ] {
        assert!(spread(colour) <= 1, "{label}: {colour:06x} carries a hue");
    }
}

#[test]
fn exlibris_inks_hold_their_contrast_in_every_mode_on_both_themes() {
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
            // The extreme white tint collapses the shared model's pale stops
            // to white, so distinct dyes can share a painted colour there; the
            // distinctness proof in `exlibris_cases.rs` excludes it, and every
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
fn the_production_reading_keeps_exlibris_on_its_themes_polarity() {
    let config = crate::config::Config::default();
    let placement = placed(&exlibris_identity("Sidebar rewrite"), Density::Expanded);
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
                "{name} {mode:?}: the production reading is the theme's field"
            );
            let plate = field(&theme);
            assert!(
                ratio(exlibris::engraving(reading, plate), reading.ground)
                    >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the engraving reads on the plate"
            );
            assert!(
                ratio(exlibris::surround_ink(reading, plate), reading.ground)
                    >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the surround reads on the plate"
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
