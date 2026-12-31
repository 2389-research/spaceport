// ABOUTME: Pins Truss's inks (PRD §38): the polarity-driven stock, the accent, the reverse hatch and the folded contrast.
// ABOUTME: Headless: the readings are the shared model's and the ratios are the real painted pairs.
use super::*;

use super::truss::{TEXT_SIZE, placed, reading_of, truss_identity};
use crate::identity::truss;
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
fn the_pale_stock_and_deep_ground_follow_the_interface() {
    let dark = Theme::builtin("Default").expect("the default dark theme");
    let light = Theme::builtin("Catppuccin Latte").expect("the light theme");
    assert_ne!(crate::caption::dark(&dark), crate::caption::dark(&light));
    // The Atlas `newInk` for `k = 12` follows the interface: `dark = theme === 1`
    // (k is in neither `[7,8,9,13]` nor `[6,11,14]`), so a light theme draws
    // the `#f9fbfc` stock and a dark theme the deep ground.
    let pale_wash = Wash::of(
        0,
        ColorMode::Full,
        Field::Pale,
        Tint::Theme,
        light.primary(),
    )
    .expect("a dye");
    let stocked = truss::stock(pale_wash, ColorMode::Full, Field::Pale);
    assert_eq!(truss::STOCK, 0xF9FBFC);
    assert_eq!(truss::STOCK_SHARE, 0.16);
    assert_eq!(
        stocked.ground,
        palette::blend(truss::STOCK, pale_wash.mark, 0.16)
    );
    assert_eq!(
        stocked.stock, stocked.ground,
        "the diamond box carries no other stock"
    );
    assert!(luminance(stocked.ground) > 0.5);
    // In Mono and Tinted the pale stock is the mapped dye mixed 86% to white.
    for mode in [ColorMode::Monochrome, ColorMode::Tinted] {
        let wash = Wash::of(0, mode, Field::Pale, Tint::Theme, light.primary()).expect("a dye");
        let stocked = truss::stock(wash, mode, Field::Pale);
        assert_eq!(truss::MODE_STOCK_SHARE, 0.86);
        assert_eq!(stocked.ground, palette::blend(wash.mark, 0xffffff, 0.86));
    }
    // On the deep field the shared model's 74% black ground is the Atlas's
    // Full-colour `newInk` `mix(a, black, .74)`.
    let deep_wash =
        Wash::of(0, ColorMode::Full, Field::Deep, Tint::Theme, dark.primary()).expect("a dye");
    let deep = truss::stock(deep_wash, ColorMode::Full, Field::Deep);
    assert_eq!(deep.ground, palette::blend(deep_wash.mark, 0x000000, 0.74));
    assert_eq!(
        deep.ground, deep_wash.ground,
        "the deep field keeps the shared model's ground"
    );
    assert!(luminance(deep.ground) < 0.1);
    assert_ne!(deep.ground, stocked.ground);
}

#[test]
fn the_fixture_pigments_take_the_atlas_inks() {
    let dark = Theme::builtin("Default").expect("the default dark theme");
    let light = Theme::builtin("Catppuccin Latte").expect("the light theme");
    // The pinned fixture 01 in Full on both fields: dye #ED4816, the soft ink
    // 52% toward white and the contrasting ink 84% to black on the pale field
    // or 87% to white on the deep one.
    let light_reading = reading_of(0, ColorMode::Full, Tint::Theme, &light);
    let dark_reading = reading_of(0, ColorMode::Full, Tint::Theme, &dark);
    for reading in [light_reading, dark_reading] {
        assert_eq!(reading.mark, 0xED4816);
        assert_eq!(truss::SOFT_SHARE, 0.52);
        assert_eq!(
            truss::soft(reading),
            palette::blend(0xED4816, 0xffffff, 0.52)
        );
        assert_eq!(truss::soft(reading), 0xF6A78F);
        assert_eq!(truss::ink(reading, Field::Pale), 0xED4816);
        assert_eq!(truss::ink(reading, Field::Deep), 0xF6A78F);
    }
    assert_eq!(truss::DEEP_SHARE, 0.84);
    assert_eq!(
        truss::contrast(light_reading, Field::Pale),
        palette::blend(0xED4816, 0x000000, 0.84)
    );
    assert_eq!(truss::contrast(light_reading, Field::Pale), 0x260C04);
    assert_eq!(truss::PALE_SHARE, 0.87);
    assert_eq!(
        truss::contrast(dark_reading, Field::Deep),
        palette::blend(0xF6A78F, 0xffffff, 0.87)
    );
    assert_eq!(truss::contrast(dark_reading, Field::Deep), 0xFEF4F0);
    // The light field is pale and the dark field deep, whichever theme's words
    // sit on them.
    assert!(luminance(light_reading.ground) > 0.5);
    assert!(luminance(dark_reading.ground) < 0.1);
    assert_ne!(light_reading.ground, dark_reading.ground);
    for reading in [light_reading, dark_reading] {
        assert!(
            ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
            "the theme's words read on the plate"
        );
    }
}

