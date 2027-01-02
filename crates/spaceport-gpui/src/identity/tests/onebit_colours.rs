// ABOUTME: Pins One Bit's Atlas vintageArt i = 14 inks: the dyed-white special, the generic enamel, the VS-06 mode ramps, the pale paper ground and the held inks.
// ABOUTME: Headless: the readings are the shared model's and the ratios are the real painted pairs.
use super::*;

use super::onebit::{PROJECT, TEXT_SIZE, hue_of, onebit_identity, placed, reading_of};
use crate::identity::onebit;
use display::{Density, Role};
use palette::{Field, Reading, Wash};
use spaceport_settings::contrast::{luminance, ratio};
use spaceport_settings::{ColorMode, Theme, Tint};

/// The three channels of `colour`, for the neutral checks.
fn spread(colour: u32) -> u32 {
    let (red, green, blue) = (colour >> 16 & 255, colour >> 8 & 255, colour & 255);
    red.max(green).max(blue) - red.min(green).min(blue)
}

/// Every raw ink the branch's shapes paint, held or not, over all forms, cuts
/// and both densities.
fn branch_inks() -> Vec<u32> {
    let mut inks = Vec::new();
    for form in 0..5u8 {
        for cut in 0..4u8 {
            for elapsed in [0., 0.25, 1.6] {
                for shape in onebit::plate_shapes(
                    form,
                    cut,
                    TEXT_SIZE,
                    onebit::PLATE_WIDTH,
                    onebit::PLATE_HEIGHT,
                    elapsed,
                ) {
                    inks.extend(shape.branch_inks());
                }
            }
            for shape in onebit::tab_shapes(onebit::TAB.width, onebit::TAB.height) {
                inks.extend(shape.branch_inks());
            }
            for shape in onebit::tab_icon_shapes(form, cut, onebit::TAB.height) {
                inks.extend(shape.branch_inks());
            }
        }
    }
    inks.sort_unstable();
    inks.dedup();
    inks
}

#[test]
fn the_enamel_matches_the_atlas_i_fourteen_formula() {
    let dye = 0xED4816;
    // The Atlas `vintageArt` i = 14 `enamel`: `i = 14` is in the dyed-white
    // list `[0, 2, 12, 14]`, so the pale `L = #ffffff` becomes
    // `mix(dye, white, .83)` — PRD §75's subtle stock tint — and the pure black
    // `Z = #000000` stays black.
    assert_eq!(
        onebit::enamel(onebit::PAPER, dye),
        palette::blend(dye, 0x00FF_FFFF, 0.83)
    );
    assert_ne!(onebit::enamel(onebit::PAPER, dye), 0x00FF_FFFF);
    assert_eq!(
        onebit::enamel(onebit::WHITE, dye),
        onebit::enamel(onebit::PAPER, dye)
    );
    assert_eq!(onebit::enamel(onebit::BLACK, dye), 0x0000_0000);
    // A flat colour takes the `.42` share toward its tone body: the dark ink
    // `K = #101010` (tone 0.063) mixes `mix(black, dye, 2v)`.
    let ink_body = palette::blend(onebit::BLACK, dye, 2. * palette::tone(onebit::INK));
    assert_eq!(
        onebit::enamel(onebit::INK, dye),
        palette::blend(onebit::INK, ink_body, onebit::WEAK_SHARE)
    );
    // A strong colour takes the `.84` share and dyes toward the session. The
    // navy `#000080` is NOT in the `#000080` special list `{1, 5, 15}`, so it
    // takes the generic formula.
    assert_eq!(onebit::STRONG_THRESHOLD, 38);
    assert_eq!((onebit::STRONG_SHARE, onebit::WEAK_SHARE), (0.84, 0.42));
    let navy = 0x0000_0080;
    let navy_body = palette::blend(onebit::BLACK, dye, 2. * palette::tone(navy));
    assert_eq!(
        onebit::enamel(navy, dye),
        palette::blend(navy, navy_body, onebit::STRONG_SHARE)
    );
    assert_ne!(
        onebit::enamel(navy, dye),
        palette::blend(dye, onebit::BLACK, 0.52),
        "i = 14 is not in the #000080 special list"
    );
    assert!(
        luminance(onebit::enamel(onebit::INK, dye)) < luminance(onebit::enamel(onebit::PAPER, dye)),
        "the dark ink stays darker than the dyed white plate"
    );
}

