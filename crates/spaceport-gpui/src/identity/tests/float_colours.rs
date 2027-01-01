// ABOUTME: Pins Float's Atlas volumeInk k = 30 inks: the pale glass paper, its dark-theme nudge, lens stops and contrast floors.
// ABOUTME: Headless: the readings are the shared model's and the ratios are the real painted pairs.
use super::*;

use super::float::{TEXT_SIZE, float_identity, hue_of, placed, reading_of};
use crate::identity::float;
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
fn the_pale_stock_takes_the_volume_paper_and_the_dark_theme_nudge() {
    let dark = Theme::builtin("Default").expect("the default dark theme");
    let light = Theme::builtin("Catppuccin Latte").expect("the light theme");
    // The Atlas `volumeInk` row for k = 30 is `#e6f4ff #102c46 #ff5b23 #2763f4
    // #65dcfc` with dark = false: a pale study in both themes.
    assert_eq!(float::STUDY_PAPER, 0xE6F4FF);
    assert_eq!(float::STUDY_INK, 0x102C46);
    assert_eq!(float::STUDY_A, 0xFF5B23);
    assert_eq!(float::STUDY_B, 0x2763F4);
    assert_eq!(float::STUDY_Y, 0x65DCFC);
    assert!(luminance(float::STUDY_PAPER) > 0.5);
    assert!(!float::study_is_dark());
    assert!(float::THEME_NUDGE_LIST.contains(&30));
    assert_eq!(float::PAPER_DYE_SHARE, 0.18);
    assert_eq!(float::INK_DYE_SHARE, 0.11);
    assert_eq!(float::SOFT_SHARE, 0.52);
    assert_eq!(float::A_SHARE, 0.14);
    assert_eq!(float::B_SHARE, 0.22);
    assert_eq!(float::MODE_STOCK_SHARE, 0.86);
    // k = 30 is in the Atlas theme-nudge list: the light theme keeps
    // mix(#e6f4ff, dye, .18), while the dark theme nudges it 6.2% to black.
    for theme in [&dark, &light] {
        let is_dark = crate::caption::dark(theme);
        let wash = Wash::of(
            0,
            ColorMode::Full,
            Field::Pale,
            Tint::Theme,
            theme.primary(),
        )
        .expect("a dye");
        let stocked = float::stock(wash, ColorMode::Full, Field::Pale, is_dark);
        assert_eq!(
            stocked.ground,
            float::paper(wash.mark, is_dark),
            "the paper takes the dye and the theme's nudge"
        );
        assert_eq!(stocked.stock, stocked.ground, "the plate is its own stock");
        assert!(luminance(stocked.ground) > 0.5);
    }
    assert_eq!(
        float::paper(0xED4816, false),
        palette::blend(float::STUDY_PAPER, 0xED4816, 0.18)
    );
    assert_eq!(
        float::paper(0xED4816, true),
        palette::blend(float::paper(0xED4816, false), 0x000000, 0.062)
    );
    assert_ne!(float::paper(0xED4816, true), float::paper(0xED4816, false));
    // In Mono and Tinted the paper is the mapped dye mixed 86% to white.
    for mode in [ColorMode::Monochrome, ColorMode::Tinted] {
        let wash = Wash::of(0, mode, Field::Pale, Tint::Theme, light.primary()).expect("a dye");
        let stocked = float::stock(wash, mode, Field::Pale, true);
        assert_eq!(stocked.ground, palette::blend(wash.mark, 0xffffff, 0.86));
    }
}

#[test]
fn the_inks_take_the_volume_ink_and_follow_the_colour_mode() {
    let dark = Theme::builtin("Default").expect("the default dark theme");
    let light = Theme::builtin("Catppuccin Latte").expect("the light theme");
    // The pinned fixture 01 in Full: dye #ED4816, the Atlas ink
    // mix(#102c46, dye, .11), the accent mix(dye, #ff5b23, .14) and the
    // companion mix(soft, #2763f4, .22).
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &light);
    assert_eq!(reading.mark, 0xED4816);
    assert_eq!(float::STUDY_INK, 0x102C46);
    assert_eq!(
        float::study_ink(reading, ColorMode::Full, 0),
        palette::blend(float::STUDY_INK, reading.mark, 0.11)
    );
    assert_eq!(
        float::accent_ink(reading, ColorMode::Full, 0),
        palette::blend(reading.mark, float::STUDY_A, 0.14)
    );
    assert_eq!(
        float::soft(reading),
        palette::blend(reading.mark, 0xffffff, 0.52)
    );
    assert_eq!(
        float::companion_ink(reading, ColorMode::Full, 0),
        palette::blend(float::soft(reading), float::STUDY_B, 0.22)
    );
    assert_eq!(
        float::accent_y(reading, ColorMode::Full, 0),
        palette::blend(reading.contour, float::STUDY_Y, 0.45)
    );
    // AX-02 holds the painted inks to the graphic floor over the paper.
    for (name, raw, held) in [
        (
            "deep",
            float::study_ink(reading, ColorMode::Full, 0),
            float::deep_ink(reading, ColorMode::Full, 0),
        ),
        (
            "accent",
            float::accent_ink(reading, ColorMode::Full, 0),
            float::accent_fill(reading, ColorMode::Full, 0),
        ),
        (
            "companion",
            float::companion_ink(reading, ColorMode::Full, 0),
            float::companion_fill(reading, ColorMode::Full, 0),
        ),
    ] {
        assert_eq!(
            held,
            float::held(raw, reading, palette::GRAPHIC_CONTRAST),
            "{name}"
        );
        assert!(
            ratio(held, reading.ground) >= palette::GRAPHIC_CONTRAST,
            "{name}: {held:06x} on {:06x} is {:.2}",
            reading.ground,
            ratio(held, reading.ground)
        );
    }
    // Mono and Tinted map the fixed stops before mixing, so a monochrome
    // plate carries no hue and a tinted one keeps the tint's ramp.
    let hue = hue_of(Tint::Theme, &light);
    for stop in [
        float::STUDY_INK,
        float::STUDY_A,
        float::STUDY_B,
        float::STUDY_Y,
    ] {
        assert_eq!(
            float::mode_stop(stop, ColorMode::Monochrome, hue),
            palette::neutral(stop)
        );
        assert_eq!(
            float::mode_stop(stop, ColorMode::Tinted, hue),
            palette::tinted(stop, hue)
        );
    }
    let dark_hue = hue_of(Tint::Theme, &dark);
    let dark_reading = reading_of(0, ColorMode::Full, Tint::Theme, &dark);
    // The raw art stops answer the dye alone, in both themes; the dark theme's
    // 6.2% paper nudge moves the ground and the theme's words.
    assert_eq!(
        float::study_ink(dark_reading, ColorMode::Full, dark_hue),
        float::study_ink(reading, ColorMode::Full, hue)
    );
    assert_eq!(
        float::accent_ink(dark_reading, ColorMode::Full, dark_hue),
        float::accent_ink(reading, ColorMode::Full, hue)
    );
    assert_eq!(
        float::companion_ink(dark_reading, ColorMode::Full, dark_hue),
        float::companion_ink(reading, ColorMode::Full, hue)
    );
    assert_ne!(dark_reading.ground, reading.ground);
    assert_ne!(dark_reading.text, reading.text);
    assert!(
        ratio(dark_reading.text, dark_reading.ground) >= palette::TEXT_CONTRAST,
        "the dark theme's words read on the paper"
    );
    assert!(luminance(dark_reading.ground) > 0.5);
}

