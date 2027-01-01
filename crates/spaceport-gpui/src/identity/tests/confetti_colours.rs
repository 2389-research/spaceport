// ABOUTME: Pins Confetti's Atlas volumeInk k = 18 inks: the light study's paper, stops, parity field and contrast floors.
// ABOUTME: Headless: the readings are the shared model's and the ratios are the real painted pairs.
use super::*;

use super::confetti::{TEXT_SIZE, confetti_identity, hue_of, placed, reading_of};
use crate::identity::confetti;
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
fn the_paper_takes_the_atlas_volume_ink() {
    let dark = Theme::builtin("Default").expect("the default dark theme");
    let light = Theme::builtin("Catppuccin Latte").expect("the light theme");
    // The Atlas `volumeInk` row for k = 18 is `#ffb5cf #161426 #16c9ba #7346db
    // #ffe63b`, with dark = false: a light study in both themes.
    assert_eq!(confetti::STUDY_PAPER, 0xFFB5CF);
    assert_eq!(confetti::STUDY_INK, 0x161426);
    assert_eq!(confetti::STUDY_A, 0x16C9BA);
    assert_eq!(confetti::STUDY_B, 0x7346DB);
    assert_eq!(confetti::STUDY_Y, 0xFFE63B);
    assert!(luminance(confetti::STUDY_PAPER) > 0.5);
    assert_eq!(confetti::PAPER_DYE_SHARE, 0.18);
    assert_eq!(confetti::INK_DYE_SHARE, 0.11);
    for theme in [&dark, &light] {
        let hue = hue_of(Tint::Theme, theme);
        let wash = Wash::of(
            0,
            ColorMode::Full,
            Field::Pale,
            Tint::Theme,
            theme.primary(),
        )
        .expect("a dye");
        let stocked = confetti::stock(wash, ColorMode::Full, hue);
        assert_eq!(
            stocked.ground,
            palette::blend(confetti::STUDY_PAPER, wash.mark, 0.18)
        );
        assert_eq!(
            stocked.ground,
            confetti::paper(wash.mark, ColorMode::Full, hue)
        );
        assert_eq!(
            stocked.stock, stocked.ground,
            "the label face is the same Atlas paper as the field in mode"
        );
        assert!(
            luminance(stocked.ground) > 0.32,
            "the Atlas paper is the light study"
        );
    }
    // In Mono and Tinted the study paper stop is mapped through the shared ramp
    // before it is blended with the reading's dye.
    for mode in [ColorMode::Monochrome, ColorMode::Tinted] {
        let hue = hue_of(Tint::Theme, &light);
        let wash = Wash::of(0, mode, Field::Pale, Tint::Theme, light.primary()).expect("a dye");
        let stocked = confetti::stock(wash, mode, hue);
        let stop = confetti::mode_stop(confetti::STUDY_PAPER, mode, hue);
        assert_eq!(stocked.ground, palette::blend(stop, wash.mark, 0.18));
        assert_eq!(stocked.stock, stocked.ground);
        assert_eq!(
            confetti::mode_stop(confetti::STUDY_PAPER, ColorMode::Monochrome, hue),
            palette::neutral(confetti::STUDY_PAPER)
        );
        assert_eq!(
            confetti::mode_stop(confetti::STUDY_PAPER, ColorMode::Tinted, hue),
            palette::tinted(confetti::STUDY_PAPER, hue)
        );
    }
}

#[test]
fn the_inks_take_the_volume_ink_and_follow_the_colour_mode() {
    let dark = Theme::builtin("Default").expect("the default dark theme");
    let light = Theme::builtin("Catppuccin Latte").expect("the light theme");
    for theme in [&dark, &light] {
        let hue = hue_of(Tint::Theme, theme);
        for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
            let reading = reading_of(0, mode, Tint::Theme, theme);
            let soft = palette::blend(reading.mark, 0xffffff, 0.52);
            assert_eq!(confetti::soft(reading), soft);
            assert_eq!(
                confetti::ink(reading, mode, hue),
                palette::blend(
                    confetti::mode_stop(confetti::STUDY_INK, mode, hue),
                    reading.mark,
                    0.11
                )
            );
            assert_eq!(
                confetti::accent(reading, mode, hue),
                palette::blend(
                    reading.mark,
                    confetti::mode_stop(confetti::STUDY_A, mode, hue),
                    0.14
                )
            );
            assert_eq!(
                confetti::companion(reading, mode, hue),
                palette::blend(
                    soft,
                    confetti::mode_stop(confetti::STUDY_B, mode, hue),
                    0.22
                )
            );
            // Y is the Atlas mix, held to the graphic floor against the ink F
            // whose dots and inner square stand on it (AX-02).
            assert_eq!(
                confetti::third(reading, mode, hue),
                spaceport_settings::contrast::ink_on_chrome(
                    palette::blend(
                        reading.contour,
                        confetti::mode_stop(confetti::STUDY_Y, mode, hue),
                        0.45
                    ),
                    [confetti::ink(reading, mode, hue); 3],
                    palette::GRAPHIC_CONTRAST,
                )
            );
            // The field is the Full-colour parity literal and the paper in
            // Mono and Tinted.
            assert_eq!(
                confetti::field(1, reading.stock, mode),
                match mode {
                    ColorMode::Full => confetti::FIELD_ODD,
                    _ => reading.stock,
                }
            );
            assert_eq!(
                confetti::field(0, reading.stock, mode),
                match mode {
                    ColorMode::Full => confetti::FIELD_EVEN,
                    _ => reading.stock,
                }
            );
            assert_eq!(
                confetti::field(2, reading.stock, mode),
                confetti::field(0, reading.stock, mode)
            );
            assert_eq!(
                confetti::field(3, reading.stock, mode),
                confetti::field(1, reading.stock, mode)
            );
        }
    }
}

