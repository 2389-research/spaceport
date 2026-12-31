// ABOUTME: Pins Rose Window's inks (PRD §39): the dark glass, the facet blends, the lead lines, the light ink and the deep ink.
// ABOUTME: Headless: the readings are the shared model's and the ratios are the real painted pairs.
use super::*;

use super::rosewindow::{TEXT_SIZE, placed, reading_of, rosewindow_identity};
use crate::identity::rosewindow;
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
fn the_deep_glass_and_inks_take_the_atlas_inks() {
    let dark = Theme::builtin("Default").expect("the default dark theme");
    let light = Theme::builtin("Catppuccin Latte").expect("the light theme");
    // Rose Window is forced dark in both themes: the Atlas `newInk` k = 13 is
    // in `[7,8,9,13]`, so `dark` is true whichever theme is on.
    for theme in [&dark, &light] {
        let wash = Wash::of(
            0,
            ColorMode::Full,
            Field::Deep,
            Tint::Theme,
            theme.primary(),
        )
        .expect("a dye");
        assert_eq!(wash.ground, palette::blend(0xED4816, 0x000000, 0.74));
        let reading = Reading::of(Some(wash), Field::Deep, theme);
        assert_eq!(reading.mark, 0xED4816);
        assert!(luminance(reading.ground) < 0.1, "{:06x}", reading.ground);
    }
    // The pinned fixture 01 in Full: dye #ED4816, the deep ink 68% toward black
    // and the light ink 77% toward white, both from the contrasted dye.
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &light);
    assert_eq!(reading.mark, 0xED4816);
    assert_eq!(rosewindow::DEEP_SHARE, 0.68);
    assert_eq!(rosewindow::LIGHT_SHARE, 0.77);
    assert_eq!(rosewindow::deep(reading), 0x4C1707);
    assert_eq!(
        rosewindow::deep(reading),
        palette::blend(reading.mark, 0x000000, 0.68)
    );
    assert_eq!(rosewindow::light(reading), 0xFBD5C9);
    assert_eq!(
        rosewindow::light(reading),
        palette::blend(reading.mark, 0xffffff, 0.77)
    );
    // The dark glass is the same whichever theme's words sit on it, while the
    // words answer each theme.
    let dark_reading = reading_of(0, ColorMode::Full, Tint::Theme, &dark);
    assert_eq!(dark_reading.ground, reading.ground);
    assert_eq!(dark_reading.mark, reading.mark);
    assert_ne!(dark_reading.text, reading.text);
    assert!(
        ratio(dark_reading.text, dark_reading.ground) >= palette::TEXT_CONTRAST,
        "the dark theme's words read on the glass"
    );
    assert!(luminance(dark_reading.ground) < 0.1);
}

/// The contrast floors one reading must clear on its dark glass: the words, the
/// dye and the second ink and the light ink over the ground, the facet blends
/// over the ground, the deep ink over the light ink (the spoke outline and the
/// boss on a light fill), the ground as the opaque lead line over every fill,
/// the edge against both the plate and the page, the deep polarity, and — in
/// Mono — that every ink the dye derives is a neutral value.
///
/// The detail pairs over the facet fills (the light ink over the dye, the deep
/// ink over the second ink) are the Atlas's own, as `device()` draws them.
fn check_reading(reading: Reading, mode: ColorMode, theme: &Theme, dark_page: bool, label: &str) {
    check_words(reading, label);
    check_fills(reading, label);
    check_edge(reading, theme, dark_page, label);
    // The plate is dark in both themes.
    assert!(
        luminance(reading.ground) < 0.1,
        "{label}: the deep glass on {:.3} luminance",
        luminance(reading.ground)
    );
    if mode == ColorMode::Monochrome {
        check_neutral(reading, label);
    }
}

