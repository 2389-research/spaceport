// ABOUTME: Pins Contact Sheet's inks (PRD §48): the dark film stock, the volume-ink mixes, grain alpha and contrast floors.
// ABOUTME: Headless: the readings are the shared model's and the ratios are the real painted pairs.
use super::*;

use super::contactsheet::{TEXT_SIZE, contactsheet_identity, placed, reading_of};
use crate::identity::contactsheet;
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
fn the_film_stock_takes_the_atlas_volume_ink() {
    let dark = Theme::builtin("Default").expect("the default dark theme");
    let light = Theme::builtin("Catppuccin Latte").expect("the light theme");
    // Contact Sheet is forced dark in both themes: the Atlas volume stock
    // #211e20 has luminance below .32 (`volumeInk`, dark true).
    assert_eq!(contactsheet::STUDY_PAPER, 0x211E20);
    assert!(luminance(contactsheet::STUDY_PAPER) < 0.32);
    assert_eq!(contactsheet::STUDY_INK, 0xF5ECD4);
    assert_eq!(contactsheet::STUDY_A, 0xFF922E);
    assert_eq!(contactsheet::STUDY_B, 0x89BBF1);
    assert_eq!(contactsheet::STUDY_Y, 0xEBD6A1);
    assert_eq!(contactsheet::PAPER_DYE_SHARE, 0.28);
    assert_eq!(contactsheet::MODE_STOCK_SHARE, 0.86);
    for theme in [&dark, &light] {
        let wash = Wash::of(
            0,
            ColorMode::Full,
            Field::Deep,
            Tint::Theme,
            theme.primary(),
        )
        .expect("a dye");
        let stocked = contactsheet::stock(wash, ColorMode::Full);
        assert_eq!(
            stocked.ground,
            palette::blend(contactsheet::STUDY_PAPER, wash.mark, 0.28)
        );
        assert_eq!(
            stocked.stock, stocked.ground,
            "the film plate carries no other stock"
        );
        assert!(luminance(stocked.ground) < 0.32);
    }
    // The Atlas theme nudge excludes k = 22, so the stock is the same on both
    // themes.
    let dark_reading = reading_of(0, ColorMode::Full, Tint::Theme, &dark);
    let light_reading = reading_of(0, ColorMode::Full, Tint::Theme, &light);
    assert_eq!(dark_reading.ground, light_reading.ground);
    assert!(
        ratio(dark_reading.text, dark_reading.ground) >= palette::TEXT_CONTRAST,
        "the dark theme's words read on the dark stock"
    );
    assert!(
        ratio(light_reading.text, light_reading.ground) >= palette::TEXT_CONTRAST,
        "the light theme's words read on the dark stock"
    );
    // In Mono and Tinted the film stock is the mapped dye mixed 86% to black.
    for mode in [ColorMode::Monochrome, ColorMode::Tinted] {
        let wash = Wash::of(0, mode, Field::Deep, Tint::Theme, light.primary()).expect("a dye");
        let stocked = contactsheet::stock(wash, mode);
        assert_eq!(stocked.ground, palette::blend(wash.mark, 0x000000, 0.86));
        assert!(luminance(stocked.ground) < 0.32);
    }
}

#[test]
fn the_fixture_inks_take_the_volume_mixes() {
    let light = Theme::builtin("Catppuccin Latte").expect("the light theme");
    // The pinned fixture 01 in Full: dye #ED4816, the film stock #5A2A1D and
    // the ink #F4DABF.
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &light);
    assert_eq!(reading.mark, 0xED4816);
    assert_eq!(contactsheet::paper(0xED4816), 0x5A2A1D);
    assert_eq!(contactsheet::ink(0xED4816, ColorMode::Full, 0), 0xF4DABF);
    assert_eq!(contactsheet::deep(reading), reading.ground);
    assert_eq!(contactsheet::light(reading, ColorMode::Full, 0), 0xF4DABF);
    // The volume ink mixes: soft 52% to white, the warm accent 14% into it,
    // the blue companion 22% into the dye, the third ink 45% into the second
    // ink, and the terrain bands 36/56/76% from the companion to the deep ink.
    assert_eq!(contactsheet::SOFT_SHARE, 0.52);
    assert_eq!(contactsheet::ACCENT_SHARE, 0.14);
    assert_eq!(contactsheet::COMPANION_SHARE, 0.22);
    assert_eq!(contactsheet::THIRD_SHARE, 0.45);
    let soft = palette::blend(reading.mark, 0xffffff, 0.52);
    assert_eq!(soft, 0xF6A78F);
    assert_eq!(contactsheet::soft(reading), soft);
    assert_eq!(
        contactsheet::accent_ink(reading, ColorMode::Full, 0),
        0xF7A481
    );
    assert_eq!(
        contactsheet::accent_ink(reading, ColorMode::Full, 0),
        palette::blend(soft, contactsheet::STUDY_A, 0.14)
    );
    assert_eq!(
        contactsheet::companion_ink(reading, ColorMode::Full, 0),
        0xD76146
    );
    assert_eq!(
        contactsheet::companion_ink(reading, ColorMode::Full, 0),
        palette::blend(reading.mark, contactsheet::STUDY_B, 0.22)
    );
    assert_eq!(
        contactsheet::third_ink(reading, ColorMode::Full, 0),
        palette::blend(reading.contour, contactsheet::STUDY_Y, 0.45)
    );
    for band in 0..contactsheet::TERRAIN_BANDS {
        assert_eq!(
            contactsheet::terrain_ink(reading, band, ColorMode::Full, 0),
            palette::blend(
                contactsheet::companion_ink(reading, ColorMode::Full, 0),
                contactsheet::deep(reading),
                contactsheet::terrain_share(band)
            )
        );
    }
}

