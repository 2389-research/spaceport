// ABOUTME: Pins Rose Window's inks (PRD §39): the forced deep plate, the dark ink, highlight, companion and hot facets.
// ABOUTME: Headless: the readings are the shared model's and the ratios are the real painted pairs.
use super::*;

use super::rosewindow::{TEXT_SIZE, placed, reading_of, rosewindow_identity, shape};
use crate::identity::rosewindow;
use display::Density;
use fixtures::FIRST;
use palette::Reading;
use spaceport_settings::contrast::{ink_on_chrome, luminance, ratio};
use spaceport_settings::{ColorMode, Theme, Tint};

/// The three channels of `colour`, for the neutral checks.
fn spread(colour: u32) -> u32 {
    let (red, green, blue) = (colour >> 16 & 255, colour >> 8 & 255, colour & 255);
    red.max(green).max(blue) - red.min(green).min(blue)
}

#[test]
fn the_rosewindow_plate_is_forced_deep_in_both_themes() {
    let dark = Theme::builtin("Default").expect("the default dark theme");
    let light = Theme::builtin("Catppuccin Latte").expect("the light theme");
    assert_ne!(crate::caption::dark(&dark), crate::caption::dark(&light));
    // The Atlas `newInk` sets `dark = [7,8,9,13].includes(k) || theme === 1 &&
    // ![6,11,14].includes(k)`. For `k = 13` the first list holds it, so `dark`
    // is true whichever theme is on and the plate keeps the deep field.
    assert!([7u8, 8, 9, 13].contains(&13));
    for theme in [&dark, &light] {
        let reading = reading_of(0, ColorMode::Full, Tint::Theme, theme);
        assert_eq!(reading.mark, 0xED4816, "the fixture 01 dye");
        assert_eq!(reading.ground, palette::blend(0xED4816, 0x000000, 0.74));
        assert_eq!(reading.ground, 0x3E1306);
        assert!(
            luminance(reading.ground) < 0.1,
            "the deep plate on {:.3} luminance",
            luminance(reading.ground)
        );
    }
    // The fixture 01 pigments in Full, on either theme: the dark ink 68% to
    // black, the highlight 77% to white and the companion ink 52% to white.
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &dark);
    assert_eq!(rosewindow::DEEP_SHARE, 0.68);
    assert_eq!(
        rosewindow::deep(reading),
        palette::blend(0xED4816, 0x000000, 0.68)
    );
    assert_eq!(rosewindow::deep(reading), 0x4C1707);
    assert_eq!(rosewindow::LIGHT_SHARE, 0.77);
    assert_eq!(
        rosewindow::light(reading),
        palette::blend(0xED4816, 0xffffff, 0.77)
    );
    assert_eq!(rosewindow::light(reading), 0xFBD5C9);
    assert_eq!(rosewindow::SOFT_SHARE, 0.52);
    assert_eq!(
        rosewindow::soft(reading),
        palette::blend(0xED4816, 0xffffff, 0.52)
    );
    assert_eq!(rosewindow::soft(reading), 0xF6A78F);
    // The hot facet takes the reading's second ink in Full, re-inked against
    // the ground at AX-02's graphic floor; in Mono and Tinted it is the Atlas
    // `mix(a, b, .42)`.
    assert_eq!(
        rosewindow::hot(reading, ColorMode::Full),
        ink_on_chrome(
            reading.contour,
            [reading.ground; 3],
            palette::GRAPHIC_CONTRAST
        )
    );
    assert!(
        ratio(rosewindow::hot(reading, ColorMode::Full), reading.ground)
            >= palette::GRAPHIC_CONTRAST
    );
    assert_eq!(rosewindow::HOT_MIX, 0.42);
    for mode in [ColorMode::Monochrome, ColorMode::Tinted] {
        let reading = reading_of(0, mode, Tint::Theme, &dark);
        assert_eq!(
            rosewindow::hot(reading, mode),
            palette::blend(reading.mark, rosewindow::soft(reading), 0.42)
        );
        assert!(ratio(rosewindow::hot(reading, mode), reading.ground) >= palette::GRAPHIC_CONTRAST);
    }
    // The lead lines are the plate's own ground, opaque.
    assert_eq!(rosewindow::lead(reading), reading.ground);
    assert_eq!(rosewindow::lead(reading) >> 24, 0);
}

