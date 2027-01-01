// ABOUTME: Pins Pinstripe's Atlas vintageArt i = 4 inks: the dye-remapped enamel, the mode ramps, the pale sheet and AX-02 floors.
// ABOUTME: Headless: the readings are the shared model's and the ratios are the real painted pairs.
use super::*;

use super::pinstripe::{TEXT_SIZE, hue_of, pinstripe_identity, placed, reading_of};
use crate::identity::pinstripe;
use display::Density;
use palette::{Field, Reading, Wash};
use spaceport_settings::contrast::{luminance, ratio};
use spaceport_settings::{ColorMode, Theme, Tint};

/// The three channels of `colour`, for the neutral checks.
fn spread(colour: u32) -> u32 {
    let (red, green, blue) = (colour >> 16 & 255, colour >> 8 & 255, colour & 255);
    red.max(green).max(blue) - red.min(green).min(blue)
}

/// Every raw ink the branch's shapes paint, as `rrggbb`, over all forms, cuts
/// and both densities.
fn branch_inks() -> Vec<u32> {
    let mut inks = Vec::new();
    let take = |shape: &pinstripe::Shape, inks: &mut Vec<u32>| {
        for raw in shape.inks() {
            inks.push(raw >> 8);
        }
    };
    for form in 0..5u8 {
        for cut in 0..4u8 {
            for phase in [0., 9.5] {
                for shape in pinstripe::expanded_shapes(
                    form,
                    cut,
                    pinstripe::LINE_SIZE,
                    pinstripe::PLATE_WIDTH,
                    pinstripe::PLATE_HEIGHT,
                ) {
                    take(&shape, &mut inks);
                }
                for shape in
                    pinstripe::pole_shapes(pinstripe::LINE_SIZE, pinstripe::PLATE_WIDTH, phase)
                {
                    take(&shape, &mut inks);
                }
            }
            for shape in pinstripe::tab_shapes(pinstripe::TAB.width, pinstripe::TAB.height) {
                take(&shape, &mut inks);
            }
            for shape in pinstripe::tab_beads(form, cut) {
                take(&shape, &mut inks);
            }
        }
    }
    inks.sort_unstable();
    inks.dedup();
    inks
}

#[test]
fn the_enamel_matches_the_atlas_fixture_01_recording() {
    let dye = 0x00ED_4816;
    // The Atlas `vintageArt` i = 4 `enamel` for fixture 01's dye, pinned to the
    // recorded canvas fills: the sheet's `#e7eef5` mid stop, the white `L`, the
    // title ramp, the separator, the glass button, the pole and the lamps.
    assert_eq!(pinstripe::enamel(0x00E7_EEF5, dye), 0x00F0_EAEC);
    assert_eq!(pinstripe::enamel(0x00FF_FFFF, dye), 0x00FF_FFFF);
    assert_eq!(pinstripe::enamel(0x0010_1010, dye), 0x0016_0D0B);
    assert_eq!(pinstripe::enamel(0x0080_8080, dye), 0x00AE_6954);
    assert_eq!(pinstripe::enamel(0x00EE_EEEE, dye), 0x00F4_EBE8);
    assert_eq!(pinstripe::enamel(0x00FD_FDFD, dye), 0x00FE_FDFC);
    assert_eq!(pinstripe::enamel(0x00CE_CECE, dye), 0x00E0_C5BD);
    assert_eq!(pinstripe::enamel(0x00A1_A1A1, dye), 0x00C3_9080);
    assert_eq!(pinstripe::enamel(0x006D_7279, dye), 0x0098_5D4F);
    assert_eq!(pinstripe::enamel(0x0022_6DB5, dye), 0x00A2_412B);
    assert_eq!(pinstripe::enamel(0x0041_6F91, dye), 0x00AD_4326);
    assert_eq!(pinstripe::enamel(0x0060_C9FF, dye), 0x00DD_9C8D);
    assert_eq!(pinstripe::enamel(0x00FF_372B, dye), 0x00D3_3D17);
    assert_eq!(pinstripe::enamel(0x00FF_BA05, dye), 0x00F6_935C);
    assert_eq!(pinstripe::enamel(0x005B_C42B, dye), 0x00D7_6C2E);
    // The fixture's own bead colour, `#1baebf` for F = 3.
    assert_eq!(pinstripe::enamel(0x001B_AEBF, dye), 0x00CC_623E);
    // White has no special case in this branch (`i = 4` is not in the Atlas's
    // `[0, 2, 12, 14]` list), and needs none: its tone body is white, so the
    // weak share leaves it white for every dye.
    assert_eq!(pinstripe::enamel(0x00FF_FFFF, 0x0045_44EE), 0x00FF_FFFF);
    // The strong-share colours (strength > 38) mix .84 toward the body; the
    // greys keep .42.
    let strong_tone = palette::tone(0x0022_6DB5);
    assert!(strong_tone < 0.5);
    let strong_body = palette::blend(0x0000_0000, dye, strong_tone * 2.);
    assert_eq!(
        pinstripe::enamel(0x0022_6DB5, dye),
        palette::blend(0x0022_6DB5, strong_body, pinstripe::STRONG_SHARE)
    );
    let weak_tone = palette::tone(0x00CE_CECE);
    let weak_body = palette::blend(dye, 0x00FF_FFFF, weak_tone * 2. - 1.);
    assert_eq!(
        pinstripe::enamel(0x00CE_CECE, dye),
        palette::blend(0x00CE_CECE, weak_body, pinstripe::WEAK_SHARE)
    );
}

