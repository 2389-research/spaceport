// ABOUTME: Pins Tracker's Atlas vintageArt i = 3 inks: the dye-remapped enamel, the mode ramps, the pale document and AX-02 floors.
// ABOUTME: Headless: the readings are the shared model's and the ratios are the real painted pairs.
use super::*;

use super::tracker::{TEXT_SIZE, hue_of, placed, reading_of, tracker_identity};
use crate::identity::tracker;
use display::Density;
use palette::{Field, Reading, Wash};
use spaceport_settings::contrast::{luminance, ratio};
use spaceport_settings::{ColorMode, Theme, Tint};

/// The three channels of `colour`, for the neutral checks.
fn spread(colour: u32) -> u32 {
    let (red, green, blue) = (colour >> 16 & 255, colour >> 8 & 255, colour & 255);
    red.max(green).max(blue) - red.min(green).min(blue)
}

/// Every raw ink the branch's shapes paint, over all forms, cuts, bar steps
/// and both densities.
fn branch_inks() -> Vec<u32> {
    let mut inks = Vec::new();
    for form in 0..5u8 {
        for cut in 0..4u8 {
            for lit in 0..3usize {
                for shape in tracker::expanded_shapes(
                    form,
                    cut,
                    tracker::LINE_SIZE,
                    tracker::PLATE_WIDTH,
                    tracker::PLATE_HEIGHT,
                    tracker::tab_stop("tinyboi", tracker::LINE_SIZE),
                    lit,
                ) {
                    inks.extend(shape.inks());
                }
            }
            for shape in tracker::tab_shapes(tracker::TAB.width, tracker::TAB.height) {
                inks.extend(shape.inks());
            }
            for shape in tracker::tab_icon_shapes(form, cut) {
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
    // The Atlas `vintageArt` i = 3 `enamel` for fixture 01's dye, pinned to
    // the recorded canvas fills: the document `#d8d8d8`, the tab's two
    // gradient stops, its rail, the depth square's stops and edge, the
    // document's `L` and `V` rail, the corner rules, the two activity bars and
    // the icon's fixed stops.
    assert_eq!(tracker::enamel(tracker::DOCUMENT, dye), 0xE6D1CB);
    assert_eq!(tracker::enamel(tracker::TAB_TOP, dye), 0xFBD4B7);
    assert_eq!(tracker::enamel(tracker::TAB_BOTTOM, dye), 0xF7A16A);
    assert_eq!(tracker::enamel(tracker::RAIL_LIGHT, dye), 0xFEF2E5);
    assert_eq!(tracker::enamel(tracker::RAIL_SHADE, dye), 0xD34B12);
    assert_eq!(tracker::enamel(tracker::DEPTH_TOP, dye), 0xFCE4CF);
    assert_eq!(tracker::enamel(tracker::DEPTH_BOTTOM, dye), 0xED7034);
    assert_eq!(tracker::enamel(tracker::DEPTH_EDGE, dye), 0x792B0B);
    assert_eq!(tracker::enamel(tracker::WHITE, dye), 0xFFFFFF);
    assert_eq!(tracker::enamel(tracker::GREY, dye), 0xAE6954);
    assert_eq!(tracker::enamel(tracker::INK, dye), 0x160D0B);
    assert_eq!(tracker::enamel(tracker::BLACK, dye), 0x000000);
    assert_eq!(tracker::enamel(tracker::YELLOW, dye), 0xF7AB7B);
    assert_eq!(tracker::enamel(tracker::BAR_LIT, dye), 0x953D2B);
    assert_eq!(tracker::enamel(tracker::BAR_IDLE, dye), 0xE9E5E6);
    assert_eq!(tracker::enamel(tracker::SILVER, dye), 0xD7B5AA);
    assert_eq!(tracker::enamel(tracker::NAVY, dye), 0x220A18);
    assert_eq!(tracker::enamel(tracker::ICE, dye), 0xDFA292);
    assert_eq!(tracker::enamel(tracker::PROGRAM_GREEN, dye), 0x8A3817);
    // `i = 3` is in neither of the prelude's special cases: `#ffffff` is not
    // the dyed white of `i` in `[0, 2, 12, 14]` and `#000080` is not mixed
    // toward black as for `i` in `[1, 5, 15]`.
    assert_ne!(
        tracker::enamel(tracker::WHITE, dye),
        palette::blend(dye, tracker::WHITE, 0.83)
    );
    assert_ne!(
        tracker::enamel(tracker::NAVY, dye),
        palette::blend(dye, tracker::BLACK, 0.52)
    );
    // The strong-share colours (strength > 38) mix .84 toward the body; the
    // greys keep .42.
    let strong_tone = palette::tone(tracker::YELLOW);
    let strong_body = palette::blend(dye, tracker::WHITE, strong_tone * 2. - 1.);
    assert_eq!(
        tracker::enamel(tracker::YELLOW, dye),
        palette::blend(tracker::YELLOW, strong_body, tracker::STRONG_SHARE)
    );
    let weak_tone = palette::tone(tracker::DOCUMENT);
    let weak_body = palette::blend(dye, tracker::WHITE, weak_tone * 2. - 1.);
    assert_eq!(
        tracker::enamel(tracker::DOCUMENT, dye),
        palette::blend(tracker::DOCUMENT, weak_body, tracker::WEAK_SHARE)
    );
}

#[test]
fn the_colour_modes_use_the_shared_ramps() {
    let theme = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let hue = hue_of(Tint::Custom(0x6641CF), &theme);
    for raw in branch_inks() {
        assert_eq!(
            tracker::paint_raw(raw, 0xED4816, ColorMode::Full, hue),
            tracker::enamel(raw, 0xED4816),
            "Full: {raw:06x}"
        );
        assert_eq!(
            tracker::paint_raw(raw, 0xED4816, ColorMode::Monochrome, hue),
            palette::neutral(raw),
            "Mono: {raw:06x}"
        );
        assert_eq!(
            tracker::paint_raw(raw, 0xED4816, ColorMode::Tinted, hue),
            palette::tinted(raw, hue),
            "Tinted: {raw:06x}"
        );
        assert_eq!(
            tracker::mode_stop(raw, ColorMode::Full, hue),
            raw,
            "Full mode_stop: {raw:06x}"
        );
        assert_eq!(
            tracker::mode_stop(raw, ColorMode::Monochrome, hue),
            palette::neutral(raw),
            "Mono mode_stop: {raw:06x}"
        );
        assert_eq!(
            tracker::mode_stop(raw, ColorMode::Tinted, hue),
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
        let stocked = tracker::stock(wash, mode, hue);
        let want = match mode {
            ColorMode::Full => tracker::field_ink(wash.mark, mode, hue),
            ColorMode::Monochrome | ColorMode::Tinted => {
                palette::blend(wash.mark, 0xffffff, tracker::MODE_STOCK_SHARE)
            }
        };
        assert_eq!(stocked.ground, want, "{mode:?}");
        assert_eq!(stocked.stock, stocked.ground, "{mode:?}");
    }
    assert_eq!(
        tracker::field_ink(0xED4816, ColorMode::Full, hue),
        tracker::enamel(tracker::DOCUMENT, 0xED4816)
    );
    assert_eq!(
        tracker::field_ink(0xED4816, ColorMode::Monochrome, hue),
        palette::neutral(tracker::DOCUMENT)
    );
    assert_eq!(
        tracker::field_ink(0xED4816, ColorMode::Tinted, hue),
        palette::tinted(tracker::DOCUMENT, hue)
    );
    // The field is the pale stock in both themes and every mode: the enamel
    // document in Full, the mapped dye 86% toward white in Mono and Tinted.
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

/// The contrast floors one reading must clear on the vintage field: the words,
/// the dye and contour over the field, the painted outlines over the field, the
/// edge against both the plate and the page, the pale polarity, and — in Mono
/// — that every ink the branch derives is neutral.
fn check_reading(reading: Reading, mode: ColorMode, theme: &Theme, tint: Tint, label: &str) {
    let hue = hue_of(tint, theme);
    let outline = tracker::outline_ink(reading, mode, hue);
    let depth_edge = tracker::depth_edge_ink(reading, mode, hue);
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
        ("the depth edge #644507", depth_edge),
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
        tracker::paint_ink(tracker::DOCUMENT, reading, mode, hue),
        reading.ground
    );
    assert_eq!(
        tracker::paint_ink(tracker::INK, reading, mode, hue),
        outline
    );
    assert_eq!(
        tracker::paint_ink(tracker::DEPTH_EDGE, reading, mode, hue),
        depth_edge
    );
    assert_ne!(
        tracker::bar_ink(true, reading, mode, hue),
        tracker::bar_ink(false, reading, mode, hue),
        "{label}: the lit and unlit bars stay distinguishable"
    );
    if mode == ColorMode::Monochrome {
        for raw in branch_inks() {
            let painted = tracker::paint_ink(raw, reading, mode, hue);
            assert!(
                spread(painted) <= 1,
                "{label}: {raw:06x} -> {painted:06x} carries a hue in Mono"
            );
        }
    }
}

#[test]
fn tracker_inks_hold_their_contrast_in_every_mode_on_both_themes() {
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
fn the_production_reading_keeps_tracker_on_its_pale_field() {
    let config = crate::config::Config::default();
    let placement = placed(&tracker_identity("Sidebar rewrite"), Density::Expanded);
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
                "{name} {mode:?}: the production reading is the pale vintage document"
            );
            let hue = hue_of(Tint::Theme, &theme);
            for (ink_name, colour) in [
                ("the outline", tracker::outline_ink(reading, mode, hue)),
                (
                    "the depth edge",
                    tracker::depth_edge_ink(reading, mode, hue),
                ),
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
