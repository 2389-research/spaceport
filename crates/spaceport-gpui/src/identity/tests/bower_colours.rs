// ABOUTME: Pins Bower's inks (Atlas volumeArt ix = 12, PRD §53): the dark study stock, the volume-ink mixes and contrast floors.
// ABOUTME: Headless: the readings are the shared model's and the ratios are the real painted pairs.
use super::*;

use super::bower::{TEXT_SIZE, bower_identity, hue_of, placed, reading_of};
use crate::identity::bower;
use display::Density;
use palette::{DYES, Field, Reading, Wash};
use spaceport_settings::contrast::{ink_on_chrome, luminance, ratio};
use spaceport_settings::{ColorMode, Theme, Tint};

/// The three channels of `colour`, for the neutral checks.
fn spread(colour: u32) -> u32 {
    let (red, green, blue) = (colour >> 16 & 255, colour >> 8 & 255, colour & 255);
    red.max(green).max(blue) - red.min(green).min(blue)
}

#[test]
fn the_study_palette_takes_the_volume_ink_mixes() {
    // The Atlas `volumeInk` for `k = 27`: `#13382b` is a dark stock
    // (`lum < .32`), so `dark` is true and the plate stands on its dark paper
    // in both themes. `k = 27` is not in the Atlas's nudge list
    // `[15, 16, 20, 24, 30]`, so no theme moves the paper.
    assert_eq!(bower::STUDY_PAPER, 0x13382B);
    assert!(luminance(bower::STUDY_PAPER) < 0.32);
    assert_eq!(bower::STUDY_INK, 0xFFF1C5);
    assert_eq!(bower::STUDY_A, 0xF39169);
    assert_eq!(bower::STUDY_B, 0x81BFA2);
    assert_eq!(bower::STUDY_Y, 0xE9C365);
    assert_eq!(bower::PAPER_DYE_SHARE, 0.28);
    assert_eq!(bower::INK_DYE_SHARE, 0.11);
    assert_eq!(bower::SOFT_SHARE, 0.52);
    assert_eq!(bower::A_SHARE, 0.14);
    assert_eq!(bower::B_SHARE, 0.22);
    assert_eq!(bower::Y_SHARE, 0.45);
    assert_eq!(bower::MODE_STOCK_SHARE, 0.86);
    // Fixture 01's dye #ED4816 on the study's paper: #503C25, the same colour
    // whichever theme the window carries.
    assert_eq!(bower::paper(0xED4816), 0x503C25);
    assert_eq!(
        bower::paper(0xED4816),
        palette::blend(bower::STUDY_PAPER, 0xED4816, 0.28)
    );
}

#[test]
fn the_stock_takes_the_study_paper_in_full_and_the_mapped_dye_in_mode() {
    let dark = Theme::builtin("Default").expect("the default dark theme");
    let light = Theme::builtin("Catppuccin Latte").expect("the light theme");
    for theme in [&dark, &light] {
        let wash = Wash::of(
            0,
            ColorMode::Full,
            Field::Deep,
            Tint::Theme,
            theme.primary(),
        )
        .expect("a dye");
        let stocked = bower::stock(wash, ColorMode::Full);
        assert_eq!(stocked.ground, bower::paper(wash.mark));
        assert_eq!(
            stocked.stock, stocked.ground,
            "the plate carries no other stock"
        );
        assert!(luminance(stocked.ground) < 0.32);
    }
    // In Mono and Tinted the stock takes the mapped dye mixed 86% to black.
    for mode in [ColorMode::Monochrome, ColorMode::Tinted] {
        let wash = Wash::of(0, mode, Field::Deep, Tint::Theme, light.primary()).expect("a dye");
        let stocked = bower::stock(wash, mode);
        assert_eq!(stocked.ground, palette::blend(wash.mark, 0x000000, 0.86));
        assert!(luminance(stocked.ground) < 0.32);
    }
}

