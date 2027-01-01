// ABOUTME: Pins Workplace's Atlas vintageArt i = 6 inks: the dye-remapped enamel, the mode ramps, the pale field and AX-02 floors.
// ABOUTME: Headless: the readings are the shared model's and the ratios are the real painted pairs.
use super::*;

use super::workplace::{TEXT_SIZE, hue_of, placed, reading_of, rest_y, workplace_identity};
use crate::identity::workplace;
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
            for shape in workplace::expanded_shapes(
                form,
                cut,
                workplace::LINE_SIZE,
                workplace::PLATE_WIDTH,
                workplace::PLATE_HEIGHT,
                rest_y(),
            ) {
                inks.extend(shape.inks());
            }
            for shape in workplace::tab_shapes(
                workplace::LINE_SIZE,
                workplace::TAB.width,
                workplace::TAB.height,
            ) {
                inks.extend(shape.inks());
            }
            for shape in workplace::tab_icon_shapes(form, cut) {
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
    // The Atlas general `enamel` for `i = 6` with fixture 01's dye, pinned to
    // the recorded canvas fills: the chassis, violet bar, `K` and `Z` inks, the
    // whites and greys, the paper, the three index stocks and the icon family.
    for (raw, expected) in [
        (workplace::CHASSIS, 0xDEC3BA),
        (workplace::VIOLET, 0x79261C),
        (workplace::INK, 0x160D0B),
        (workplace::WHITE, 0xFFFFFF),
        (workplace::BLACK, 0x000000),
        (workplace::SILVER, 0xD7B5AA),
        (workplace::GREY, 0xAE6954),
        (workplace::BEVEL_LIGHT, 0xEAD9D4),
        (workplace::BEVEL_SHADE, 0xEDDED9),
        (workplace::PAPER, 0xFFFAF0),
        (workplace::INDEX[0], 0xF9C8A6),
        (workplace::INDEX[1], 0xE8BAAE),
        (workplace::INDEX[2], 0xF29D89),
        (workplace::YELLOW, 0xF7AB7B),
        (workplace::NAVY, 0x220A18),
        (workplace::ICE, 0xDFA292),
        (workplace::PROGRAM_GREEN, 0x8A3817),
        (workplace::PROGRAM_NAV, 0x7A2F20),
        (workplace::PALM_GREEN, 0xE27C52),
        (workplace::COMPUTER_LED, 0xD75921),
        (workplace::COMPUTER_BODY[0], 0xEED3BD),
        (workplace::COMPUTER_BODY[1], 0xD84E33),
        (workplace::COMPUTER_BODY[2], 0xD87B52),
        (workplace::COMPUTER_BODY[3], 0xE74A28),
        (workplace::COMPUTER_BODY[4], 0xD55F45),
    ] {
        assert_eq!(workplace::enamel(raw, dye), expected, "{raw:06x} enamelled");
    }
    // `i = 6` takes the general formula for white and navy: no dyed white and
    // no deep navy special, which belong to other vintage rows.
    assert_eq!(workplace::enamel(workplace::WHITE, dye), workplace::WHITE);
    assert_eq!(workplace::enamel(workplace::BLACK, dye), workplace::BLACK);
    assert_ne!(
        workplace::enamel(workplace::NAVY, dye),
        palette::blend(dye, workplace::BLACK, 0.52)
    );
    // The strong-share colours (strength > 38) mix .84 toward the body; the
    // greys keep .42.
    let body_of = |colour: u32| {
        let v = palette::tone(colour);
        if v < 0.5 {
            palette::blend(workplace::BLACK, dye, v * 2.)
        } else {
            palette::blend(dye, workplace::WHITE, v * 2. - 1.)
        }
    };
    let strong = workplace::COMPUTER_BODY[1];
    assert_eq!(
        workplace::enamel(strong, dye),
        palette::blend(strong, body_of(strong), workplace::STRONG_SHARE)
    );
    assert_eq!(
        workplace::enamel(workplace::CHASSIS, dye),
        palette::blend(
            workplace::CHASSIS,
            body_of(workplace::CHASSIS),
            workplace::WEAK_SHARE
        )
    );
}

