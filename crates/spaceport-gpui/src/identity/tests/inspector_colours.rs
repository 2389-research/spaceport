// ABOUTME: Pins Inspector's Atlas vintageArt i = 8 inks: the dye-remapped enamel, the mode ramps, the deep field and AX-02 floors.
// ABOUTME: Headless: the readings are the shared model's and the ratios are the real painted pairs.
use super::*;

use super::inspector::{TEXT_SIZE, hue_of, inspector_identity, placed, reading_of};
use crate::identity::inspector;
use display::{Density, Role};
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
            for shape in inspector::expanded_shapes(
                form,
                cut,
                inspector::LINE_SIZE,
                inspector::PLATE_WIDTH,
                inspector::PLATE_HEIGHT,
                0,
            ) {
                inks.extend(shape.inks());
            }
            for shape in inspector::tab_shapes(inspector::TAB.width, inspector::TAB.height) {
                inks.extend(shape.inks());
            }
            for shape in inspector::tab_icon_shapes(form, cut) {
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
    // The Atlas `vintageArt` i = 8 `enamel` for fixture 01's dye, pinned to
    // the recorded canvas fills: the field `#101010`, the rail, the tile and
    // its shade, the white `L` and black `Z`, the bevels, the yellow light and
    // the icon-family stops.
    assert_eq!(inspector::enamel(inspector::INK, dye), 0x160D0B);
    assert_eq!(inspector::enamel(inspector::RAIL, dye), 0xA66450);
    assert_eq!(inspector::enamel(inspector::BLACK, dye), 0x000000);
    assert_eq!(inspector::enamel(inspector::SILVER, dye), 0xD7B5AA);
    assert_eq!(inspector::enamel(inspector::TILE, dye), 0xC99A8D);
    assert_eq!(inspector::enamel(inspector::TILE_SHADE, dye), 0x714436);
    assert_eq!(inspector::enamel(inspector::WHITE, dye), 0xFFFFFF);
    assert_eq!(inspector::enamel(inspector::GREY, dye), 0xAE6954);
    assert_eq!(inspector::enamel(inspector::BEVEL_LIGHT, dye), 0xEAD9D4);
    assert_eq!(inspector::enamel(inspector::BEVEL_SHADE, dye), 0xEDDED9);
    assert_eq!(inspector::enamel(inspector::YELLOW, dye), 0xF7AB7B);
    assert_eq!(inspector::enamel(inspector::NAVY, dye), 0x220A18);
    assert_eq!(inspector::enamel(inspector::ICE, dye), 0xDFA292);
    assert_eq!(inspector::enamel(inspector::PROGRAM_GREEN, dye), 0x8A3817);
    assert_eq!(inspector::enamel(inspector::PROGRAM_NAV, dye), 0x7A2F20);
    assert_eq!(inspector::enamel(inspector::PALM_GREEN, dye), 0xE27C52);
    // `i = 8` has neither the white nor the navy special case: `#ffffff` and
    // `#000080` take the general tone-body formula.
    assert_eq!(
        inspector::enamel(inspector::WHITE, dye),
        palette::blend(
            inspector::WHITE,
            palette::blend(dye, inspector::WHITE, 1.),
            inspector::WEAK_SHARE
        )
    );
    assert_eq!(
        inspector::enamel(inspector::NAVY, dye),
        palette::blend(
            inspector::NAVY,
            palette::blend(0x000000, dye, palette::tone(inspector::NAVY) * 2.),
            inspector::STRONG_SHARE
        )
    );
    // The strong-share colours (strength > 38) mix .84 toward the body; the
    // greys keep .42.
    let strong_tone = palette::tone(0x00A1_A8EC);
    let strong_body = palette::blend(dye, inspector::WHITE, strong_tone * 2. - 1.);
    assert_eq!(
        inspector::enamel(0x00A1_A8EC, dye),
        palette::blend(0x00A1_A8EC, strong_body, inspector::STRONG_SHARE)
    );
    let weak_tone = palette::tone(inspector::RAIL);
    let weak_body = palette::blend(0x000000, dye, weak_tone * 2.);
    assert_eq!(
        inspector::enamel(inspector::RAIL, dye),
        palette::blend(inspector::RAIL, weak_body, inspector::WEAK_SHARE)
    );
}

