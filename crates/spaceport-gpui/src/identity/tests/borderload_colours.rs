// ABOUTME: Pins Border Load's Atlas vintageArt i = 11 inks: the generic enamel, the VS-06 mode ramps, the black ground and the held word inks.
// ABOUTME: Headless: the readings are the shared model's and the ratios are the real painted pairs.
use super::*;

use super::borderload::{
    HOST, ORDINAL, PROJECT, TEXT_SIZE, borderload_identity, hue_of, placed, reading_of,
};
use crate::identity::borderload;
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
            for elapsed in [0., 0.1, 0.58, 1.6] {
                for shape in borderload::expanded_shapes(
                    form,
                    cut,
                    (PROJECT, HOST, ORDINAL),
                    TEXT_SIZE,
                    borderload::PLATE_WIDTH,
                    borderload::PLATE_HEIGHT,
                    elapsed,
                ) {
                    inks.extend(shape.raw_inks());
                }
            }
            for shape in borderload::tab_shapes(borderload::TAB.width, borderload::TAB.height) {
                inks.extend(shape.raw_inks());
            }
            for shape in borderload::tab_icon_shapes(form, cut) {
                inks.extend(shape.raw_inks());
            }
            for shape in borderload::tab_rainbow_shapes() {
                inks.extend(shape.raw_inks());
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
    // The Atlas `vintageArt` i = 11 generic `enamel` for fixture 01's dye: the
    // black ground and the white paper have strength 0 and keep their tone
    // bodies, the dark ink `K` takes the `.84` share and dyes to #160D0B, and
    // the scanline cyan `#00ffff` dyes to #CEA992.
    assert_eq!(borderload::enamel(borderload::GROUND, dye), 0x0000_0000);
    assert_eq!(borderload::enamel(borderload::PAPER, dye), 0x00FF_FFFF);
    assert_eq!(borderload::enamel(borderload::INK, dye), 0x0016_0D0B);
    assert_eq!(borderload::enamel(borderload::SCAN_CYAN, dye), 0x00CE_A992);
    assert_eq!(borderload::enamel(borderload::SCAN_RED, dye), 0x00AC_2C13);
    assert_eq!(borderload::enamel(borderload::SCAN_BLUE, dye), 0x0050_1B25);
    // The four painted rainbow stripes, in the branch's own order.
    assert_eq!(borderload::enamel(borderload::STRIPES[0], dye), 0x008C_200E);
    assert_eq!(borderload::enamel(borderload::STRIPES[1], dye), 0x00F6_B47B);
    assert_eq!(borderload::enamel(borderload::STRIPES[2], dye), 0x00C0_5A1E);
    assert_eq!(borderload::enamel(borderload::STRIPES[3], dye), 0x00CA_7253);
    // In Mono the tonal values are neutral: the ground and paper are black and
    // white, the ink `K` is #101010 and the cyan scanline `#00ffff`, tone 0.72,
    // is #B8B8B8.
    assert_eq!(palette::neutral(borderload::GROUND), 0x0000_0000);
    assert_eq!(palette::neutral(borderload::PAPER), 0x00FF_FFFF);
    assert_eq!(palette::neutral(borderload::INK), 0x0010_1010);
    assert_eq!(palette::neutral(borderload::SCAN_CYAN), 0x00B8_B8B8);
    // `i = 11` has no `#000080` or `#ffffff` special case: the generic formula
    // maps `K` to a dark dyed ink and `L` to white.
    assert!(
        luminance(borderload::enamel(borderload::INK, dye))
            < luminance(borderload::enamel(borderload::PAPER, dye))
    );
}

