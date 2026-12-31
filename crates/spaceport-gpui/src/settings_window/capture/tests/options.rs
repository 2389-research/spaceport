// ABOUTME: Pins the Settings capture fixture's options and its fail-closed parsing.
// ABOUTME: Pure: no environment, window or display is read.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;

/// Parses the four variables from explicit values, so a test names exactly
/// what a run asked for.
fn parse(
    treatment: Option<&str>,
    theme: Option<&str>,
    theme_name: Option<&str>,
    hold: Option<&str>,
) -> Result<Options> {
    Options::parse(treatment, theme, theme_name, hold)
}

#[test]
fn every_variable_is_named_and_the_hold_defaults() {
    let options = parse(Some("2"), Some("dark"), Some("Default"), None).unwrap();
    assert_eq!(options.treatment, Treatment::new(2).unwrap());
    assert!(!options.light);
    assert_eq!(options.theme, "Default");
    assert_eq!(options.hold, Duration::from_millis(DEFAULT_HOLD_MS));
    let summary = options.summary();
    assert_eq!(summary, "treatment=2 theme=dark size=960x780");
    let identity = options.identity();
    assert!(identity.enabled);
    assert_eq!(identity.treatment, options.treatment);
}

#[test]
fn a_light_theme_names_itself_and_sets_the_mode() {
    let options = parse(
        Some("5"),
        Some("light"),
        Some("Catppuccin Latte"),
        Some("1500"),
    )
    .unwrap();
    assert!(options.light);
    assert_eq!(options.theme, "Catppuccin Latte");
    assert_eq!(options.mode(), "light");
    assert_eq!(options.hold, Duration::from_millis(1500));
    assert_eq!(options.summary(), "treatment=5 theme=light size=960x780");
}

#[test]
fn a_missing_or_empty_variable_is_refused() {
    for (treatment, theme, name) in [
        (None, Some("dark"), Some("Default")),
        (Some("2"), None, Some("Default")),
        (Some("2"), Some("dark"), None),
        (Some("2"), Some("dark"), Some("")),
    ] {
        assert!(
            parse(treatment, theme, name, None).is_err(),
            "{treatment:?} {theme:?} {name:?} was accepted"
        );
    }
}

#[test]
fn a_treatment_must_be_a_drawn_id() {
    for bad in ["0", "76", "255", "x", "", "-1"] {
        assert!(
            parse(Some(bad), Some("dark"), Some("Default"), None).is_err(),
            "{bad:?} was accepted"
        );
    }
    for good in ["1", "2", "3", "4", "5"] {
        assert!(
            parse(Some(good), Some("dark"), Some("Default"), None).is_ok(),
            "{good:?} was refused"
        );
    }
}

#[test]
fn a_treatment_this_build_does_not_draw_is_refused() {
    let undrawn = (Treatment::MIN..=Treatment::MAX)
        .filter_map(Treatment::new)
        .find(|treatment| {
            *treatment != Treatment::CALLSIGN && Style::of(*treatment) == Style::Callsign
        })
        .unwrap();
    assert!(
        parse(
            Some(&undrawn.id().to_string()),
            Some("dark"),
            Some("Default"),
            None
        )
        .is_err(),
        "undrawn treatment {} was accepted",
        undrawn.id()
    );
    let drawn: Vec<String> = (Treatment::MIN..=Treatment::MAX)
        .filter_map(Treatment::new)
        .filter(|treatment| draws(*treatment))
        .map(|treatment| treatment.id().to_string())
        .collect();
    for id in drawn {
        assert!(
            parse(Some(&id), Some("dark"), Some("Default"), None).is_ok(),
            "drawn treatment {id} was refused"
        );
    }
}

#[test]
fn an_unknown_theme_mode_is_refused() {
    for bad in ["darkk", "Light", "", "system"] {
        assert!(
            parse(Some("2"), Some(bad), Some("Default"), None).is_err(),
            "{bad:?} was accepted"
        );
    }
}

#[test]
fn the_hold_is_bounded_and_an_unreadable_one_is_refused() {
    assert_eq!(
        parse(Some("2"), Some("dark"), Some("Default"), Some("60000"))
            .unwrap()
            .hold,
        Duration::from_millis(MAX_HOLD_MS)
    );
    assert_eq!(
        parse(Some("2"), Some("dark"), Some("Default"), Some("0"))
            .unwrap()
            .hold,
        Duration::ZERO
    );
    for bad in [Some("60001"), Some("soon"), Some("-1"), Some("")] {
        assert!(
            parse(Some("2"), Some("dark"), Some("Default"), bad).is_err(),
            "{bad:?} was accepted"
        );
    }
}