/// The words on the plate: the shared text inks clear AX-02's text floor.
fn check_words(reading: Reading, label: &str) {
    assert!(
        ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: text on the plate"
    );
    assert!(
        ratio(reading.muted, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: muted text on the plate"
    );
}

/// Every facet clears the opaque lead lines, which are the plate's ground: the
/// hot main facet, the companion main facet at every sector angle and turn,
/// the dye outer facet and the highlight outer facet.
fn check_facets(reading: Reading, mode: ColorMode, label: &str) {
    let lead = rosewindow::lead(reading);
    let hot = rosewindow::hot(reading, mode);
    let bright = rosewindow::light(reading);
    let companion_ink = rosewindow::soft(reading);
    assert!(
        ratio(hot, lead) >= palette::GRAPHIC_CONTRAST,
        "{label}: the hot facet ({hot:06x}) against the lead ({lead:06x}, {:.2})",
        ratio(hot, lead)
    );
    assert!(
        ratio(reading.mark, lead) >= palette::GRAPHIC_CONTRAST,
        "{label}: the dye facet ({:06x}) against the lead ({:.2})",
        reading.mark,
        ratio(reading.mark, lead)
    );
    assert!(
        ratio(bright, lead) >= palette::GRAPHIC_CONTRAST,
        "{label}: the highlight facet ({bright:06x}) against the lead ({:.2})",
        ratio(bright, lead)
    );
    assert!(
        ratio(companion_ink, lead) >= palette::GRAPHIC_CONTRAST,
        "{label}: the companion ink ({companion_ink:06x}) against the lead ({:.2})",
        ratio(companion_ink, lead)
    );
    for form in 0..5u8 {
        for index in 0..rosewindow::sectors(form) {
            let angle = rosewindow::sector_angle(form, index);
            for elapsed in [0., 0.5, 1.7, 4.1, 10.7] {
                let turn = rosewindow::turn_at(elapsed);
                let fill = rosewindow::companion(reading, turn, angle);
                assert!(
                    ratio(fill, lead) >= palette::GRAPHIC_CONTRAST,
                    "{label}: companion facet form {form} sector {index} at {elapsed} ({fill:06x} on {lead:06x}, {:.2})",
                    ratio(fill, lead)
                );
            }
        }
    }
}

/// The disc, its rim, the spoke star, the boss over the star, its opening and
/// ring, and the folded silhouette and hub: the dark glass is no darker than
/// the ground and under a tenth of the page, and the highlight clears both the
/// ground and the dark ink.
fn check_glass(reading: Reading, label: &str) {
    let dark = rosewindow::deep(reading);
    let bright = rosewindow::light(reading);
    assert!(
        palette::tone(dark) >= palette::tone(reading.ground),
        "{label}: the disc glass is no darker than the plate"
    );
    assert!(
        luminance(dark) < 0.1,
        "{label}: the disc glass on {:.3} luminance",
        luminance(dark)
    );
    assert!(
        ratio(bright, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: the disc rim ({bright:06x}) on the plate ({:.2})",
        ratio(bright, reading.ground)
    );
    assert!(
        ratio(bright, dark) >= palette::GRAPHIC_CONTRAST,
        "{label}: the rim, the spoke star, the opening, the ring and the hub ({bright:06x}) on the dark ink ({dark:06x}, {:.2})",
        ratio(bright, dark)
    );
}

/// The plate's edge. A deep plate on a pale page cannot take one pole that
/// clears both sides (Orrery's exception, as Departures and Waterfall keep it):
/// on a dark page the edge clears both sides, and on a pale page the edge
/// answers the page and the plate's own deep ground carries the boundary with
/// it.
fn check_edge(reading: Reading, theme: &Theme, dark_page: bool, label: &str) {
    if dark_page {
        assert!(
            ratio(reading.edge, reading.ground) >= palette::GRAPHIC_CONTRAST,
            "{label}: the edge ({:06x}) on the plate ({:06x}, {:.2})",
            reading.edge,
            reading.ground,
            ratio(reading.edge, reading.ground)
        );
        assert!(
            ratio(reading.edge, theme.background) >= palette::GRAPHIC_CONTRAST,
            "{label}: the edge ({:06x}) on the dark page ({:06x}, {:.2})",
            reading.edge,
            theme.background,
            ratio(reading.edge, theme.background)
        );
    } else {
        assert!(
            ratio(reading.edge, reading.ground) >= palette::GRAPHIC_CONTRAST
                || ratio(reading.edge, theme.background) >= palette::GRAPHIC_CONTRAST,
            "{label}: the edge ({:06x}) lines neither the plate nor the pale page",
            reading.edge
        );
        assert!(
            ratio(reading.ground, theme.background) >= palette::GRAPHIC_CONTRAST,
            "{label}: the deep ground ({:06x}) on the pale page ({:06x}, {:.2})",
            reading.ground,
            theme.background,
            ratio(reading.ground, theme.background)
        );
    }
}

/// The theme's own text keeps its hue; every ink the dye derives is neutral in
/// Mono.
fn check_neutral(reading: Reading, mode: ColorMode, label: &str) {
    if mode != ColorMode::Monochrome {
        return;
    }
    let angle = rosewindow::sector_angle(4, 0);
    for colour in [
        reading.ground,
        reading.stock,
        reading.mark,
        reading.edge,
        reading.contour,
        rosewindow::deep(reading),
        rosewindow::light(reading),
        rosewindow::soft(reading),
        rosewindow::hot(reading, mode),
        rosewindow::lead(reading),
        rosewindow::companion(reading, 0., angle),
        rosewindow::companion(reading, rosewindow::turn_at(1.7), angle),
    ] {
        assert!(spread(colour) <= 1, "{label}: {colour:06x} carries a hue");
    }
}

/// The contrast floors one reading must clear on its deep plate: the words,
/// the facets and opaque lead lines, the disc, rim, spoke star, boss, opening
/// and ring, the edge, the deep plate's polarity, and — in Mono — that every
/// ink the dye derives is a neutral value.
fn check_reading(reading: Reading, mode: ColorMode, theme: &Theme, dark_page: bool, label: &str) {
    check_words(reading, label);
    check_facets(reading, mode, label);
    check_glass(reading, label);
    check_edge(reading, theme, dark_page, label);
    // The plate is deep in both themes, as the sheet draws it: even the palest
    // dye mixed 74% into black stays under a tenth of the page's white.
    assert!(
        luminance(reading.ground) < 0.1,
        "{label}: the plate on {:.3} luminance",
        luminance(reading.ground)
    );
    check_neutral(reading, mode, label);
}

#[test]
fn rosewindow_inks_hold_their_contrast_in_every_mode_on_both_themes() {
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
            // The extreme white tint collapses the shared model's pale stops to
            // white, so distinct dyes can share a painted colour there; the
            // distinctness proof in `rosewindow_cases.rs` excludes it, and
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
                    check_reading(reading, mode, theme, dark_page, &label);
                }
            }
        }
    }
}