#[test]
fn the_pinned_fixture_and_themes_pin_the_volume_inks() {
    let dark = Theme::builtin("Default").expect("the default dark theme");
    let light = Theme::builtin("Catppuccin Latte").expect("the light theme");
    // The pinned fixture 01 in Full on both themes: dye #ED4816, the Atlas
    // paper mix but lifted by AX-02's backing pass until the dye and words
    // read, and the study's ink mix.
    let hue = hue_of(Tint::Theme, &light);
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &light);
    assert_eq!(reading.mark, 0xED4816);
    assert_eq!(reading.ground, reading.stock);
    // AX-02 lifts the raw `mix(#ffb5cf, dye, .18)` paper until the dye clears
    // the graphic floor over it; the ink is the exact study mix over the
    // contrasted dye.
    assert!(
        ratio(
            reading.mark,
            confetti::paper(reading.mark, ColorMode::Full, hue)
        ) < 3.,
        "fixture 01's dye fails the raw Atlas paper before AX-02 lifts it"
    );
    assert!(reading.ground != confetti::paper(reading.mark, ColorMode::Full, hue));
    assert_eq!(
        confetti::ink(reading, ColorMode::Full, hue),
        palette::blend(confetti::STUDY_INK, reading.mark, 0.11)
    );
    assert_ne!(confetti::ink(reading, ColorMode::Full, hue), reading.ground);
    // k = 18 is not in the Atlas theme-nudge list [15, 16, 20, 24, 30], so the
    // paper and the stops are the same whichever theme's words sit on it.
    let dark_hue = hue_of(Tint::Theme, &dark);
    let dark_reading = reading_of(0, ColorMode::Full, Tint::Theme, &dark);
    assert_eq!(dark_reading.ground, reading.ground);
    assert_eq!(dark_reading.stock, reading.stock);
    assert_eq!(dark_reading.mark, reading.mark);
    assert_eq!(
        confetti::ink(dark_reading, ColorMode::Full, dark_hue),
        confetti::ink(reading, ColorMode::Full, hue)
    );
    assert_eq!(
        confetti::accent(dark_reading, ColorMode::Full, dark_hue),
        confetti::accent(reading, ColorMode::Full, hue)
    );
    assert_eq!(
        confetti::companion(dark_reading, ColorMode::Full, dark_hue),
        confetti::companion(reading, ColorMode::Full, hue)
    );
    assert_eq!(
        confetti::third(dark_reading, ColorMode::Full, dark_hue),
        confetti::third(reading, ColorMode::Full, hue)
    );
    assert_ne!(dark_reading.text, reading.text);
}

