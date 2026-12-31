// ABOUTME: Pins Departures' inks (PRD §34): the soft metal, the flap bands and every colour mode's contrast.
// ABOUTME: Headless: the readings are the shared model's and the ratios are the real painted pairs.
use super::*;

use super::departures::{TEXT_SIZE, departures_identity, placed, reading_of};
use crate::identity::departures;
use display::Density;
use palette::Reading;
use spaceport_settings::contrast::{luminance, ratio};
use spaceport_settings::{ColorMode, Theme, Tint};

/// The three channels of `colour`, for the neutral checks.
fn spread(colour: u32) -> u32 {
    let (red, green, blue) = (colour >> 16 & 255, colour >> 8 & 255, colour & 255);
    red.max(green).max(blue) - red.min(green).min(blue)
}

#[test]
fn the_metal_takes_the_dyes_soft_ink_and_reverses_over_filled_housings() {
    let theme = Theme::builtin("Default").expect("the default theme");
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &theme);
    // The soft ink is the sheet's `p.b`: the reading's dye mixed 52% to white.
    assert_eq!(
        departures::soft(reading),
        palette::blend(reading.mark, 0xffffff, departures::SOFT_SHARE)
    );
    assert_eq!(departures::SOFT_SHARE, 0.52);
    assert_eq!(departures::soft(reading), 0xF6A78F);
    assert_eq!(reading.mark, 0xED4816);
    assert_eq!(reading.ground, 0x3E1306);
    // The metal clears the graphic floor over the board, and the ground clears
    // it back over the housing the arrow reverses into.
    assert!(ratio(departures::soft(reading), reading.ground) >= 3.);
    assert!(ratio(reading.ground, departures::soft(reading)) >= 3.);
    assert!(ratio(departures::soft(reading), reading.ground) > 8.);
    // The flap's bands are the ground lightened 13% and 7% and darkened 60%.
    assert_eq!(
        departures::cell_top(reading.ground),
        palette::blend(
            reading.ground,
            0xffffff,
            departures::CELL_TOP_ALPHA as f32 / 255.
        )
    );
    assert_eq!(
        departures::cell_bottom(reading.ground),
        palette::blend(
            reading.ground,
            0xffffff,
            departures::CELL_BOTTOM_ALPHA as f32 / 255.
        )
    );
    assert_eq!(
        departures::cell_split(reading.ground),
        palette::blend(
            reading.ground,
            0x000000,
            departures::CELL_SPLIT_ALPHA as f32 / 255.
        )
    );
    assert!(luminance(departures::cell_top(reading.ground)) > luminance(reading.ground));
    assert!(luminance(departures::cell_bottom(reading.ground)) > luminance(reading.ground));
    assert!(luminance(departures::cell_split(reading.ground)) < luminance(reading.ground));
    // The project's glyphs clear AX-02's text floor over the flap they sit on;
    // the theme's text already cleared, so it is the same ink.
    let ink = departures::flap_ink(reading);
    assert_eq!(ink, reading.text);
    assert!(ratio(ink, departures::cell_top(reading.ground)) >= palette::TEXT_CONTRAST);
    assert!(ratio(ink, departures::cell_bottom(reading.ground)) >= palette::TEXT_CONTRAST);
    assert!(ratio(ink, reading.ground) >= palette::TEXT_CONTRAST);
}