#[test]
fn the_colour_modes_use_the_shared_ramps() {
    let theme = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let hue = hue_of(Tint::Custom(0x6641CF), &theme);
    for raw in branch_inks() {
        assert_eq!(
            onebit::paint_raw(raw, 0xED4816, ColorMode::Full, hue),
            onebit::enamel(raw, 0xED4816),
            "Full: {raw:06x}"
        );
        assert_eq!(
            onebit::paint_raw(raw, 0xED4816, ColorMode::Monochrome, hue),
            palette::neutral(raw),
            "Mono: {raw:06x}"
        );
        assert_eq!(
            onebit::paint_raw(raw, 0xED4816, ColorMode::Tinted, hue),
            palette::tinted(raw, hue),
            "Tinted: {raw:06x}"
        );
        assert_eq!(onebit::mode_stop(raw, ColorMode::Full, hue), raw);
        assert_eq!(
            onebit::mode_stop(raw, ColorMode::Monochrome, hue),
            palette::neutral(raw)
        );
        assert_eq!(
            onebit::mode_stop(raw, ColorMode::Tinted, hue),
            palette::tinted(raw, hue)
        );
    }
}

#[test]
fn the_plate_takes_the_dyed_white_paper_and_works_on_plain_white_in_mono() {
    let theme = Theme::builtin("Default").expect("the default theme");
    let light = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let hue = hue_of(Tint::Theme, &light);
    let field = Field::Pale;
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let wash =
            Wash::of(0, mode, field, Tint::Theme, theme.primary()).expect("a wash for dye 0");
        let stocked = onebit::stock(wash, mode, hue);
        assert_eq!(
            stocked.ground,
            onebit::field_ink(wash.mark, mode, hue),
            "{mode:?}"
        );
        assert_eq!(stocked.stock, stocked.ground, "{mode:?}");
    }
    // Full colour dyes the white plate toward the session; Mono and Tinted keep
    // it plain white, so "Mono must work on plain white" (PRD §75).
    assert_eq!(
        onebit::field_ink(0xED4816, ColorMode::Full, hue),
        palette::blend(0xED4816, 0x00FF_FFFF, 0.83)
    );
    assert_eq!(
        onebit::field_ink(0xED4816, ColorMode::Monochrome, hue),
        0x00FF_FFFF
    );
    assert_eq!(
        onebit::field_ink(0xED4816, ColorMode::Tinted, hue),
        0x00FF_FFFF
    );
    for dye in 0..20u8 {
        for theme in [&theme, &light] {
            for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
                for tint in [Tint::Theme, Tint::Custom(0x000000), Tint::Custom(0xffffff)] {
                    let reading = onebit::reading_of(dye, mode, tint, theme);
                    assert!(
                        luminance(reading.ground) > 0.5,
                        "dye {dye} {mode:?} {tint:?}: the plate is dark"
                    );
                }
            }
        }
    }
    // The pure black `Z` and the dark `K` are the only plate inks; the object
    // keeps its own mapped stops.
    let reading = onebit::reading_of(0, ColorMode::Full, Tint::Theme, &theme);
    assert_eq!(
        onebit::paint_ink(onebit::PAPER, reading, ColorMode::Full, hue),
        reading.ground
    );
    assert_eq!(
        onebit::paint_ink(onebit::BLACK, reading, ColorMode::Full, hue),
        0x0000_0000
    );
    assert_eq!(
        onebit::paint_ink(onebit::INK, reading, ColorMode::Full, hue),
        onebit::word_ink(reading, ColorMode::Full, hue)
    );
}

#[test]
fn the_paper_and_the_held_inks_clear_their_floors_in_every_mode() {
    let themes = [
        Theme::builtin("Default").expect("the default theme"),
        Theme::builtin("Catppuccin Latte").expect("a light built-in theme"),
    ];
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
                    let reading = onebit::reading_of(dye, mode, *tint, theme);
                    let hue = hue_of(*tint, theme);
                    let paper = reading.ground;
                    let word = onebit::word_ink(reading, mode, hue);
                    let held = onebit::held_ink(onebit::INK, reading, mode, hue);
                    let label = format!("{mode:?} {tint:?} dye {dye}");
                    assert_eq!(
                        onebit::paint_ink(onebit::PAPER, reading, mode, hue),
                        paper,
                        "{label}: the paper resolves to the reading's own"
                    );
                    assert_eq!(
                        onebit::paint_ink(onebit::INK, reading, mode, hue),
                        word,
                        "{label}: the dark ink takes its held value"
                    );
                    assert!(
                        ratio(word, paper) >= palette::TEXT_CONTRAST,
                        "{label}: the project, host, tag, arrows and hand read on the paper ({:.2})",
                        ratio(word, paper)
                    );
                    assert!(
                        ratio(held, paper) >= palette::GRAPHIC_CONTRAST,
                        "{label}: the object's held strokes read on the paper ({:.2})",
                        ratio(held, paper)
                    );
                    // The pure black `Z` is black in every mode and clears the
                    // paper with no hold of its own.
                    assert_eq!(
                        onebit::paint_ink(onebit::BLACK, reading, mode, hue),
                        0x0000_0000,
                        "{label}: the black stays black"
                    );
                    assert!(
                        ratio(0x0000_0000, paper) >= palette::GRAPHIC_CONTRAST,
                        "{label}: the plate edge, hatch, rule, divider and dial ring read on the paper"
                    );
                    if mode == ColorMode::Monochrome {
                        for raw in [onebit::BLACK, onebit::INK, onebit::PAPER, onebit::WHITE]
                            .into_iter()
                            .chain(branch_inks())
                        {
                            let painted = onebit::paint_raw(raw, reading.mark, mode, hue);
                            assert!(
                                spread(painted) <= 1,
                                "{label}: {raw:06x} -> {painted:06x} carries a hue in Mono"
                            );
                        }
                        for raw in [word, held] {
                            assert!(spread(raw) <= 1, "{label}: {raw:06x} carries a hue in Mono");
                        }
                    }
                }
            }
        }
    }
}

