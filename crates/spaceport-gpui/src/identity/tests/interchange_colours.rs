// ABOUTME: Pins Interchange's inks (Atlas volumeArt ix = 5, PRD §46): the dark study stock, the volume-ink mixes and contrast floors.
// ABOUTME: Headless: the readings are the shared model's and the ratios are the real painted pairs.
use super::*;

use super::interchange::{TEXT_SIZE, interchange_identity, placed, reading_of};
use crate::identity::interchange;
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
fn the_study_palette_takes_the_volume_ink_mixes() {
    // The Atlas `volumeInk` for `k = 20`: `#101a29` is a dark stock
    // (`lum < .32`), so `dark` is true and the plate stands on its dark paper in
    // both themes, nudged 6.2% toward white on a dark interface theme.
    assert_eq!(interchange::STUDY_PAPER, 0x101A29);
    assert!(luminance(interchange::STUDY_PAPER) < 0.32);
    assert_eq!(interchange::STUDY_INK, 0xF4F7F3);
    assert_eq!(interchange::STUDY_A, 0xFFB81C);
    assert_eq!(interchange::STUDY_B, 0x53E0FF);
    assert_eq!(interchange::STUDY_Y, 0xF45445);
    assert_eq!(interchange::PAPER_DYE_SHARE, 0.28);
    assert_eq!(interchange::INK_DYE_SHARE, 0.11);
    assert_eq!(interchange::SOFT_SHARE, 0.52);
    assert_eq!(interchange::A_SHARE, 0.14);
    assert_eq!(interchange::B_SHARE, 0.22);
    assert_eq!(interchange::Y_SHARE, 0.45);
    assert_eq!(interchange::THEME_NUDGE, 0.062);
    assert_eq!(interchange::MODE_STOCK_SHARE, 0.86);
    // Fixture 01's dye #ED4816 on the study's paper: #593432 on a dark theme and
    // #4E2724 on a light one.
    assert_eq!(interchange::paper(0xED4816, true), 0x593432);
    assert_eq!(interchange::paper(0xED4816, false), 0x4E2724);
    assert_eq!(
        interchange::paper(0xED4816, true),
        palette::blend(
            palette::blend(interchange::STUDY_PAPER, 0xED4816, 0.28),
            0xffffff,
            0.062
        )
    );
    assert_eq!(
        interchange::paper(0xED4816, false),
        palette::blend(interchange::STUDY_PAPER, 0xED4816, 0.28)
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
            Field::Deep,
            Tint::Theme,
            theme.primary(),
        )
        .expect("a dye");
        let stocked = interchange::stock(wash, ColorMode::Full, crate::caption::dark(theme));
        assert_eq!(
            stocked.ground,
            interchange::paper(wash.mark, crate::caption::dark(theme))
        );
        assert_eq!(
            stocked.stock, stocked.ground,
            "the plate carries no other stock"
        );
        assert!(luminance(stocked.ground) < 0.32);
    }
    // In Mono and Tinted the stock takes the mapped dye mixed 86% to black.
    for mode in [ColorMode::Monochrome, ColorMode::Tinted] {
        let wash = Wash::of(0, mode, Field::Deep, Tint::Theme, light.primary()).expect("a dye");
        let stocked = interchange::stock(wash, mode, true);
        assert_eq!(stocked.ground, palette::blend(wash.mark, 0x000000, 0.86));
        assert!(luminance(stocked.ground) < 0.32);
    }
}

#[test]
fn the_plate_stands_on_its_dark_study_in_both_themes() {
    let dark = Theme::builtin("Default").expect("the default dark theme");
    let light = Theme::builtin("Catppuccin Latte").expect("the light theme");
    // The two themes answer the Atlas's 6.2% paper nudge, not a polarity flip:
    // both grounds stay dark and each theme's words read over them.
    let dark_reading = reading_of(0, ColorMode::Full, Tint::Theme, &dark);
    let light_reading = reading_of(0, ColorMode::Full, Tint::Theme, &light);
    for (name, reading) in [("dark", dark_reading), ("light", light_reading)] {
        assert!(
            luminance(reading.ground) < 0.32,
            "{name}: the plate stays dark ({:.3})",
            luminance(reading.ground)
        );
        assert!(
            ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
            "{name}: the words read on the dark stock"
        );
        assert!(
            ratio(reading.muted, reading.ground) >= palette::TEXT_CONTRAST,
            "{name}: the muted words read on the dark stock"
        );
    }
    assert_ne!(
        dark_reading.ground, light_reading.ground,
        "the dark theme nudges the study's paper toward white"
    );
    assert_ne!(
        dark_reading.text, light_reading.text,
        "each theme's words answer its own theme"
    );
}

