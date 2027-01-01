// ABOUTME: Pins Broadside's inks (Atlas volumeInk k = 17): the pale volume paper, the ink and dye mixes, the held text inks.
// ABOUTME: Headless: the readings are the shared model's and the ratios are the real painted pairs.
use super::*;

use super::broadside::{TEXT_SIZE, area, broadside_identity, placed, reading_of};
use crate::identity::broadside;
use display::{Density, Style};
use measure::Rect;
use palette::{Field, Reading, Wash};
use spaceport_settings::contrast::{luminance, ratio};
use spaceport_settings::{ColorMode, Theme, Tint};

/// The three channels of `colour`, for the neutral checks.
fn spread(colour: u32) -> u32 {
    let (red, green, blue) = (colour >> 16 & 255, colour >> 8 & 255, colour & 255);
    red.max(green).max(blue) - red.min(green).min(blue)
}

#[test]
fn the_paper_and_the_inks_take_the_atlas_volume_ink() {
    let dark = Theme::builtin("Default").expect("the default dark theme");
    let light = Theme::builtin("Catppuccin Latte").expect("the light theme");
    // Broadside is always pale in both themes: the Atlas volumeInk paper
    // #f3e8c8 has luminance .63, so `dark = lum(paper) < .32` is false.
    assert!(luminance(broadside::PAPER) > 0.5);
    for theme in [&dark, &light] {
        let wash = Wash::of(
            0,
            ColorMode::Full,
            Field::Pale,
            Tint::Theme,
            theme.primary(),
        )
        .expect("a dye");
        let stocked = broadside::stock(wash, ColorMode::Full);
        assert_eq!(
            stocked.ground,
            palette::blend(broadside::PAPER, wash.mark, 0.18)
        );
        assert_eq!(
            stocked.stock, stocked.ground,
            "the shard box carries no other stock"
        );
        assert!(luminance(stocked.ground) > 0.5);
    }
    // In Mono and Tinted the pale paper is the mapped dye mixed 86% to white.
    for mode in [ColorMode::Monochrome, ColorMode::Tinted] {
        let wash = Wash::of(0, mode, Field::Pale, Tint::Theme, light.primary()).expect("a dye");
        let stocked = broadside::stock(wash, mode);
        assert_eq!(stocked.ground, palette::blend(wash.mark, 0xffffff, 0.86));
    }
    // The pinned fixture 01 in Full: dye #ED4816, the Atlas ink #1a1916 with
    // 11% of the dye and the dye #cd2a17 with 14% of it.
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &light);
    let hue = broadside::hue(Tint::Theme, &light);
    assert_eq!(reading.mark, 0xED4816);
    assert_eq!(broadside::ink(reading, ColorMode::Full, hue), 0x311E16);
    assert_eq!(broadside::dye(reading, ColorMode::Full, hue), 0xE94416);
    // The host is the plate's paper over the ink box; the caption is the ink
    // over the paper; the ordinal is `safe(A)` held over the disc.
    assert_eq!(
        broadside::host_ink(true, reading, ColorMode::Full, hue),
        reading.ground
    );
    assert!(ratio(reading.ground, 0x311E16) >= palette::TEXT_CONTRAST);
    assert_eq!(
        broadside::caption_ink(reading, ColorMode::Full, hue),
        0x311E16
    );
    let disc = broadside::dye(reading, ColorMode::Full, hue);
    assert_eq!(broadside::safe_ink(disc), broadside::WHITE);
    let ordinal = broadside::ordinal_ink(true, reading, ColorMode::Full, hue);
    assert!(
        ratio(ordinal, disc) >= palette::TEXT_CONTRAST,
        "the ordinal's ink {ordinal:06x} on the disc ({}):2",
        ratio(ordinal, disc)
    );
    // The pale paper is the same whichever theme's words sit on it, while the
    // words answer each theme.
    let dark_reading = reading_of(0, ColorMode::Full, Tint::Theme, &dark);
    assert_eq!(dark_reading.ground, reading.ground);
    assert_eq!(dark_reading.mark, reading.mark);
    assert_ne!(dark_reading.text, reading.text);
    assert!(
        ratio(dark_reading.text, dark_reading.ground) >= palette::TEXT_CONTRAST,
        "the dark theme's words read on the pale paper"
    );
    assert!(luminance(dark_reading.ground) > 0.5);
}

