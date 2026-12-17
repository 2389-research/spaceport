use super::*;
use crate::Ambient;

/// Every style with the spelling the file uses for it, in the order the
/// settings window shows them: off, the four scenes the sidebar has always
/// drawn, the alien instruments, then the Exo Array.
const SPELLINGS: [(&str, Ambient); 30] = [
    ("off", Ambient::Off),
    ("starfield", Ambient::Starfield),
    ("warp", Ambient::Warp),
    ("orbit", Ambient::Orbit),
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
fn ambient_styles_are_named_in_the_order_settings_shows_them() {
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