/// The plate's edge clears one side of the boundary: a dark page asks the edge
/// to clear both the ground and the page; on a pale page either the ground or
/// the edge separates the plate from the page (VS-05).
fn check_edge(reading: Reading, theme: &Theme, label: &str) {
    let dark_page = luminance(theme.background) < luminance(theme.foreground);
    assert!(
        ratio(reading.edge, reading.ground) >= palette::GRAPHIC_CONTRAST
            || ratio(reading.edge, theme.background) >= palette::GRAPHIC_CONTRAST,
        "{label}: the edge lines neither the plate nor the page"
    );
    if dark_page {
        assert!(
            ratio(reading.edge, reading.ground) >= palette::GRAPHIC_CONTRAST
                && ratio(reading.edge, theme.background) >= palette::GRAPHIC_CONTRAST,
            "{label}: a dark page asks the edge to clear both sides"
        );
    } else {
        assert!(
            ratio(reading.ground, theme.background) >= palette::GRAPHIC_CONTRAST
                || ratio(reading.edge, theme.background) >= palette::GRAPHIC_CONTRAST,
            "{label}: nothing separates the plate from a pale page"
        );
    }
}

/// The contrast floors one reading must clear on One Bit's plate.
fn check_reading(reading: Reading, mode: ColorMode, theme: &Theme, tint: Tint, label: &str) {
    let hue = hue_of(tint, theme);
    let paper = reading.ground;
    let word = onebit::word_ink(reading, mode, hue);
    assert!(
        ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: text on the paper"
    );
    assert!(
        ratio(reading.muted, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: muted text on the paper"
    );
    assert!(
        ratio(word, paper) >= palette::TEXT_CONTRAST,
        "{label}: the words on the paper"
    );
    assert!(
        ratio(reading.mark, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: the dye ({:06x}) on the paper ({:06x}, {:.2})",
        reading.mark,
        reading.ground,
        ratio(reading.mark, reading.ground)
    );
    assert!(
        ratio(reading.mark, reading.stock) >= palette::GRAPHIC_CONTRAST,
        "{label}: the dye on the stock"
    );
    assert!(
        ratio(reading.contour, reading.stock) >= palette::GRAPHIC_CONTRAST,
        "{label}: the contour on the stock"
    );
    check_edge(reading, theme, label);
    assert_eq!(onebit::paint_ink(onebit::PAPER, reading, mode, hue), paper);
    assert_eq!(onebit::paint_ink(onebit::INK, reading, mode, hue), word);
    if mode == ColorMode::Monochrome {
        for raw in branch_inks() {
            let painted = onebit::paint_raw(raw, reading.mark, mode, hue);
            assert!(
                spread(painted) <= 1,
                "{label}: {raw:06x} -> {painted:06x} carries a hue in Mono"
            );
        }
        assert!(
            spread(word) <= 1,
            "{label}: {word:06x} carries a hue in Mono"
        );
    }
}

#[test]
fn onebit_inks_hold_their_contrast_in_every_mode_on_both_themes() {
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
fn the_folded_line_holds_its_role_inks_over_the_paper() {
    let theme = Theme::builtin("Catppuccin Latte").expect("a light theme");
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        for dye in 0..20u8 {
            let reading = reading_of(dye, mode, Tint::Theme, &theme);
            let paper = reading.ground;
            for role in [Role::Initials, Role::Host, Role::Ordinal, Role::Code] {
                let ink = onebit::line_ink(role, reading);
                assert!(
                    ratio(ink, paper) >= palette::TEXT_CONTRAST,
                    "{mode:?} dye {dye} {role:?}: the folded line reads on the paper ({:.2})",
                    ratio(ink, paper)
                );
            }
        }
    }
}

#[test]
fn the_production_reading_keeps_onebit_on_its_pale_field() {
    let config = crate::config::Config::default();
    let placement = placed(&onebit_identity(PROJECT), Density::Expanded);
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
                "{name} {mode:?}: the production reading is the dyed white plate's field"
            );
            let hue = hue_of(Tint::Theme, &theme);
            let word = onebit::word_ink(reading, mode, hue);
            assert!(
                ratio(word, reading.ground) >= palette::TEXT_CONTRAST,
                "{name} {mode:?}: the words read on the paper"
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
