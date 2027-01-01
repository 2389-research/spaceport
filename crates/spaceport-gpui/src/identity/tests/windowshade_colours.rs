// ABOUTME: Pins WindowShade's Atlas vintageArt i = 0 inks: the dye-remapped enamel, the mode ramps, the pale field and AX-02 floors.
// ABOUTME: Headless: the readings are the shared model's and the ratios are the real painted pairs.
use super::*;

use super::windowshade::{TEXT_SIZE, hue_of, placed, reading_of, windowshade_identity};
use crate::identity::windowshade;
use display::Density;
use palette::{Field, Reading, Wash};
use spaceport_settings::contrast::{luminance, ratio};
use spaceport_settings::{ColorMode, Theme, Tint};

/// The three channels of `colour`, for the neutral checks.
fn spread(colour: u32) -> u32 {
    let (red, green, blue) = (colour >> 16 & 255, colour >> 8 & 255, colour & 255);
    red.max(green).max(blue) - red.min(green).min(blue)
}

/// Every raw ink the branch's shapes paint, over all forms, cuts and both
/// densities.
fn branch_inks() -> Vec<u32> {
    let mut inks = Vec::new();
    for form in 0..5u8 {
        for cut in 0..4u8 {
            for lit in [false, true] {
                for shape in windowshade::expanded_shapes(
                    form,
                    cut,
                    windowshade::LINE_SIZE,
                    windowshade::PLATE_WIDTH,
                    windowshade::PLATE_HEIGHT,
                    lit,
                ) {
                    inks.extend(shape.inks());
                }
            }
            for shape in windowshade::tab_shapes(
                windowshade::LINE_SIZE,
                windowshade::TAB.width,
                windowshade::TAB.height,
            ) {
                inks.extend(shape.inks());
            }
            for shape in windowshade::tab_icon_shapes(form, cut) {
                inks.extend(shape.inks());
            }
        }
    }
    inks.sort_unstable();
    inks.dedup();
    inks
}

#[test]
fn the_enamel_matches_the_atlas_fixture_01_recording() {
    let dye = 0xED4816;
    // The Atlas `vintageArt` i = 0 `enamel` for fixture 01's dye, pinned to
    // the recorded canvas fills: the field `#cecece`, the dyed white `L`, the
    // dark `K` and `Z` inks, the shade `V`, the title gradient's `#e9e9e9`,
    // the panel, sheet, folder and silver stops.
    assert_eq!(windowshade::enamel(windowshade::PLATINUM, dye), 0xE0C5BD);
    assert_eq!(windowshade::enamel(windowshade::WHITE, dye), 0xFCE0D7);
    assert_eq!(windowshade::enamel(windowshade::INK, dye), 0x160D0B);
    assert_eq!(windowshade::enamel(windowshade::BLACK, dye), 0x000000);
    assert_eq!(windowshade::enamel(windowshade::GREY, dye), 0xAE6954);
    assert_eq!(windowshade::enamel(windowshade::TITLE_HI, dye), 0xF1E5E1);
    assert_eq!(windowshade::enamel(windowshade::PANEL, dye), 0xE4CCC5);
    assert_eq!(windowshade::enamel(windowshade::SHEET, dye), 0xEFE1DD);
    assert_eq!(windowshade::enamel(windowshade::FOLDER_BLUE, dye), 0xE3A594);
    assert_eq!(windowshade::enamel(windowshade::SILVER, dye), 0xD7B5AA);
    // `#ffffff` takes the special dyed white, not the generic tone body.
    assert_eq!(
        windowshade::enamel(windowshade::WHITE, dye),
        palette::blend(dye, windowshade::WHITE, windowshade::WHITE_DYE_SHARE)
    );
    assert_ne!(
        windowshade::enamel(windowshade::WHITE, dye),
        palette::blend(
            windowshade::WHITE,
            palette::blend(dye, windowshade::WHITE, 1.),
            0.42
        )
    );
    // The strong-share colours (strength > 38) mix .84 toward the body; the
    // greys keep .42.
    let strong_tone = palette::tone(0x00A1_A8EC);
    let strong_body = palette::blend(dye, windowshade::WHITE, strong_tone * 2. - 1.);
    assert_eq!(
        windowshade::enamel(0x00A1_A8EC, dye),
        palette::blend(0x00A1_A8EC, strong_body, windowshade::STRONG_SHARE)
    );
    let weak_tone = palette::tone(windowshade::PLATINUM);
    let weak_body = palette::blend(dye, windowshade::WHITE, weak_tone * 2. - 1.);
    assert_eq!(
        windowshade::enamel(windowshade::PLATINUM, dye),
        palette::blend(windowshade::PLATINUM, weak_body, windowshade::WEAK_SHARE)
    );
}

