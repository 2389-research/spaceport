// ABOUTME: Pins Professional's Atlas vintageArt i = 5 inks: the dye-remapped enamel with its #000080 re-dye, the mode ramps, the pale field, the graduated title and AX-02 floors.
// ABOUTME: Headless: the readings are the shared model's and the ratios are the real painted pairs.
use super::*;

use super::professional::{TEXT_SIZE, hue_of, placed, professional_identity, reading_of};
use crate::identity::professional;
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
            for elapsed in [0., 0.1, 0.8, 1.6] {
                for shape in professional::expanded_shapes(
                    form,
                    cut,
                    professional::LINE_SIZE,
                    professional::PLATE_WIDTH,
                    professional::PLATE_HEIGHT,
                    elapsed,
                ) {
                    inks.extend(shape.inks());
                }
            }
            for shape in professional::tab_shapes(professional::TAB.width, professional::TAB.height)
            {
                inks.extend(shape.inks());
            }
            for shape in professional::tab_icon_shapes(form, cut) {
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
    // The Atlas `vintageArt` i = 5 `enamel` for fixture 01's dye, pinned to the
    // recorded canvas fills: the warm gray chassis, the light icon well, the
    // graduated title's two stops, the dark `K` and `Z` inks, the shade `V`, the
    // nav strip, the separator rules and the signal bars.
    assert_eq!(professional::enamel(professional::CHASSIS, dye), 0xE3C7BB);
    assert_eq!(professional::enamel(professional::WELL, dye), 0xF4EBEB);
    assert_eq!(
        professional::enamel(professional::TITLE_DARK, dye),
        0x411917
    );
    assert_eq!(
        professional::enamel(professional::TITLE_LIGHT, dye),
        0xEAB2A6
    );
    assert_eq!(professional::enamel(professional::INK, dye), 0x160D0B);
    assert_eq!(professional::enamel(professional::BLACK, dye), 0x000000);
    assert_eq!(professional::enamel(professional::GREY, dye), 0xAE6954);
    assert_eq!(professional::enamel(professional::SILVER, dye), 0xD7B5AA);
    assert_eq!(professional::enamel(professional::NAV, dye), 0x7A2F20);
    assert_eq!(professional::enamel(professional::RULES[0], dye), 0xF59360);
    assert_eq!(professional::enamel(professional::RULES[1], dye), 0xD4583E);
    assert_eq!(professional::enamel(professional::RULES[2], dye), 0xE39C8C);
    assert_eq!(professional::enamel(professional::BAR_LIT, dye), 0xA94532);
    assert_eq!(professional::enamel(professional::BAR_DARK, dye), 0xF0C8BF);
    // `i = 5` is not in the `#ffffff` dyed-white list [0, 2, 12, 14], so the
    // document stays white and the title's white stays white.
    assert_eq!(professional::enamel(professional::WHITE, dye), 0xFFFFFF);
    assert_eq!(
        professional::enamel(professional::WHITE, dye),
        palette::blend(
            professional::WHITE,
            palette::blend(dye, professional::WHITE, 1.),
            0.42
        )
    );
    // `i` in {1, 5, 15} re-dyes the Atlas `#000080` toward black.
    assert_eq!(professional::enamel(professional::NAVY, dye), 0x72230B);
    assert_eq!(
        professional::enamel(professional::NAVY, dye),
        palette::blend(dye, professional::BLACK, professional::NAVY_DYE_SHARE)
    );
    assert_ne!(
        professional::enamel(professional::NAVY, dye),
        palette::blend(
            professional::NAVY,
            palette::blend(dye, professional::WHITE, 1.),
            0.42
        ),
        "the #000080 case is the branch's own, not the generic tone body"
    );
    // A colour below the tone pivot takes the dark body `mix(black, dye, 2v)`;
    // one above it takes `mix(dye, white, 2v − 1)`. Both of these are strong
    // (strength > 38), so they mix .84 toward that body, while the greys keep
    // .42.
    let nav_tone = palette::tone(professional::NAV);
    let nav_body = palette::blend(professional::BLACK, dye, nav_tone * 2.);
    assert_eq!(
        professional::enamel(professional::NAV, dye),
        palette::blend(professional::NAV, nav_body, professional::STRONG_SHARE)
    );
    let strong_tone = palette::tone(professional::RULES[2]);
    let strong_body = palette::blend(dye, professional::WHITE, strong_tone * 2. - 1.);
    assert_eq!(
        professional::enamel(professional::RULES[2], dye),
        palette::blend(
            professional::RULES[2],
            strong_body,
            professional::STRONG_SHARE
        )
    );
    let weak_tone = palette::tone(professional::CHASSIS);
    let weak_body = palette::blend(dye, professional::WHITE, weak_tone * 2. - 1.);
    assert_eq!(
        professional::enamel(professional::CHASSIS, dye),
        palette::blend(professional::CHASSIS, weak_body, professional::WEAK_SHARE)
    );
}