#[test]
fn the_colour_modes_use_the_shared_ramps() {
    let theme = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let hue = hue_of(Tint::Custom(0x6641CF), &theme);
    for raw in branch_inks() {
        assert_eq!(
            pinstripe::paint_raw(raw, 0xED4816, ColorMode::Full, hue),
            pinstripe::enamel(raw, 0xED4816),
            "Full: {raw:06x}"
        );
        assert_eq!(
            pinstripe::paint_raw(raw, 0xED4816, ColorMode::Monochrome, hue),
            palette::neutral(raw),
            "Mono: {raw:06x}"
        );
        assert_eq!(
            pinstripe::paint_raw(raw, 0xED4816, ColorMode::Tinted, hue),
            palette::tinted(raw, hue),
            "Tinted: {raw:06x}"
        );
        assert_eq!(
            pinstripe::mode_stop(raw, ColorMode::Full, hue),
            raw,
            "Full mode_stop: {raw:06x}"
        );
        assert_eq!(
            pinstripe::mode_stop(raw, ColorMode::Monochrome, hue),
            palette::neutral(raw),
            "Mono mode_stop: {raw:06x}"
        );
        assert_eq!(
            pinstripe::mode_stop(raw, ColorMode::Tinted, hue),
            palette::tinted(raw, hue),
            "Tinted mode_stop: {raw:06x}"
        );
    }
}

#[test]
fn the_pale_sheet_takes_the_dye_enamel_and_the_mode_ramps() {
    let theme = Theme::builtin("Default").expect("the default theme");
    let light = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let hue = hue_of(Tint::Custom(0x6641CF), &theme);
    // Full colour: the `#e7eef5` mid stop enamel-mapped from the dye, in both
    // themes.
    assert_eq!(
        pinstripe::field_ink(palette::DYES[0], ColorMode::Full, hue),
        pinstripe::enamel(0x00E7_EEF5, palette::DYES[0])
    );
    assert_eq!(
        reading_of(0, ColorMode::Full, Tint::Custom(0x6641CF), &theme).ground,
        reading_of(0, ColorMode::Full, Tint::Custom(0x6641CF), &light).ground,
        "the vintage enamel field comes from the dye, not the theme"
    );
    // Mono and Tinted: the mapped dye mixed 86% toward white, so a monochrome
    // plate carries no hue and a tinted one stays on its hue.
    for dye in 0..20u8 {
        let wash = Wash::of(
            dye,
            ColorMode::Monochrome,
            Field::Pale,
            Tint::Custom(0x6641CF),
            theme.primary(),
        )
        .expect("a dye this build carries");
        let stocked = pinstripe::stock(wash, ColorMode::Monochrome, hue);
        assert_eq!(
            stocked.ground,
            palette::blend(wash.mark, 0x00FF_FFFF, pinstripe::MODE_STOCK_SHARE)
        );
        assert_eq!(spread(stocked.ground), 0, "Mono keeps no hue in the sheet");
        let tinted_wash = Wash::of(
            dye,
            ColorMode::Tinted,
            Field::Pale,
            Tint::Custom(0x6641CF),
            theme.primary(),
        )
        .expect("a dye this build carries");
        assert_eq!(
            tinted_wash.mark,
            palette::tinted(palette::DYES[usize::from(dye)], hue),
            "the tinted wash runs on the tint's ramp"
        );
        let tinted = pinstripe::stock(tinted_wash, ColorMode::Tinted, hue);
        assert_eq!(
            tinted.ground,
            palette::blend(tinted_wash.mark, 0x00FF_FFFF, pinstripe::MODE_STOCK_SHARE),
            "the tinted sheet is the tinted dye mixed toward white"
        );
        assert!(spread(tinted.ground) > 0, "Tinted runs on the tint's hue");
    }
}