/// The words, the dye, the companion ink and the light ink over the dark glass.
fn check_words(reading: Reading, label: &str) {
    let light = rosewindow::light(reading);
    let second = rosewindow::companion(reading);
    assert!(
        ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: text on the glass"
    );
    assert!(
        ratio(reading.muted, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: muted text on the glass"
    );
    // The dye fills the q = 0 triangles, the companion ink the q = 0 quads and
    // the light ink the q = 1 triangles, the rim and the spokes: all over the
    // dark glass.
    assert!(
        ratio(reading.mark, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: the dye ({:06x}) on the glass ({:.2})",
        reading.mark,
        ratio(reading.mark, reading.ground)
    );
    assert!(
        ratio(second, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: the companion ink ({second:06x}) on the glass ({:.2})",
        ratio(second, reading.ground)
    );
    assert!(
        ratio(light, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: the light ink ({light:06x}) on the glass ({:.2})",
        ratio(light, reading.ground)
    );
}

/// The facet fills, the lead lines over them and the deep ink's own outlines.
fn check_fills(reading: Reading, label: &str) {
    let second = rosewindow::companion(reading);
    let deep = rosewindow::deep(reading);
    let light = rosewindow::light(reading);
    // The q = 1 quads blend the dye and the companion ink across 0.13..0.97,
    // and the shade holds the floor over the glass at every share.
    for step in 0..=20 {
        let share = 0.13 + (0.97 - 0.13) * step as f32 / 20.;
        let shade = palette::blend(reading.mark, second, share);
        let held = spaceport_settings::contrast::ink_on_chrome(
            shade,
            [reading.ground; 3],
            palette::GRAPHIC_CONTRAST,
        );
        assert!(
            ratio(held, reading.ground) >= palette::GRAPHIC_CONTRAST,
            "{label}: the facet shade at {share:.2} ({held:06x}) on the glass ({:.2})",
            ratio(held, reading.ground)
        );
        // The opaque lead line is the glass itself and reads over the shade.
        assert!(
            ratio(reading.ground, held) >= palette::GRAPHIC_CONTRAST,
            "{label}: the lead line over the shade at {share:.2}"
        );
    }
    // The facets the plate actually draws take the held shades at every phase.
    for form in 0..5u8 {
        for facet in rosewindow::facets(form) {
            check_facet(facet, reading, label);
        }
    }
    // The lead lines are the plate's ground over every fill.
    assert!(
        ratio(reading.ground, reading.mark) >= palette::GRAPHIC_CONTRAST,
        "{label}: the lead lines over the dye"
    );
    assert!(
        ratio(reading.ground, light) >= palette::GRAPHIC_CONTRAST,
        "{label}: the lead lines over the light ink"
    );
    // The spoke outline and the boss stand in the deep ink over the light ink.
    // The boss also covers the q = 1 facets, and the disc's own fill is the
    // same deep ink, as the Atlas draws it: those detail pairs over the facet
    // fills stay as the sheet draws them.
    assert!(
        ratio(deep, light) >= palette::GRAPHIC_CONTRAST,
        "{label}: the deep ink ({deep:06x}) on the light ink ({light:06x}, {:.2})",
        ratio(deep, light)
    );
}

/// One facet at every turn of the clock: its fill, its highlight and the lead
/// line around them all hold the graphic floor over the glass.
fn check_facet(facet: rosewindow::Facet, reading: Reading, label: &str) {
    for step in 0..=6 {
        let phase = std::f32::consts::TAU * step as f32 / 6.;
        let (fill, tri) = rosewindow::facet_ink(facet, phase, reading);
        assert!(
            ratio(fill, reading.ground) >= palette::GRAPHIC_CONTRAST,
            "{label}: facet {} q {} at {phase:.2}: the fill on the glass",
            facet.j,
            facet.q
        );
        assert!(
            ratio(tri, reading.ground) >= palette::GRAPHIC_CONTRAST,
            "{label}: facet {} q {} at {phase:.2}: the highlight on the glass",
            facet.j,
            facet.q
        );
        assert!(
            ratio(reading.ground, fill) >= palette::GRAPHIC_CONTRAST,
            "{label}: facet {} q {}: the lead line over the fill",
            facet.j,
            facet.q
        );
    }
}

/// The plate's edge is the boundary between the dark glass and the page behind
/// it. A dark plate on a pale page cannot take one pole that clears both sides
/// (Orrery's exception), so the edge answers the page on a pale page and both
/// sides on a dark one.
fn check_edge(reading: Reading, theme: &Theme, dark_page: bool, label: &str) {
    assert!(
        ratio(reading.edge, reading.ground) >= palette::GRAPHIC_CONTRAST
            || ratio(reading.edge, theme.background) >= palette::GRAPHIC_CONTRAST,
        "{label}: the edge lines neither the glass nor the page"
    );
    if dark_page {
        assert!(
            ratio(reading.edge, reading.ground) >= palette::GRAPHIC_CONTRAST,
            "{label}: the edge on the glass ({:06x} on {:06x}, {:.2})",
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
    } else {
        // The glass itself carries the boundary with a pale page: its fill
        // clears the page at the graphic floor.
        assert!(
            ratio(reading.ground, theme.background) >= palette::GRAPHIC_CONTRAST
                || ratio(reading.edge, theme.background) >= palette::GRAPHIC_CONTRAST,
            "{label}: nothing separates the glass from a pale page"
        );
    }
}

/// In Mono the theme's own text keeps its hue; every ink the dye derives is a
/// neutral value.
fn check_neutral(reading: Reading, label: &str) {
    for colour in [
        reading.ground,
        reading.stock,
        reading.mark,
        reading.edge,
        reading.contour,
        rosewindow::companion(reading),
        rosewindow::deep(reading),
        rosewindow::light(reading),
    ] {
        assert!(spread(colour) <= 1, "{label}: {colour:06x} carries a hue");
    }
}

#[test]
fn rosewindow_inks_hold_their_contrast_in_every_mode_on_both_themes() {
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
            // The extreme tints collapse the shared model's stops, so distinct
            // dyes can share a painted colour there; the distinctness proof in
            // `rosewindow_cases.rs` excludes them, and every floor still holds.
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
                    check_reading(reading, mode, theme, dark_page, &label);
                }
            }
        }
    }
}

#[test]
fn the_production_reading_keeps_rosewindow_on_its_deep_glass() {
    let config = crate::config::Config::default();
    let placement = placed(&rosewindow_identity("Sidebar rewrite"), Density::Expanded);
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
                "{name} {mode:?}: the production reading is the forced deep glass"
            );
            assert!(
                ratio(reading.mark, reading.ground) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the dye reads on the glass"
            );
            assert!(
                ratio(rosewindow::light(reading), reading.ground) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the light ink reads on the glass"
            );
            assert!(
                luminance(reading.ground) < 0.5,
                "{name} {mode:?}: the light theme keeps its dark glass"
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