#[test]
fn the_plate_stands_on_its_dark_study_in_both_themes() {
    let dark = Theme::builtin("Default").expect("the default dark theme");
    let light = Theme::builtin("Catppuccin Latte").expect("the light theme");
    let dark_reading = reading_of(0, ColorMode::Full, Tint::Theme, &dark);
    let light_reading = reading_of(0, ColorMode::Full, Tint::Theme, &light);
    for (name, reading) in [("dark", dark_reading), ("light", light_reading)] {
        assert!(
            luminance(reading.ground) < 0.32,
            "{name}: the plate stays dark ({:.3})",
            luminance(reading.ground)
        );
        assert!(
            ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
            "{name}: the words read on the dark stock"
        );
        assert!(
            ratio(reading.muted, reading.ground) >= palette::TEXT_CONTRAST,
            "{name}: the muted words read on the dark stock"
        );
    }
    assert_eq!(
        dark_reading.ground, light_reading.ground,
        "the Atlas nudges no theme's paper for k = 27"
    );
    assert_ne!(
        dark_reading.text, light_reading.text,
        "each theme's words answer its own theme"
    );
    // The label face is the plate's own ground, so the words' floor over the
    // plate is their floor over the label.
    assert_eq!(bower::deep(dark_reading), dark_reading.ground);
}

#[test]
fn the_fixture_inks_take_the_volume_mixes() {
    let dark = Theme::builtin("Default").expect("the default dark theme");
    // The pinned fixture 01 in Full: dye #ED4816, the ink #FDDEB2, the soft ink
    // #F6A78F, the accent #F6A48A, the companion #D56235 and the gold over the
    // reading's second ink.
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &dark);
    assert_eq!(reading.mark, 0xED4816);
    let ink = bower::light_ink(reading, ColorMode::Full, 0);
    assert_eq!(ink, 0xFDDEB2);
    assert_eq!(ink, palette::blend(bower::STUDY_INK, 0xED4816, 0.11));
    let soft = bower::soft(reading);
    assert_eq!(soft, 0xF6A78F);
    assert_eq!(soft, palette::blend(0xED4816, 0xffffff, 0.52));
    let petal = bower::petal_ink(reading, ColorMode::Full, 0);
    assert_eq!(petal, 0xF6A48A);
    assert_eq!(petal, palette::blend(soft, bower::STUDY_A, 0.14));
    let leaf = bower::leaf_ink(reading, ColorMode::Full, 0);
    assert_eq!(leaf, 0xD56235);
    assert_eq!(leaf, palette::blend(0xED4816, bower::STUDY_B, 0.22));
    let gold = bower::gold_ink(reading, ColorMode::Full, 0);
    assert_eq!(gold, palette::blend(reading.contour, bower::STUDY_Y, 0.45));
    // The held fills: the accent over the plate, and the centre over the petals
    // it covers and the plate.
    assert_eq!(
        bower::petal_fill(reading, ColorMode::Full, 0),
        ink_on_chrome(petal, [reading.ground; 3], palette::GRAPHIC_CONTRAST)
    );
    assert_eq!(
        bower::leaf_fill(reading, ColorMode::Full, 0),
        ink_on_chrome(leaf, [reading.ground; 3], palette::GRAPHIC_CONTRAST)
    );
    assert_eq!(
        bower::gold_stroke(reading, ColorMode::Full, 0),
        ink_on_chrome(gold, [reading.ground; 3], palette::GRAPHIC_CONTRAST)
    );
    let painted_petal = bower::petal_fill(reading, ColorMode::Full, 0);
    assert!(
        ratio(bower::deep(reading), painted_petal) >= palette::GRAPHIC_CONTRAST,
        "the deep ring reads against the petals"
    );
    for cut in 0..4u8 {
        let centre = bower::centre_fill(reading, ColorMode::Full, 0, cut, painted_petal);
        assert!(
            ratio(centre, painted_petal) >= palette::GRAPHIC_CONTRAST,
            "C = {cut}: the centre reads on the petals it covers"
        );
        if let Some(_opening) = bower::opening_radius(9., cut) {
            let hole = bower::opening_fill(reading, centre);
            assert!(
                ratio(hole, centre) >= palette::GRAPHIC_CONTRAST,
                "C = {cut}: the opening {hole:06x} against {centre:06x}"
            );
        }
    }
}

