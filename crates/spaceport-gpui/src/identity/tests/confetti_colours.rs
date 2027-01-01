// ABOUTME: Pins Confetti's inks (PRD §44): the light paper field and label, the dye, the second ink, the deep disc and the rim.
// ABOUTME: Headless: the readings are the shared model's and the ratios are the real painted pairs.
use super::*;

use super::confetti::{TEXT_SIZE, confetti_identity, placed, reading_of};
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
fn the_full_paper_field_and_label_take_the_dye() {
    let dark = Theme::builtin("Default").expect("the default dark theme");
    let light = Theme::builtin("Catppuccin Latte").expect("the light theme");
    // Confetti is drawn on a light paper field in both themes: VS-05's family
    // 16–35 rule mixes 18% of the session dye into the light stock, and the
    // paper label takes 4% so the two papers stay distinct.
    assert_eq!(confetti::PAPER, 0xF5F0E2);
    assert_eq!(confetti::LABEL_PAPER, 0xFEFCF6);
    assert_eq!(confetti::PAPER_DYE_SHARE, 0.18);
    assert_eq!(confetti::LABEL_DYE_SHARE, 0.04);
    for theme in [&dark, &light] {
        let wash = Wash::of(
            0,
            ColorMode::Full,
            Field::Pale,
            Tint::Theme,
            theme.primary(),
        )
        .expect("a dye");
        let stocked = confetti::stock(wash, ColorMode::Full);
        assert_eq!(
            stocked.ground,
            palette::blend(confetti::PAPER, wash.mark, 0.18)
        );
        assert_eq!(
            stocked.stock,
            palette::blend(confetti::LABEL_PAPER, wash.mark, 0.04)
        );
        assert!(luminance(stocked.ground) > 0.5);
        assert!(
            luminance(stocked.stock) > luminance(stocked.ground),
            "the paper label is paler than the field"
        );
    }
}

#[test]
fn the_mode_papers_mix_the_mapped_dye_toward_white() {
    let light = Theme::builtin("Catppuccin Latte").expect("the light theme");
    // In Mono and Tinted the mapped dye is mixed 78% to white for the field and
    // 97% for the label, so the label stays paler.
    assert_eq!(confetti::MODE_FIELD_SHARE, 0.78);
    assert_eq!(confetti::MODE_LABEL_SHARE, 0.97);
    for mode in [ColorMode::Monochrome, ColorMode::Tinted] {
        for dye in 0..20u8 {
            let wash =
                Wash::of(dye, mode, Field::Pale, Tint::Theme, light.primary()).expect("a dye");
            let stocked = confetti::stock(wash, mode);
            assert_eq!(stocked.ground, palette::blend(wash.mark, 0xffffff, 0.78));
            assert_eq!(stocked.stock, palette::blend(wash.mark, 0xffffff, 0.97));
            assert!(
                luminance(stocked.stock) > luminance(stocked.ground),
                "{mode:?} dye {dye}: the label is paler than the field"
            );
        }
    }
}

#[test]
fn the_fixture_papers_are_shared_across_themes() {
    let dark = Theme::builtin("Default").expect("the default dark theme");
    let light = Theme::builtin("Catppuccin Latte").expect("the light theme");
    // The pinned fixture 01 in Full: dye #ED4816 on the pale paper, the deep ink
    // 68% toward black and the second ink held over the field.
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &light);
    assert_eq!(reading.mark, 0xED4816);
    assert_eq!(confetti::DEEP_SHARE, 0.68);
    assert_eq!(confetti::deep(reading), 0x4C1707);
    assert_eq!(
        confetti::deep(reading),
        palette::blend(reading.mark, 0x000000, 0.68)
    );
    assert!(
        ratio(confetti::second(reading), reading.ground) >= palette::GRAPHIC_CONTRAST,
        "the second ink reads on the field"
    );
    assert_ne!(confetti::second(reading), confetti::deep(reading));
    // The paper is the same whichever theme's words sit on it, while the words
    // answer each theme.
    let dark_reading = reading_of(0, ColorMode::Full, Tint::Theme, &dark);
    assert_eq!(dark_reading.ground, reading.ground);
    assert_eq!(dark_reading.stock, reading.stock);
    assert_eq!(dark_reading.mark, reading.mark);
    assert_ne!(dark_reading.text, reading.text);
    assert!(
        ratio(dark_reading.text, dark_reading.stock) >= palette::TEXT_CONTRAST,
        "the dark theme's words read on the paper label"
    );
    assert!(luminance(dark_reading.ground) > 0.5);
}