/// The contrast floors one reading must clear on its Atlas light plate: the
/// words on the field and on the paper face (through [`confetti::label_text`]
/// and [`confetti::label_muted`]), the ink contour over the field, the yellow
/// rail and the backings, the paper rim where the ink pair merges, the edge
/// against both the plate and the page, the pale polarity, and — in Mono —
/// that every ink the plate derives is a neutral value.
fn check_reading(reading: Reading, mode: ColorMode, hue: u32, theme: &Theme, label: &str) {
    let ink = confetti::ink(reading, mode, hue);
    let accent = confetti::accent(reading, mode, hue);
    let companion = confetti::companion(reading, mode, hue);
    let third = confetti::third(reading, mode, hue);
    let label_text = confetti::label_text(reading);
    let label_muted = confetti::label_muted(reading);
    assert!(
        ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: text on the field"
    );
    assert!(
        ratio(reading.text, reading.stock) >= palette::TEXT_CONTRAST,
        "{label}: text on the paper face"
    );
    assert!(
        ratio(label_text, reading.stock) >= palette::TEXT_CONTRAST,
        "{label}: the label's project ink on the paper face"
    );
    assert!(
        ratio(reading.muted, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: muted text on the field"
    );
    assert!(
        ratio(label_muted, reading.stock) >= palette::TEXT_CONTRAST,
        "{label}: the label's host ink on the paper face"
    );
    // The ink F paints the dots, the slanted lines, the label slabs and every
    // form's contour; it clears the field, the paper face and the yellow rail.
    for (name, under) in [
        ("field", reading.ground),
        ("paper face", reading.stock),
        ("yellow rail", third),
        ("companion", companion),
    ] {
        assert!(
            ratio(ink, under) >= palette::GRAPHIC_CONTRAST,
            "{label}: the ink ({ink:06x}) on the {name} ({under:06x}, {:.2})",
            ratio(ink, under)
        );
    }
    // Every paper face clears the ink slabs behind it.
    assert!(
        ratio(reading.stock, ink) >= palette::GRAPHIC_CONTRAST,
        "{label}: the paper face ({:06x}) on the ink ({ink:06x}, {:.2})",
        reading.stock,
        ratio(reading.stock, ink)
    );
    // The paper rim is drawn only where the burst or nested squares' ink
    // stands on an ink backing, and it clears both.
    for form in [1u8, 2] {
        for cut in [2u8, 3] {
            if !confetti::needs_rim(form, cut, reading, mode, hue) {
                continue;
            }
            let backing = confetti::backing_ink(cut, reading, mode, hue).expect("a backing");
            let rim = confetti::rim_ink(reading, ink, backing);
            assert!(
                ratio(rim, ink) >= palette::GRAPHIC_CONTRAST,
                "{label} form {form} cut {cut}: the rim ({rim:06x}) stands off the motif ink"
            );
            assert!(
                ratio(rim, backing) >= palette::GRAPHIC_CONTRAST,
                "{label} form {form} cut {cut}: the rim ({rim:06x}) stands off the backing"
            );
        }
    }
    // The Atlas pastels are painted as the branch draws them; their role is
    // recorded here so a future change to the formulas cannot hide behind a
    // floor assertion.
    for (name, colour) in [
        ("accent", accent),
        ("companion", companion),
        ("yellow", third),
    ] {
        assert_ne!(colour, 0, "{label}: the {name} is painted");
    }
    // The plate's edge is the boundary between the light study paper and the
    // page behind it. A pastel paper around 0.42–0.54 luminance on a dark page
    // leaves no grey that clears both sides (Contact Sheet's exception in
    // reverse), so the edge answers at least one side at the graphic floor.
    assert!(
        ratio(reading.edge, reading.ground) >= palette::GRAPHIC_CONTRAST
            || ratio(reading.edge, theme.background) >= palette::GRAPHIC_CONTRAST,
        "{label}: the edge ({:06x}) lines neither the paper ({:06x}) nor the page ({:06x})",
        reading.edge,
        reading.ground,
        theme.background
    );
    if mode != ColorMode::Monochrome {
        return;
    }
    // The theme's own text keeps its hue; every ink the plate derives is neutral.
    for colour in [
        reading.ground,
        reading.stock,
        reading.mark,
        reading.edge,
        reading.contour,
        ink,
        accent,
        companion,
        third,
    ] {
        assert!(spread(colour) <= 1, "{label}: {colour:06x} carries a hue");
    }
}

#[test]
fn confetti_inks_hold_their_contrast_in_every_mode_on_both_themes() {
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
                let hue = hue_of(*tint, theme);
                for dye in 0..20u8 {
                    let reading = reading_of(dye, mode, *tint, theme);
                    let label = format!("{mode:?} {tint:?} dye {dye}");
                    check_reading(reading, mode, hue, theme, &label);
                }
            }
        }
    }
}

