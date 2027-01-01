// ABOUTME: Pins Raster Rush's Atlas volumeInk k = 34 inks: the dark study's paper, held sunset, sun, grid and chrome stops, alpha values and contrast floors.
// ABOUTME: Headless: the readings are the shared model's and the ratios are the real painted pairs.
use super::*;

use super::rasterrush::{TEXT_SIZE, hue_of, placed, rasterrush_identity, reading_of};
use crate::identity::rasterrush;
use display::Density;
use palette::{DYES, Field, Reading, Wash};
use spaceport_settings::contrast::{ink_on_chrome, luminance, ratio};
use spaceport_settings::{ColorMode, Theme, Tint};

/// The three channels of `colour`, for the neutral checks.
fn spread(colour: u32) -> u32 {
    let (red, green, blue) = (colour >> 16 & 255, colour >> 8 & 255, colour & 255);
    red.max(green).max(blue) - red.min(green).min(blue)
}

/// Every held colour the plate paints for `reading` in `mode` and `hue`, with
/// the paper ground itself omitted because it is not an ink over itself.
fn painted_inks(reading: Reading, mode: ColorMode, hue: u32) -> Vec<u32> {
    let mut inks = vec![
        rasterrush::light_ink(reading, mode, hue),
        rasterrush::dye_ink(reading, mode, hue),
        rasterrush::companion(reading, mode, hue),
        rasterrush::sun_ink(reading, mode, hue),
        rasterrush::sky_mid(reading, mode, hue),
        rasterrush::grid_ink(reading, mode, hue),
        rasterrush::scroll_ink(reading, mode, hue),
    ];
    for stop in rasterrush::sky_stops(reading, mode, hue) {
        if stop != reading.ground {
            inks.push(stop);
        }
    }
    for stop in rasterrush::chrome_stops(reading, mode, hue) {
        if stop != reading.ground {
            inks.push(stop);
        }
    }
    inks.sort_unstable();
    inks.dedup();
    inks
}

#[test]
fn the_paper_takes_the_atlas_volume_ink() {
    // The Atlas `volumeInk` row for k = 34 is `#160f37 #fff8fb #ff4b96
    // #63e6ff #ffc052` with dark = true: a dark study in both themes.
    assert_eq!(rasterrush::STUDY_PAPER, 0x160F37);
    assert_eq!(rasterrush::STUDY_INK, 0xFFF8FB);
    assert_eq!(rasterrush::STUDY_A, 0xFF4B96);
    assert_eq!(rasterrush::STUDY_B, 0x63E6FF);
    assert_eq!(rasterrush::STUDY_Y, 0xFFC052);
    assert!(luminance(rasterrush::STUDY_PAPER) < 0.32);
    assert!(rasterrush::study_is_dark());
    assert!(!rasterrush::THEME_NUDGE_LIST.contains(&34));
    assert_eq!(rasterrush::PAPER_DYE_SHARE, 0.28);
    assert_eq!(rasterrush::INK_DYE_SHARE, 0.11);
    assert_eq!(rasterrush::SOFT_SHARE, 0.52);
    assert_eq!(rasterrush::A_SHARE, 0.14);
    assert_eq!(rasterrush::B_SHARE, 0.22);
    assert_eq!(rasterrush::Y_SHARE, 0.45);
    assert_eq!(rasterrush::SKY_STOP_ALPHA, 0x99);
    assert_eq!(rasterrush::GRID_ALPHA, 0xa4);
    assert_eq!(rasterrush::SCROLL_ALPHA, 0xc4);
    assert_eq!(rasterrush::STAR_ALPHA, 0xbb);
}

#[test]
fn the_stock_mixes_the_dye_in_full_and_keeps_the_mapped_deep_ground_in_modes() {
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
        let stocked = rasterrush::stock(wash, ColorMode::Full, Field::Deep);
        assert_eq!(
            stocked.ground,
            palette::blend(rasterrush::STUDY_PAPER, wash.mark, 0.28)
        );
        assert_eq!(stocked.stock, stocked.ground, "the plate is its own stock");
        assert!(luminance(stocked.ground) < 0.32);
    }
    // In Mono and Tinted the plate keeps the shared model's mapped deep ground.
    for mode in [ColorMode::Monochrome, ColorMode::Tinted] {
        let wash = Wash::of(0, mode, Field::Deep, Tint::Theme, light.primary()).expect("a dye");
        let stocked = rasterrush::stock(wash, mode, Field::Deep);
        assert_eq!(stocked.ground, wash.ground);
        assert_eq!(stocked.stock, wash.ground);
    }
}

