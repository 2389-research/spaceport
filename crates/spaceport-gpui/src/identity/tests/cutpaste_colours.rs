// ABOUTME: Pins Cut & Paste's inks (Atlas volumeArt ix = 16, PRD §57): the light study stock, the volume-ink mixes and contrast floors.
// ABOUTME: Headless: the readings are the shared model's and the ratios are the real painted pairs.
use super::*;

use super::cutpaste::{TEXT_SIZE, cutpaste_identity, hue_of, placed, reading_of};
use crate::identity::cutpaste;
use display::Density;
use palette::{DYES, Field, Reading, Wash};
use spaceport_settings::contrast::{ink_on_chrome, luminance, ratio};
use spaceport_settings::{ColorMode, Theme, Tint};

/// The three channels of `colour`, for the neutral checks.
fn spread(colour: u32) -> u32 {
    let (red, green, blue) = (colour >> 16 & 255, colour >> 8 & 255, colour & 255);
    red.max(green).max(blue) - red.min(green).min(blue)
}

#[test]
fn the_study_palette_takes_the_volume_ink_mixes() {
    // The Atlas `volumeInk` for `k = 31`: `#eeeada` is a light stock
    // (`lum > .32`), so `dark` is false and the plate stands on its pale paper
    // in both themes. `k = 31` is not in the Atlas's nudge list
    // `[15, 16, 20, 24, 30]`, so no theme moves the paper.
    assert_eq!(cutpaste::STUDY_PAPER, 0xEEEADA);
    assert!(luminance(cutpaste::STUDY_PAPER) > 0.32);
    assert_eq!(cutpaste::STUDY_INK, 0x141414);
    assert_eq!(cutpaste::STUDY_A, 0xFFFF34);
    assert_eq!(cutpaste::STUDY_B, 0xFF4988);
    assert_eq!(cutpaste::STUDY_Y, 0x48FFBF);
    assert_eq!(cutpaste::PAPER_DYE_SHARE, 0.18);
    assert_eq!(cutpaste::INK_DYE_SHARE, 0.11);
    assert_eq!(cutpaste::SOFT_SHARE, 0.52);
    assert_eq!(cutpaste::A_SHARE, 0.14);
    assert_eq!(cutpaste::B_SHARE, 0.22);
    assert_eq!(cutpaste::Y_SHARE, 0.45);
    assert_eq!(cutpaste::MODE_STOCK_SHARE, 0.86);
    // Fixture 01's dye #ED4816 on the study's paper: #EECDB7, the same colour
    // whichever theme the window carries.
    assert_eq!(cutpaste::paper(0xED4816), 0xEECDB7);
    assert_eq!(
        cutpaste::paper(0xED4816),
        palette::blend(cutpaste::STUDY_PAPER, 0xED4816, 0.18)
    );
}

#[test]
fn the_stock_takes_the_study_paper_in_full_and_the_mapped_dye_in_mode() {
    let dark = Theme::builtin("Default").expect("the default dark theme");
    let light = Theme::builtin("Catppuccin Latte").expect("the light theme");
    for theme in [&dark, &light] {
        let wash = Wash::of(
            0,
            ColorMode::Full,
            Field::Pale,
            Tint::Theme,
            theme.primary(),
        )
        .expect("a dye");
        let stocked = cutpaste::stock(wash, ColorMode::Full, Field::Pale);
        assert_eq!(stocked.ground, cutpaste::paper(wash.mark));
        assert_eq!(
            stocked.stock, stocked.ground,
            "the plate carries no other stock"
        );
        assert!(luminance(stocked.ground) > 0.32);
    }
    // In Mono and Tinted the stock takes the mapped dye mixed 86% to white.
    for mode in [ColorMode::Monochrome, ColorMode::Tinted] {
        let wash = Wash::of(0, mode, Field::Pale, Tint::Theme, light.primary()).expect("a dye");
        let stocked = cutpaste::stock(wash, mode, Field::Pale);
        assert_eq!(stocked.ground, palette::blend(wash.mark, 0xffffff, 0.86));
        assert!(luminance(stocked.ground) > 0.32);
    }
}

#[test]
fn the_plate_stands_on_its_pale_study_in_both_themes() {
    let dark = Theme::builtin("Default").expect("the default dark theme");
    let light = Theme::builtin("Catppuccin Latte").expect("the light theme");
    let dark_reading = reading_of(0, ColorMode::Full, Tint::Theme, &dark);
    let light_reading = reading_of(0, ColorMode::Full, Tint::Theme, &light);
    for (name, reading) in [("dark", dark_reading), ("light", light_reading)] {
        assert!(
            luminance(reading.ground) > 0.32,
            "{name}: the plate stays pale ({:.3})",
            luminance(reading.ground)
        );
        assert!(
            ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
            "{name}: the words read on the pale stock"
        );
        assert!(
            ratio(reading.muted, reading.ground) >= palette::TEXT_CONTRAST,
            "{name}: the muted words read on the pale stock"
        );
    }
    assert_eq!(
        dark_reading.ground, light_reading.ground,
        "the Atlas nudges no theme's paper for k = 31"
    );
    assert_ne!(
        dark_reading.text, light_reading.text,
        "each theme's words answer its own theme"
    );
}

