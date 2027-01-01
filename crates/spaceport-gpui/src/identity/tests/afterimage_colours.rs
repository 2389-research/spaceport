// ABOUTME: Pins Afterimage's Atlas volumeInk k = 19 inks: the light study's paper, volume ink and contrast floors.
// ABOUTME: Headless: the readings are the shared model's and the ratios are the real painted pairs.
use super::*;

use super::afterimage::{TEXT_SIZE, afterimage_identity, hue_of, placed, reading_of};
use crate::identity::afterimage;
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
    // The Atlas `volumeInk` row for k = 19 is `#fcfaf4 #141418 #fc4a21
    // #3422e8 #fbed38` with dark = false: a light study in both themes.
    assert_eq!(afterimage::PAPER, 0xFCFAF4);
    assert!(luminance(afterimage::PAPER) > 0.5);
    assert_eq!(afterimage::STUDY_INK, 0x141418);
    assert_eq!(afterimage::PAPER_DYE_SHARE, 0.18);
    assert_eq!(afterimage::INK_DYE_SHARE, 0.11);
    assert_eq!(afterimage::MODE_STOCK_SHARE, 0.86);
    for theme in [&dark, &light] {
        let wash = Wash::of(
            0,
            ColorMode::Full,
            Field::Pale,
            Tint::Theme,
            theme.primary(),
        )
        .expect("a dye");
        let stocked = afterimage::stock(wash, ColorMode::Full);
        assert_eq!(
            stocked.ground,
            palette::blend(afterimage::PAPER, wash.mark, 0.18)
        );
        assert_eq!(stocked.ground, 0xF9DACC);
        assert_eq!(
            stocked.stock, stocked.ground,
            "the opaque pill is the same paper"
        );
        assert!(luminance(stocked.ground) > 0.5);
    }
    // In Mono and Tinted the paper is the mapped dye mixed 86% to white.
    for mode in [ColorMode::Monochrome, ColorMode::Tinted] {
        let wash = Wash::of(0, mode, Field::Pale, Tint::Theme, light.primary()).expect("a dye");
        let stocked = afterimage::stock(wash, mode);
        assert_eq!(stocked.ground, palette::blend(wash.mark, 0xffffff, 0.86));
    }
}

#[test]
fn the_inks_take_the_volume_ink_and_follow_the_colour_mode() {
    let dark = Theme::builtin("Default").expect("the default dark theme");
    let light = Theme::builtin("Catppuccin Latte").expect("the light theme");
    // The pinned fixture 01 in Full: dye #ED4816, the Atlas ink
    // mix(#141418, dye, .11) on the lightly dyed paper.
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &light);
    assert_eq!(reading.mark, 0xED4816);
    // AX-02's backing nudge lifts the paper until the dye and the text clear
    // their floors on it: the paper paints at 0xFAE0D4 in Full colour.
    assert_eq!(reading.ground, 0xFAE0D4);
    assert_eq!(afterimage::check_ink(reading, ColorMode::Full, 0), 0x2C1A18);
    assert_eq!(
        afterimage::check_ink(reading, ColorMode::Full, 0),
        palette::blend(afterimage::STUDY_INK, reading.mark, 0.11)
    );
    assert_ne!(
        afterimage::check_ink(reading, ColorMode::Full, 0),
        reading.ground
    );
    // Mono and Tinted map the fixed ink stop before mixing, so a monochrome
    // plate carries no hue and a tinted one keeps the tint's ramp.
    let hue = hue_of(Tint::Theme, &light);
    assert_eq!(
        afterimage::mode_stop(afterimage::STUDY_INK, ColorMode::Monochrome, hue),
        palette::neutral(afterimage::STUDY_INK)
    );
    assert_eq!(
        afterimage::mode_stop(afterimage::STUDY_INK, ColorMode::Tinted, hue),
        palette::tinted(afterimage::STUDY_INK, hue)
    );
    // k = 19 is not in the Atlas theme-nudge list [15, 16, 20, 24, 30], so the
    // paper and the check ink are the same whichever theme's words sit on it.
    let dark_reading = reading_of(0, ColorMode::Full, Tint::Theme, &dark);
    assert_eq!(dark_reading.ground, reading.ground);
    assert_eq!(dark_reading.mark, reading.mark);
    assert_eq!(
        afterimage::check_ink(dark_reading, ColorMode::Full, 0),
        afterimage::check_ink(reading, ColorMode::Full, 0)
    );
    assert_ne!(dark_reading.text, reading.text);
    assert!(
        ratio(dark_reading.text, dark_reading.ground) >= palette::TEXT_CONTRAST,
        "the dark theme's words read on the paper"
    );
    assert!(luminance(dark_reading.ground) > 0.5);
}

/// The contrast floors one reading must clear on its lightly dyed paper: the
/// words, the dye and the second ink over the paper, the Atlas check ink over
/// the paper, the edge against both the plate and the page, the pale polarity,
/// and — in Mono — that every ink the dye derives is a neutral value.
fn check_reading(reading: Reading, mode: ColorMode, theme: &Theme, hue: u32, label: &str) {
    let check = afterimage::check_ink(reading, mode, hue);
    assert!(
        ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: text on the paper"
    );
    assert!(
        ratio(reading.muted, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: muted text on the paper"
    );
    assert!(
        ratio(reading.mark, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: the dye ({:06x}) on the paper ({:.2})",
        reading.mark,
        ratio(reading.mark, reading.ground)
    );
    assert!(
        ratio(reading.contour, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: the second ink ({:06x}) on the paper ({:.2})",
        reading.contour,
        ratio(reading.contour, reading.ground)
    );
    // The dark checks stand in the Atlas ink over the lightly dyed paper, and
    // the pill is the same paper they stand against.
    assert!(
        ratio(check, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: the Atlas check ink ({check:06x}) on the paper ({:.2})",
        ratio(check, reading.ground)
    );
    assert_ne!(
        check, reading.ground,
        "{label}: the dark checks differ from the paper"
    );
    // The plate's edge is the boundary between the paper and the page behind
    // it and answers both sides at the graphic floor in either theme.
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
    // The paper is pale in both themes.
    assert!(
        luminance(reading.ground) > 0.5,
        "{label}: the lightly dyed paper on {:.3} luminance",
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
        check,
    ] {
        assert!(spread(colour) <= 1, "{label}: {colour:06x} carries a hue");
    }
}

#[test]
fn afterimage_inks_hold_their_contrast_in_every_mode_on_both_themes() {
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
            // distinctness proof in `afterimage_cases.rs` excludes it, and every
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
fn the_production_reading_keeps_afterimage_on_its_lightly_dyed_paper() {
    let config = crate::config::Config::default();
    let placement = placed(&afterimage_identity("Sidebar rewrite"), Density::Expanded);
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
                "{name} {mode:?}: the production reading is the lightly dyed paper"
            );
            assert!(
                ratio(afterimage::check_ink(reading, mode, hue), reading.ground)
                    >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the Atlas check ink reads on the paper"
            );
            assert!(
                ratio(reading.mark, reading.ground) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the dye reads on the paper"
            );
            assert!(
                ratio(reading.contour, reading.ground) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the second ink reads on the paper"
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