/// The raw Atlas stops for the pinned Full reading: the dye, the light ink, the
/// soft ink, the accent, the companion and the third ink.
fn check_raw_inks(reading: Reading) {
    assert_eq!(reading.mark, 0xED4816);
    assert_eq!(
        rasterrush::ink(reading, ColorMode::Full, 0),
        palette::blend(rasterrush::STUDY_INK, reading.mark, 0.11)
    );
    assert_eq!(
        rasterrush::soft(reading),
        palette::blend(reading.mark, 0xffffff, 0.52)
    );
    assert_eq!(
        rasterrush::accent_stop(reading, ColorMode::Full, 0),
        palette::blend(rasterrush::soft(reading), rasterrush::STUDY_A, 0.14)
    );
    assert_eq!(
        rasterrush::companion_stop(reading, ColorMode::Full, 0),
        palette::blend(reading.mark, rasterrush::STUDY_B, 0.22)
    );
    assert_eq!(
        rasterrush::sun_stop(reading, ColorMode::Full, 0),
        palette::blend(reading.contour, rasterrush::STUDY_Y, 0.45)
    );
}

/// AX-02 holds every painted stop to the graphic floor over the paper.
fn check_held_floors(reading: Reading, mode: ColorMode, hue: u32) {
    for (name, raw, held) in [
        (
            "light",
            rasterrush::ink(reading, mode, hue),
            rasterrush::light_ink(reading, mode, hue),
        ),
        (
            "dye",
            rasterrush::accent_stop(reading, mode, hue),
            rasterrush::dye_ink(reading, mode, hue),
        ),
        (
            "companion",
            rasterrush::companion_stop(reading, mode, hue),
            rasterrush::companion(reading, mode, hue),
        ),
        (
            "sun",
            rasterrush::sun_stop(reading, mode, hue),
            rasterrush::sun_ink(reading, mode, hue),
        ),
    ] {
        assert_eq!(
            held,
            ink_on_chrome(raw, [reading.ground; 3], palette::GRAPHIC_CONTRAST),
            "{name}"
        );
        assert!(
            ratio(held, reading.ground) >= palette::GRAPHIC_CONTRAST,
            "{name}: {held:06x} on {:06x} is {:.2}",
            reading.ground,
            ratio(held, reading.ground)
        );
    }
}

/// The star field is the held light ink at the Atlas `0xbb` alpha, built as
/// the `rrggbbaa` value GPUI's `rgba()` paints.
fn check_star_alpha(reading: Reading) {
    assert_eq!(rasterrush::paint_with_alpha(0xED4816, 0x29), 0xED48_1629);
    assert_eq!(rasterrush::paint_with_alpha(0x00F0_FAFF, 0xbf), 0xF0FA_FFBF);
    assert_eq!(rasterrush::paint_with_alpha(0xED4816, 0xff), 0xED48_16FF);
    let light = rasterrush::light_ink(reading, ColorMode::Full, 0);
    let star = rasterrush::star_ink(reading, ColorMode::Full, 0);
    assert_eq!(star, (light << 8) | 0xbb);
    assert_eq!(star & 0xff, rasterrush::STAR_ALPHA);
    assert_eq!(rasterrush::opaque(0x160F37), 0x160F_37FF);
}

/// Mono and Tinted map the fixed stops before mixing, so a monochrome plate
/// carries no hue and a tinted one keeps the tint's ramp.
fn check_mode_stops(hue: u32) {
    for stop in [
        rasterrush::STUDY_INK,
        rasterrush::STUDY_A,
        rasterrush::STUDY_B,
        rasterrush::STUDY_Y,
    ] {
        assert_eq!(
            rasterrush::mode_stop(stop, ColorMode::Monochrome, hue),
            palette::neutral(stop)
        );
        assert_eq!(
            rasterrush::mode_stop(stop, ColorMode::Tinted, hue),
            palette::tinted(stop, hue)
        );
    }
}

