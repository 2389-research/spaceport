// ABOUTME: Pins Interchange's inks (PRD §46): the dye for the route and sign and the contrast ink the arrow takes.
// ABOUTME: Headless: the readings are the shared model's and the ratios are the real painted pairs.
use super::*;

use super::interchange::{TEXT_SIZE, interchange_identity, placed, reading_of};
use crate::identity::interchange;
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
fn the_dye_and_the_arrow_ink_take_the_readings_inks() {
    let dark = Theme::builtin("Default").expect("the default dark theme");
    let light = Theme::builtin("Catppuccin Latte").expect("the light theme");
    // Interchange keeps the polarity of the interface: a dark theme takes the
    // deep field and a light one the pale, and the dye is the session's own
    // whichever theme is on.
    let dark_reading = reading_of(0, ColorMode::Full, Tint::Theme, &dark);
    let light_reading = reading_of(0, ColorMode::Full, Tint::Theme, &light);
    assert_eq!(dark_reading.mark, 0xED4816);
    assert_eq!(light_reading.mark, 0xED4816);
    assert!(
        luminance(dark_reading.ground) < 0.5,
        "a dark theme's plate is deep: {:.3}",
        luminance(dark_reading.ground)
    );
    assert!(
        luminance(light_reading.ground) > 0.5,
        "a light theme's plate is pale: {:.3}",
        luminance(light_reading.ground)
    );
    assert_ne!(dark_reading.ground, light_reading.ground);
    assert_ne!(dark_reading.text, light_reading.text);
    // The dye is the route's and the sign's ink: it clears the graphic floor
    // over the plate in both themes.
    for (name, reading) in [("dark", dark_reading), ("light", light_reading)] {
        assert!(
            ratio(reading.mark, reading.ground) >= palette::GRAPHIC_CONTRAST,
            "{name}: the dye ({:06x}) on the plate ({:.2})",
            reading.mark,
            ratio(reading.mark, reading.ground)
        );
        // The arrow's ink is chosen by contrast over the dyed sign.
        let arrow = interchange::arrow_ink(reading);
        assert!(
            ratio(arrow, reading.mark) >= palette::GRAPHIC_CONTRAST,
            "{name}: the arrow ({arrow:06x}) on the sign ({:.2})",
            ratio(arrow, reading.mark)
        );
        // The plate's ground already clears the dye, so the ink stays the
        // ground rather than moving.
        assert_eq!(arrow, reading.ground, "{name}: the plate's own ground");
    }
    // The marker's opening is the plate's ground, which the same floor holds
    // against the dye.
    assert!(ratio(light_reading.ground, light_reading.mark) >= palette::GRAPHIC_CONTRAST);
}

/// The contrast floors one reading must clear: the words over the plate, the
/// dye over the plate (the route and the sign's housing), the arrow and the
/// `C` 3 inner ring over the dye (the sign's housing), the marker's opening of
/// the ground over the dye, the edge against both the plate and the page, and —
/// in Mono — that every ink the dye derives is a neutral value.
///
/// Interchange paints no second ink: the plate takes the dye, the ground and
/// the contrast ink the arrow takes, so those three pairs are the ones the
/// floors are measured on.
fn check_reading(reading: Reading, mode: ColorMode, theme: &Theme, label: &str) {
    let arrow = interchange::arrow_ink(reading);
    assert!(
        ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: text on the plate"
    );
    assert!(
        ratio(reading.muted, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: muted text on the plate"
    );
    // The route, its six stops, the marker's ring and the sign's housing stand
    // in the dye over the plate.
    assert!(
        ratio(reading.mark, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: the dye ({:06x}) on the plate ({:.2})",
        reading.mark,
        ratio(reading.mark, reading.ground)
    );
    // The arrow and the concentric housing's inner ring stand over the dye.
    assert!(
        ratio(arrow, reading.mark) >= palette::GRAPHIC_CONTRAST,
        "{label}: the arrow ink ({arrow:06x}) on the sign ({:.2})",
        ratio(arrow, reading.mark)
    );
    // The marker's opening is the plate's own ground, which stands over the
    // dyed route it cuts.
    assert!(
        ratio(reading.ground, reading.mark) >= palette::GRAPHIC_CONTRAST,
        "{label}: the marker's opening ({:06x}) on the dye ({:.2})",
        reading.ground,
        ratio(reading.ground, reading.mark)
    );
    // The plate's edge is the boundary between the plate and the page behind
    // it and answers both sides at the graphic floor in either theme.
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
    // The plate keeps the interface's own polarity.
    assert_eq!(
        luminance(reading.ground) < 0.5,
        crate::caption::dark(theme),
        "{label}: the plate follows the interface's field"
    );
    if mode != ColorMode::Monochrome {
        return;
    }
    // The theme's own text keeps its hue; every ink the dye derives is neutral.
    for colour in [
        reading.ground,
        reading.stock,
        reading.mark,
        reading.edge,
        arrow,
    ] {
        assert!(spread(colour) <= 1, "{label}: {colour:06x} carries a hue");
    }
}

#[test]
fn interchange_inks_hold_their_contrast_in_every_mode_on_both_themes() {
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
            // The extreme white tint collapses the shared model's pale stops to
            // white, so distinct dyes can share a painted colour there; the
            // distinctness proof in `interchange_cases.rs` excludes it, and
            // every floor still holds.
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
                    check_reading(reading, mode, theme, &label);
                }
            }
        }
    }
}

#[test]
fn the_production_reading_keeps_interchange_on_the_interfaces_field() {
    let config = crate::config::Config::default();
    let placement = placed(&interchange_identity("Sidebar rewrite"), Density::Expanded);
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
                "{name} {mode:?}: the production reading follows the interface's field"
            );
            let arrow = interchange::arrow_ink(reading);
            assert!(
                ratio(reading.mark, reading.ground) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the dye reads on the plate"
            );
            assert!(
                ratio(arrow, reading.mark) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the arrow ink reads on the sign"
            );
            assert!(
                ratio(reading.ground, reading.mark) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the marker's opening reads on the route"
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
        // MT-02's opaque fallback leaves the theme's own plate too.
        let opaque = paint::Ink {
            opaque: true,
            ..ink
        };
        let fallback = paint::reading(&placement, &opaque);
        assert!(
            ratio(fallback.text, fallback.ground) >= palette::TEXT_CONTRAST,
            "{name}: the opaque fallback's words still read"
        );
    }
    // The reading's own field is the interface's, whichever density draws.
    let theme = Theme::builtin("Default").expect("the default theme");
    let wash = Wash::of(
        dye,
        ColorMode::Full,
        Field::Deep,
        Tint::Theme,
        theme.primary(),
    );
    assert!(wash.is_some(), "the fixture's dye is a drawn one");
}
