// ABOUTME: Pins Green Desk's Atlas vintageArt i = 12 inks: the dyed-white special, the generic enamel, the VS-06 mode ramps, the pale paper ground and the held inks.
// ABOUTME: Headless: the readings are the shared model's and the ratios are the real painted pairs.
use super::*;

use super::greendesk::{
    HOST, ORDINAL, PROJECT, TEXT_SIZE, greendesk_identity, hue_of, placed, reading_of,
};
use crate::identity::greendesk;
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
            for elapsed in [0., 0.1, 2. / 6., 1.6] {
                for shape in greendesk::expanded_shapes(
                    form,
                    cut,
                    (PROJECT, HOST, ORDINAL),
                    TEXT_SIZE,
                    greendesk::PLATE_WIDTH,
                    greendesk::PLATE_HEIGHT,
                    elapsed,
                ) {
                    inks.extend(shape.branch_inks());
                }
            }
            for shape in greendesk::tab_shapes(greendesk::TAB.width, greendesk::TAB.height) {
                inks.extend(shape.branch_inks());
            }
            for shape in greendesk::tab_icon_shapes(form, cut) {
                inks.extend(shape.branch_inks());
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
    // The Atlas `vintageArt` i = 12 `enamel` for fixture 01's dye: `i = 12` is
    // in the dyed-white list, so `L` becomes `mix(dye, white, .83)` = #FCE0D7;
    // the desktop green `#00945c` takes the generic `.42` share and dyes to
    // #97461D, the dark ink `K` to #160D0B, and the pure black `Z` stays black.
    assert_eq!(greendesk::enamel(greendesk::DESK, dye), 0x0097_461D);
    assert_eq!(greendesk::enamel(greendesk::PAPER, dye), 0x00FC_E0D7);
    assert_eq!(greendesk::enamel(greendesk::BLACK, dye), 0x0000_0000);
    assert_eq!(greendesk::enamel(greendesk::INK, dye), 0x0016_0D0B);
    // The dyed white is the special case, not the generic formula: `#ffffff`
    // has strength 0 and would otherwise keep its own white.
    assert_eq!(
        greendesk::enamel(greendesk::WHITE, dye),
        palette::blend(dye, 0x00FF_FFFF, greendesk::WHITE_DYE_SHARE)
    );
    assert_ne!(greendesk::enamel(greendesk::PAPER, dye), 0x00FF_FFFF);
    // The object bank's own stops dye the same way: its silver `G = #c0c0c0`,
    // grey `V = #808080`, yellow folder and leaf LED.
    assert_eq!(greendesk::enamel(0x00C0_C0C0, dye), 0x00D7_B5AA);
    assert_eq!(greendesk::enamel(0x0080_8080, dye), 0x00AE_6954);
    assert_eq!(greendesk::enamel(0x00FF_CF26, dye), 0x00F7_AB7B);
    assert_eq!(greendesk::enamel(0x0054_EE84, dye), 0x00DA_9E73);
    // In Mono the tonal values are neutral: the desktop green is #616161, the
    // dyed white and the black stay white and black, and the ink `K` is
    // #101010.
    assert_eq!(palette::neutral(greendesk::DESK), 0x0061_6161);
    assert_eq!(palette::neutral(greendesk::PAPER), 0x00FF_FFFF);
    assert_eq!(palette::neutral(greendesk::BLACK), 0x0000_0000);
    assert_eq!(palette::neutral(greendesk::INK), 0x0010_1010);
    assert!(
        luminance(greendesk::enamel(greendesk::INK, dye))
            < luminance(greendesk::enamel(greendesk::PAPER, dye))
    );
}