#[test]
fn the_colour_modes_use_the_shared_ramps() {
    let theme = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let hue = hue_of(Tint::Custom(0x6641CF), &theme);
    for raw in branch_inks() {
        assert_eq!(
            borderload::paint_raw(raw, 0xED4816, ColorMode::Full, hue),
            borderload::enamel(raw, 0xED4816),
            "Full: {raw:06x}"
        );
        assert_eq!(
            borderload::paint_raw(raw, 0xED4816, ColorMode::Monochrome, hue),
            palette::neutral(raw),
            "Mono: {raw:06x}"
        );
        assert_eq!(
            borderload::paint_raw(raw, 0xED4816, ColorMode::Tinted, hue),
            palette::tinted(raw, hue),
            "Tinted: {raw:06x}"
        );
        assert_eq!(borderload::mode_stop(raw, ColorMode::Full, hue), raw);
        assert_eq!(
            borderload::mode_stop(raw, ColorMode::Monochrome, hue),
            palette::neutral(raw)
        );
        assert_eq!(
            borderload::mode_stop(raw, ColorMode::Tinted, hue),
            palette::tinted(raw, hue)
        );
    }
}

#[test]
fn the_black_ground_takes_the_dye_enamel_and_the_mode_ramps() {
    let theme = Theme::builtin("Default").expect("the default theme");
    let light = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let hue = hue_of(Tint::Theme, &light);
    let field = Field::Deep;
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let wash =
            Wash::of(0, mode, field, Tint::Theme, theme.primary()).expect("a wash for dye 0");
        let stocked = borderload::stock(wash, mode, hue);
        assert_eq!(
            stocked.ground,
            borderload::field_ink(wash.mark, mode, hue),
            "{mode:?}"
        );
        assert_eq!(stocked.stock, stocked.ground, "{mode:?}");
    }
    assert_eq!(
        borderload::field_ink(0xED4816, ColorMode::Full, hue),
        borderload::enamel(borderload::GROUND, 0xED4816)
    );
    assert_eq!(
        borderload::field_ink(0xED4816, ColorMode::Monochrome, hue),
        palette::neutral(borderload::GROUND)
    );
    assert_eq!(
        borderload::field_ink(0xED4816, ColorMode::Tinted, hue),
        palette::tinted(borderload::GROUND, hue)
    );
    // The black ground is black for every dye in every mode in both themes, so
    // the plate stands on a deep field in all of them.
    for dye in 0..20u8 {
        for theme in [&theme, &light] {
            for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
                let reading = reading_of(dye, mode, Tint::Theme, theme);
                assert_eq!(reading.ground, 0x0000_0000, "dye {dye} {mode:?}");
                assert!(luminance(reading.ground) < 0.5, "dye {dye} {mode:?}");
            }
        }
    }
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
                    let reading = reading_of(dye, mode, *tint, theme);
                    let hue = hue_of(*tint, theme);
                    let paper = borderload::paper_ink(reading, mode, hue);
                    let word = borderload::word_ink(reading, mode, hue);
                    let project = borderload::project_ink(reading, mode, hue);
                    let label = format!("{mode:?} {tint:?} dye {dye}");
                    assert_eq!(
                        borderload::paint_ink(borderload::GROUND, reading, mode, hue),
                        reading.ground,
                        "{label}: the ground resolves to the reading's own"
                    );
                    assert_eq!(
                        borderload::paint_ink(borderload::PAPER, reading, mode, hue),
                        paper,
                        "{label}: the paper takes its held value"
                    );
                    assert_eq!(
                        borderload::paint_ink(borderload::INK, reading, mode, hue),
                        word,
                        "{label}: the ink takes its held value"
                    );
                    assert!(
                        ratio(paper, reading.ground) >= palette::GRAPHIC_CONTRAST,
                        "{label}: the paper separates from the border ({:.2})",
                        ratio(paper, reading.ground)
                    );
                    assert!(
                        ratio(word, paper) >= palette::TEXT_CONTRAST,
                        "{label}: the host and TAB line read on the paper ({:.2})",
                        ratio(word, paper)
                    );
                    assert!(
                        ratio(project, word) >= palette::TEXT_CONTRAST,
                        "{label}: the project reads on the header ({:.2})",
                        ratio(project, word)
                    );
                    // The header is the dark ink held over the paper, so the
                    // project's contrast is also the header's own.
                    if mode == ColorMode::Monochrome {
                        for raw in [
                            borderload::GROUND,
                            borderload::PAPER,
                            borderload::INK,
                            borderload::SCAN_CYAN,
                            borderload::SCAN_RED,
                            borderload::SCAN_BLUE,
                        ] {
                            let painted = borderload::paint_ink(raw, reading, mode, hue);
                            assert!(
                                spread(painted) <= 1,
                                "{label}: {raw:06x} -> {painted:06x} carries a hue in Mono"
                            );
                        }
                        for raw in [paper, word, project] {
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

/// The contrast floors one reading must clear on Border Load's plate: the words
/// over the surfaces they are painted on, the dye and contour over the ground,
/// the edge against both the plate and the page, and — in Mono — that every raw
/// ink the branch derives is neutral.
fn check_reading(reading: Reading, mode: ColorMode, theme: &Theme, tint: Tint, label: &str) {
    let hue = hue_of(tint, theme);
    let paper = borderload::paper_ink(reading, mode, hue);
    let word = borderload::word_ink(reading, mode, hue);
    let project = borderload::project_ink(reading, mode, hue);
    assert!(
        ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: text on the ground"
    );
    assert!(
        ratio(reading.muted, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: muted text on the ground"
    );
    assert!(
        ratio(word, paper) >= palette::TEXT_CONTRAST,
        "{label}: the host and TAB line on the paper"
    );
    assert!(
        ratio(project, word) >= palette::TEXT_CONTRAST,
        "{label}: the project on the header"
    );
    assert!(
        ratio(paper, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: the paper on the border"
    );
    for (name, colour) in [("the dye", reading.mark), ("the paper", paper)] {
        assert!(
            ratio(colour, reading.ground) >= palette::GRAPHIC_CONTRAST,
            "{label}: {name} ({colour:06x}) on the border ({:06x}, {:.2})",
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
    check_edge(reading, theme, label);
    assert_eq!(
        borderload::paint_ink(borderload::GROUND, reading, mode, hue),
        reading.ground
    );
    assert_eq!(
        borderload::paint_ink(borderload::PAPER, reading, mode, hue),
        paper
    );
    assert_eq!(
        borderload::paint_ink(borderload::INK, reading, mode, hue),
        word
    );
    if mode == ColorMode::Monochrome {
        for raw in branch_inks() {
            let painted = borderload::paint_ink(raw, reading, mode, hue);
            assert!(
                spread(painted) <= 1,
                "{label}: {raw:06x} -> {painted:06x} carries a hue in Mono"
            );
        }
        for colour in [paper, word, project] {
            assert!(
                spread(colour) <= 1,
                "{label}: {colour:06x} carries a hue in Mono"
            );
        }
    }
}

#[test]
fn borderload_inks_hold_their_contrast_in_every_mode_on_both_themes() {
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
fn the_folded_line_holds_its_role_inks_over_the_black_strip() {
    let theme = Theme::builtin("Catppuccin Latte").expect("a light theme");
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        for dye in 0..20u8 {
            let reading = reading_of(dye, mode, Tint::Theme, &theme);
            for role in [Role::Initials, Role::Host, Role::Ordinal, Role::Code] {
                let ink = borderload::line_ink(role, reading);
                assert!(
                    ratio(ink, reading.ground) >= palette::TEXT_CONTRAST,
                    "{mode:?} dye {dye} {role:?}: the folded line reads on the strip ({:.2})",
                    ratio(ink, reading.ground)
                );
            }
        }
    }
}

#[test]
fn the_production_reading_keeps_borderload_on_its_deep_field() {
    let config = crate::config::Config::default();
    let placement = placed(&borderload_identity(PROJECT), Density::Expanded);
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
                "{name} {mode:?}: the production reading is the black border's field"
            );
            let hue = hue_of(Tint::Theme, &theme);
            let word = borderload::word_ink(reading, mode, hue);
            let paper = borderload::paper_ink(reading, mode, hue);
            assert!(
                ratio(word, paper) >= palette::TEXT_CONTRAST,
                "{name} {mode:?}: the host and TAB line read on the paper"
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
