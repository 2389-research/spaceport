// ABOUTME: Pins Workbench's Atlas vintageArt i = 2 inks: the dye-remapped enamel, the mode ramps, the dark drawer field and AX-02 floors.
// ABOUTME: Headless: the readings are the shared model's and the ratios are the real painted pairs.
use super::*;

use super::workbench::{TEXT_SIZE, hue_of, placed, reading_of, workbench_identity};
use crate::identity::workbench::{self, Ink};
use display::Density;
use palette::{Field, Reading, Wash};
use spaceport_settings::contrast::{luminance, ratio};
use spaceport_settings::{ColorMode, Theme, Tint};

/// The three channels of `colour`, for the neutral checks.
fn spread(colour: u32) -> u32 {
    let (red, green, blue) = (colour >> 16 & 255, colour >> 8 & 255, colour & 255);
    red.max(green).max(blue) - red.min(green).min(blue)
}

/// The raw fixed stop behind one ink token.
fn raw_of(ink: Ink) -> u32 {
    match ink {
        Ink::Raw(raw)
        | Ink::Outline(raw)
        | Ink::OnRail(raw)
        | Ink::TextOnDrawer(raw)
        | Ink::TextOnRail(raw) => raw,
    }
}

/// Every ink token the branch paints, over all forms, cuts, densities and the
/// wheel's two sampled frames.
fn branch_inks() -> Vec<Ink> {
    let mut inks = vec![
        Ink::TextOnDrawer(workbench::WHITE),
        Ink::TextOnDrawer(workbench::ORANGE),
        Ink::TextOnRail(workbench::DRAWER_BLUE),
        Ink::OnRail(workbench::INK),
        Ink::OnRail(workbench::PALM_GREEN),
        Ink::OnRail(workbench::ORANGE),
    ];
    for form in 0..5u8 {
        for cut in 0..4u8 {
            for elapsed in [0., 1.] {
                for shape in workbench::expanded_shapes(
                    form,
                    cut,
                    workbench::LINE_SIZE,
                    workbench::PLATE_WIDTH,
                    workbench::PLATE_HEIGHT,
                    elapsed,
                ) {
                    inks.extend(shape.inks());
                }
            }
            for shape in workbench::tab_shapes(workbench::TAB.width, workbench::TAB.height) {
                inks.extend(shape.inks());
            }
            for shape in workbench::tab_icon_shapes(form, cut) {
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
    // The Atlas `vintageArt` i = 2 `enamel` for fixture 01's dye, pinned to
    // the recorded canvas fills: the drawer `a`, the orange `o`, the dyed white
    // `L`, the dark `K` and `Z` inks, the silver and grey stops, and the object
    // family colours.
    assert_eq!(workbench::enamel(workbench::DRAWER_BLUE, dye), 0x763226);
    assert_eq!(workbench::enamel(workbench::ORANGE, dye), 0xF2692F);
    assert_eq!(workbench::enamel(workbench::WHITE, dye), 0xFCE0D7);
    assert_eq!(workbench::enamel(workbench::INK, dye), 0x160D0B);
    assert_eq!(workbench::enamel(workbench::BLACK, dye), 0x000000);
    assert_eq!(workbench::enamel(workbench::SILVER, dye), 0xD7B5AA);
    assert_eq!(workbench::enamel(workbench::GREY, dye), 0xAE6954);
    assert_eq!(workbench::enamel(workbench::YELLOW, dye), 0xF7AB7B);
    assert_eq!(workbench::enamel(workbench::PROGRAM_GREEN, dye), 0x8A3817);
    assert_eq!(workbench::enamel(workbench::PALM_GREEN, dye), 0xE27C52);
    assert_eq!(workbench::enamel(workbench::LEAF, dye), 0xDA9E73);
    assert_eq!(
        workbench::enamel(workbench::COMPUTER_BODY[0], dye),
        0xEED3BD
    );
    assert_eq!(
        workbench::enamel(workbench::COMPUTER_SCREEN[3], dye),
        0xF8B9B0
    );
    // `#ffffff` takes the special dyed white, not the generic tone body.
    assert_eq!(
        workbench::enamel(workbench::WHITE, dye),
        palette::blend(dye, workbench::WHITE, workbench::WHITE_DYE_SHARE)
    );
    assert_ne!(
        workbench::enamel(workbench::WHITE, dye),
        palette::blend(
            workbench::DRAWER_BLUE,
            palette::blend(dye, workbench::WHITE, 1.),
            0.42
        )
    );
    // The strong-share colours (strength > 38) mix .84 toward the body; the
    // greys keep .42.
    let strong_tone = palette::tone(workbench::DRAWER_BLUE);
    let strong_body = palette::blend(workbench::BLACK, dye, strong_tone * 2.);
    assert_eq!(
        workbench::enamel(workbench::DRAWER_BLUE, dye),
        palette::blend(workbench::DRAWER_BLUE, strong_body, workbench::STRONG_SHARE)
    );
    let weak_tone = palette::tone(workbench::SILVER);
    let weak_body = palette::blend(dye, workbench::WHITE, weak_tone * 2. - 1.);
    assert_eq!(
        workbench::enamel(workbench::SILVER, dye),
        palette::blend(workbench::SILVER, weak_body, workbench::WEAK_SHARE)
    );
}

#[test]
fn the_colour_modes_use_the_shared_ramps() {
    let theme = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let hue = hue_of(Tint::Custom(0x6641CF), &theme);
    for ink in branch_inks() {
        let raw = raw_of(ink);
        assert_eq!(
            workbench::paint_raw(raw, 0xED4816, ColorMode::Full, hue),
            workbench::enamel(raw, 0xED4816),
            "Full: {raw:06x}"
        );
        assert_eq!(
            workbench::paint_raw(raw, 0xED4816, ColorMode::Monochrome, hue),
            palette::neutral(raw),
            "Mono: {raw:06x}"
        );
        assert_eq!(
            workbench::paint_raw(raw, 0xED4816, ColorMode::Tinted, hue),
            palette::tinted(raw, hue),
            "Tinted: {raw:06x}"
        );
        assert_eq!(
            workbench::mode_stop(raw, ColorMode::Full, hue),
            raw,
            "Full mode_stop: {raw:06x}"
        );
        assert_eq!(
            workbench::mode_stop(raw, ColorMode::Monochrome, hue),
            palette::neutral(raw),
            "Mono mode_stop: {raw:06x}"
        );
        assert_eq!(
            workbench::mode_stop(raw, ColorMode::Tinted, hue),
            palette::tinted(raw, hue),
            "Tinted mode_stop: {raw:06x}"
        );
    }
}

#[test]
fn the_dark_drawer_takes_the_dye_enamel_and_the_mode_ramps() {
    let theme = Theme::builtin("Default").expect("the default theme");
    let light = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let hue = hue_of(Tint::Theme, &light);
    let field = Field::Deep;
    for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
        let wash =
            Wash::of(0, mode, field, Tint::Theme, theme.primary()).expect("a wash for dye 0");
        let stocked = workbench::stock(wash, mode, hue);
        let want = workbench::field_ink(wash.mark, mode, hue);
        assert_eq!(stocked.ground, want, "{mode:?}");
        assert_eq!(stocked.stock, stocked.ground, "{mode:?}");
    }
    assert_eq!(
        workbench::field_ink(0xED4816, ColorMode::Full, hue),
        workbench::enamel(workbench::DRAWER_BLUE, 0xED4816)
    );
    assert_eq!(
        workbench::field_ink(0xED4816, ColorMode::Monochrome, hue),
        palette::neutral(workbench::DRAWER_BLUE)
    );
    assert_eq!(
        workbench::field_ink(0xED4816, ColorMode::Tinted, hue),
        palette::tinted(workbench::DRAWER_BLUE, hue)
    );
    // The field is the dark drawer in both themes and every mode.
    for theme in [&theme, &light] {
        for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
            let reading = reading_of(0, mode, Tint::Theme, theme);
            assert!(
                luminance(reading.ground) < 0.32,
                "{mode:?}: the drawer is dark ({:06x})",
                reading.ground
            );
            let rail = workbench::rail_ink(reading, mode, workbench::hue(Tint::Theme, theme));
            assert!(
                ratio(rail, reading.ground) >= palette::GRAPHIC_CONTRAST,
                "{mode:?}: the pale rail reads on the drawer"
            );
        }
    }
}

/// The edge floor on a dark plate: it answers the drawer on a dark page, and
/// on a pale page it must line either the plate or the page (a dark plate on a
/// pale page cannot always take one pole that clears both, as Gold Seam and
/// Raster Rush record).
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
            "{label}: nothing separates the drawer from a pale page"
        );
    }
}