#[test]
fn the_colour_modes_use_the_shared_ramps() {
    let theme = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let hue = hue_of(Tint::Custom(0x6641CF), &theme);
    for raw in branch_inks() {
        assert_eq!(
            greendesk::paint_raw(raw, 0xED4816, ColorMode::Full, hue),
            greendesk::enamel(raw, 0xED4816),
            "Full: {raw:06x}"
        );
        assert_eq!(
            greendesk::paint_raw(raw, 0xED4816, ColorMode::Monochrome, hue),
            palette::neutral(raw),
            "Mono: {raw:06x}"
        );
        assert_eq!(
            greendesk::paint_raw(raw, 0xED4816, ColorMode::Tinted, hue),
            palette::tinted(raw, hue),
            "Tinted: {raw:06x}"
        );
        assert_eq!(greendesk::mode_stop(raw, ColorMode::Full, hue), raw);
        assert_eq!(
            greendesk::mode_stop(raw, ColorMode::Monochrome, hue),
            palette::neutral(raw)
        );
        assert_eq!(
            greendesk::mode_stop(raw, ColorMode::Tinted, hue),
            palette::tinted(raw, hue)
        );
    }
}

#[test]
fn the_paper_takes_the_dyed_white_and_the_mode_ramps() {
    let theme = Theme::builtin("Default").expect("the default theme");
    let light = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let hue = hue_of(Tint::Theme, &light);
    let field = Field::Pale;
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let wash =
            Wash::of(0, mode, field, Tint::Theme, theme.primary()).expect("a wash for dye 0");
        let stocked = greendesk::stock(wash, mode, hue);
        assert_eq!(
            stocked.ground,
            greendesk::field_ink(wash.mark, mode, hue),
            "{mode:?}"
        );
        assert_eq!(stocked.stock, stocked.ground, "{mode:?}");
    }
    assert_eq!(
        greendesk::field_ink(0xED4816, ColorMode::Full, hue),
        greendesk::enamel(greendesk::PAPER, 0xED4816)
    );
    assert_eq!(
        greendesk::field_ink(0xED4816, ColorMode::Monochrome, hue),
        palette::neutral(greendesk::PAPER)
    );
    assert_eq!(
        greendesk::field_ink(0xED4816, ColorMode::Tinted, hue),
        palette::tinted(greendesk::PAPER, hue)
    );
    // The dyed white paper is light for every dye in every mode in both themes:
    // 0.726 to 0.854 in Full colour and white in Mono and Tinted, so the plate
    // stands on a pale field in all of them.
    for dye in 0..20u8 {
        for theme in [&theme, &light] {
            for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
                for tint in [Tint::Theme, Tint::Custom(0x000000), Tint::Custom(0xffffff)] {
                    let reading = reading_of(dye, mode, tint, theme);
                    assert!(
                        luminance(reading.ground) > 0.5,
                        "dye {dye} {mode:?} {tint:?}: the paper is dark ({:.3})",
                        luminance(reading.ground)
                    );
                    // AX-02 only ever steps the paper toward white, so the
                    // reading's ground is at least as light as the dyed white
                    // the branch maps.
                    let paper = greendesk::field_ink(reading.mark, mode, hue_of(tint, theme));
                    assert!(
                        luminance(reading.ground) >= luminance(paper),
                        "dye {dye} {mode:?} {tint:?}: the paper darkened"
                    );
                }
            }
        }
    }
    // The desktop dye is decoration: it keeps the branch's own mapping rather
    // than the reading's paper.
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let reading = reading_of(0, mode, Tint::Theme, &theme);
        let desk = greendesk::paint_ink(greendesk::DESK, reading, mode, hue);
        assert_eq!(
            desk,
            greendesk::paint_raw(greendesk::DESK, reading.mark, mode, hue)
        );
        assert_ne!(
            desk, reading.ground,
            "{mode:?}: the desktop is not the paper"
        );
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
                    let paper = reading.ground;
                    let title = greendesk::title_ink(reading, mode, hue);
                    let word = greendesk::word_ink(reading, mode, hue);
                    let held = greendesk::held_ink(greendesk::INK, reading, mode, hue);
                    let label = format!("{mode:?} {tint:?} dye {dye}");
                    assert_eq!(
                        greendesk::paint_ink(greendesk::PAPER, reading, mode, hue),
                        paper,
                        "{label}: the paper resolves to the reading's own"
                    );
                    assert_eq!(
                        greendesk::paint_ink(greendesk::WHITE, reading, mode, hue),
                        paper,
                        "{label}: every white is the paper"
                    );
                    assert_eq!(
                        greendesk::paint_ink(greendesk::INK, reading, mode, hue),
                        word,
                        "{label}: the dark ink takes its held value"
                    );
                    assert!(
                        ratio(title, paper) >= palette::TEXT_CONTRAST,
                        "{label}: the title reads on the paper ({:.2})",
                        ratio(title, paper)
                    );
                    assert!(
                        ratio(word, paper) >= palette::TEXT_CONTRAST,
                        "{label}: the host and DISK line read on the paper ({:.2})",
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
                        greendesk::paint_ink(greendesk::BLACK, reading, mode, hue),
                        0x0000_0000,
                        "{label}: the black stays black"
                    );
                    assert!(
                        ratio(0x0000_0000, paper) >= palette::GRAPHIC_CONTRAST,
                        "{label}: the hatch and edges read on the paper"
                    );
                    if mode == ColorMode::Monochrome {
                        for raw in [
                            greendesk::DESK,
                            greendesk::PAPER,
                            greendesk::BLACK,
                            greendesk::INK,
                        ] {
                            let painted = greendesk::paint_ink(raw, reading, mode, hue);
                            assert!(
                                spread(painted) <= 1,
                                "{label}: {raw:06x} -> {painted:06x} carries a hue in Mono"
                            );
                        }
                        for raw in [title, word, held] {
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

/// The contrast floors one reading must clear on Green Desk's plate: the words
/// over the paper they are painted on, the dye and contour over the ground, the
/// edge against both the plate and the page, and — in Mono — that every raw ink
/// the branch derives is neutral.
fn check_reading(reading: Reading, mode: ColorMode, theme: &Theme, tint: Tint, label: &str) {
    let hue = hue_of(tint, theme);
    let paper = reading.ground;
    let title = greendesk::title_ink(reading, mode, hue);
    let word = greendesk::word_ink(reading, mode, hue);
    assert!(
        ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: text on the paper"
    );
    assert!(
        ratio(reading.muted, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: muted text on the paper"
    );
    assert!(
        ratio(title, paper) >= palette::TEXT_CONTRAST,
        "{label}: the title on the paper"
    );
    assert!(
        ratio(word, paper) >= palette::TEXT_CONTRAST,
        "{label}: the host and DISK line on the paper"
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
    assert_eq!(
        greendesk::paint_ink(greendesk::PAPER, reading, mode, hue),
        paper
    );
    assert_eq!(
        greendesk::paint_ink(greendesk::INK, reading, mode, hue),
        word
    );
    if mode == ColorMode::Monochrome {
        for raw in branch_inks() {
            let painted = greendesk::paint_raw(raw, reading.mark, mode, hue);
            assert!(
                spread(painted) <= 1,
                "{label}: {raw:06x} -> {painted:06x} carries a hue in Mono"
            );
        }
        for colour in [paper, title, word] {
            assert!(
                spread(colour) <= 1,
                "{label}: {colour:06x} carries a hue in Mono"
            );
        }
    }
}

#[test]
fn greendesk_inks_hold_their_contrast_in_every_mode_on_both_themes() {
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
            for role in [Role::Initials, Role::Host, Role::Ordinal, Role::Code] {
                let ink = greendesk::line_ink(role, reading);
                assert!(
                    ratio(ink, reading.ground) >= palette::TEXT_CONTRAST,
                    "{mode:?} dye {dye} {role:?}: the folded line reads on the paper ({:.2})",
                    ratio(ink, reading.ground)
                );
            }
        }
    }
}

#[test]
fn the_production_reading_keeps_greendesk_on_its_pale_field() {
    let config = crate::config::Config::default();
    let placement = placed(&greendesk_identity(PROJECT), Density::Expanded);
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
                "{name} {mode:?}: the production reading is the dyed paper's field"
            );
            let hue = hue_of(Tint::Theme, &theme);
            let word = greendesk::word_ink(reading, mode, hue);
            assert!(
                ratio(word, reading.ground) >= palette::TEXT_CONTRAST,
                "{name} {mode:?}: the host and DISK line read on the paper"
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
