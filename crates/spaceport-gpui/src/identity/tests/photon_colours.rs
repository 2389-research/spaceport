// ABOUTME: Pins Photon's Atlas vintageArt i = 7 inks: the dye-remapped enamel, the mode ramps, the pale field and AX-02 floors.
// ABOUTME: Headless: the readings are the shared model's and the ratios are the real painted pairs.
use super::*;

use super::photon::{TEXT_SIZE, hue_of, photon_identity, placed, reading_of};
use crate::identity::photon;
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
/// densities, plus the plate's header stops.
fn branch_inks() -> Vec<u32> {
    let mut inks = vec![
        photon::FIELD,
        photon::BLUE,
        photon::HEADER_TOP,
        photon::HEADER_MID,
        photon::HEADER_BOTTOM,
        photon::INK,
        photon::BLACK,
        photon::WHITE,
        photon::GREY,
        photon::HOST_FILL,
        photon::BEVEL_SHADE,
        photon::PANEL_LIGHT,
        photon::CONTROL_BOTTOM,
        photon::CONTROL_EDGE,
        photon::DARK,
    ];
    inks.extend(photon::TAG_COLORS);
    for form in 0..5u8 {
        for cut in 0..4u8 {
            for elapsed in [0., 0.7] {
                for shape in photon::expanded_shapes(
                    form,
                    cut,
                    photon::LINE_SIZE,
                    photon::PLATE_WIDTH,
                    photon::PLATE_HEIGHT,
                    elapsed,
                ) {
                    inks.extend(shape.inks());
                }
            }
            for shape in photon::tab_shapes(photon::TAB.width, photon::TAB.height)
                .into_iter()
                .chain(photon::tab_grid_shapes(form, cut))
            {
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
    // `vintageArt` `i = 7` uses the classic enamel without the i = 0/2/12/14
    // dyed-white special: `#ffffff` stays white and every other fixed colour
    // mixes strength > 38 ? .84 : .42 toward the tone body.
    assert_eq!(photon::enamel(photon::WHITE, dye), 0xFFFFFF);
    assert_ne!(
        photon::enamel(photon::WHITE, dye),
        palette::blend(dye, photon::WHITE, 0.83)
    );
    assert_eq!(photon::enamel(photon::FIELD, dye), 0xE5D1CE);
    assert_eq!(photon::enamel(photon::BLUE, dye), 0x9E3F27);
    assert_eq!(photon::enamel(photon::HEADER_TOP, dye), 0xF2D3CC);
    assert_eq!(photon::enamel(photon::HEADER_MID, dye), 0xD96545);
    assert_eq!(photon::enamel(photon::HEADER_BOTTOM, dye), 0x9D3E23);
    assert_eq!(photon::enamel(photon::INK, dye), 0x160D0B);
    assert_eq!(photon::enamel(photon::BLACK, dye), 0x000000);
    assert_eq!(photon::enamel(photon::GREY, dye), 0xAE6954);
    assert_eq!(photon::enamel(photon::HOST_FILL, dye), 0xF3EDEC);
    assert_eq!(photon::enamel(photon::CONTROL_BOTTOM, dye), 0xE0836B);
    assert_eq!(photon::enamel(photon::CONTROL_EDGE, dye), 0x662817);
    assert_eq!(photon::enamel(photon::DARK, dye), 0x2D2026);
    // The strong-share colours (strength > 38) mix .84 toward the body; the
    // greys keep .42.
    let strong_tone = palette::tone(photon::CONTROL_BOTTOM);
    let strong_body = palette::blend(dye, photon::WHITE, strong_tone * 2. - 1.);
    assert_eq!(
        photon::enamel(photon::CONTROL_BOTTOM, dye),
        palette::blend(photon::CONTROL_BOTTOM, strong_body, photon::STRONG_SHARE)
    );
    let weak_tone = palette::tone(photon::FIELD);
    let weak_body = palette::blend(dye, photon::WHITE, weak_tone * 2. - 1.);
    assert_eq!(
        photon::enamel(photon::FIELD, dye),
        palette::blend(photon::FIELD, weak_body, photon::WEAK_SHARE)
    );
}

#[test]
fn the_colour_modes_use_the_shared_ramps() {
    let theme = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let hue = hue_of(Tint::Custom(0x6641CF), &theme);
    for raw in branch_inks() {
        assert_eq!(
            photon::paint_raw(raw, 0xED4816, ColorMode::Full, hue),
            photon::enamel(raw, 0xED4816),
            "Full: {raw:06x}"
        );
        assert_eq!(
            photon::paint_raw(raw, 0xED4816, ColorMode::Monochrome, hue),
            palette::neutral(raw),
            "Mono: {raw:06x}"
        );
        assert_eq!(
            photon::paint_raw(raw, 0xED4816, ColorMode::Tinted, hue),
            palette::tinted(raw, hue),
            "Tinted: {raw:06x}"
        );
        assert_eq!(
            photon::mode_stop(raw, ColorMode::Full, hue),
            raw,
            "Full mode_stop: {raw:06x}"
        );
        assert_eq!(
            photon::mode_stop(raw, ColorMode::Monochrome, hue),
            palette::neutral(raw),
            "Mono mode_stop: {raw:06x}"
        );
        assert_eq!(
            photon::mode_stop(raw, ColorMode::Tinted, hue),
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
        let stocked = photon::stock(wash, mode, hue);
        let want = match mode {
            ColorMode::Full => photon::field_ink(wash.mark, mode, hue),
            ColorMode::Monochrome | ColorMode::Tinted => {
                palette::blend(wash.mark, 0xffffff, photon::MODE_STOCK_SHARE)
            }
        };
        assert_eq!(stocked.ground, want, "{mode:?}");
        assert_eq!(stocked.stock, stocked.ground, "{mode:?}");
    }
    assert_eq!(
        photon::field_ink(0xED4816, ColorMode::Full, hue),
        photon::enamel(photon::FIELD, 0xED4816)
    );
    assert_eq!(
        photon::field_ink(0xED4816, ColorMode::Monochrome, hue),
        palette::neutral(photon::FIELD)
    );
    assert_eq!(
        photon::field_ink(0xED4816, ColorMode::Tinted, hue),
        palette::tinted(photon::FIELD, hue)
    );
    // The field is the pale stock in both themes and every mode.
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

/// The contrast floors one reading must clear on the Photon field: the words,
/// edge and dye, the held outlines, the header gradient over the white title,
/// the blue header and its white label, the active-cell inset, the host field
/// words, the folded tab's held words and the meter bars.
fn check_reading(reading: Reading, mode: ColorMode, theme: &Theme, tint: Tint, label: &str) {
    let hue = hue_of(tint, theme);
    check_words(reading, theme, label);
    let outline = photon::outline_ink(reading, mode, hue);
    let shadow = photon::shadow_ink(reading, mode, hue);
    for (name, colour) in [("outline K", outline), ("shadow Z", shadow)] {
        assert!(
            ratio(colour, reading.ground) >= palette::TEXT_CONTRAST,
            "{label}: {name} ({colour:06x}) on the field ({:06x}, {:.2})",
            reading.ground,
            ratio(colour, reading.ground)
        );
    }
    check_header(reading, mode, hue, label);
    check_host_and_tab(reading, mode, hue, label);
    check_metre_and_grid(reading, mode, hue, label);
}

/// The shared words, edge and dye over the pale console field.
fn check_words(reading: Reading, theme: &Theme, label: &str) {
    for (name, colour) in [("text", reading.text), ("muted", reading.muted)] {
        assert!(
            ratio(colour, reading.ground) >= palette::TEXT_CONTRAST,
            "{label}: {name} ({colour:06x}) on the field ({:06x}, {:.2})",
            reading.ground,
            ratio(colour, reading.ground)
        );
    }
    assert!(
        ratio(reading.edge, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: the edge on the field"
    );
    assert!(
        ratio(reading.edge, theme.background) >= palette::GRAPHIC_CONTRAST,
        "{label}: the edge on the page"
    );
    assert!(
        ratio(reading.mark, reading.stock) >= palette::GRAPHIC_CONTRAST,
        "{label}: the dye on the stock"
    );
}

/// The held header gradient, its white title, outline and control foot, the
/// blue map header, its white label and the active-cell inset.
fn check_header(reading: Reading, mode: ColorMode, hue: u32, label: &str) {
    let header = photon::header_stops(reading, mode, hue);
    let text = photon::header_text_ink(reading, mode, hue);
    let blue = photon::blue_ink(reading, mode, hue);
    let host = photon::host_field_ink(reading, mode, hue);
    for (index, stop) in header.iter().enumerate() {
        assert!(
            ratio(*stop, text) >= palette::TEXT_CONTRAST,
            "{label}: header stop {index} ({stop:06x}) against white ({:.2})",
            ratio(*stop, text)
        );
        assert!(
            ratio(photon::header_outline_ink(reading, mode, hue), *stop)
                >= palette::GRAPHIC_CONTRAST,
            "{label}: the header outline over stop {index}"
        );
        assert!(
            ratio(photon::control_bottom_ink(reading, mode, hue), *stop)
                >= palette::GRAPHIC_CONTRAST,
            "{label}: the control foot over stop {index}"
        );
    }
    for (name, backing) in [
        ("white", 0xFFFFFF),
        ("host field", host),
        ("ground", reading.ground),
    ] {
        assert!(
            ratio(blue, backing) >= palette::TEXT_CONTRAST,
            "{label}: blue on {name} ({:.2})",
            ratio(blue, backing)
        );
    }
    assert!(
        ratio(photon::world_view_text_ink(reading, mode, hue), blue) >= palette::TEXT_CONTRAST,
        "{label}: the World View label on blue"
    );
    assert!(
        ratio(0xFFFFFF, blue) >= palette::TEXT_CONTRAST,
        "{label}: the active cell inset on blue"
    );
}

/// The host and ordinal words over the recessed host field, and the folded
/// tab's shared line over the gradient stops.
fn check_host_and_tab(reading: Reading, mode: ColorMode, hue: u32, label: &str) {
    let host = photon::host_field_ink(reading, mode, hue);
    for (name, base) in [("host", reading.muted), ("ordinal", reading.text)] {
        let held = photon::host_text_ink(base, reading, mode, hue);
        assert!(
            ratio(held, host) >= palette::TEXT_CONTRAST,
            "{label}: the {name} on the host field ({:.2})",
            ratio(held, host)
        );
    }
    for (name, base) in [
        ("host", reading.muted),
        ("ordinal", reading.text),
        ("code", reading.muted),
    ] {
        let held = photon::tab_text_ink(base, reading, mode, hue);
        for stop in photon::header_stops(reading, mode, hue) {
            assert!(
                ratio(held, stop) >= palette::TEXT_CONTRAST,
                "{label}: the tab {name} over a header stop ({:.2})",
                ratio(held, stop)
            );
        }
    }
}

/// The five tag-color bars, the folded grid's active and ground cells, and the
/// monochrome no-hue rule over every branch raw stop.
fn check_metre_and_grid(reading: Reading, mode: ColorMode, hue: u32, label: &str) {
    let host = photon::host_field_ink(reading, mode, hue);
    for index in 0..photon::TAG_COLORS.len() {
        let tag = photon::tag_ink(index, reading, mode, hue);
        assert!(
            ratio(tag, reading.ground) >= palette::GRAPHIC_CONTRAST,
            "{label}: tag {index} on the ground"
        );
        assert!(
            ratio(tag, host) >= palette::GRAPHIC_CONTRAST,
            "{label}: tag {index} on the host field"
        );
    }
    let active = photon::paint_ink(photon::WHITE, reading, mode, hue);
    let inactive = photon::paint_ink(photon::DARK, reading, mode, hue);
    assert!(
        ratio(active, inactive) >= palette::GRAPHIC_CONTRAST,
        "{label}: the mini grid's active and ground cells ({:.2})",
        ratio(active, inactive)
    );
    if mode == ColorMode::Monochrome {
        for raw in branch_inks() {
            let painted = photon::paint_ink(raw, reading, mode, hue);
            assert!(
                spread(painted) <= 1,
                "{label}: {raw:06x} -> {painted:06x} carries a hue in Mono"
            );
        }
    }
}

#[test]
fn photon_inks_hold_their_contrast_in_every_mode_on_both_themes() {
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
fn the_production_reading_keeps_photon_on_its_pale_console_field() {
    let config = crate::config::Config::default();
    let placement = placed(&photon_identity("Sidebar rewrite"), Density::Expanded);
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
                "{name} {mode:?}: the production reading is the pale console field"
            );
            let hue = hue_of(Tint::Theme, &theme);
            let header = photon::header_stops(reading, mode, hue);
            assert!(
                header.iter().all(
                    |stop| ratio(*stop, photon::header_text_ink(reading, mode, hue))
                        >= palette::TEXT_CONTRAST
                ),
                "{name} {mode:?}: the white title reads across the header"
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