#[test]
fn the_colour_modes_use_the_shared_ramps() {
    let theme = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let hue = hue_of(Tint::Custom(0x6641CF), &theme);
    for raw in branch_inks() {
        assert_eq!(
            windowshade::paint_raw(raw, 0xED4816, ColorMode::Full, hue),
            windowshade::enamel(raw, 0xED4816),
            "Full: {raw:06x}"
        );
        assert_eq!(
            windowshade::paint_raw(raw, 0xED4816, ColorMode::Monochrome, hue),
            palette::neutral(raw),
            "Mono: {raw:06x}"
        );
        assert_eq!(
            windowshade::paint_raw(raw, 0xED4816, ColorMode::Tinted, hue),
            palette::tinted(raw, hue),
            "Tinted: {raw:06x}"
        );
        assert_eq!(
            windowshade::mode_stop(raw, ColorMode::Full, hue),
            raw,
            "Full mode_stop: {raw:06x}"
        );
        assert_eq!(
            windowshade::mode_stop(raw, ColorMode::Monochrome, hue),
            palette::neutral(raw),
            "Mono mode_stop: {raw:06x}"
        );
        assert_eq!(
            windowshade::mode_stop(raw, ColorMode::Tinted, hue),
            palette::tinted(raw, hue),
            "Tinted mode_stop: {raw:06x}"
        );
    }
}

#[test]
fn the_pale_field_takes_the_dye_enamel_and_the_mode_ramps() {
    let theme = Theme::builtin("Default").expect("the default theme");
    let light = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let hue = hue_of(Tint::Theme, &light);
    let field = Field::Pale;
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let wash =
            Wash::of(0, mode, field, Tint::Theme, theme.primary()).expect("a wash for dye 0");
        let stocked = windowshade::stock(wash, mode, hue);
        let want = match mode {
            ColorMode::Full => windowshade::field_ink(wash.mark, mode, hue),
            ColorMode::Monochrome | ColorMode::Tinted => {
                palette::blend(wash.mark, 0xffffff, windowshade::MODE_STOCK_SHARE)
            }
        };
        assert_eq!(stocked.ground, want, "{mode:?}");
        assert_eq!(stocked.stock, stocked.ground, "{mode:?}");
    }
    let hue = hue_of(Tint::Theme, &light);
    assert_eq!(
        windowshade::field_ink(0xED4816, ColorMode::Full, hue),
        windowshade::enamel(windowshade::PLATINUM, 0xED4816)
    );
    assert_eq!(
        windowshade::field_ink(0xED4816, ColorMode::Monochrome, hue),
        palette::neutral(windowshade::PLATINUM)
    );
    assert_eq!(
        windowshade::field_ink(0xED4816, ColorMode::Tinted, hue),
        palette::tinted(windowshade::PLATINUM, hue)
    );
    // The field is the pale stock in both themes and every mode: the enamel
    // field in Full, the mapped dye 86% toward white in Mono and Tinted.
    for theme in [&theme, &light] {
        for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
            let reading = reading_of(0, mode, Tint::Theme, theme);
            assert!(
                luminance(reading.ground) > 0.5,
                "{mode:?}: the field is pale ({:06x})",
                reading.ground
            );
        }
    }
}

