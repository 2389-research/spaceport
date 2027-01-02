// ABOUTME: Pins Filer's Atlas vintageArt i = 13 inks: the generic enamel with no dyed-white special, the VS-06 mode ramps, the white directory ground and the held inks.
// ABOUTME: Headless: the readings are the shared model's and the ratios are the real painted pairs.
use super::*;

use super::filer::{PROJECT, TEXT_SIZE, filer_identity, hue_of, placed, reading_of};
use crate::identity::filer;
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
            for elapsed in [0., 0.3, 1.6] {
                for shape in filer::plate_shapes(
                    form,
                    cut,
                    filer::SAMPLE_DETAIL,
                    TEXT_SIZE,
                    filer::PLATE_WIDTH,
                    filer::PLATE_HEIGHT,
                    elapsed,
                ) {
                    inks.extend(shape.branch_inks());
                }
            }
            for shape in
                filer::tab_shapes(filer::TAB.width, filer::TAB.height, filer::SAMPLE_DETAIL)
            {
                inks.extend(shape.branch_inks());
            }
            for shape in filer::tab_icon_shapes(form, cut, filer::TAB.height) {
                inks.extend(shape.branch_inks());
            }
        }
    }
    inks.sort_unstable();
    inks.dedup();
    inks
}

#[test]
fn the_enamel_matches_the_atlas_i_thirteen_formula() {
    let dye = 0xED4816;
    // The Atlas `vintageArt` i = 13 `enamel`: `i = 13` is in neither special
    // list, so the pale `L = #ffffff` keeps its own white and the pure black
    // `Z = #000000` its black.
    assert_eq!(filer::enamel(filer::PAPER, dye), 0x00FF_FFFF);
    assert_eq!(filer::enamel(filer::WHITE, dye), 0x00FF_FFFF);
    assert_eq!(filer::enamel(filer::BLACK, dye), 0x0000_0000);
    // A flat colour takes the `.42` share toward its tone body: the stone
    // `G = #c0c0c0` (tone 0.753) mixes `mix(dye, white, 2v − 1)` and the dark
    // ink `K = #101010` (tone 0.063) mixes `mix(black, dye, 2v)`.
    let stone_body = palette::blend(dye, 0x00FF_FFFF, 2. * palette::tone(filer::STONE) - 1.);
    assert_eq!(
        filer::enamel(filer::STONE, dye),
        palette::blend(filer::STONE, stone_body, filer::WEAK_SHARE)
    );
    let ink_body = palette::blend(filer::BLACK, dye, 2. * palette::tone(filer::INK));
    assert_eq!(
        filer::enamel(filer::INK, dye),
        palette::blend(filer::INK, ink_body, filer::WEAK_SHARE)
    );
    // The warm title `#eece97` has channel strength 87 > 38, so it takes the
    // `.84` share: the branch's "dye the title".
    assert_eq!(filer::STRONG_THRESHOLD, 38);
    assert_eq!(
        (filer::STRONG_SHARE, filer::WEAK_SHARE),
        (0.84, 0.42),
        "the strong share dyes further toward the body than the weak one"
    );
    let title_body = palette::blend(dye, 0x00FF_FFFF, 2. * palette::tone(filer::TITLE) - 1.);
    assert_eq!(
        filer::enamel(filer::TITLE, dye),
        palette::blend(filer::TITLE, title_body, filer::STRONG_SHARE)
    );
    assert_ne!(filer::enamel(filer::TITLE, dye), filer::TITLE);
    // The two stipple inks are flat greys too, so they take the `.42` share
    // and stay on either side of the stone field.
    assert_eq!(
        filer::enamel(filer::STIP_DARK, dye),
        palette::blend(
            filer::STIP_DARK,
            palette::blend(dye, 0x00FF_FFFF, 2. * palette::tone(filer::STIP_DARK) - 1.),
            filer::WEAK_SHARE
        )
    );
    assert_eq!(
        filer::enamel(filer::STIP_PALE, dye),
        palette::blend(
            filer::STIP_PALE,
            palette::blend(dye, 0x00FF_FFFF, 2. * palette::tone(filer::STIP_PALE) - 1.),
            filer::WEAK_SHARE
        )
    );
    assert!(
        luminance(filer::enamel(filer::INK, dye)) < luminance(filer::enamel(filer::PAPER, dye)),
        "the dark ink stays darker than the white directory"
    );
}