#[test]
fn the_fixture_inks_take_the_volume_mixes() {
    let dark = Theme::builtin("Default").expect("the default dark theme");
    // The pinned fixture 01 in Full: dye #ED4816, the light ink #F3E4DB, the
    // soft ink #F6A78F, the accent #F7A97F, the third ink over the reading's
    // contour and the companion #CB6949.
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &dark);
    assert_eq!(reading.mark, 0xED4816);
    let ink = interchange::light_ink(reading, ColorMode::Full, 0);
    assert_eq!(ink, 0xF3E4DB);
    assert_eq!(ink, palette::blend(interchange::STUDY_INK, 0xED4816, 0.11));
    let soft = interchange::soft(reading);
    assert_eq!(soft, 0xF6A78F);
    assert_eq!(soft, palette::blend(0xED4816, 0xffffff, 0.52));
    let accent = interchange::accent_ink(reading, ColorMode::Full, 0);
    assert_eq!(accent, 0xF7A97F);
    assert_eq!(accent, palette::blend(soft, interchange::STUDY_A, 0.14));
    let marker = interchange::marker_ink(reading, ColorMode::Full, 0);
    assert_eq!(
        marker,
        palette::blend(reading.contour, interchange::STUDY_Y, 0.45)
    );
    let companion = interchange::companion_ink(reading, ColorMode::Full, 0);
    assert_eq!(companion, 0xCB6949);
    assert_eq!(
        companion,
        palette::blend(0xED4816, interchange::STUDY_B, 0.22)
    );
    // The deep ink is the reading's ground and the light ink is the study's.
    assert_eq!(interchange::deep(reading), reading.ground);
    assert_eq!(interchange::stop_fill(reading, ColorMode::Full, 0), ink);
    assert_eq!(
        interchange::route_stroke(reading, ColorMode::Full, 0),
        accent
    );
    assert!(
        ratio(
            interchange::marker_fill(reading, ColorMode::Full, 0),
            reading.ground
        ) >= palette::GRAPHIC_CONTRAST
    );
}

#[test]
fn the_arrow_and_the_ordinal_take_the_atlas_thresholds() {
    let dark = Theme::builtin("Default").expect("the default dark theme");
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &dark);
    let ink = interchange::light_ink(reading, ColorMode::Full, 0);
    // A bright accent takes the deep paper for the arrow and the accent itself
    // for the ordinal (Atlas `lum(A) > .34 ? D : L` and `lum(A) < .36 ? L : A`).
    let bright = interchange::accent_ink(reading, ColorMode::Full, 0);
    assert!(luminance(bright) > interchange::ARROW_LUM);
    assert!(luminance(bright) > interchange::ORDINAL_LUM);
    assert_eq!(
        interchange::arrow_ink(reading, ColorMode::Full, 0, bright),
        reading.ground
    );
    assert_eq!(
        interchange::ordinal_ink(reading, ColorMode::Full, 0, bright),
        bright
    );
    // A dark accent flips both thresholds to the light ink, held to their
    // floors.
    let dim = 0x202020;
    assert!(luminance(dim) <= interchange::ARROW_LUM);
    assert!(luminance(dim) < interchange::ORDINAL_LUM);
    assert_eq!(
        interchange::arrow_ink(reading, ColorMode::Full, 0, dim),
        ink
    );
    assert_eq!(
        interchange::ordinal_ink(reading, ColorMode::Full, 0, dim),
        ink
    );
    assert_eq!(interchange::ARROW_LUM, 0.34);
    assert_eq!(interchange::ORDINAL_LUM, 0.36);
}