#[test]
fn the_grain_takes_the_two_translucent_inks() {
    // Atlas `L+'48'` and `D+'44'`: the light ink at alpha 0x48 and the deep
    // ink at alpha 0x44, deliberately below opaque.
    assert_eq!(contactsheet::GRAIN_LIGHT_ALPHA, 0x48);
    assert_eq!(contactsheet::GRAIN_DEEP_ALPHA, 0x44);
    let reading = reading_of(
        0,
        ColorMode::Full,
        Tint::Theme,
        &Theme::builtin("Default").expect("the default theme"),
    );
    let full_light = contactsheet::light(reading, ColorMode::Full, 0);
    let light = (full_light << 8) | contactsheet::GRAIN_LIGHT_ALPHA;
    let deep = (contactsheet::deep(reading) << 8) | contactsheet::GRAIN_DEEP_ALPHA;
    assert_eq!(light & 0xff, 0x48);
    assert_eq!(deep & 0xff, 0x44);
    assert_ne!(light, deep);
    assert!(full_light != contactsheet::deep(reading));
    // Fixture 01's particle stream uses both inks.
    let particles = contactsheet::grain(2_390_451_419);
    assert!(particles.iter().any(|particle| particle.light));
    assert!(particles.iter().any(|particle| !particle.light));
}

/// The contrast floors one reading must clear on its dark film plate: the
/// words, the ink over the stock and the edge against the plate (and the page,
/// where one pole can clear both), the dark polarity, and — in Mono — that the
/// shared model's stops carry no hue.
fn check_reading(
    reading: Reading,
    mode: ColorMode,
    hue: u32,
    theme: &Theme,
    dark_page: bool,
    label: &str,
) {
    let light = contactsheet::light(reading, mode, hue);
    assert!(
        ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: text on the film plate"
    );
    assert!(
        ratio(reading.muted, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: muted text on the film plate"
    );
    assert!(
        ratio(reading.text, contactsheet::deep(reading)) >= palette::TEXT_CONTRAST,
        "{label}: text on the painted stock ({:06x} on {:06x}, {:.2})",
        reading.text,
        contactsheet::deep(reading),
        ratio(reading.text, contactsheet::deep(reading))
    );
    assert!(
        ratio(reading.muted, contactsheet::deep(reading)) >= palette::TEXT_CONTRAST,
        "{label}: muted text on the painted stock ({:.2})",
        ratio(reading.muted, contactsheet::deep(reading))
    );
    assert!(
        ratio(light, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: the light ink ({:06x}) on the film plate ({:.2})",
        light,
        ratio(light, reading.ground)
    );
    // The edge is the boundary between the dark plate and the page behind it.
    // A dark plate on a pale page cannot take one pole that clears both sides
    // (Waterfall's and Rose Window's exception), so the edge answers the page
    // on a pale page and both sides on a dark one.
    assert!(
        ratio(reading.edge, reading.ground) >= palette::GRAPHIC_CONTRAST
            || ratio(reading.edge, theme.background) >= palette::GRAPHIC_CONTRAST,
        "{label}: the edge lines neither the plate nor the page"
    );
    if dark_page {
        assert!(
            ratio(reading.edge, reading.ground) >= palette::GRAPHIC_CONTRAST,
            "{label}: the edge on the plate ({:.2})",
            ratio(reading.edge, reading.ground)
        );
        assert!(
            ratio(reading.edge, theme.background) >= palette::GRAPHIC_CONTRAST,
            "{label}: the edge on the page ({:.2})",
            ratio(reading.edge, theme.background)
        );
    } else {
        assert!(
            ratio(reading.ground, theme.background) >= palette::GRAPHIC_CONTRAST
                || ratio(reading.edge, theme.background) >= palette::GRAPHIC_CONTRAST,
            "{label}: nothing separates the plate from a pale page"
        );
    }
    assert!(
        luminance(reading.ground) < 0.32,
        "{label}: the dark film plate on {:.3} luminance",
        luminance(reading.ground)
    );
    assert!(
        luminance(light) > luminance(contactsheet::deep(reading)),
        "{label}: the light ink is lighter than the deep ink"
    );
    if mode != ColorMode::Monochrome {
        return;
    }
    for colour in [
        reading.ground,
        reading.stock,
        reading.mark,
        reading.edge,
        reading.contour,
        light,
        contactsheet::accent_ink(reading, mode, hue),
        contactsheet::companion_ink(reading, mode, hue),
        contactsheet::terrain_ink(reading, 0, mode, hue),
    ] {
        assert!(spread(colour) <= 1, "{label}: {colour:06x} carries a hue");
    }
}

#[test]
fn contactsheet_inks_hold_their_contrast_in_every_mode_on_both_themes() {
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
        let dark_page = crate::caption::dark(theme);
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
                    let label = format!("{mode:?} {tint:?} dye {dye} dark_page={dark_page}");
                    let hue = contactsheet::hue(*tint, theme);
                    check_reading(reading, mode, hue, theme, dark_page, &label);
                }
            }
        }
    }
}

#[test]
fn the_production_reading_uses_the_dark_film_field() {
    let config = crate::config::Config::default();
    let placement = placed(&contactsheet_identity("Sidebar rewrite"), Density::Expanded);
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
                "{name} {mode:?}: the production reading follows the dark film field"
            );
            assert!(
                luminance(reading.ground) < 0.32,
                "{name} {mode:?}: the plate keeps its dark film stock"
            );
            assert!(
                ratio(
                    contactsheet::light(reading, mode, contactsheet::hue(Tint::Theme, &theme)),
                    reading.ground
                ) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the ink reads on the film plate"
            );
        }
    }
}