/// The contrast floors one reading and its branch tokens must clear: the words
/// over the drawer, the rail over the drawer, the project label and orange
/// insert over the rail, the object outlines and orange accents over the drawer,
/// and — in Mono — that every ink the branch derives is neutral.
fn check_reading(reading: Reading, mode: ColorMode, theme: &Theme, tint: Tint, label: &str) {
    let hue = hue_of(tint, theme);
    let rail = workbench::rail_ink(reading, mode, hue);
    assert!(
        ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: text on the drawer"
    );
    assert!(
        ratio(reading.muted, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: muted text on the drawer"
    );
    for (name, ink) in [
        ("the outline K", Ink::Outline(workbench::INK)),
        ("the shadow Z", Ink::Outline(workbench::BLACK)),
        ("the orange accent", Ink::Outline(workbench::ORANGE)),
    ] {
        let colour = workbench::paint_ink(ink, reading, mode, hue);
        assert!(
            ratio(colour, reading.ground) >= palette::GRAPHIC_CONTRAST,
            "{label}: {name} ({colour:06x}) on the drawer ({:06x}, {:.2})",
            reading.ground,
            ratio(colour, reading.ground)
        );
    }
    for (name, ink) in [
        ("the host", Ink::TextOnDrawer(workbench::WHITE)),
        ("the UNIT line", Ink::TextOnDrawer(workbench::ORANGE)),
    ] {
        let colour = workbench::paint_ink(ink, reading, mode, hue);
        assert!(
            ratio(colour, reading.ground) >= palette::TEXT_CONTRAST,
            "{label}: {name} ({colour:06x}) on the drawer"
        );
    }
    for (name, ink) in [
        ("the project label", Ink::TextOnRail(workbench::DRAWER_BLUE)),
        ("the orange insert", Ink::OnRail(workbench::ORANGE)),
        ("the palm symbol", Ink::OnRail(workbench::INK)),
    ] {
        let colour = workbench::paint_ink(ink, reading, mode, hue);
        let target = if name == "the project label" {
            palette::TEXT_CONTRAST
        } else {
            palette::GRAPHIC_CONTRAST
        };
        assert!(
            ratio(colour, rail) >= target,
            "{label}: {name} ({colour:06x}) on the pale rail ({rail:06x}, {:.2})",
            ratio(colour, rail)
        );
    }
    assert!(
        ratio(reading.mark, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: the dye on the drawer"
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
        workbench::paint_ink(Ink::Raw(workbench::DRAWER_BLUE), reading, mode, hue),
        reading.ground
    );
    if mode == ColorMode::Monochrome {
        for ink in branch_inks() {
            let painted = workbench::paint_ink(ink, reading, mode, hue);
            assert!(
                spread(painted) <= 1,
                "{label}: {ink:?} -> {painted:06x} carries a hue in Mono"
            );
        }
    }
}

#[test]
fn workbench_inks_hold_their_contrast_in_every_mode_on_both_themes() {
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
fn the_production_reading_keeps_workbench_on_its_dark_drawer() {
    let config = crate::config::Config::default();
    let placement = placed(&workbench_identity("Sidebar rewrite"), Density::Expanded);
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
                "{name} {mode:?}: the production reading is the dark vintage drawer"
            );
            assert!(
                luminance(reading.ground) < 0.32,
                "{name} {mode:?}: the drawer stays dark"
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