/// The contrast floors one reading must clear on its own field: the words, the
/// accent over the ground for every rim, strap, top outline and selected fill,
/// the reverse hatch's ground over the selected dye, the folded tab's
/// contrasting ink over the ground for its outlines, fill and bar, the edge
/// against both the plate and the page, the field's polarity, and — in Mono —
/// that every ink the dye derives is a neutral value.
fn check_reading(reading: Reading, mode: ColorMode, field: Field, theme: &Theme, label: &str) {
    let accent = truss::ink(reading, field);
    let contrast = truss::contrast(reading, field);
    assert!(
        ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: text on the plate"
    );
    assert!(
        ratio(reading.muted, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: muted text on the plate"
    );
    // The rims, wall straps, top outlines and the selected plate's fill stand
    // in the accent over the ground.
    assert!(
        ratio(accent, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: the accent ({accent:06x}) on the plate ({:06x}, {:.2})",
        reading.ground,
        ratio(accent, reading.ground)
    );
    // The reverse hatch over the selected dye plate is the ground, and the
    // unselected plates hatch in the accent over their ground fill.
    assert_eq!(truss::top_fill(reading, field, true), accent);
    assert_eq!(truss::hatch_ink(reading, field, true), reading.ground);
    assert!(
        ratio(
            truss::top_fill(reading, field, true),
            truss::hatch_ink(reading, field, true)
        ) >= palette::GRAPHIC_CONTRAST,
        "{label}: the reverse hatch over the selected dye"
    );
    assert_eq!(truss::top_fill(reading, field, false), reading.ground);
    assert_eq!(truss::hatch_ink(reading, field, false), accent);
    // The folded tab outlines every diamond in the contrasting ink and fills
    // the selected layer with it; the unselected layers keep the ground.
    assert!(
        ratio(contrast, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: the folded tab's contrast ({contrast:06x}) on the plate ({:.2})",
        ratio(contrast, reading.ground)
    );
    assert_eq!(truss::tab_fill(reading, field, true), contrast);
    assert_eq!(truss::tab_fill(reading, field, false), reading.ground);
    // The plate's edge answers both the ground and the page at the graphic
    // floor in either theme.
    assert!(
        ratio(reading.edge, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: the edge on the plate ({:06x} on {:06x}, {:.2})",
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
    // The field keeps the interface's polarity.
    match field {
        Field::Pale => assert!(
            luminance(reading.ground) > 0.5,
            "{label}: the pale stock on {:.3} luminance",
            luminance(reading.ground)
        ),
        Field::Deep => assert!(
            luminance(reading.ground) < 0.5,
            "{label}: the deep ground on {:.3} luminance",
            luminance(reading.ground)
        ),
    }
    if mode != ColorMode::Monochrome {
        return;
    }
    // The theme's own text keeps its hue; every ink the dye derives is neutral.
    for colour in [
        reading.ground,
        reading.stock,
        reading.mark,
        reading.edge,
        reading.contour,
        accent,
        contrast,
        truss::soft(reading),
    ] {
        assert!(spread(colour) <= 1, "{label}: {colour:06x} carries a hue");
    }
}

#[test]
fn truss_inks_hold_their_contrast_in_every_mode_on_both_themes() {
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
        let field = Field::of(crate::caption::dark(theme));
        for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
            // The extreme white tint collapses the shared model's pale stops to
            // white, so distinct dyes can share a painted colour there; the
            // distinctness proof in `truss_cases.rs` excludes it, and every
            // floor still holds.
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
                    let label = format!("{mode:?} {tint:?} {field:?} dye {dye}");
                    check_reading(reading, mode, field, theme, &label);
                }
            }
        }
    }
}

#[test]
fn the_production_reading_keeps_truss_on_the_interface_polarity() {
    let config = crate::config::Config::default();
    let placement = placed(&truss_identity("Sidebar rewrite"), Density::Expanded);
    let dye = placement
        .display
        .commit
        .art
        .inputs
        .expect("the fixture holds a dye")
        .dye;
    for (name, deep) in [("Default", true), ("Catppuccin Latte", false)] {
        let theme = Theme::builtin(name).expect(name);
        assert_eq!(crate::caption::dark(&theme), deep, "{name}");
        let field = Field::of(deep);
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
                "{name} {mode:?}: the production reading follows the theme's polarity"
            );
            let accent = truss::ink(reading, field);
            let contrast = truss::contrast(reading, field);
            assert!(
                ratio(accent, reading.ground) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the accent reads on the plate"
            );
            assert!(
                ratio(contrast, reading.ground) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the folded contrast reads on the plate"
            );
            match field {
                Field::Pale => assert!(
                    luminance(reading.ground) > 0.5,
                    "{name} {mode:?}: the light theme keeps its pale stock"
                ),
                Field::Deep => assert!(
                    luminance(reading.ground) < 0.5,
                    "{name} {mode:?}: the dark theme keeps its deep ground"
                ),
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
    }
}