#[test]
fn the_production_reading_keeps_rosewindow_on_the_deep_plate() {
    let config = crate::config::Config::default();
    let placement = placed(&rosewindow_identity("Sidebar rewrite"), Density::Expanded);
    let dye = placement
        .display
        .commit
        .art
        .inputs
        .expect("the fixture holds a dye")
        .dye;
    assert_eq!(dye, 0, "fixture 01 holds dye 0");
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
                "{name} {mode:?}: the production reading keeps the deep field"
            );
            assert!(
                luminance(reading.ground) < 0.1,
                "{name} {mode:?}: the deep plate on {:.3} luminance",
                luminance(reading.ground)
            );
            let hot = rosewindow::hot(reading, mode);
            assert!(
                ratio(hot, rosewindow::lead(reading)) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the hot facet reads against the lead"
            );
            assert!(
                ratio(rosewindow::light(reading), reading.ground) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the highlight reads on the plate"
            );
            assert!(
                ratio(reading.mark, reading.ground) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the dye facet reads on the plate"
            );
            assert!(
                ratio(rosewindow::deep(reading), rosewindow::light(reading))
                    >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the boss reads against the spoke star"
            );
            assert!(
                ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
                "{name} {mode:?}: the words read on the plate"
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

/// One neutral-gray frame at 1×: the sector count, the resting angle, the
/// bounded operation count and the shape digest, after asserting the neutral
/// inks, their floors and the facet bounds inside the disc and left of the
/// text lead.
fn check_neutral_plate(
    fixture: usize,
    treatment: spaceport_settings::Treatment,
    theme: &Theme,
) -> (usize, usize, Vec<u32>, f32) {
    let identity = fixtures::commit(fixture, "Sidebar rewrite", "tinyboi", Some(1), Some("KJ"))
        .at_treatment(treatment);
    let inputs = identity.art.inputs.expect("the fixture holds a slot");
    let sectors = rosewindow::sectors(inputs.form);
    let placed = placed(&identity, Density::Expanded);
    // 1×: the plate is the standard 370 × 111 and the words fit it.
    assert_eq!(placed.rect.width(), rosewindow::EXPANDED.width);
    assert_eq!(placed.rect.height(), rosewindow::EXPANDED.height);
    assert_eq!(placed.mask, rosewindow::art_box(placed.rect));
    // Neutral gray: every ink the dye derives is a neutral value with no hue,
    // and the hot and companion facets still clear the lead.
    let reading = reading_of(inputs.dye, ColorMode::Monochrome, Tint::Theme, theme);
    for colour in [
        reading.ground,
        reading.mark,
        rosewindow::deep(reading),
        rosewindow::light(reading),
        rosewindow::soft(reading),
        rosewindow::hot(reading, ColorMode::Monochrome),
        rosewindow::lead(reading),
    ] {
        assert!(
            spread(colour) <= 1,
            "dye {}: {colour:06x} carries a hue",
            inputs.dye
        );
    }
    for turn in [0., rosewindow::turn_at(0.9)] {
        for index in 0..sectors {
            let angle = rosewindow::sector_angle(inputs.form, index);
            let fill = rosewindow::companion(reading, turn, angle);
            assert!(spread(fill) <= 1, "{fill:06x} carries a hue");
            assert!(
                ratio(fill, rosewindow::lead(reading)) >= palette::GRAPHIC_CONTRAST,
                "sector {index} at {turn}: {fill:06x} on the lead"
            );
        }
    }
    assert!(
        ratio(
            rosewindow::hot(reading, ColorMode::Monochrome),
            rosewindow::lead(reading)
        ) >= palette::GRAPHIC_CONTRAST
    );
    assert!(
        ratio(rosewindow::light(reading), rosewindow::deep(reading)) >= palette::GRAPHIC_CONTRAST
    );
    // Every facet of this form stays inside the 50-unit disc and left of the
    // text lead at 1×.
    let frame = rosewindow::Frame::expanded(placed.mask);
    let centre = frame.point(rosewindow::CENTRE.0, rosewindow::CENTRE.1);
    let facets = (0..sectors).flat_map(|index| {
        (0..2).flat_map(move |half| {
            let main = rosewindow::main_facet(inputs.form, index, half);
            let outer = rosewindow::outer_facet(inputs.form, index, half);
            main.into_iter().chain(outer).collect::<Vec<_>>()
        })
    });
    for (x, y) in facets {
        let (px, py) = frame.point(x, y);
        assert!((px - centre.0).hypot(py - centre.1) <= rosewindow::DISC_RADIUS * frame.ux + 1e-3);
        assert!(
            px <= placed.rect.left + rosewindow::TEXT_LEAD,
            "{px} crosses the lead"
        );
        assert!(py >= placed.rect.top && py <= placed.rect.bottom);
    }
    (
        sectors,
        rosewindow::primitive_count(inputs.form, inputs.cut, Density::Expanded),
        shape(inputs.form, inputs.cut, Density::Expanded),
        rosewindow::sector_angle(inputs.form, 0),
    )
}

#[test]
fn the_eight_and_thirteen_sector_versions_read_in_neutral_gray_at_one_x() {
    // The ticket's verification frame: the eight-sector (F = 1) and
    // thirteen-sector (F = 3) versions in neutral gray at 1× text. Fixture 05
    // is F = 1 (C = 3) and fixture 03 is F = 3 (C = 2).
    let theme = Theme::builtin("Default").expect("the default theme");
    let treatment = spaceport_settings::Treatment::new(rosewindow::TREATMENT).unwrap();
    let eight = check_neutral_plate(FIRST + 4, treatment, &theme);
    let thirteen = check_neutral_plate(FIRST + 2, treatment, &theme);
    assert_eq!(eight.0, 8);
    assert_eq!(thirteen.0, 13);
    assert_ne!(eight.2, thirteen.2, "eight and thirteen sectors differ");
    assert!(
        eight.1 < thirteen.1,
        "the thirteen-sector rosette paints more facets: {} against {}",
        eight.1,
        thirteen.1
    );
    // The eight-sector version (F = 1, turned 0.2) and the thirteen-sector one
    // (F = 3, turned 0.6) start on different angles.
    assert!((eight.3 - 0.2).abs() < 1e-5);
    assert!((thirteen.3 - 0.6).abs() < 1e-5);
    // Both versions stand on the deep plate: the ground is under a tenth of
    // the page's white in neutral gray as in Full colour.
    for fixture in [FIRST + 4, FIRST + 2] {
        let dye = fixtures::FIXTURES[fixture].dye;
        for mode in [ColorMode::Full, ColorMode::Monochrome] {
            let reading = reading_of(dye, mode, Tint::Theme, &theme);
            assert!(
                luminance(reading.ground) < 0.1,
                "fixture {} {mode:?}: {:.3}",
                fixture + 1,
                luminance(reading.ground)
            );
        }
    }
}