#[test]
fn the_centre_disc_takes_the_deep_ink_only_when_the_atlas_accent_is_dark() {
    // The Atlas `safe(A) === '#ffffff'` test is `lum(A) <= .32`: D at 113/255
    // on a dark accent, L at 142/255 otherwise.
    assert_eq!(float::SAFE_DARK, 0.32);
    let theme = Theme::builtin("Catppuccin Latte").expect("a light theme");
    let mut saw_deep = false;
    let mut saw_light = false;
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
            let hue = hue_of(*tint, &theme);
            for dye in 0..20u8 {
                let reading = reading_of(dye, mode, *tint, &theme);
                let accent = float::accent_ink(reading, mode, hue);
                let deep = luminance(accent) <= float::SAFE_DARK;
                assert_eq!(
                    float::centre_is_deep(reading, mode, hue),
                    deep,
                    "{mode:?} {tint:?} dye {dye}"
                );
                let (colour, alpha) = float::centre_ink(reading, mode, hue);
                if deep {
                    saw_deep = true;
                    assert_eq!(colour, float::deep_ink(reading, mode, hue));
                    assert_eq!(alpha, float::CENTRE_ALPHA_DEEP);
                } else {
                    saw_light = true;
                    assert_eq!(colour, reading.ground);
                    assert_eq!(alpha, float::CENTRE_ALPHA_LIGHT);
                }
            }
        }
    }
    assert!(
        saw_deep,
        "at least one study accent is dark enough for the deep centre"
    );
    assert!(saw_light, "a light tint takes the light centre");
}

/// The contrast floors one reading must clear on its pale glass: the words,
/// the dye and second ink over the paper, the painted deep, accent and
/// companion inks over the paper, the edge against both the plate and the page,
/// the pale polarity, and — in Mono — that every ink the plate derives is
/// neutral.
fn check_reading(reading: Reading, mode: ColorMode, theme: &Theme, tint: Tint, label: &str) {
    let hue = hue_of(tint, theme);
    let deep = float::deep_ink(reading, mode, hue);
    let accent = float::accent_fill(reading, mode, hue);
    let companion = float::companion_fill(reading, mode, hue);
    assert!(
        ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: text on the paper"
    );
    assert!(
        ratio(reading.muted, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: muted text on the paper"
    );
    for (name, colour) in [
        ("the dye", reading.mark),
        ("the second ink", reading.contour),
        ("the deep ink", deep),
        ("the accent", accent),
        ("the companion", companion),
    ] {
        assert!(
            ratio(colour, reading.ground) >= palette::GRAPHIC_CONTRAST,
            "{label}: {name} ({colour:06x}) on the paper ({:06x}, {:.2})",
            reading.ground,
            ratio(colour, reading.ground)
        );
    }
    assert!(
        ratio(reading.edge, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: the edge on the paper ({:06x} on {:06x}, {:.2})",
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
    assert!(
        luminance(reading.ground) > 0.5,
        "{label}: the pale glass on {:.3} luminance",
        luminance(reading.ground)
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
        deep,
        accent,
        companion,
    ] {
        assert!(spread(colour) <= 1, "{label}: {colour:06x} carries a hue");
    }
}

#[test]
fn float_inks_hold_their_contrast_in_every_mode_on_both_themes() {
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
fn the_production_reading_keeps_float_on_its_pale_glass() {
    let config = crate::config::Config::default();
    let placement = placed(&float_identity("Sidebar rewrite"), Density::Expanded);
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
                "{name} {mode:?}: the production reading is the pale study stock"
            );
            let hue = hue_of(Tint::Theme, &theme);
            assert!(
                ratio(float::deep_ink(reading, mode, hue), reading.ground)
                    >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the deep ink reads on the glass"
            );
            assert!(
                ratio(float::accent_fill(reading, mode, hue), reading.ground)
                    >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the accent reads on the glass"
            );
            assert!(
                ratio(float::companion_fill(reading, mode, hue), reading.ground)
                    >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the companion reads on the glass"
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