#[test]
fn the_colour_modes_use_the_shared_ramps() {
    let theme = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let hue = hue_of(Tint::Custom(0x6641CF), &theme);
    for raw in branch_inks() {
        assert_eq!(
            inspector::paint_raw(raw, 0xED4816, ColorMode::Full, hue),
            inspector::enamel(raw, 0xED4816),
            "Full: {raw:06x}"
        );
        assert_eq!(
            inspector::paint_raw(raw, 0xED4816, ColorMode::Monochrome, hue),
            palette::neutral(raw),
            "Mono: {raw:06x}"
        );
        assert_eq!(
            inspector::paint_raw(raw, 0xED4816, ColorMode::Tinted, hue),
            palette::tinted(raw, hue),
            "Tinted: {raw:06x}"
        );
        assert_eq!(
            inspector::mode_stop(raw, ColorMode::Full, hue),
            raw,
            "Full mode_stop: {raw:06x}"
        );
        assert_eq!(
            inspector::mode_stop(raw, ColorMode::Monochrome, hue),
            palette::neutral(raw),
            "Mono mode_stop: {raw:06x}"
        );
        assert_eq!(
            inspector::mode_stop(raw, ColorMode::Tinted, hue),
            palette::tinted(raw, hue),
            "Tinted mode_stop: {raw:06x}"
        );
    }
}

#[test]
fn the_deep_field_takes_the_inspector_enamel_and_the_mode_ramps() {
    let dark = Theme::builtin("Default").expect("the default theme");
    let light = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let hue = hue_of(Tint::Theme, &light);
    let field = Field::Deep;
    for theme in [&dark, &light] {
        for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
            let wash =
                Wash::of(0, mode, field, Tint::Theme, theme.primary()).expect("a wash for dye 0");
            let stocked = inspector::stock(wash, mode, hue);
            let want = match mode {
                ColorMode::Full => inspector::paint_raw(inspector::INK, wash.mark, mode, hue),
                ColorMode::Monochrome | ColorMode::Tinted => {
                    palette::blend(wash.mark, 0x000000, inspector::MODE_STOCK_SHARE)
                }
            };
            assert_eq!(stocked.ground, want, "{mode:?}");
            assert_eq!(stocked.stock, stocked.ground, "{mode:?}");
            let reading = reading_of(0, mode, Tint::Theme, theme);
            assert!(
                luminance(reading.ground) < 0.5,
                "{mode:?}: the field is deep ({:06x})",
                reading.ground
            );
        }
    }
    assert_eq!(
        inspector::paint_raw(inspector::INK, 0xED4816, ColorMode::Full, hue),
        inspector::enamel(inspector::INK, 0xED4816)
    );
    assert_eq!(
        inspector::paint_raw(inspector::INK, 0xED4816, ColorMode::Monochrome, hue),
        palette::neutral(inspector::INK)
    );
    assert_eq!(
        inspector::paint_raw(inspector::INK, 0xED4816, ColorMode::Tinted, hue),
        palette::tinted(inspector::INK, hue)
    );
}

