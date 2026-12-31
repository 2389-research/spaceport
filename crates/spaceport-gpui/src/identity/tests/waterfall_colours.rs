// ABOUTME: Pins Waterfall's inks (PRD §35): the dye-to-soft ramp, the pale playhead, the meter marks and every mode's contrast.
// ABOUTME: Headless: the readings are the shared model's and the ratios are the real painted pairs.
use super::*;

use super::waterfall::{TEXT_SIZE, placed, reading_of, waterfall_identity};
use crate::identity::waterfall;
use display::Density;
use palette::Reading;
use spaceport_settings::contrast::{luminance, ratio};
use spaceport_settings::{ColorMode, Theme, Tint};

/// The three channels of `colour`, for the neutral checks.
fn spread(colour: u32) -> u32 {
    let (red, green, blue) = (colour >> 16 & 255, colour >> 8 & 255, colour & 255);
    red.max(green).max(blue) - red.min(green).min(blue)
}

/// The dim meter marks composited over the board: the dye at the Atlas's 44%
/// alpha, as the plate paints them.
fn dim_meter(reading: Reading) -> u32 {
    palette::blend(
        reading.ground,
        reading.mark,
        waterfall::METER_ALPHA as f32 / 255.,
    )
}

#[test]
fn the_ramp_climbs_from_the_dye_to_the_soft_ink_and_the_playhead_is_white() {
    let theme = Theme::builtin("Default").expect("the default theme");
    let reading = reading_of(0, ColorMode::Full, Tint::Theme, &theme);
    // The soft ink is the Atlas's `p.b`: the reading's dye mixed 52% to white.
    assert_eq!(waterfall::SOFT_SHARE, 0.52);
    assert_eq!(
        waterfall::soft(reading),
        palette::blend(reading.mark, 0xffffff, 0.52)
    );
    assert_eq!(waterfall::soft(reading), 0xF6A78F);
    assert_eq!(reading.mark, 0xED4816);
    assert_eq!(reading.ground, 0x3E1306);
    // The pale ink is the soft ink mixed 87% to white: the plate's white
    // playhead and the folded tab's columns.
    assert_eq!(waterfall::PALE_SHARE, 0.87);
    assert_eq!(
        waterfall::pale(reading),
        palette::blend(waterfall::soft(reading), 0xffffff, 0.87)
    );
    assert_eq!(waterfall::pale(reading), 0xFEF4F0);
    assert!(luminance(waterfall::pale(reading)) > 0.85);
    // Segment j is the dye mixed j/10 of the way toward the soft ink, so the
    // first segment is the dye itself and the tenth is 90% of the way up.
    assert_eq!(waterfall::step_ink(0, reading), reading.mark);
    assert_eq!(waterfall::step_ink(0, reading), 0xED4816);
    assert_eq!(waterfall::step_ink(9, reading), 0xF59E83);
    assert_eq!(
        waterfall::step_ink(9, reading),
        palette::blend(reading.mark, waterfall::soft(reading), 0.9)
    );
    let steps: Vec<u32> = (0..waterfall::SEGMENTS)
        .map(|step| waterfall::step_ink(step, reading))
        .collect();
    for pair in steps.windows(2) {
        assert!(
            luminance(pair[1]) > luminance(pair[0]),
            "{:06x} does not climb to {:06x}",
            pair[0],
            pair[1]
        );
    }
    // The whole ramp clears the graphic floor over the board, and so does the
    // soft ink the lit meter mark takes.
    for (step, &colour) in steps.iter().enumerate() {
        assert!(
            ratio(colour, reading.ground) >= palette::GRAPHIC_CONTRAST,
            "step {step}: {:.2}:1",
            ratio(colour, reading.ground)
        );
    }
    assert!(ratio(waterfall::soft(reading), reading.ground) >= 3.);
    // The playhead reads as white against the board and stands clearly off the
    // brightest segment it covers, so the moving light is not just decoration.
    assert!(ratio(waterfall::pale(reading), reading.ground) > 10.);
    assert!(ratio(waterfall::pale(reading), steps[9]) >= 1.4);
    assert!(luminance(waterfall::pale(reading)) - luminance(steps[9]) >= 0.3);
    // The dim meter marks are decoration at the Atlas's 44% alpha; they are
    // still brighter than the board they sit on.
    assert_eq!(waterfall::METER_ALPHA, 0x70);
    let dim = dim_meter(reading);
    assert!(luminance(dim) > luminance(reading.ground));
    assert!(ratio(dim, reading.ground) > 1.2);
}