#[test]
fn the_fixture_inks_take_the_volume_mixes() {
    let dark = Theme::builtin("Default").expect("the default dark theme");
    // Fixture 01 in Full: dye #ED4816, the deep ink #2C1A14, the soft ink
    // #F6A78F, the accent #F0621A, the companion #F8928D.
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &dark);
    assert_eq!(reading.mark, 0xED4816);
    let ink = cutpaste::study_ink(reading, ColorMode::Full, 0);
    assert_eq!(ink, 0x2C1A14);
    assert_eq!(ink, palette::blend(cutpaste::STUDY_INK, 0xED4816, 0.11));
    let soft = cutpaste::soft(reading);
    assert_eq!(soft, 0xF6A78F);
    assert_eq!(soft, palette::blend(0xED4816, 0xffffff, 0.52));
    let accent = cutpaste::accent_ink(reading, ColorMode::Full, 0);
    assert_eq!(accent, 0xF0621A);
    assert_eq!(accent, palette::blend(0xED4816, cutpaste::STUDY_A, 0.14));
    let companion = cutpaste::companion_ink(reading, ColorMode::Full, 0);
    assert_eq!(companion, 0xF8928D);
    assert_eq!(companion, palette::blend(soft, cutpaste::STUDY_B, 0.22));
    let third = cutpaste::accent_y(reading, ColorMode::Full, 0);
    assert_eq!(
        third,
        palette::blend(reading.contour, cutpaste::STUDY_Y, 0.45)
    );
    // The held fills: the deep shapes and accent over the plate, the burst over
    // the paper and the band, and each word over the surface it stands on.
    let deep = cutpaste::deep_fill(reading, ColorMode::Full, 0);
    let held_accent = cutpaste::accent_fill(reading, ColorMode::Full, 0);
    let burst = cutpaste::burst_fill(reading, ColorMode::Full, 0);
    assert_eq!(
        deep,
        ink_on_chrome(ink, [reading.ground; 3], palette::GRAPHIC_CONTRAST)
    );
    assert_eq!(
        held_accent,
        ink_on_chrome(accent, [reading.ground; 3], palette::GRAPHIC_CONTRAST)
    );
    assert_eq!(
        burst,
        ink_on_chrome(ink, [reading.ground; 3], palette::GRAPHIC_CONTRAST)
    );
    assert_eq!(
        cutpaste::lights_on_deep(reading, ColorMode::Full, 0),
        ink_on_chrome(reading.ground, [deep; 3], palette::TEXT_CONTRAST)
    );
    assert_eq!(
        cutpaste::deep_on_paper(reading, ColorMode::Full, 0),
        ink_on_chrome(ink, [reading.ground; 3], palette::TEXT_CONTRAST)
    );
    assert_eq!(
        cutpaste::code_on_deep(reading, ColorMode::Full, 0),
        ink_on_chrome(reading.muted, [deep; 3], palette::TEXT_CONTRAST)
    );
    assert_eq!(
        cutpaste::ordinal_on_burst(reading, burst),
        ink_on_chrome(reading.ground, [burst; 3], palette::TEXT_CONTRAST)
    );
    assert_eq!(
        cutpaste::tab_reversal(reading, ColorMode::Full, 0),
        ink_on_chrome(reading.ground, [deep; 3], palette::GRAPHIC_CONTRAST)
    );
    assert!(
        ratio(deep, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "the deep shapes read on the paper"
    );
    assert!(
        ratio(held_accent, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "the band reads on the paper"
    );
    assert!(
        ratio(burst, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "the burst reads on the paper"
    );
}

/// The contrast floors one reading must clear on its light study plate: the
/// words, the deep shapes, the accent, the burst over the paper, each slip and
/// strip word over its own paper, the ordinal over the burst, the reversed tab
/// burst over the deep square, the edge against the plate or the page, the pale
/// polarity and — in Mono — that every ink the plate derives carries no hue.
fn check_reading(reading: Reading, mode: ColorMode, hue: u32, theme: &Theme, label: &str) {
    let deep = cutpaste::deep_fill(reading, mode, hue);
    let accent = cutpaste::accent_fill(reading, mode, hue);
    let burst = cutpaste::burst_fill(reading, mode, hue);
    let light_text = cutpaste::lights_on_deep(reading, mode, hue);
    let deep_text = cutpaste::deep_on_paper(reading, mode, hue);
    let ordinal = cutpaste::ordinal_on_burst(reading, burst);
    let tab_reverse = cutpaste::tab_reversal(reading, mode, hue);
    let code = cutpaste::code_on_deep(reading, mode, hue);
    assert!(
        ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: text on the plate"
    );
    assert!(
        ratio(reading.muted, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: muted text on the plate"
    );
    for (name, colour) in [("deep ink", deep), ("accent", accent)] {
        assert!(
            ratio(colour, reading.ground) >= palette::GRAPHIC_CONTRAST,
            "{label}: the {name} ({colour:06x}) on the plate ({:.2})",
            ratio(colour, reading.ground)
        );
    }
    assert!(
        ratio(burst, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: the burst on the plate"
    );
    assert!(
        ratio(light_text, deep) >= palette::TEXT_CONTRAST,
        "{label}: paper on a deep slip"
    );
    assert!(
        ratio(deep_text, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: deep ink on a paper slip"
    );
    assert!(
        ratio(light_text, deep) >= palette::TEXT_CONTRAST,
        "{label}: the project on the strip"
    );
    assert!(
        ratio(code, deep) >= palette::TEXT_CONTRAST,
        "{label}: the code on the strip"
    );
    assert!(
        ratio(ordinal, burst) >= palette::TEXT_CONTRAST,
        "{label}: the ordinal over the burst"
    );
    assert!(
        ratio(tab_reverse, deep) >= palette::GRAPHIC_CONTRAST,
        "{label}: the reversed tab burst"
    );
    // The plate is pale in both themes.
    assert!(
        luminance(reading.ground) > 0.32,
        "{label}: the study's paper stays pale ({:.3})",
        luminance(reading.ground)
    );
    let mut painted = vec![
        reading.ground,
        reading.stock,
        reading.mark,
        deep,
        accent,
        burst,
        light_text,
        deep_text,
        ordinal,
        tab_reverse,
    ];
    // The edge is the boundary between the pale plate and the page behind it.
    assert!(
        ratio(reading.edge, reading.ground) >= palette::GRAPHIC_CONTRAST
            || ratio(reading.edge, theme.background) >= palette::GRAPHIC_CONTRAST,
        "{label}: the edge lines neither the plate nor the page"
    );
    if mode != ColorMode::Monochrome {
        return;
    }
    // The theme's own text keeps its hue; every ink the plate derives is
    // neutral. The strip code starts from the theme's muted ink and is exempt.
    let _ = code;
    painted.push(reading.edge);
    for colour in painted {
        assert!(spread(colour) <= 1, "{label}: {colour:06x} carries a hue");
    }
}

#[test]
fn cutpaste_inks_hold_their_contrast_in_every_mode_on_both_themes() {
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
                let hue = hue_of(*tint, theme);
                for dye in 0..20u8 {
                    let reading = reading_of(dye, mode, *tint, theme);
                    let label = format!("{mode:?} {tint:?} dye {dye}");
                    check_reading(reading, mode, hue, theme, &label);
                }
            }
        }
    }
}

#[test]
fn the_production_reading_keeps_cutpaste_on_the_light_study() {
    let config = crate::config::Config::default();
    let placement = placed(&cutpaste_identity("Sidebar rewrite"), Density::Expanded);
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
                "{name} {mode:?}: the production reading follows the light study"
            );
            let hue = hue_of(Tint::Theme, &theme);
            let deep = cutpaste::deep_fill(reading, mode, hue);
            let accent = cutpaste::accent_fill(reading, mode, hue);
            let burst = cutpaste::burst_fill(reading, mode, hue);
            for (kind, colour) in [("deep", deep), ("accent", accent)] {
                assert!(
                    ratio(colour, reading.ground) >= palette::GRAPHIC_CONTRAST,
                    "{name} {mode:?}: the {kind} reads on the plate"
                );
            }
            assert!(
                ratio(burst, reading.ground) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the burst reads on the plate"
            );
            assert!(
                ratio(cutpaste::ordinal_on_burst(reading, burst), burst) >= palette::TEXT_CONTRAST,
                "{name} {mode:?}: the ordinal reads over the burst"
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
        // MT-02's opaque fallback leaves the theme's own plate too.
        let opaque = paint::Ink {
            opaque: true,
            ..ink
        };
        let fallback = paint::reading(&placement, &opaque);
        assert!(
            ratio(fallback.text, fallback.ground) >= palette::TEXT_CONTRAST,
            "{name}: the opaque fallback's words still read"
        );
    }
    // The production field is the light study, whichever density draws.
    let theme = Theme::builtin("Default").expect("the default theme");
    let wash = Wash::of(
        dye,
        ColorMode::Full,
        Field::Pale,
        Tint::Theme,
        theme.primary(),
    );
    assert!(wash.is_some(), "the fixture's dye is a drawn one");
    assert!(luminance(cutpaste::paper(DYES[usize::from(dye)])) > 0.32);
}