#[test]
fn the_production_reading_keeps_confetti_on_its_atlas_paper() {
    let config = crate::config::Config::default();
    let placement = placed(&confetti_identity("agent-tubes"), Density::Expanded);
    let dye = placement
        .display
        .commit
        .art
        .inputs
        .expect("the fixture holds a dye")
        .dye;
    for name in ["Default", "Catppuccin Latte"] {
        let theme = Theme::builtin(name).expect(name);
        let hue = hue_of(Tint::Theme, &theme);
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
                "{name} {mode:?}: the production reading is the Atlas light paper"
            );
            let ink_f = confetti::ink(reading, mode, hue);
            assert!(
                ratio(ink_f, reading.ground) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the ink reads on the field"
            );
            assert!(
                ratio(ink_f, reading.stock) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the ink reads on the paper face"
            );
            assert!(
                ratio(confetti::label_text(reading), reading.stock) >= palette::TEXT_CONTRAST,
                "{name} {mode:?}: the label's project ink reads on the paper face"
            );
            assert!(
                ratio(confetti::label_muted(reading), reading.stock) >= palette::TEXT_CONTRAST,
                "{name} {mode:?}: the label's host ink reads on the paper face"
            );
        }
        // MT-02's opaque step drops the session's wash while Confetti still
        // draws the paper face: the reading keeps the theme's own ground and
        // stock, and the label inks still clear the text floor over the stock.
        let opaque = paint::Ink {
            color_mode: ColorMode::Full,
            mono: &config.terminal,
            project: &config.sidebar,
            text_size: TEXT_SIZE,
            theme: &theme,
            opaque: true,
            tint: Tint::Theme,
            animates: false,
        };
        let bare = paint::reading(&placement, &opaque);
        assert_eq!(
            bare,
            Reading::of(None, Field::Pale, &theme),
            "{name}: the opaque step paints the theme's own plate"
        );
        assert!(
            ratio(confetti::label_text(bare), bare.stock) >= palette::TEXT_CONTRAST,
            "{name}: the opaque label's project ink reads on the stock"
        );
        assert!(
            ratio(confetti::label_muted(bare), bare.stock) >= palette::TEXT_CONTRAST,
            "{name}: the opaque label's host ink reads on the stock"
        );
    }
}

#[test]
fn the_no_wash_label_words_clear_the_text_floor_in_every_theme() {
    // MT-02's opaque step keeps the papers but drops the session's wash:
    // Reading::of(None, Field::Pale, theme) takes ground = theme.surface and
    // stock = theme.active, and Default's label is darker than its field. The
    // label inks still clear 4.5:1 over the stock in every bundled theme.
    for name in [
        "Default",
        "Nord",
        "Dracula",
        "Catppuccin Mocha",
        "Catppuccin Latte",
    ] {
        let theme = Theme::builtin(name).unwrap_or_else(|| panic!("built-in theme {name}"));
        let bare = Reading::of(None, Field::Pale, &theme);
        assert!(
            ratio(confetti::label_text(bare), bare.stock) >= palette::TEXT_CONTRAST,
            "{name}: the label's project ink reads on the opaque stock"
        );
        assert!(
            ratio(confetti::label_muted(bare), bare.stock) >= palette::TEXT_CONTRAST,
            "{name}: the label's host ink reads on the opaque stock"
        );
    }
}

#[test]
fn the_empty_plate_inks_its_label_words_over_the_fallback_stock() {
    // With no accepted slot there is no wash either: the plate keeps the
    // theme's fallback surface and stock, and the label inks still read.
    let config = crate::config::Config::default();
    let mut placement = placed(&confetti_identity("agent-tubes"), Density::Expanded);
    placement.display.commit.slot = None;
    for name in ["Default", "Catppuccin Latte"] {
        let theme = Theme::builtin(name).expect(name);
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
        let bare = paint::reading(&placement, &ink);
        assert_eq!(
            bare,
            Reading::of(None, Field::Pale, &theme),
            "{name}: an empty plate paints the theme's own plate"
        );
        assert!(
            ratio(bare.text, bare.ground) >= palette::TEXT_CONTRAST,
            "{name}: the empty plate's words still read on the field"
        );
        assert!(
            ratio(confetti::label_text(bare), bare.stock) >= palette::TEXT_CONTRAST,
            "{name}: the empty label's project ink reads on the stock"
        );
        assert!(
            ratio(confetti::label_muted(bare), bare.stock) >= palette::TEXT_CONTRAST,
            "{name}: the empty label's host ink reads on the stock"
        );
    }
}

#[test]
fn the_fixture_twenty_burst_and_ink_disc_pair_keeps_its_rim_in_every_mode() {
    // Fixture 20's F = 1 burst stands on C = 3's ink disc: the pair is the same
    // ink at 1:1, so the paper rim must stand off both whichever theme or
    // colour mode is on.
    let themes = [
        Theme::builtin("Default").expect("the default theme"),
        Theme::builtin("Catppuccin Latte").expect("a light built-in theme"),
    ];
    for theme in &themes {
        let hue = hue_of(Tint::Theme, theme);
        for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
            let reading = reading_of(15, mode, Tint::Theme, theme);
            let ink = confetti::ink(reading, mode, hue);
            let backing = confetti::backing_ink(3, reading, mode, hue).expect("the ink disc");
            assert!(confetti::needs_rim(1, 3, reading, mode, hue));
            let rim = confetti::rim_ink(reading, ink, backing);
            assert!(
                ratio(rim, ink) >= palette::GRAPHIC_CONTRAST,
                "{mode:?}: the rim stands off the burst"
            );
            assert!(
                ratio(rim, backing) >= palette::GRAPHIC_CONTRAST,
                "{mode:?}: the rim stands off the ink disc"
            );
        }
    }
}