#[test]
fn the_colour_modes_use_the_shared_ramps() {
    let theme = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let hue = hue_of(Tint::Custom(0x6641CF), &theme);
    for raw in branch_inks() {
        assert_eq!(
            professional::paint_raw(raw, 0xED4816, ColorMode::Full, hue),
            professional::enamel(raw, 0xED4816),
            "Full: {raw:06x}"
        );
        assert_eq!(
            professional::paint_raw(raw, 0xED4816, ColorMode::Monochrome, hue),
            palette::neutral(raw),
            "Mono: {raw:06x}"
        );
        assert_eq!(
            professional::paint_raw(raw, 0xED4816, ColorMode::Tinted, hue),
            palette::tinted(raw, hue),
            "Tinted: {raw:06x}"
        );
        assert_eq!(
            professional::mode_stop(raw, ColorMode::Full, hue),
            raw,
            "Full mode_stop: {raw:06x}"
        );
        assert_eq!(
            professional::mode_stop(raw, ColorMode::Monochrome, hue),
            palette::neutral(raw),
            "Mono mode_stop: {raw:06x}"
        );
        assert_eq!(
            professional::mode_stop(raw, ColorMode::Tinted, hue),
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
        let stocked = professional::stock(wash, mode, hue);
        let want = match mode {
            ColorMode::Full => professional::field_ink(wash.mark, mode, hue),
            ColorMode::Monochrome | ColorMode::Tinted => {
                palette::blend(wash.mark, 0xffffff, professional::MODE_STOCK_SHARE)
            }
        };
        assert_eq!(stocked.ground, want, "{mode:?}");
        assert_eq!(stocked.stock, stocked.ground, "{mode:?}");
    }
    assert_eq!(
        professional::field_ink(0xED4816, ColorMode::Full, hue),
        professional::enamel(professional::CHASSIS, 0xED4816)
    );
    assert_eq!(
        professional::field_ink(0xED4816, ColorMode::Monochrome, hue),
        palette::neutral(professional::CHASSIS)
    );
    assert_eq!(
        professional::field_ink(0xED4816, ColorMode::Tinted, hue),
        palette::tinted(professional::CHASSIS, hue)
    );
    // The chassis maps pale for every dye in every mode in both themes, so the
    // plate is a pale study in all of them.
    for dye in 0..20u8 {
        for theme in [&theme, &light] {
            for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
                let reading = reading_of(dye, mode, Tint::Theme, theme);
                assert!(
                    luminance(reading.ground) > 0.5,
                    "dye {dye} {mode:?}: the chassis is pale ({:06x})",
                    reading.ground
                );
            }
        }
    }
}