#[test]
fn the_colour_modes_use_the_shared_ramps() {
    let theme = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let hue = hue_of(Tint::Custom(0x6641CF), &theme);
    for raw in branch_inks() {
        assert_eq!(
            workplace::paint_raw(raw, 0xED4816, ColorMode::Full, hue),
            workplace::enamel(raw, 0xED4816),
            "Full: {raw:06x}"
        );
        assert_eq!(
            workplace::paint_raw(raw, 0xED4816, ColorMode::Monochrome, hue),
            palette::neutral(raw),
            "Mono: {raw:06x}"
        );
        assert_eq!(
            workplace::paint_raw(raw, 0xED4816, ColorMode::Tinted, hue),
            palette::tinted(raw, hue),
            "Tinted: {raw:06x}"
        );
        assert_eq!(
            workplace::mode_stop(raw, ColorMode::Full, hue),
            raw,
            "Full mode_stop: {raw:06x}"
        );
        assert_eq!(
            workplace::mode_stop(raw, ColorMode::Monochrome, hue),
            palette::neutral(raw),
            "Mono mode_stop: {raw:06x}"
        );
        assert_eq!(
            workplace::mode_stop(raw, ColorMode::Tinted, hue),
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
        let stocked = workplace::stock(wash, mode, hue);
        let want = match mode {
            ColorMode::Full => workplace::field_ink(wash.mark, mode, hue),
            ColorMode::Monochrome | ColorMode::Tinted => {
                palette::blend(wash.mark, 0xffffff, workplace::MODE_STOCK_SHARE)
            }
        };
        assert_eq!(stocked.ground, want, "{mode:?}");
        assert_eq!(stocked.stock, stocked.ground, "{mode:?}");
    }
    assert_eq!(
        workplace::field_ink(0xED4816, ColorMode::Full, hue),
        workplace::enamel(workplace::CHASSIS, 0xED4816)
    );
    assert_eq!(
        workplace::field_ink(0xED4816, ColorMode::Monochrome, hue),
        palette::neutral(workplace::CHASSIS)
    );
    assert_eq!(
        workplace::field_ink(0xED4816, ColorMode::Tinted, hue),
        palette::tinted(workplace::CHASSIS, hue)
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

/// The contrast floors one reading must clear on the pale chassis field: the
/// words, the dye and contour over the field, the painted outlines over the
/// field, the edge against both the plate and the page, the title over the
/// violet bar, the host and ordinal over the paper, the index labels over their
/// own stocks, the folded line over the bar, the pale polarity, and — in Mono
/// — that every ink the branch derives is neutral.
fn check_reading(reading: Reading, mode: ColorMode, theme: &Theme, tint: Tint, label: &str) {
    let hue = hue_of(tint, theme);
    let outline = workplace::outline_ink(reading, mode, hue);
    let shadow = workplace::shadow_ink(reading, mode, hue);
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
        workplace::paint_ink(workplace::CHASSIS, reading, mode, hue),
        reading.ground
    );
    assert_eq!(
        workplace::paint_ink(workplace::INK, reading, mode, hue),
        outline
    );
    assert_eq!(
        workplace::paint_ink(workplace::BLACK, reading, mode, hue),
        shadow
    );
    // The words held over the bar, the paper and each index stock.
    let bar = workplace::paint_ink(workplace::VIOLET, reading, mode, hue);
    let title = workplace::title_ink(true, reading, mode, hue);
    assert!(
        ratio(title, bar) >= palette::TEXT_CONTRAST,
        "{label}: the project on the violet bar ({title:06x} on {bar:06x})"
    );
    let paper = workplace::paint_ink(workplace::PAPER, reading, mode, hue);
    let host = workplace::paper_ink(true, reading, mode, hue);
    let ordinal = workplace::ordinal_ink(true, reading, mode, hue);
    for (name, colour) in [("the host", host), ("the ordinal", ordinal)] {
        assert!(
            ratio(colour, paper) >= palette::TEXT_CONTRAST,
            "{label}: {name} on the paper ({colour:06x} on {paper:06x})"
        );
    }
    for index in 0..workplace::INDEX.len() {
        let stock = workplace::paint_ink(workplace::INDEX[index], reading, mode, hue);
        let label_colour = workplace::index_ink(true, index, reading, mode, hue);
        assert!(
            ratio(label_colour, stock) >= palette::TEXT_CONTRAST,
            "{label}: index label {index} on its stock ({label_colour:06x} on {stock:06x})"
        );
    }
    for role in [Role::Code, Role::Host, Role::Ordinal, Role::Initials] {
        let colour = workplace::line_ink(true, role, reading, mode, hue);
        assert!(
            ratio(colour, bar) >= palette::TEXT_CONTRAST,
            "{label}: the folded {role:?} line on the bar ({colour:06x} on {bar:06x})"
        );
    }
    if mode == ColorMode::Monochrome {
        for raw in branch_inks() {
            let painted = workplace::paint_ink(raw, reading, mode, hue);
            assert!(
                spread(painted) <= 1,
                "{label}: {raw:06x} -> {painted:06x} carries a hue in Mono"
            );
        }
    }
}

#[test]
fn workplace_inks_hold_their_contrast_in_every_mode_on_both_themes() {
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
fn the_exhausted_plate_grounds_workplace_words_on_the_reading() {
    // An exhausted workspace draws no notebook, so every word stands on the
    // reading's ground rather than on an artwork stock (H-06, AX-02).
    for name in ["Default", "Catppuccin Latte"] {
        let theme = Theme::builtin(name).unwrap_or_else(|| panic!("built-in theme {name}"));
        let hue = hue_of(Tint::Theme, &theme);
        let bare = Reading::of(None, Field::Pale, &theme);
        for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
            let label = format!("{name} {mode:?}");
            let title = workplace::title_ink(false, bare, mode, hue);
            let host = workplace::paper_ink(false, bare, mode, hue);
            let ordinal = workplace::ordinal_ink(false, bare, mode, hue);
            assert_eq!(title, bare.text, "{label}: the project");
            assert_eq!(host, bare.muted, "{label}: the host");
            assert_eq!(ordinal, bare.text, "{label}: the ordinal");
            for (name, colour) in [
                ("the project", title),
                ("the host", host),
                ("the ordinal", ordinal),
            ] {
                assert!(
                    ratio(colour, bare.ground) >= palette::TEXT_CONTRAST,
                    "{label}: {name} reads on the bare plate"
                );
            }
            for index in 0..workplace::INDEX.len() {
                let colour = workplace::index_ink(false, index, bare, mode, hue);
                assert_eq!(colour, bare.text, "{label}: index label {index}");
                assert!(
                    ratio(colour, bare.ground) >= palette::TEXT_CONTRAST,
                    "{label}: index label {index} reads on the bare plate"
                );
            }
            for role in [Role::Code, Role::Host, Role::Ordinal, Role::Initials] {
                let colour = workplace::line_ink(false, role, bare, mode, hue);
                assert_eq!(
                    colour,
                    paint::role_colour(role, bare),
                    "{label}: the folded {role:?} line"
                );
                assert!(
                    ratio(colour, bare.ground) >= palette::TEXT_CONTRAST,
                    "{label}: the folded {role:?} line reads on the bare plate"
                );
            }
        }
    }
}

#[test]
fn the_production_reading_keeps_workplace_on_its_pale_field() {
    let config = crate::config::Config::default();
    let placement = placed(&workplace_identity("Sidebar rewrite"), Density::Expanded);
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
                "{name} {mode:?}: the production reading is the pale chassis field"
            );
            let hue = hue_of(Tint::Theme, &theme);
            for (ink_name, colour) in [
                ("the outline", workplace::outline_ink(reading, mode, hue)),
                ("the shadow", workplace::shadow_ink(reading, mode, hue)),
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