/// The contrast floors one reading must clear on its paper plate: the words on
/// the field and on the paper label (through [`confetti::label_text`] and
/// [`confetti::label_muted`]), the dye on both, the second ink and the deep ink
/// on the field, the edge against both the plate and the page, the pale
/// polarity, and — in Mono — that every ink the dye derives is a neutral value.
///
/// When the motif and a backing (`C` 1's square, `C` 2's bars or `C` 3's dark
/// disc) merge under the graphic floor, the rim is checked against both the
/// motif's dye and the backing ink it is clipped to.
fn check_reading(reading: Reading, mode: ColorMode, theme: &Theme, label: &str) {
    let second = confetti::second(reading);
    let deep = confetti::deep(reading);
    let label_text = confetti::label_text(reading);
    let label_muted = confetti::label_muted(reading);
    assert!(
        ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: text on the field"
    );
    assert!(
        ratio(reading.text, reading.stock) >= palette::TEXT_CONTRAST,
        "{label}: text on the paper label"
    );
    assert!(
        ratio(label_text, reading.stock) >= palette::TEXT_CONTRAST,
        "{label}: the label's project ink on the paper label"
    );
    assert!(
        ratio(reading.muted, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: muted text on the field"
    );
    assert!(
        ratio(reading.muted, reading.stock) >= palette::TEXT_CONTRAST,
        "{label}: muted text on the paper label"
    );
    assert!(
        ratio(label_muted, reading.stock) >= palette::TEXT_CONTRAST,
        "{label}: the label's muted ink on the paper label"
    );
    // The dots, the zigzag, the label's hairline and the motif stand in the dye
    // on the field; the motif's counters and the label are the paper stock.
    assert!(
        ratio(reading.mark, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: the dye ({:06x}) on the field ({:.2})",
        reading.mark,
        ratio(reading.mark, reading.ground)
    );
    assert!(
        ratio(reading.mark, reading.stock) >= palette::GRAPHIC_CONTRAST,
        "{label}: the dye ({:06x}) on the paper label ({:.2})",
        reading.mark,
        ratio(reading.mark, reading.stock)
    );
    // `C`'s square and lines and the far end's cropped disc stand in the second
    // ink on the field.
    assert!(
        ratio(second, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: the second ink ({second:06x}) on the field ({:.2})",
        ratio(second, reading.ground)
    );
    // `C` 3's dark disc stands in the deep ink on the field.
    assert!(
        ratio(deep, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: the deep ink ({deep:06x}) on the field ({:.2})",
        ratio(deep, reading.ground)
    );
    // A rim is drawn whenever the motif and a backing merge, and it must stand
    // off both the motif's dye and the backing ink it is clipped to (`C` 2's
    // bars). A solid backing covers the whole rim; the three bars clip it, so
    // it is never measured against the field.
    for cut in [1u8, 2, 3] {
        if !confetti::merges(cut, reading) {
            continue;
        }
        let backing = confetti::backing_ink(cut, reading).expect("a backing");
        let rim = confetti::rim_ink(reading, backing);
        assert!(
            ratio(rim, reading.mark) >= palette::GRAPHIC_CONTRAST,
            "{label} cut {cut}: the rim ({rim:06x}) stands off the dye ({:.2})",
            ratio(rim, reading.mark)
        );
        assert!(
            ratio(rim, backing) >= palette::GRAPHIC_CONTRAST,
            "{label} cut {cut}: the rim ({rim:06x}) stands off the backing ({backing:06x}, {:.2})",
            ratio(rim, backing)
        );
    }
    // The plate's edge is the boundary between the pale plate and the page
    // behind it and answers both sides at the graphic floor in either theme.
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
    // The field is pale in both themes.
    assert!(
        luminance(reading.ground) > 0.5,
        "{label}: the pale field on {:.3} luminance",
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
        reading.edge,
        reading.contour,
        second,
        deep,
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
            // The extreme white tint collapses the shared model's pale stops to
            // white, so distinct dyes can share a painted colour there; the
            // distinctness proof in `confetti_cases.rs` excludes it, and every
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
                    let label = format!("{mode:?} {tint:?} dye {dye}");
                    check_reading(reading, mode, theme, &label);
                }
            }
        }
    }
}

#[test]
fn the_production_reading_keeps_confetti_on_its_pale_paper() {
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
                "{name} {mode:?}: the production reading is the light paper field"
            );
            let second = confetti::second(reading);
            let deep = confetti::deep(reading);
            assert!(
                ratio(reading.mark, reading.ground) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the dye reads on the field"
            );
            assert!(
                ratio(reading.mark, reading.stock) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the dye reads on the paper label"
            );
            assert!(
                ratio(second, reading.ground) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the second ink reads on the field"
            );
            assert!(
                ratio(deep, reading.ground) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the deep ink reads on the field"
            );
            assert!(
                ratio(reading.text, reading.stock) >= palette::TEXT_CONTRAST,
                "{name} {mode:?}: the words read on the paper label"
            );
            assert!(
                ratio(confetti::label_text(reading), reading.stock) >= palette::TEXT_CONTRAST,
                "{name} {mode:?}: the label's project ink reads on the paper label"
            );
            assert!(
                ratio(confetti::label_muted(reading), reading.stock) >= palette::TEXT_CONTRAST,
                "{name} {mode:?}: the label's muted ink reads on the paper label"
            );
            assert!(luminance(reading.ground) > 0.5, "{name} {mode:?}");
        }
        // MT-02's opaque step drops the session's wash while Confetti still
        // draws the paper label: the reading keeps the theme's own ground and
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
            "{name}: the opaque label's muted ink reads on the stock"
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
            "{name}: the label's muted ink reads on the opaque stock"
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
            "{name}: the empty label's muted ink reads on the stock"
        );
    }
}

#[test]
fn the_fixture_twenty_burst_and_disc_pair_keeps_its_rim_in_every_mode() {
    // Fixture 20's dark brown dye merges its six-point burst with the deep dark
    // disc, and the rim must stand off both whichever theme or colour mode is on.
    let themes = [
        Theme::builtin("Default").expect("the default theme"),
        Theme::builtin("Catppuccin Latte").expect("a light built-in theme"),
    ];
    for theme in &themes {
        for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
            let reading = reading_of(15, mode, Tint::Theme, theme);
            let deep = confetti::deep(reading);
            let rim = confetti::rim_ink(reading, deep);
            assert!(
                ratio(rim, reading.mark) >= palette::GRAPHIC_CONTRAST,
                "{mode:?}: the rim stands off the burst"
            );
            assert!(
                ratio(rim, deep) >= palette::GRAPHIC_CONTRAST,
                "{mode:?}: the rim stands off the dark disc"
            );
        }
    }
}