#[test]
fn the_title_rail_holds_white_over_its_light_stop_in_every_mode() {
    let themes = [
        Theme::builtin("Default").expect("the default theme"),
        Theme::builtin("Catppuccin Latte").expect("a light built-in theme"),
    ];
    for theme in &themes {
        for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
            for dye in 0..20u8 {
                let reading = reading_of(dye, mode, Tint::Theme, theme);
                let hue = hue_of(Tint::Theme, theme);
                let title = professional::title(reading, mode, hue);
                assert_eq!(
                    title.ink, 0xFFFFFF,
                    "{mode:?} dye {dye}: the title's white maps to itself for i = 5"
                );
                assert!(
                    ratio(title.ink, title.light) >= palette::TEXT_CONTRAST,
                    "{mode:?} dye {dye}: white on the light stop ({} on {}, {:.2})",
                    title.ink,
                    title.light,
                    ratio(title.ink, title.light)
                );
                assert!(
                    ratio(title.ink, title.dark) >= palette::TEXT_CONTRAST,
                    "{mode:?} dye {dye}: white on the dark stop"
                );
                assert!(
                    luminance(title.light) > luminance(title.dark),
                    "{mode:?} dye {dye}: the rail stays a graduation, darker at the left"
                );
            }
        }
    }
}

/// The contrast floors one reading must clear on the vintage field: the words,
/// the dye and contour over the field, the painted outlines over the field, the
/// edge against both the plate and the page, the pale polarity, and — in Mono
/// — that every ink the branch derives is neutral.
fn check_reading(reading: Reading, mode: ColorMode, theme: &Theme, tint: Tint, label: &str) {
    let hue = hue_of(tint, theme);
    let outline = professional::outline_ink(reading, mode, hue);
    let shadow = professional::shadow_ink(reading, mode, hue);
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
        professional::paint_ink(professional::CHASSIS, reading, mode, hue),
        reading.ground
    );
    assert_eq!(
        professional::paint_ink(professional::INK, reading, mode, hue),
        outline
    );
    assert_eq!(
        professional::paint_ink(professional::BLACK, reading, mode, hue),
        shadow
    );
    assert_eq!(
        professional::paint_ink(professional::WHITE, reading, mode, hue),
        0xFFFFFF,
        "{label}: the white document stays white"
    );
    // The host stands on that white document, so its ink must clear the text
    // floor there too, not only on the chassis.
    for (name, colour) in [("text", reading.text), ("muted", reading.muted)] {
        assert!(
            ratio(colour, 0xFFFFFF) >= palette::TEXT_CONTRAST,
            "{label}: {name} ({colour:06x}) on the white document ({:.2})",
            ratio(colour, 0xFFFFFF)
        );
    }
    assert_ne!(
        professional::bar_ink(false, reading, mode, hue),
        professional::bar_ink(true, reading, mode, hue),
        "{label}: the lit and unlit bars stay distinguishable"
    );
    if mode == ColorMode::Monochrome {
        for raw in branch_inks() {
            let painted = professional::paint_ink(raw, reading, mode, hue);
            assert!(
                spread(painted) <= 1,
                "{label}: {raw:06x} -> {painted:06x} carries a hue in Mono"
            );
        }
    }
}

#[test]
fn professional_inks_hold_their_contrast_in_every_mode_on_both_themes() {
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
fn the_production_reading_keeps_professional_on_its_pale_field() {
    let config = crate::config::Config::default();
    let placement = placed(&professional_identity("Sidebar rewrite"), Density::Expanded);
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
                ("the outline", professional::outline_ink(reading, mode, hue)),
                ("the shadow", professional::shadow_ink(reading, mode, hue)),
            ] {
                assert!(
                    ratio(colour, reading.ground) >= palette::GRAPHIC_CONTRAST,
                    "{name} {mode:?}: {ink_name} reads on the field"
                );
            }
            let title = professional::title(reading, mode, hue);
            assert!(
                ratio(title.ink, title.light) >= palette::TEXT_CONTRAST,
                "{name} {mode:?}: the title's white reads over its light stop"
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