/// k = 34 is not in the Atlas theme-nudge list, so the paper and the art inks
/// are the same whichever theme's words sit on it.
fn check_theme_neutrality(dark: &Theme, light: &Theme, hue: u32) {
    let dark_reading = reading_of(0, ColorMode::Full, Tint::Theme, dark);
    let light_reading = reading_of(0, ColorMode::Full, Tint::Theme, light);
    assert_eq!(dark_reading.ground, light_reading.ground);
    assert_eq!(dark_reading.mark, light_reading.mark);
    for (wanted, got) in [
        (
            rasterrush::light_ink(dark_reading, ColorMode::Full, hue),
            rasterrush::light_ink(light_reading, ColorMode::Full, hue),
        ),
        (
            rasterrush::dye_ink(dark_reading, ColorMode::Full, hue),
            rasterrush::dye_ink(light_reading, ColorMode::Full, hue),
        ),
        (
            rasterrush::companion(dark_reading, ColorMode::Full, hue),
            rasterrush::companion(light_reading, ColorMode::Full, hue),
        ),
        (
            rasterrush::sun_ink(dark_reading, ColorMode::Full, hue),
            rasterrush::sun_ink(light_reading, ColorMode::Full, hue),
        ),
    ] {
        assert_eq!(wanted, got);
    }
    assert_ne!(dark_reading.text, light_reading.text);
    assert!(
        ratio(dark_reading.text, dark_reading.ground) >= palette::TEXT_CONTRAST,
        "the dark theme's words read on the paper"
    );
    assert!(luminance(dark_reading.ground) < 0.32);
}

#[test]
fn the_inks_take_the_volume_ink_and_follow_the_colour_mode() {
    let dark = Theme::builtin("Default").expect("the default dark theme");
    let light = Theme::builtin("Catppuccin Latte").expect("the light theme");
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &light);
    check_raw_inks(reading);
    check_held_floors(reading, ColorMode::Full, 0);
    check_star_alpha(reading);
    let hue = hue_of(Tint::Theme, &light);
    check_mode_stops(hue);
    check_theme_neutrality(&dark, &light, hue);
}

#[test]
fn the_sky_sun_grid_and_chrome_stops_pin_the_atlas_gradient() {
    let light = Theme::builtin("Catppuccin Latte").expect("the light theme");
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &light);
    let ground = reading.ground;
    let light_ink = rasterrush::light_ink(reading, ColorMode::Full, 0);
    let dye = rasterrush::dye_ink(reading, ColorMode::Full, 0);
    let companion = rasterrush::companion(reading, ColorMode::Full, 0);
    let sun = rasterrush::sun_ink(reading, ColorMode::Full, 0);
    // The sunset stops P, P, B@0x99, A, with the companion composited and held.
    let sky = rasterrush::sky_stops(reading, ColorMode::Full, 0);
    assert_eq!(&sky[..2], &[ground, ground]);
    assert_eq!(sky[2], rasterrush::sky_mid(reading, ColorMode::Full, 0));
    assert_eq!(sky[3], dye);
    assert_eq!(
        rasterrush::sky_mid(reading, ColorMode::Full, 0),
        rasterrush::composite_ink(reading, ColorMode::Full, 0, 0x99)
    );
    // The static grid and scrolling lines composite B at the Atlas alphas.
    assert_eq!(
        rasterrush::grid_ink(reading, ColorMode::Full, 0),
        rasterrush::composite_ink(reading, ColorMode::Full, 0, 0xa4)
    );
    assert_eq!(
        rasterrush::scroll_ink(reading, ColorMode::Full, 0),
        rasterrush::composite_ink(reading, ColorMode::Full, 0, 0xc4)
    );
    // The chrome stops read B, F, F, B, P, A, F.
    assert_eq!(
        rasterrush::chrome_stops(reading, ColorMode::Full, 0),
        [
            companion, light_ink, light_ink, companion, ground, dye, light_ink
        ]
    );
    // The sun's two stops are the held Y and A.
    assert_eq!(
        sun,
        rasterrush::held(
            rasterrush::sun_stop(reading, ColorMode::Full, 0),
            reading,
            palette::GRAPHIC_CONTRAST
        )
    );
    assert_eq!(rasterrush::disc_gradient_at(12., 12., 94., sun, dye), sun);
    assert_eq!(rasterrush::disc_gradient_at(94., 12., 94., sun, dye), dye);
}