/// The contrast floors one reading must clear on its dark study plate: the
/// words, the petals, the leaves, the gold, each cut's centre disc over the
/// petals it stands on, the `C = 2` opening over that centre, the deep ring
/// against both, the edge against the plate or the page, the dark polarity and
/// — in Mono — that every ink the plate paints carries no hue.
fn check_reading(reading: Reading, mode: ColorMode, hue: u32, theme: &Theme, label: &str) {
    let petal = bower::petal_fill(reading, mode, hue);
    let leaf = bower::leaf_fill(reading, mode, hue);
    let gold = bower::gold_stroke(reading, mode, hue);
    let deep = bower::deep(reading);
    assert!(
        ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: text on the plate"
    );
    assert!(
        ratio(reading.muted, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: muted text on the plate"
    );
    for (name, colour) in [("petals", petal), ("leaves", leaf), ("gold", gold)] {
        assert!(
            ratio(colour, reading.ground) >= palette::GRAPHIC_CONTRAST,
            "{label}: the {name} ({colour:06x}) on the plate ({:.2})",
            ratio(colour, reading.ground)
        );
    }
    // The plate is dark in both themes.
    assert!(
        luminance(reading.ground) < 0.32,
        "{label}: the study's paper stays dark ({:.3})",
        luminance(reading.ground)
    );
    let mut painted = vec![
        reading.ground,
        reading.stock,
        reading.mark,
        petal,
        leaf,
        gold,
    ];
    assert!(
        ratio(deep, petal) >= palette::GRAPHIC_CONTRAST,
        "{label}: the deep ring reads against the petals"
    );
    for cut in 0..4u8 {
        let centre = bower::centre_fill(reading, mode, hue, cut, petal);
        assert!(
            ratio(centre, petal) >= palette::GRAPHIC_CONTRAST,
            "{label}: C = {cut} centre over its petals"
        );
        painted.push(centre);
        if bower::opening_radius(9., cut).is_some() {
            let hole = bower::opening_fill(reading, centre);
            assert!(
                ratio(hole, centre) >= palette::GRAPHIC_CONTRAST,
                "{label}: C = {cut} opening over the centre"
            );
            painted.push(hole);
        }
    }
    // The edge is the boundary between the dark plate and the page behind it. A
    // dark plate on a pale page cannot take one pole that clears both sides, so
    // the edge answers one side at the floor.
    assert!(
        ratio(reading.edge, reading.ground) >= palette::GRAPHIC_CONTRAST
            || ratio(reading.edge, theme.background) >= palette::GRAPHIC_CONTRAST,
        "{label}: the edge lines neither the plate nor the page"
    );
    if mode != ColorMode::Monochrome {
        return;
    }
    // The theme's own text keeps its hue; every ink the plate derives is neutral.
    painted.push(reading.edge);
    for colour in painted {
        assert!(spread(colour) <= 1, "{label}: {colour:06x} carries a hue");
    }
}

#[test]
fn bower_inks_hold_their_contrast_in_every_mode_on_both_themes() {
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
            // distinctness proof in `bower_cases.rs` excludes it, and every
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
fn the_production_reading_keeps_bower_on_the_dark_study() {
    let config = crate::config::Config::default();
    let placement = placed(&bower_identity("Sidebar rewrite"), Density::Expanded);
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
                "{name} {mode:?}: the production reading follows the dark study"
            );
            let hue = hue_of(Tint::Theme, &theme);
            let petal = bower::petal_fill(reading, mode, hue);
            assert!(
                ratio(petal, reading.ground) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the petals read on the plate"
            );
            let centre = bower::centre_fill(reading, mode, hue, 3, petal);
            assert!(
                ratio(centre, petal) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the C = 3 centre reads on the petals"
            );
            let hole = bower::opening_fill(reading, centre);
            assert!(
                ratio(hole, centre) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the paper opening reads on the centre"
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
    // The production field is the dark study, whichever density draws.
    let theme = Theme::builtin("Default").expect("the default theme");
    let wash = Wash::of(
        dye,
        ColorMode::Full,
        Field::Deep,
        Tint::Theme,
        theme.primary(),
    );
    assert!(wash.is_some(), "the fixture's dye is a drawn one");
    assert!(luminance(bower::paper(DYES[usize::from(dye)])) < 0.32);
}