#[test]
fn the_colour_modes_use_the_shared_ramps() {
    let theme = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let hue = hue_of(Tint::Custom(0x6641CF), &theme);
    for raw in branch_inks() {
        assert_eq!(
            filer::paint_raw(raw, 0xED4816, ColorMode::Full, hue),
            filer::enamel(raw, 0xED4816),
            "Full: {raw:06x}"
        );
        assert_eq!(
            filer::paint_raw(raw, 0xED4816, ColorMode::Monochrome, hue),
            palette::neutral(raw),
            "Mono: {raw:06x}"
        );
        assert_eq!(
            filer::paint_raw(raw, 0xED4816, ColorMode::Tinted, hue),
            palette::tinted(raw, hue),
            "Tinted: {raw:06x}"
        );
        assert_eq!(filer::mode_stop(raw, ColorMode::Full, hue), raw);
        assert_eq!(
            filer::mode_stop(raw, ColorMode::Monochrome, hue),
            palette::neutral(raw)
        );
        assert_eq!(
            filer::mode_stop(raw, ColorMode::Tinted, hue),
            palette::tinted(raw, hue)
        );
    }
}

#[test]
fn the_directory_takes_the_white_paper_and_the_mode_ramps() {
    let theme = Theme::builtin("Default").expect("the default theme");
    let light = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let hue = hue_of(Tint::Theme, &light);
    let field = Field::Pale;
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let wash =
            Wash::of(0, mode, field, Tint::Theme, theme.primary()).expect("a wash for dye 0");
        let stocked = filer::stock(wash, mode, hue);
        assert_eq!(
            stocked.ground,
            filer::field_ink(wash.mark, mode, hue),
            "{mode:?}"
        );
        assert_eq!(stocked.stock, stocked.ground, "{mode:?}");
    }
    // `i = 13` has no dyed-white special, so the directory is white in every
    // mode and dye: the plate always stands on a pale field.
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        assert_eq!(
            filer::field_ink(0xED4816, mode, hue),
            0x00FF_FFFF,
            "{mode:?}"
        );
    }
    for dye in 0..20u8 {
        for theme in [&theme, &light] {
            for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
                for tint in [Tint::Theme, Tint::Custom(0x000000), Tint::Custom(0xffffff)] {
                    let reading = reading_of(dye, mode, tint, theme);
                    assert_eq!(
                        reading.ground, 0x00FF_FFFF,
                        "dye {dye} {mode:?} {tint:?}: the directory is not white"
                    );
                    assert!(
                        luminance(reading.ground) > 0.5,
                        "dye {dye} {mode:?} {tint:?}: the paper is dark"
                    );
                }
            }
        }
    }
    // The stone field and the warm bar are decoration: they keep the branch's
    // own mapping rather than the reading's paper.
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let reading = reading_of(0, mode, Tint::Theme, &theme);
        for raw in [filer::STONE, filer::TITLE, filer::STIP_DARK] {
            let painted = filer::paint_ink(raw, reading, mode, hue);
            assert_eq!(painted, filer::paint_raw(raw, reading.mark, mode, hue));
            assert_ne!(painted, reading.ground, "{mode:?}: {raw:06x} is the paper");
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
                    let paper = reading.ground;
                    let word = filer::word_ink(reading, mode, hue);
                    let bar = filer::bar_fill(reading, mode, hue);
                    let header = filer::bar_ink(reading, mode, hue);
                    let held = filer::held_ink(filer::INK, reading, mode, hue);
                    let label = format!("{mode:?} {tint:?} dye {dye}");
                    assert_eq!(
                        filer::paint_ink(filer::PAPER, reading, mode, hue),
                        paper,
                        "{label}: the paper resolves to the reading's own"
                    );
                    assert_eq!(
                        filer::paint_ink(filer::INK, reading, mode, hue),
                        word,
                        "{label}: the dark ink takes its held value"
                    );
                    assert_eq!(
                        filer::bar_fill(reading, mode, hue),
                        filer::paint_raw(filer::TITLE, reading.mark, mode, hue),
                        "{label}: the warm bar is the branch's mapping"
                    );
                    assert!(
                        ratio(word, paper) >= palette::TEXT_CONTRAST,
                        "{label}: the project and tag read on the paper ({:.2})",
                        ratio(word, paper)
                    );
                    assert!(
                        ratio(header, bar) >= palette::TEXT_CONTRAST,
                        "{label}: the path header reads on the warm bar ({:.2})",
                        ratio(header, bar)
                    );
                    assert!(
                        luminance(bar) > luminance(header),
                        "{label}: the warm bar is lighter than its header ink"
                    );
                    assert!(
                        ratio(held, paper) >= palette::GRAPHIC_CONTRAST,
                        "{label}: the object's held strokes read on the paper ({:.2})",
                        ratio(held, paper)
                    );
                    // The pure black `Z` is black in every mode and clears the
                    // paper with no hold of its own.
                    assert_eq!(
                        filer::paint_ink(filer::BLACK, reading, mode, hue),
                        0x0000_0000,
                        "{label}: the black stays black"
                    );
                    assert!(
                        ratio(0x0000_0000, paper) >= palette::GRAPHIC_CONTRAST,
                        "{label}: the plate edge, glyphs and arrows read on the paper"
                    );
                    if mode == ColorMode::Monochrome {
                        for raw in [
                            filer::STONE,
                            filer::TITLE,
                            filer::STIP_DARK,
                            filer::STIP_PALE,
                            filer::PAPER,
                            filer::BLACK,
                            filer::INK,
                            filer::BEVEL_LIGHT,
                            filer::GREY,
                        ] {
                            let painted = filer::paint_ink(raw, reading, mode, hue);
                            assert!(
                                spread(painted) <= 1,
                                "{label}: {raw:06x} -> {painted:06x} carries a hue in Mono"
                            );
                        }
                        for raw in [word, bar, header, held] {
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

/// The contrast floors one reading must clear on Filer's plate: the words over
/// the paper and the warm bar they are painted on, the dye and contour over the
/// ground, the edge against both the plate and the page, and — in Mono — that
/// every raw ink the branch derives is neutral.
fn check_reading(reading: Reading, mode: ColorMode, theme: &Theme, tint: Tint, label: &str) {
    let hue = hue_of(tint, theme);
    let paper = reading.ground;
    let word = filer::word_ink(reading, mode, hue);
    let bar = filer::bar_fill(reading, mode, hue);
    let header = filer::bar_ink(reading, mode, hue);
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
        "{label}: the project and tag on the paper"
    );
    assert!(
        ratio(header, bar) >= palette::TEXT_CONTRAST,
        "{label}: the path header on the warm bar"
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
    assert_eq!(filer::paint_ink(filer::PAPER, reading, mode, hue), paper);
    assert_eq!(filer::paint_ink(filer::INK, reading, mode, hue), word);
    if mode == ColorMode::Monochrome {
        for raw in branch_inks() {
            let painted = filer::paint_raw(raw, reading.mark, mode, hue);
            assert!(
                spread(painted) <= 1,
                "{label}: {raw:06x} -> {painted:06x} carries a hue in Mono"
            );
        }
        for colour in [paper, word, bar, header] {
            assert!(
                spread(colour) <= 1,
                "{label}: {colour:06x} carries a hue in Mono"
            );
        }
    }
}

#[test]
fn filer_inks_hold_their_contrast_in_every_mode_on_both_themes() {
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
fn the_folded_line_holds_its_role_inks_over_the_warm_bar() {
    let theme = Theme::builtin("Catppuccin Latte").expect("a light theme");
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        for dye in 0..20u8 {
            let reading = reading_of(dye, mode, Tint::Theme, &theme);
            let hue = hue_of(Tint::Theme, &theme);
            let bar = filer::bar_fill(reading, mode, hue);
            for role in [Role::Initials, Role::Host, Role::Ordinal, Role::Code] {
                let ink = filer::line_ink(role, reading, mode, hue);
                assert!(
                    ratio(ink, bar) >= palette::TEXT_CONTRAST,
                    "{mode:?} dye {dye} {role:?}: the folded line reads on the warm bar ({:.2})",
                    ratio(ink, bar)
                );
            }
        }
    }
}

#[test]
fn the_production_reading_keeps_filer_on_its_pale_field() {
    let config = crate::config::Config::default();
    let placement = placed(&filer_identity(PROJECT), Density::Expanded);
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
                "{name} {mode:?}: the production reading is the white directory's field"
            );
            let hue = hue_of(Tint::Theme, &theme);
            let word = filer::word_ink(reading, mode, hue);
            let bar = filer::bar_fill(reading, mode, hue);
            let header = filer::bar_ink(reading, mode, hue);
            assert!(
                ratio(word, reading.ground) >= palette::TEXT_CONTRAST,
                "{name} {mode:?}: the project and tag read on the paper"
            );
            assert!(
                ratio(header, bar) >= palette::TEXT_CONTRAST,
                "{name} {mode:?}: the path header reads on the warm bar"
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