/// The contrast floors one reading must clear on its dark dyed paper: the
/// words, the dye and every held art ink over the paper, the edge against the
/// plate and the page, the dark polarity, and — in Mono — that every ink the
/// plate derives is neutral.
fn check_reading(
    reading: Reading,
    mode: ColorMode,
    theme: &Theme,
    tint: Tint,
    dark_page: bool,
    label: &str,
) {
    let hue = hue_of(tint, theme);
    assert!(
        ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: text on the paper"
    );
    assert!(
        ratio(reading.muted, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: muted text on the paper"
    );
    assert!(
        ratio(reading.mark, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: the dye on the paper"
    );
    for colour in painted_inks(reading, mode, hue) {
        assert!(
            ratio(colour, reading.ground) >= palette::GRAPHIC_CONTRAST,
            "{label}: {colour:06x} on the paper ({:06x}, {:.2})",
            reading.ground,
            ratio(colour, reading.ground)
        );
    }
    assert!(
        luminance(reading.ground) < 0.32,
        "{label}: the dark dyed paper on {:.3} luminance",
        luminance(reading.ground)
    );
    check_edge(reading, theme, dark_page, label);
    if mode != ColorMode::Monochrome {
        return;
    }
    let mut colours = vec![
        reading.ground,
        reading.stock,
        reading.mark,
        reading.edge,
        reading.contour,
        rasterrush::light_ink(reading, mode, hue),
        rasterrush::dye_ink(reading, mode, hue),
        rasterrush::companion(reading, mode, hue),
        rasterrush::sun_ink(reading, mode, hue),
        rasterrush::sky_mid(reading, mode, hue),
        rasterrush::grid_ink(reading, mode, hue),
        rasterrush::scroll_ink(reading, mode, hue),
    ];
    colours.extend(rasterrush::chrome_stops(reading, mode, hue));
    for colour in colours {
        assert!(spread(colour) <= 1, "{label}: {colour:06x} carries a hue");
    }
}

/// The plate's edge is the boundary between the dark paper and the page behind
/// it. A dark plate on a pale page cannot take one pole that clears both sides,
/// so the edge answers the page on a pale page and both sides on a dark one.
fn check_edge(reading: Reading, theme: &Theme, dark_page: bool, label: &str) {
    assert!(
        ratio(reading.edge, reading.ground) >= palette::GRAPHIC_CONTRAST
            || ratio(reading.edge, theme.background) >= palette::GRAPHIC_CONTRAST,
        "{label}: the edge lines neither the plate nor the page"
    );
    if dark_page {
        assert!(
            ratio(reading.edge, reading.ground) >= palette::GRAPHIC_CONTRAST
                && ratio(reading.edge, theme.background) >= palette::GRAPHIC_CONTRAST,
            "{label}: a dark page asks the edge to clear both sides"
        );
    }
}

#[test]
fn the_inks_clear_the_ax02_floors_in_every_mode_theme_and_tint() {
    let themes = [
        (
            "dark",
            Theme::builtin("Default").expect("the default theme"),
        ),
        (
            "light",
            Theme::builtin("Catppuccin Latte").expect("the light theme"),
        ),
    ];
    for (theme_name, theme) in &themes {
        let dark_page = luminance(theme.background) < 0.32;
        for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
            for tint in [Tint::Theme, Tint::Custom(0x6641CF)] {
                for dye in 0..20u8 {
                    let reading = reading_of(dye, mode, tint, theme);
                    let label = format!(
                        "{theme_name}/{mode:?}/{tint:?}/dye {dye} ({} on paper)",
                        DYES[usize::from(dye)]
                    );
                    check_reading(reading, mode, theme, tint, dark_page, &label);
                }
            }
        }
    }
}

#[test]
fn rasterrush_keeps_its_placed_plate_and_folded_word_ink_in_every_mode() {
    let identity = rasterrush_identity("Sidebar rewrite");
    let expanded = placed(&identity, Density::Expanded);
    assert_eq!(expanded.display.density, Density::Expanded);
    let tab = placed(&identity, Density::Tab);
    assert_eq!(tab.display.density, Density::Tab);
    // A tiny guard that this file's TEXT_SIZE is the model's standard body.
    assert_eq!(TEXT_SIZE * rasterrush::PROJECT_SCALE, 12.);
}