/// The contrast floors one reading must clear on its board: the words, the
/// project's flap glyphs, the metal and the reversed arrow, the edge, and — in
/// Mono — that every ink the dye derives is a neutral value.
fn check_reading(reading: Reading, mode: ColorMode, theme: &Theme, dark_page: bool, label: &str) {
    let metal = departures::soft(reading);
    let top = departures::cell_top(reading.ground);
    let bottom = departures::cell_bottom(reading.ground);
    let ink = departures::flap_ink(reading);
    assert!(
        ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: text on the board"
    );
    assert!(
        ratio(reading.muted, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: muted text on the board"
    );
    assert!(
        ratio(ink, top) >= palette::TEXT_CONTRAST,
        "{label}: the project's glyph on the flap's upper half ({ink:06x} on {top:06x}, {:.2})",
        ratio(ink, top)
    );
    assert!(
        ratio(ink, bottom) >= palette::TEXT_CONTRAST,
        "{label}: the project's glyph on the flap's lower half"
    );
    assert!(
        ratio(ink, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: the project's glyph on the board"
    );
    // The metal, and the ground the arrow reverses into over a filled housing,
    // clear AX-02's graphic floor.
    assert!(
        ratio(metal, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: the soft ink on the board ({metal:06x} on {:06x}, {:.2})",
        reading.ground,
        ratio(metal, reading.ground)
    );
    assert!(
        ratio(reading.ground, metal) >= palette::GRAPHIC_CONTRAST,
        "{label}: the reversed arrow on its housing"
    );
    // The plate's edge is the boundary between the dark board and the page
    // behind it. A dark plate on a pale page cannot take one pole that clears
    // both sides (Orrery's exception), so the edge answers the page on a pale
    // page and both sides on a dark one.
    assert!(
        ratio(reading.edge, reading.ground) >= palette::GRAPHIC_CONTRAST
            || ratio(reading.edge, theme.background) >= palette::GRAPHIC_CONTRAST,
        "{label}: the edge lines neither the board nor the page"
    );
    if dark_page {
        assert!(
            ratio(reading.edge, reading.ground) >= palette::GRAPHIC_CONTRAST,
            "{label}: the edge on the board's ground"
        );
        assert!(
            ratio(reading.edge, theme.background) >= palette::GRAPHIC_CONTRAST,
            "{label}: the edge on the page ({:06x} on {:06x}, {:.2})",
            reading.edge,
            theme.background,
            ratio(reading.edge, theme.background)
        );
    } else {
        // The board itself carries the boundary with a pale page: its fill
        // clears the page at the graphic floor.
        assert!(
            ratio(reading.ground, theme.background) >= palette::GRAPHIC_CONTRAST
                || ratio(reading.edge, theme.background) >= palette::GRAPHIC_CONTRAST,
            "{label}: nothing separates the board from a pale page"
        );
    }
    // The board is dark in both themes, as the sheet draws it: even the palest
    // dye mixed 74% into black stays under a tenth of the page's white.
    assert!(
        luminance(reading.ground) < 0.1,
        "{label}: the board on {:.3} luminance",
        luminance(reading.ground)
    );
    if mode != ColorMode::Monochrome {
        return;
    }
    // The theme's own text keeps its hue; every ink the dye derives is neutral.
    for colour in [
        reading.ground,
        reading.stock,
        reading.mark,
        metal,
        reading.edge,
        top,
        bottom,
    ] {
        assert!(spread(colour) <= 1, "{label}: {colour:06x} carries a hue");
    }
}

#[test]
fn departures_inks_hold_their_contrast_in_every_mode_on_both_themes() {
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
        let dark_page = luminance(theme.background) < luminance(theme.foreground);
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
                    check_reading(reading, mode, theme, dark_page, &label);
                }
            }
        }
    }
}

#[test]
fn the_production_reading_keeps_departures_on_the_dark_board() {
    let config = crate::config::Config::default();
    let placement = placed(&departures_identity("Sidebar rewrite"), Density::Expanded);
    let dye = placement
        .display
        .commit
        .art
        .inputs
        .expect("the fixture holds a dye")
        .dye;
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
                "{name} {mode:?}: the production reading is the deep field"
            );
            assert!(
                ratio(departures::soft(reading), reading.ground) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the metal reads on the board"
            );
            assert!(
                ratio(
                    departures::flap_ink(reading),
                    departures::cell_top(reading.ground)
                ) >= palette::TEXT_CONTRAST,
                "{name} {mode:?}: the flap glyphs read on their flap"
            );
        }
        // With no accepted slot the board keeps the theme's fallback surface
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
            "{name}: the empty board's words still read"
        );
    }
}