/// The contrast floors one reading must clear on its dark study plate: the
/// words, the route, the stops, the marker, the arrow over the accent, the
/// ordinal, the edge against the plate or the page, the dark polarity, and —
/// in Mono — that every ink the plate paints carries no hue.
fn check_reading(reading: Reading, mode: ColorMode, hue: u32, theme: &Theme, label: &str) {
    let accent = interchange::route_stroke(reading, mode, hue);
    let light = interchange::stop_fill(reading, mode, hue);
    let marker = interchange::marker_fill(reading, mode, hue);
    let arrow = interchange::arrow_ink(reading, mode, hue, accent);
    let ordinal = interchange::ordinal_ink(reading, mode, hue, accent);
    assert!(
        ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: text on the plate"
    );
    assert!(
        ratio(reading.muted, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: muted text on the plate"
    );
    // The route and the sign's housing stand in the accent over the plate, and
    // the paper rings that cut the stops and the marker are that same plate.
    assert!(
        ratio(accent, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: the accent ({accent:06x}) on the plate ({:.2})",
        ratio(accent, reading.ground)
    );
    // The stops take the light ink and the marker the third ink over the plate.
    assert!(
        ratio(light, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: the light ink ({light:06x}) on the plate ({:.2})",
        ratio(light, reading.ground)
    );
    assert!(
        ratio(marker, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: the marker ({marker:06x}) on the plate ({:.2})",
        ratio(marker, reading.ground)
    );
    // The arrow stands inside the accent housing.
    assert!(
        ratio(arrow, accent) >= palette::GRAPHIC_CONTRAST,
        "{label}: the arrow ({arrow:06x}) on the accent ({:.2})",
        ratio(arrow, accent)
    );
    // The ordinal stands by itself over the plate at the text floor.
    assert!(
        ratio(ordinal, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: the ordinal ({ordinal:06x}) on the plate ({:.2})",
        ratio(ordinal, reading.ground)
    );
    // The plate is dark in both themes.
    assert!(
        luminance(reading.ground) < 0.32,
        "{label}: the study's paper stays dark ({:.3})",
        luminance(reading.ground)
    );
    // The edge is the boundary between the dark plate and the page behind it. A
    // dark plate on a pale page cannot take one pole that clears both sides
    // (Contact Sheet's exception), so the edge answers one side at the floor.
    assert!(
        ratio(reading.edge, reading.ground) >= palette::GRAPHIC_CONTRAST
            || ratio(reading.edge, theme.background) >= palette::GRAPHIC_CONTRAST,
        "{label}: the edge lines neither the plate nor the page"
    );
    if mode != ColorMode::Monochrome {
        return;
    }
    // The theme's own text keeps its hue; every ink the plate derives is neutral.
    for colour in [
        reading.ground,
        reading.stock,
        reading.mark,
        reading.edge,
        accent,
        light,
        marker,
        arrow,
        ordinal,
    ] {
        assert!(spread(colour) <= 1, "{label}: {colour:06x} carries a hue");
    }
}

#[test]
fn interchange_inks_hold_their_contrast_in_every_mode_on_both_themes() {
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
            // distinctness proof in `interchange_cases.rs` excludes it, and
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
                let hue = interchange::hue(*tint, theme);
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
fn the_production_reading_keeps_interchange_on_the_dark_study() {
    let config = crate::config::Config::default();
    let placement = placed(&interchange_identity("Sidebar rewrite"), Density::Expanded);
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
                "{name} {mode:?}: the production reading follows the dark study"
            );
            let hue = interchange::hue(Tint::Theme, &theme);
            let accent = interchange::route_stroke(reading, mode, hue);
            assert!(
                ratio(accent, reading.ground) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the accent reads on the plate"
            );
            assert!(
                ratio(interchange::arrow_ink(reading, mode, hue, accent), accent)
                    >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the arrow reads on the sign"
            );
            assert!(
                ratio(reading.ground, accent) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the paper ring reads on the accent"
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
    // The reading's own field is the dark study, whichever density draws.
    let theme = Theme::builtin("Default").expect("the default theme");
    let wash = Wash::of(
        dye,
        ColorMode::Full,
        Field::Deep,
        Tint::Theme,
        theme.primary(),
    );
    assert!(wash.is_some(), "the fixture's dye is a drawn one");
}
