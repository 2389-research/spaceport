// ABOUTME: Pins Network Neighbor's Atlas vintageArt i = 1 inks: the #000080 dye mix, the remapped enamel, the mode ramps, the pale field and AX-02 floors.
// ABOUTME: Headless: the readings are the shared model's and the ratios are the real painted pairs.
use super::*;

use super::networkneighbor::{TEXT_SIZE, hue_of, networkneighbor_identity, placed, reading_of};
use crate::identity::networkneighbor;
use display::Density;
use palette::{Field, Reading, Wash};
use spaceport_settings::contrast::{luminance, ratio};
use spaceport_settings::{ColorMode, Theme, Tint};

/// The three channels of `colour`, for the neutral checks.
fn spread(colour: u32) -> u32 {
    let (red, green, blue) = (colour >> 16 & 255, colour >> 8 & 255, colour & 255);
    red.max(green).max(blue) - red.min(green).min(blue)
}

/// Every raw ink the branch's shapes paint, over all forms, cuts, clock
/// frames and both densities.
fn branch_inks() -> Vec<u32> {
    let mut inks = Vec::new();
    for form in 0..5u8 {
        for cut in 0..4u8 {
            for elapsed in [0., 0.5] {
                for shape in networkneighbor::expanded_shapes(
                    form,
                    cut,
                    networkneighbor::LINE_SIZE,
                    networkneighbor::PLATE_WIDTH,
                    networkneighbor::PLATE_HEIGHT,
                    elapsed,
                ) {
                    inks.extend(shape.inks());
                }
            }
            for shape in
                networkneighbor::tab_shapes(networkneighbor::TAB.width, networkneighbor::TAB.height)
            {
                inks.extend(shape.inks());
            }
            for shape in networkneighbor::tab_icon_shapes(form, cut) {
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
    // The Atlas `vintageArt` i = 1 `enamel` for fixture 01's dye: `#000080`
    // mixes 52% black into the dye, `#ffffff` stays white, and the frame,
    // well, bevels and pre-mixed channel dim take the generic tone body.
    assert_eq!(
        networkneighbor::enamel(networkneighbor::NAVY, dye),
        0x72230B
    );
    assert_eq!(
        networkneighbor::enamel(networkneighbor::NAVY, dye),
        palette::blend(
            dye,
            networkneighbor::BLACK,
            networkneighbor::NAVY_BLACK_SHARE
        )
    );
    assert_eq!(
        networkneighbor::enamel(networkneighbor::WHITE, dye),
        0xFFFFFF
    );
    assert_eq!(
        networkneighbor::enamel(networkneighbor::WHITE, dye),
        networkneighbor::WHITE,
        "i = 1 leaves white white, unlike WindowShade's dyed white"
    );
    assert_eq!(networkneighbor::enamel(networkneighbor::INK, dye), 0x160D0B);
    assert_eq!(
        networkneighbor::enamel(networkneighbor::BLACK, dye),
        0x000000
    );
    assert_eq!(
        networkneighbor::enamel(networkneighbor::SILVER, dye),
        0xD7B5AA
    );
    assert_eq!(
        networkneighbor::enamel(networkneighbor::GREY, dye),
        0xAE6954
    );
    assert_eq!(
        networkneighbor::enamel(networkneighbor::WELL, dye),
        0xF4EBEB
    );
    assert_eq!(
        networkneighbor::enamel(networkneighbor::BEVEL_LIGHT, dye),
        0xEAD9D4
    );
    assert_eq!(
        networkneighbor::enamel(networkneighbor::BEVEL_SHADE, dye),
        0xEDDED9
    );
    assert_eq!(
        networkneighbor::enamel(networkneighbor::CHANNEL_DIM, dye),
        0xC9A89C
    );
    // The strong-share colours (strength > 38) mix .84 toward the body; the
    // greys keep .42.
    let strong_tone = palette::tone(0x00A1_A8EC);
    let strong_body = palette::blend(dye, networkneighbor::WHITE, strong_tone * 2. - 1.);
    assert_eq!(
        networkneighbor::enamel(0x00A1_A8EC, dye),
        palette::blend(0x00A1_A8EC, strong_body, networkneighbor::STRONG_SHARE)
    );
    let weak_tone = palette::tone(networkneighbor::SILVER);
    let weak_body = palette::blend(dye, networkneighbor::WHITE, weak_tone * 2. - 1.);
    assert_eq!(
        networkneighbor::enamel(networkneighbor::SILVER, dye),
        palette::blend(
            networkneighbor::SILVER,
            weak_body,
            networkneighbor::WEAK_SHARE
        )
    );
}

#[test]
fn the_colour_modes_use_the_shared_ramps() {
    let theme = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let hue = hue_of(Tint::Custom(0x6641CF), &theme);
    for raw in branch_inks() {
        assert_eq!(
            networkneighbor::paint_raw(raw, 0xED4816, ColorMode::Full, hue),
            networkneighbor::enamel(raw, 0xED4816),
            "Full: {raw:06x}"
        );
        assert_eq!(
            networkneighbor::paint_raw(raw, 0xED4816, ColorMode::Monochrome, hue),
            palette::neutral(raw),
            "Mono: {raw:06x}"
        );
        assert_eq!(
            networkneighbor::paint_raw(raw, 0xED4816, ColorMode::Tinted, hue),
            palette::tinted(raw, hue),
            "Tinted: {raw:06x}"
        );
        assert_eq!(
            networkneighbor::mode_stop(raw, ColorMode::Full, hue),
            raw,
            "Full mode_stop: {raw:06x}"
        );
        assert_eq!(
            networkneighbor::mode_stop(raw, ColorMode::Monochrome, hue),
            palette::neutral(raw),
            "Mono mode_stop: {raw:06x}"
        );
        assert_eq!(
            networkneighbor::mode_stop(raw, ColorMode::Tinted, hue),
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
        let stocked = networkneighbor::stock(wash, mode, hue);
        let want = match mode {
            ColorMode::Full => palette::blend(
                networkneighbor::field_ink(wash.mark, mode, hue),
                0xffffff,
                networkneighbor::FIELD_WHITE_SHARE,
            ),
            ColorMode::Monochrome | ColorMode::Tinted => {
                palette::blend(wash.mark, 0xffffff, networkneighbor::MODE_STOCK_SHARE)
            }
        };
        assert_eq!(stocked.ground, want, "{mode:?}");
        assert_eq!(stocked.stock, stocked.ground, "{mode:?}");
    }
    assert_eq!(
        networkneighbor::field_ink(0xED4816, ColorMode::Full, hue),
        networkneighbor::enamel(networkneighbor::SILVER, 0xED4816)
    );
    assert_eq!(
        networkneighbor::field_ink(0xED4816, ColorMode::Monochrome, hue),
        palette::neutral(networkneighbor::SILVER)
    );
    assert_eq!(
        networkneighbor::field_ink(0xED4816, ColorMode::Tinted, hue),
        palette::tinted(networkneighbor::SILVER, hue)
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
/// title bar and its white ink, the edge against both the plate and the page,
/// the pale polarity, and — in Mono — that every ink the branch derives is
/// neutral.
fn check_reading(reading: Reading, mode: ColorMode, theme: &Theme, tint: Tint, label: &str) {
    let hue = hue_of(tint, theme);
    let outline = networkneighbor::outline_ink(reading, mode, hue);
    let shadow = networkneighbor::shadow_ink(reading, mode, hue);
    let title_bar = networkneighbor::title_bar_ink(reading, mode, hue);
    let title_text = networkneighbor::title_text_ink(reading, mode, hue);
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
        ("the title bar", title_bar),
    ] {
        assert!(
            ratio(colour, reading.ground) >= palette::GRAPHIC_CONTRAST,
            "{label}: {name} ({colour:06x}) on the field ({:06x}, {:.2})",
            reading.ground,
            ratio(colour, reading.ground)
        );
    }
    assert!(
        ratio(title_text, title_bar) >= palette::TEXT_CONTRAST,
        "{label}: the title's white ink ({title_text:06x}) on the bar ({title_bar:06x}, {:.2})",
        ratio(title_text, title_bar)
    );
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
        networkneighbor::paint_ink(networkneighbor::INK, reading, mode, hue),
        outline
    );
    assert_eq!(
        networkneighbor::paint_ink(networkneighbor::BLACK, reading, mode, hue),
        shadow
    );
    assert_eq!(
        networkneighbor::paint_ink(networkneighbor::NAVY, reading, mode, hue),
        title_bar
    );
    assert_ne!(
        networkneighbor::channel_ink(true, reading, mode, hue),
        networkneighbor::channel_ink(false, reading, mode, hue),
        "{label}: the lit and dim channel segments stay distinguishable"
    );
    if mode == ColorMode::Monochrome {
        for raw in branch_inks() {
            let painted = networkneighbor::paint_ink(raw, reading, mode, hue);
            assert!(
                spread(painted) <= 1,
                "{label}: {raw:06x} -> {painted:06x} carries a hue in Mono"
            );
        }
    }
}

#[test]
fn networkneighbor_inks_hold_their_contrast_in_every_mode_on_both_themes() {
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
fn the_production_reading_keeps_networkneighbor_on_its_pale_field() {
    let config = crate::config::Config::default();
    let placement = placed(
        &networkneighbor_identity("Sidebar rewrite"),
        Density::Expanded,
    );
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
                (
                    "the outline",
                    networkneighbor::outline_ink(reading, mode, hue),
                ),
                (
                    "the shadow",
                    networkneighbor::shadow_ink(reading, mode, hue),
                ),
                (
                    "the title bar",
                    networkneighbor::title_bar_ink(reading, mode, hue),
                ),
            ] {
                assert!(
                    ratio(colour, reading.ground) >= palette::GRAPHIC_CONTRAST,
                    "{name} {mode:?}: {ink_name} reads on the field"
                );
            }
            assert!(
                ratio(
                    networkneighbor::title_text_ink(reading, mode, hue),
                    networkneighbor::title_bar_ink(reading, mode, hue)
                ) >= palette::TEXT_CONTRAST,
                "{name} {mode:?}: the title text reads on the title bar"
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
        assert!(
            ratio(bare.muted, bare.ground) >= palette::TEXT_CONTRAST,
            "{name}: the empty plate's muted words still read"
        );
    }
}