/// The contrast floors one reading must clear on the deep field: the words over
/// their own backings, the dye and contour over the field and stock, the held
/// shadow over the field, the edge against both the plate and the page, the
/// deep polarity, and — in Mono — that every ink the branch derives is neutral.
fn check_reading(reading: Reading, mode: ColorMode, theme: &Theme, tint: Tint, label: &str) {
    let hue = hue_of(tint, theme);
    let shadow = inspector::shadow_ink(reading, mode, hue);
    let white = inspector::paint_ink(inspector::WHITE, reading, mode, hue);
    let tile = inspector::paint_ink(inspector::TILE, reading, mode, hue);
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
        ("the shadow Z", shadow),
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
        ratio(reading.edge, reading.ground) >= palette::GRAPHIC_CONTRAST
            || ratio(reading.edge, theme.background) >= palette::GRAPHIC_CONTRAST,
        "{label}: the edge lines neither the plate ({:06x} on {:06x}) nor the page ({:06x})",
        reading.edge,
        reading.ground,
        theme.background
    );
    for (name, ink, backing) in [
        (
            "the project",
            inspector::title_ink(reading, mode, hue),
            reading.ground,
        ),
        (
            "the host",
            inspector::host_ink(true, reading, mode, hue),
            white,
        ),
        (
            "the ordinal",
            inspector::ordinal_ink(true, reading, mode, hue),
            tile,
        ),
    ] {
        assert!(
            ratio(ink, backing) >= palette::TEXT_CONTRAST,
            "{label}: {name} ({ink:06x}) on its backing ({backing:06x}, {:.2})",
            ratio(ink, backing)
        );
    }
    for role in [Role::Code, Role::Host, Role::Initials, Role::Ordinal] {
        let ink = inspector::line_ink(role, reading);
        assert!(
            ratio(ink, reading.ground) >= palette::TEXT_CONTRAST,
            "{label}: the folded line's {role:?} ({ink:06x}) on the field"
        );
    }
    assert_eq!(
        inspector::paint_ink(inspector::INK, reading, mode, hue),
        reading.ground
    );
    assert_eq!(
        inspector::paint_ink(inspector::BLACK, reading, mode, hue),
        shadow
    );
    assert!(
        luminance(reading.ground) < 0.5,
        "{label}: the field is deep ({:06x})",
        reading.ground
    );
    if mode == ColorMode::Monochrome {
        for raw in branch_inks() {
            let painted = inspector::paint_ink(raw, reading, mode, hue);
            assert!(
                spread(painted) <= 1,
                "{label}: {raw:06x} -> {painted:06x} carries a hue in Mono"
            );
        }
    }
}

#[test]
fn inspector_inks_hold_their_contrast_in_every_mode_on_both_themes() {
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
fn the_exhausted_plate_grounds_inspector_words_on_the_reading() {
    // An exhausted workspace draws no panel, white plate or recess: the
    // project, host, ordinal and folded line stand on the reading's ground
    // (H-06, AX-02).
    for name in ["Default", "Catppuccin Latte"] {
        let theme = Theme::builtin(name).unwrap_or_else(|| panic!("built-in theme {name}"));
        let hue = hue_of(Tint::Theme, &theme);
        let bare = Reading::of(None, Field::Deep, &theme);
        for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
            let label = format!("{name} {mode:?}");
            let host = inspector::host_ink(false, bare, mode, hue);
            let ordinal = inspector::ordinal_ink(false, bare, mode, hue);
            assert_eq!(host, bare.muted, "{label}: the host");
            assert_eq!(ordinal, bare.text, "{label}: the ordinal");
            for (name, colour) in [
                ("the project", inspector::title_ink(bare, mode, hue)),
                ("the host", host),
                ("the ordinal", ordinal),
            ] {
                assert!(
                    ratio(colour, bare.ground) >= palette::TEXT_CONTRAST,
                    "{label}: {name} reads on the bare plate"
                );
            }
            for role in [Role::Code, Role::Host, Role::Initials, Role::Ordinal] {
                let colour = inspector::line_ink(role, bare);
                assert!(
                    ratio(colour, bare.ground) >= palette::TEXT_CONTRAST,
                    "{label}: the folded {role:?} line reads on the bare plate"
                );
            }
        }
    }
}

#[test]
fn the_production_reading_keeps_inspector_on_its_deep_field() {
    let config = crate::config::Config::default();
    let placement = placed(&inspector_identity("Sidebar rewrite"), Density::Expanded);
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
                "{name} {mode:?}: the production reading is the deep inspector field"
            );
            let hue = hue_of(Tint::Theme, &theme);
            let white = inspector::paint_ink(inspector::WHITE, reading, mode, hue);
            let tile = inspector::paint_ink(inspector::TILE, reading, mode, hue);
            assert!(
                ratio(inspector::title_ink(reading, mode, hue), reading.ground)
                    >= palette::TEXT_CONTRAST,
                "{name} {mode:?}: the project reads on the black panel"
            );
            assert!(
                ratio(inspector::host_ink(true, reading, mode, hue), white)
                    >= palette::TEXT_CONTRAST,
                "{name} {mode:?}: the host reads on the white plate"
            );
            assert!(
                ratio(inspector::ordinal_ink(true, reading, mode, hue), tile)
                    >= palette::TEXT_CONTRAST,
                "{name} {mode:?}: the ordinal reads on the grey recess"
            );
            assert!(
                ratio(inspector::shadow_ink(reading, mode, hue), reading.ground)
                    >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the held shadow reads on the field"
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