/// The contrast floors one reading must clear on the vintage field: the words,
/// the dye and contour over the field, the painted outlines over the field, the
/// edge against both the plate and the page, the pale polarity, and — in Mono
/// — that every ink the branch derives is neutral.
fn check_reading(reading: Reading, mode: ColorMode, theme: &Theme, tint: Tint, label: &str) {
    let hue = hue_of(tint, theme);
    let outline = windowshade::outline_ink(reading, mode, hue);
    let shadow = windowshade::shadow_ink(reading, mode, hue);
    let control = windowshade::control_ink(reading, mode, hue);
    assert!(
        ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: text on the field"
    );
    assert!(
        ratio(reading.muted, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: muted text on the field"
    );
    for (name, colour) in [
        ("the dye", reading.mark),
        ("the contour", reading.contour),
        ("the outline K", outline),
        ("the shadow Z", shadow),
        ("the control #444444", control),
    ] {
        assert!(
            ratio(colour, reading.ground) >= palette::GRAPHIC_CONTRAST,
            "{label}: {name} ({colour:06x}) on the field ({:06x}, {:.2})",
            reading.ground,
            ratio(colour, reading.ground)
        );
    }
    assert!(
        ratio(reading.mark, reading.stock) >= palette::GRAPHIC_CONTRAST,
        "{label}: the dye on the stock"
    );
    assert!(
        ratio(reading.contour, reading.stock) >= palette::GRAPHIC_CONTRAST,
        "{label}: the contour on the stock"
    );
    assert!(
        ratio(reading.edge, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: the edge on the field ({:06x} on {:06x}, {:.2})",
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
    assert_eq!(
        windowshade::paint_ink(windowshade::PLATINUM, reading, mode, hue),
        reading.ground
    );
    assert_eq!(
        windowshade::paint_ink(windowshade::INK, reading, mode, hue),
        outline
    );
    assert_eq!(
        windowshade::paint_ink(windowshade::BLACK, reading, mode, hue),
        shadow
    );
    assert_eq!(
        windowshade::paint_ink(windowshade::CONTROL, reading, mode, hue),
        control
    );
    assert_ne!(
        windowshade::light_ink(false, reading, mode, hue),
        windowshade::light_ink(true, reading, mode, hue),
        "{label}: the lit and unlit light stay distinguishable"
    );
    if mode == ColorMode::Monochrome {
        for raw in branch_inks() {
            let painted = windowshade::paint_ink(raw, reading, mode, hue);
            assert!(
                spread(painted) <= 1,
                "{label}: {raw:06x} -> {painted:06x} carries a hue in Mono"
            );
        }
    }
}

#[test]
fn windowshade_inks_hold_their_contrast_in_every_mode_on_both_themes() {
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
                for dye in 0..20u8 {
                    let reading = reading_of(dye, mode, *tint, theme);
                    let label = format!("{mode:?} {tint:?} dye {dye}");
                    check_reading(reading, mode, theme, *tint, &label);
                }
            }
        }
    }
}

#[test]
fn the_production_reading_keeps_windowshade_on_its_pale_field() {
    let config = crate::config::Config::default();
    let placement = placed(&windowshade_identity("Sidebar rewrite"), Density::Expanded);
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
                "{name} {mode:?}: the production reading is the pale vintage field"
            );
            let hue = hue_of(Tint::Theme, &theme);
            for (ink_name, colour) in [
                ("the outline", windowshade::outline_ink(reading, mode, hue)),
                ("the shadow", windowshade::shadow_ink(reading, mode, hue)),
                ("the control", windowshade::control_ink(reading, mode, hue)),
            ] {
                assert!(
                    ratio(colour, reading.ground) >= palette::GRAPHIC_CONTRAST,
                    "{name} {mode:?}: {ink_name} reads on the field"
                );
            }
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
        assert!(
            ratio(bare.muted, bare.ground) >= palette::TEXT_CONTRAST,
            "{name}: the empty plate's muted words still read"
        );
    }
}
