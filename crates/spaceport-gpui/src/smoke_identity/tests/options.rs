// ABOUTME: Pins the native identity capture fixture's options and fail-closed parsing.
// ABOUTME: Pure: no environment, window or display is read.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;

/// Parses the seven variables from explicit values, so a test names exactly
/// what a run asked for.
fn parse(
    treatment: Option<&str>,
    density: Option<&str>,
    color: Option<&str>,
    motion: Option<&str>,
    theme: Option<&str>,
    hold: Option<&str>,
    size: Option<&str>,
) -> Result<Options> {
    Options::parse(treatment, density, color, motion, theme, hold, size)
}

#[test]
fn the_defaults_are_callsign_expanded_full_still_dark_and_the_default_window() {
    let options = parse(None, None, None, None, None, None, None).unwrap();
    assert_eq!(options.treatment, Treatment::CALLSIGN);
    assert_eq!(options.density, StartingSize::Expanded);
    assert_eq!(options.color, ColorMode::Full);
    assert_eq!(options.motion, Motion::Still);
    assert!(!options.light);
    assert_eq!(options.hold, Duration::from_millis(DEFAULT_HOLD_MS));
    assert_eq!((options.width, options.height), (DEFAULT_WIDTH, DEFAULT_HEIGHT));
    assert_eq!(
        (
            options.density_name(),
            options.color_name(),
            options.motion_name(),
            options.theme_name()
        ),
        ("expanded", "full", "still", "dark")
    );
}

#[test]
fn every_drawn_name_maps_to_its_setting() {
    let options = parse(
        Some("4"),
        Some("tab"),
        Some("mono"),
        Some("system"),
        Some("light"),
        Some("1500"),
        Some("1100x720"),
    )
    .unwrap();
    assert_eq!(options.treatment, Treatment::new(4).unwrap());
    assert_eq!(options.density, StartingSize::Tab);
    assert_eq!(options.color, ColorMode::Monochrome);
    assert_eq!(options.motion, Motion::System);
    assert!(options.light);
    assert_eq!(options.hold, Duration::from_millis(1500));
    assert_eq!((options.width, options.height), (1100., 720.));
    assert_eq!(
        (
            options.density_name(),
            options.color_name(),
            options.motion_name(),
            options.theme_name()
        ),
        ("tab", "mono", "system", "light")
    );
    let tinted = parse(None, Some("expanded"), Some("tinted"), None, None, None, None).unwrap();
    assert_eq!(tinted.color, ColorMode::Tinted);
    assert_eq!(tinted.color_name(), "tinted");
}

#[test]
fn a_treatment_must_be_a_drawn_id() {
    for bad in ["0", "76", "255", "x", ""] {
        assert!(
            parse(Some(bad), None, None, None, None, None, None).is_err(),
            "{bad:?} was accepted"
        );
    }
    for good in ["1", "4", "75"] {
        assert!(parse(Some(good), None, None, None, None, None, None).is_ok());
    }
}

#[test]
fn an_unknown_density_colour_motion_or_theme_name_is_refused() {
    assert!(parse(None, Some("wide"), None, None, None, None, None).is_err());
    assert!(parse(None, Some("Expanded"), None, None, None, None, None).is_err());
    assert!(parse(None, None, Some("monochrome"), None, None, None, None).is_err());
    assert!(parse(None, None, None, Some("slow"), None, None, None).is_err());
    assert!(parse(None, None, None, None, Some("darkk"), None, None).is_err());
}

#[test]
fn the_hold_is_bounded_and_an_unreadable_one_is_refused() {
    assert_eq!(
        parse(None, None, None, None, None, Some("60001"), None)
            .unwrap()
            .hold,
        Duration::from_millis(MAX_HOLD_MS)
    );
    assert_eq!(
        parse(None, None, None, None, None, Some("0"), None)
            .unwrap()
            .hold,
        Duration::ZERO
    );
    assert!(parse(None, None, None, None, None, Some("soon"), None).is_err());
    assert!(parse(None, None, None, None, None, Some("-1"), None).is_err());
}

#[test]
fn the_size_is_width_x_height_inside_the_bands() {
    for (value, expected) in [("1100x720", (1100., 720.)), ("320x4096", (320., 4096.))] {
        let options = parse(None, None, None, None, None, None, Some(value)).unwrap();
        assert_eq!((options.width, options.height), expected, "{value}");
    }
    for bad in [
        "1100", "1100x", "x720", "0.5x720", "1100x4097", "319x720", "axb", "nanx720", "infx720",
    ] {
        assert!(
            parse(None, None, None, None, None, None, Some(bad)).is_err(),
            "{bad:?} was accepted"
        );
    }
}