/// The contrast floors one reading must clear on its pale volume plate: the
/// words, the caption's held ink, the host's paper over the ink box, the
/// ordinal's held ink over the disc dye, the exhausted plate's text inks, the
/// edge against both the plate and the page, the pale polarity, and — in Mono —
/// that every ink the dye derives is a neutral value.
fn check_reading(reading: Reading, mode: ColorMode, hue: u32, theme: &Theme, label: &str) {
    let ink = broadside::ink(reading, mode, hue);
    let disc = broadside::dye(reading, mode, hue);
    assert!(
        ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: text on the plate"
    );
    assert!(
        ratio(reading.muted, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: muted text on the plate"
    );
    // The caption's held ink over the paper, and the host's paper over the ink
    // title box.
    let caption = broadside::caption_ink(reading, mode, hue);
    assert!(
        ratio(caption, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: the caption ({caption:06x}) on the paper ({:.2})",
        ratio(caption, reading.ground)
    );
    let host = broadside::host_ink(true, reading, mode, hue);
    assert!(
        ratio(host, ink) >= palette::TEXT_CONTRAST,
        "{label}: the host ({host:06x}) over the ink box ({ink:06x}, {:.2})",
        ratio(host, ink)
    );
    // The exhausted plate's words: no ink box and no disc, so the host and the
    // ordinal take the reading's own text over the ground (H-06).
    assert_eq!(
        broadside::host_ink(false, reading, mode, hue),
        reading.text,
        "{label}: the host without a box"
    );
    assert_eq!(
        broadside::ordinal_ink(false, reading, mode, hue),
        reading.text,
        "{label}: the ordinal without a disc"
    );
    // The ordinal's held ink over the disc dye.
    let ordinal = broadside::ordinal_ink(true, reading, mode, hue);
    assert!(
        ratio(ordinal, disc) >= palette::TEXT_CONTRAST,
        "{label}: the ordinal ({ordinal:06x}) on the disc ({disc:06x}, {:.2})",
        ratio(ordinal, disc)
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
    // The paper is pale in both themes.
    assert!(
        luminance(reading.ground) > 0.5,
        "{label}: the pale paper on {:.3} luminance",
        luminance(reading.ground)
    );
    if mode != ColorMode::Monochrome {
        return;
    }
    // The theme's own text keeps its hue; every ink the dye derives is neutral.
    for colour in [
        reading.ground,
        reading.stock,
        ink,
        disc,
        caption,
        host,
        ordinal,
    ] {
        assert!(spread(colour) <= 1, "{label}: {colour:06x} carries a hue");
    }
}

#[test]
fn broadside_inks_hold_their_contrast_in_every_mode_on_both_themes() {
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
                let hue = broadside::hue(*tint, theme);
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
fn the_caption_the_host_and_the_ordinal_stand_on_their_held_surfaces() {
    // The host's run stays inside the ink title box, the caption's line box
    // stands below the ink slab and inside the plate, and the ordinal's box is
    // fitted inside the disc, so the held text inks stand only on the surfaces
    // they were held over (AX-02).
    let box_ = broadside::title_box();
    let cap = broadside::host_size(14.) * broadside::HOST_CAP;
    let run = [
        (0., -6.),
        (broadside::TITLE_MAX_WIDTH, -6.),
        (broadside::TITLE_MAX_WIDTH, -6. - cap),
        (0., -6. - cap),
    ];
    let mapped: Vec<(f32, f32)> = run
        .iter()
        .map(|&(x, y)| broadside::title_point((x, y)))
        .collect();
    let kept = broadside::clip_convex(&mapped, &box_);
    assert!(
        (area(&kept) - area(&mapped)).abs() < 1e-2,
        "the host's maximum run leaves the ink box"
    );
    for text_size in [TEXT_SIZE, TEXT_SIZE * 2.] {
        let height = measure::expanded_height(Style::Broadside, text_size);
        let top = broadside::caption_top(height, text_size);
        let bottom = broadside::caption_baseline(height) + text_size * broadside::CAPTION_DESCENT;
        assert!(
            top >= broadside::SLAB_FOOT * height / broadside::PLATE_HEIGHT - 1e-3,
            "at {text_size} px the caption at {top} reaches the ink slab"
        );
        assert!(
            bottom <= height + 1e-3,
            "at {text_size} px the caption at {bottom} leaves the plate {height}"
        );
        let disc = broadside::disc_box(Rect::new(0., 0., broadside::PLATE_WIDTH, height));
        let natural = broadside::ordinal_size(text_size);
        let scale = broadside::ordinal_scale(natural * 1.2, natural, disc.width(), disc.height());
        assert!(natural * scale * 1.2 <= disc.width() * broadside::ORDINAL_WIDTH_SHARE + 1e-3);
        assert!(natural * scale <= disc.height() * broadside::ORDINAL_HEIGHT_SHARE + 1e-3);
    }
}

#[test]
fn the_exhausted_plate_prints_the_ordinal_on_the_paper() {
    // An exhausted workspace draws no disc and no ink box, so its ordinal and
    // host take the reading's own text over the paper (H-06, AX-02).
    for name in ["Default", "Catppuccin Latte"] {
        let theme = Theme::builtin(name).unwrap_or_else(|| panic!("built-in theme {name}"));
        let hue = broadside::hue(Tint::Theme, &theme);
        let bare = Reading::of(None, Field::Pale, &theme);
        assert_eq!(
            broadside::ordinal_ink(false, bare, ColorMode::Full, hue),
            bare.text
        );
        assert_eq!(
            broadside::host_ink(false, bare, ColorMode::Full, hue),
            bare.text
        );
        assert!(
            ratio(
                broadside::ordinal_ink(false, bare, ColorMode::Full, hue),
                bare.ground
            ) >= palette::TEXT_CONTRAST,
            "{name}: the exhausted ordinal reads on the bare plate"
        );
        for dye in 0..20u8 {
            let reading = reading_of(dye, ColorMode::Full, Tint::Theme, &theme);
            assert!(
                ratio(
                    broadside::ordinal_ink(false, reading, ColorMode::Full, hue),
                    reading.ground
                ) >= palette::TEXT_CONTRAST,
                "{name} dye {dye}: the exhausted ordinal reads on the paper"
            );
            assert!(
                ratio(
                    broadside::ordinal_ink(true, reading, ColorMode::Full, hue),
                    broadside::dye(reading, ColorMode::Full, hue)
                ) >= palette::TEXT_CONTRAST,
                "{name} dye {dye}: the drawn ordinal reads on the disc"
            );
        }
    }
}

#[test]
fn the_production_reading_keeps_broadside_on_its_pale_paper() {
    let config = crate::config::Config::default();
    let placement = placed(&broadside_identity("Sidebar rewrite"), Density::Expanded);
    let dye = placement
        .display
        .commit
        .art
        .inputs
        .expect("the fixture holds a dye")
        .dye;
    for name in ["Default", "Catppuccin Latte"] {
        let theme = Theme::builtin(name).expect(name);
        let hue = broadside::hue(Tint::Theme, &theme);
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
                "{name} {mode:?}: the production reading is the forced pale paper"
            );
            assert!(
                ratio(broadside::caption_ink(reading, mode, hue), reading.ground)
                    >= palette::TEXT_CONTRAST,
                "{name} {mode:?}: the caption reads on the paper"
            );
            assert!(
                ratio(
                    broadside::host_ink(true, reading, mode, hue),
                    broadside::ink(reading, mode, hue)
                ) >= palette::TEXT_CONTRAST,
                "{name} {mode:?}: the host reads over the ink box"
            );
            assert!(
                ratio(
                    broadside::ordinal_ink(true, reading, mode, hue),
                    broadside::dye(reading, mode, hue)
                ) >= palette::TEXT_CONTRAST,
                "{name} {mode:?}: the ordinal reads inside the dyed disc"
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
    }
}