/// The contrast floors one reading must clear on its board: the words, every
/// ramp step, the pale playhead and the folded tab's columns, the lit and dim
/// meters, the edge, and — in Mono — that every ink the dye derives is a
/// neutral value.
fn check_reading(reading: Reading, mode: ColorMode, theme: &Theme, dark_page: bool, label: &str) {
    let soft = waterfall::soft(reading);
    let pale = waterfall::pale(reading);
    let steps: Vec<u32> = (0..waterfall::SEGMENTS)
        .map(|step| waterfall::step_ink(step, reading))
        .collect();
    assert!(
        ratio(reading.text, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: text on the plate"
    );
    assert!(
        ratio(reading.muted, reading.ground) >= palette::TEXT_CONTRAST,
        "{label}: muted text on the plate"
    );
    for (step, &colour) in steps.iter().enumerate() {
        assert!(
            ratio(colour, reading.ground) >= palette::GRAPHIC_CONTRAST,
            "{label}: ramp step {step} ({colour:06x} on {:06x}, {:.2})",
            reading.ground,
            ratio(colour, reading.ground)
        );
    }
    // The ramp climbs: every step is at least as bright as the one below and
    // the playhead is at least as pale as the top segment. (An extreme tint can
    // collapse the shared model's dye to white, where the ramp and the playhead
    // are one pale ink; the floors above still hold.)
    for pair in steps.windows(2) {
        assert!(
            luminance(pair[1]) >= luminance(pair[0]) - 1e-6,
            "{label}: the ramp falls from {:06x} to {:06x}",
            pair[0],
            pair[1]
        );
    }
    assert!(
        luminance(pale) >= luminance(steps[9]) - 1e-6,
        "{label}: the playhead is darker than the ramp's top segment"
    );
    assert!(
        ratio(pale, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: the playhead ({pale:06x} on {:06x}, {:.2})",
        reading.ground,
        ratio(pale, reading.ground)
    );
    // The lit meter mark takes the soft ink and clears the floor; the dim marks
    // are decoration, and still lift off the board.
    assert!(
        ratio(soft, reading.ground) >= palette::GRAPHIC_CONTRAST,
        "{label}: the lit meter mark ({soft:06x} on {:06x}, {:.2})",
        reading.ground,
        ratio(soft, reading.ground)
    );
    assert!(
        luminance(dim_meter(reading)) > luminance(reading.ground),
        "{label}: the dim meter marks vanish into the board"
    );
    // The plate is dark in both themes: even the palest dye mixed 74% into
    // black stays under a tenth of the page's white.
    assert!(
        luminance(reading.ground) < 0.1,
        "{label}: the plate on {:.3} luminance",
        luminance(reading.ground)
    );
    // The plate's edge is the boundary between the dark plate and the page
    // behind it. A dark plate on a pale page cannot take one pole that clears
    // both sides (Orrery's exception), so the edge answers the page on a pale
    // page and both sides on a dark one.
    assert!(
        ratio(reading.edge, reading.ground) >= palette::GRAPHIC_CONTRAST
            || ratio(reading.edge, theme.background) >= palette::GRAPHIC_CONTRAST,
        "{label}: the edge lines neither the plate nor the page"
    );
    if dark_page {
        assert!(
            ratio(reading.edge, reading.ground) >= palette::GRAPHIC_CONTRAST,
            "{label}: the edge on the plate's ground"
        );
        assert!(
            ratio(reading.edge, theme.background) >= palette::GRAPHIC_CONTRAST,
            "{label}: the edge on the page ({:06x} on {:06x}, {:.2})",
            reading.edge,
            theme.background,
            ratio(reading.edge, theme.background)
        );
    } else {
        // The plate itself carries the boundary with a pale page: its fill
        // clears the page at the graphic floor.
        assert!(
            ratio(reading.ground, theme.background) >= palette::GRAPHIC_CONTRAST
                || ratio(reading.edge, theme.background) >= palette::GRAPHIC_CONTRAST,
            "{label}: nothing separates the plate from a pale page"
        );
    }
    if mode != ColorMode::Monochrome {
        return;
    }
    // The theme's own text keeps its hue; every ink the dye derives is neutral.
    let mut colours = vec![
        reading.ground,
        reading.stock,
        reading.mark,
        soft,
        pale,
        reading.edge,
        dim_meter(reading),
    ];
    colours.extend(steps);
    for colour in colours {
        assert!(spread(colour) <= 1, "{label}: {colour:06x} carries a hue");
    }
}

#[test]
fn waterfall_inks_hold_their_contrast_in_every_mode_on_both_themes() {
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
fn the_dye_to_soft_ramp_and_the_playhead_stay_distinct_in_every_mode() {
    // Outside the extreme white tint, where the shared model collapses a pale
    // dye to white, the ramp strictly climbs and the white playhead stands
    // clearly off the top segment it covers: the display reads with the
    // playhead removed and the moving light still stands out on it.
    let themes = [
        Theme::builtin("Default").expect("the default theme"),
        Theme::builtin("Catppuccin Latte").expect("a light built-in theme"),
    ];
    for theme in &themes {
        for mode in [ColorMode::Full, ColorMode::Monochrome, ColorMode::Tinted] {
            for dye in 0..20u8 {
                let reading = reading_of(dye, mode, Tint::Theme, theme);
                let steps: Vec<u32> = (0..waterfall::SEGMENTS)
                    .map(|step| waterfall::step_ink(step, reading))
                    .collect();
                let label = format!("{mode:?} dye {dye}");
                for pair in steps.windows(2) {
                    assert!(
                        luminance(pair[1]) > luminance(pair[0]),
                        "{label}: {:06x} does not climb to {:06x}",
                        pair[0],
                        pair[1]
                    );
                }
                let pale = waterfall::pale(reading);
                assert!(
                    ratio(pale, steps[9]) >= 1.3,
                    "{label}: the playhead {pale:06x} blends into {:06x} ({:.2})",
                    steps[9],
                    ratio(pale, steps[9])
                );
                assert!(
                    luminance(pale) - luminance(steps[9]) >= 0.2,
                    "{label}: the playhead is too close to the top step"
                );
                // The folded tab's pale columns clear the graphic floor at full
                // alpha, so the tab reads in every mode.
                assert!(
                    ratio(pale, reading.ground) >= palette::GRAPHIC_CONTRAST,
                    "{label}: the folded tab's columns on the board"
                );
            }
        }
    }
}

#[test]
fn the_production_reading_keeps_waterfall_on_the_dark_plate() {
    let config = crate::config::Config::default();
    let placement = placed(&waterfall_identity("Sidebar rewrite"), Density::Expanded);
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
                ratio(waterfall::step_ink(0, reading), reading.ground) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the ramp's first segment reads on the plate"
            );
            assert!(
                ratio(waterfall::pale(reading), reading.ground) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the playhead reads on the plate"
            );
            assert!(
                ratio(waterfall::soft(reading), reading.ground) >= palette::GRAPHIC_CONTRAST,
                "{name} {mode:?}: the lit meter mark reads on the plate"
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
