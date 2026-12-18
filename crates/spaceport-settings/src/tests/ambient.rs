use super::*;
use crate::Ambient;

/// Every style with the spelling the file uses for it, in the display order:
/// off, the beacon, the ten Alien Instruments studies, then the sixteen
/// Exo Array studies.
const SPELLINGS: [(&str, Ambient); 28] = [
    ("off", Ambient::Off),
    ("beacon", Ambient::Beacon),
    ("lock", Ambient::Lock),
    ("xenotype", Ambient::Xenotype),
    ("fold", Ambient::Fold),
    ("rosetta", Ambient::Rosetta),
    ("intercept", Ambient::Intercept),
    ("flux", Ambient::Flux),
    ("sideband", Ambient::Sideband),
    ("hypercage", Ambient::Hypercage),
    ("mind", Ambient::Mind),
    ("strata", Ambient::Strata),
    ("wayfinder", Ambient::Wayfinder),
    ("vigil", Ambient::Vigil),
    ("occultation", Ambient::Occultation),
    ("parallax", Ambient::Parallax),
    ("facsimile", Ambient::Facsimile),
    ("splice", Ambient::Splice),
    ("colony", Ambient::Colony),
    ("peristalsis", Ambient::Peristalsis),
    ("switchyard", Ambient::Switchyard),
    ("lexicon", Ambient::Lexicon),
    ("cymatics", Ambient::Cymatics),
    ("hive", Ambient::Hive),
    ("shipwright", Ambient::Shipwright),
    ("bridge", Ambient::Bridge),
    ("knot", Ambient::Knot),
    ("cleavage", Ambient::Cleavage),
];

#[test]
fn ambient_defaults_off_and_parses_every_style() -> anyhow::Result<()> {
    for config in [
        Config::default(),
        Config::parse("")?,
        Config::parse(DEFAULT_CONFIG)?,
        Config::parse("[sidebar]\nsize = 14")?,
    ] {
        assert_eq!(config.sidebar_style.ambient, Ambient::Off);
    }
    for (spelling, style) in SPELLINGS {
        assert_eq!(style.as_str(), spelling);
        assert_eq!(
            Config::parse(&format!("[sidebar]\nambient = \"{}\"", style.as_str()))?
                .sidebar_style
                .ambient,
            style
        );
    }
    Ok(())
}

#[test]
fn malformed_ambient_values_are_refused() -> anyhow::Result<()> {
    for bad in [
        "\"sparkle\"",
        "\"Starfield\"",
        "\"starfield\"",
        "\"warp\"",
        "\"orbit\"",
        "\"Phase Lock\"",
        "\"\"",
        "true",
        "3",
        "[]",
    ] {
        let parsed = Config::parse(&format!("[sidebar]\nambient = {bad}"));
        assert!(parsed.is_err(), "{bad} parsed as {parsed:?}");
    }
    Ok(())
}

#[test]
fn every_style_is_named_by_a_message_in_english() {
    for style in Ambient::ALL {
        let message = style.message();
        assert_eq!(
            message,
            format!("settings-sidebar-ambient-{}", style.as_str()),
            "{style:?}"
        );
        assert_eq!(
            spaceport_i18n::takes(message),
            Some(&[] as &[&str]),
            "{style:?} names no message"
        );
    }
}

#[test]
fn ambient_styles_are_named_in_display_order() {
    assert_eq!(
        Ambient::ALL
            .iter()
            .map(|style| style.as_str())
            .collect::<Vec<_>>(),
        SPELLINGS.map(|(spelling, _)| spelling).to_vec()
    );
    assert_eq!(
        Ambient::ALL.to_vec(),
        SPELLINGS.map(|(_, style)| style).to_vec()
    );
    assert_eq!(Ambient::default(), Ambient::ALL[0]);
}

/// Stepping through the styles visits every one of them in the gallery's
/// order and wraps, so a switcher cannot walk off the end: two steps from
/// `off`, where a fresh config starts, land on the style after the beacon
/// (the third style), not on `off` again.
#[test]
fn cycling_steps_through_every_style_in_display_order_and_wraps() {
    let mut walked = vec![Ambient::default()];
    let mut style = Ambient::default();
    for _ in 1..Ambient::ALL.len() {
        style = style.next();
        walked.push(style);
    }
    assert_eq!(walked, Ambient::ALL.to_vec());
    assert_eq!(
        style.next(),
        Ambient::ALL[0],
        "the last style wraps back to the first"
    );
    assert_eq!(Ambient::Off.next().next(), Ambient::ALL[2]);
}

/// `ambient_colours` spells its two values the way the file does, and a config
/// that never names it draws the theme's inks, as every config did before the
/// key existed.
#[test]
fn ambient_colours_default_to_the_theme_and_parse_its_two_spellings() -> anyhow::Result<()> {
    use crate::AmbientColours;
    for config in [
        Config::default(),
        Config::parse("")?,
        Config::parse(DEFAULT_CONFIG)?,
        Config::parse("[sidebar]\nambient = \"lock\"")?,
    ] {
        assert_eq!(config.sidebar_style.ambient_colours, AmbientColours::Theme);
        assert_eq!(config.sidebar_style.ambient_colours.as_str(), "theme");
    }
    for (spelling, colours) in [
        ("theme", AmbientColours::Theme),
        ("own", AmbientColours::Own),
    ] {
        assert_eq!(colours.as_str(), spelling);
        assert_eq!(
            Config::parse(&format!("[sidebar]\nambient_colours = \"{spelling}\""))?
                .sidebar_style
                .ambient_colours,
            colours
        );
    }
    assert_eq!(AmbientColours::default(), AmbientColours::Theme);
    Ok(())
}

#[test]
fn malformed_ambient_colours_are_refused() -> anyhow::Result<()> {
    for bad in [
        "\"art\"",
        "\"instrument\"",
        "\"Theme\"",
        "\"Own\"",
        "\"\"",
        "true",
        "1",
        "[]",
    ] {
        let parsed = Config::parse(&format!("[sidebar]\nambient_colours = {bad}"));
        assert!(parsed.is_err(), "{bad} parsed as {parsed:?}");
    }
    Ok(())
}