#[test]
fn pinstripe_inks_hold_their_contrast_in_every_mode_on_both_themes() {
    let themes = [
        Theme::builtin("Default").expect("the default theme"),
        Theme::builtin("Catppuccin Latte").expect("a light theme"),
    ];
    for theme in &themes {
        for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
            for dye in 0..20u8 {
                let reading = reading_of(dye, mode, Tint::Custom(0x6641CF), theme);
                let hue = hue_of(Tint::Custom(0x6641CF), theme);
                for (name, ink) in [
                    ("K housing", pinstripe::outline_ink(reading, mode, hue)),
                    ("V ring", pinstripe::ring_ink(reading, mode, hue)),
                    ("glass", pinstripe::glass_ink(reading, mode, hue)),
                    ("pole", pinstripe::pole_edge_ink(reading, mode, hue)),
                ] {
                    assert!(
                        ratio(ink, reading.ground) >= palette::GRAPHIC_CONTRAST,
                        "{name} under {mode:?} dye {dye}: {ink:06x} on {:06x}",
                        reading.ground
                    );
                }
                assert!(
                    ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
                    "the words read under {mode:?} dye {dye}"
                );
                assert!(
                    ratio(reading.muted, reading.ground) >= palette::TEXT_CONTRAST,
                    "the muted line reads under {mode:?} dye {dye}"
                );
            }
        }
    }
}

#[test]
fn the_side_stops_keep_their_alpha_and_the_pale_field_is_a_pale_one() {
    // Alpha stops survive the mapping, as the Atlas's own `C(x)` keeps them.
    let theme = Theme::builtin("Default").expect("the default theme");
    let reading = reading_of(0, ColorMode::Full, Tint::Custom(0x6641CF), &theme);
    let hue = hue_of(Tint::Custom(0x6641CF), &theme);
    for (raw, alpha) in [
        (pinstripe::FIELD_RULE, 0x37),
        (pinstripe::TITLE_RULE, 0x79),
        (pinstripe::BEAD_GLINT, 0xBB),
        (pinstripe::POLE_GLOSS_TOP, 0xC9),
        (pinstripe::POLE_GLOSS_HIGH, 0x12),
        (pinstripe::POLE_GLOSS_SHADE, 0x46),
        (pinstripe::POLE_GLOSS_LOW, 0xA8),
    ] {
        let painted = pinstripe::paint_ink(raw, reading, ColorMode::Full, hue);
        assert_eq!(painted & 0xFF, alpha, "{raw:08x} keeps its alpha");
        assert_eq!(
            painted >> 8,
            pinstripe::enamel(raw >> 8, reading.mark),
            "{raw:08x} maps its colour"
        );
    }
    // The field itself resolves to the reading's own ground.
    assert_eq!(
        pinstripe::paint_ink(pinstripe::FIELD_MID, reading, ColorMode::Full, hue) >> 8,
        reading.ground
    );
    assert!(
        luminance(reading.ground) > 0.5,
        "the pinstriped sheet is a pale field: {:#08x}",
        reading.ground
    );
}

#[test]
fn the_production_reading_keeps_pinstripe_on_its_pale_field() {
    // The production painter asks the shared reading for the plate: Pinstripe
    // is on `Field::Pale` in both themes, so its words and its edges are read
    // against the pinstriped sheet rather than the theme's own surface.
    for name in ["Default", "Catppuccin Latte"] {
        let theme = Theme::builtin(name).expect("a built-in theme");
        for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
            let reading: Reading = reading_of(0, mode, Tint::Theme, &theme);
            assert!(
                luminance(reading.ground) > 0.5,
                "{name} {mode:?}: the sheet is pale"
            );
            assert!(ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST);
        }
    }
    // The plate's own geometry does not change with the theme.
    let identity = pinstripe_identity("Sidebar rewrite");
    let placed = placed(&identity, Density::Expanded);
    assert_eq!(placed.rect.width(), pinstripe::PLATE_WIDTH);
    assert_eq!(placed.rect.height(), pinstripe::PLATE_HEIGHT);
    assert_eq!(
        pinstripe::plate_height(TEXT_SIZE),
        pinstripe::PLATE_HEIGHT,
        "the standard plate is the Atlas's own height"
    );
}
