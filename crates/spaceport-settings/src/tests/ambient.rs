use super::*;
use crate::Ambient;

/// Every style with the spelling the file uses for it, in the display order:
/// off, the fleet's three scenes, the ten Alien Instruments studies, the sixteen
/// Exo Array studies, the seven Duty Cycle ones, the twenty Far Reach ones, the
/// Night Shift's ten, then the Nearfield's ten.
const SPELLINGS: [(&str, Ambient); 77] = [
    ("off", Ambient::Off),
    ("beacon", Ambient::Beacon),
    ("garden", Ambient::Garden),
    ("weather", Ambient::Weather),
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
    ("branchia", Ambient::Branchia),
    ("detent", Ambient::Detent),
    ("caduceus", Ambient::Caduceus),
    ("sounding", Ambient::Sounding),
    ("selvage", Ambient::Selvage),
    ("umbra", Ambient::Umbra),
    ("assay", Ambient::Assay),
    ("pelagia", Ambient::Pelagia),
    ("tempest", Ambient::Tempest),
    ("snowpack", Ambient::Snowpack),
    ("roost", Ambient::Roost),
    ("fenlight", Ambient::Fenlight),
    ("hotwork", Ambient::Hotwork),
    ("brocade", Ambient::Brocade),
    ("grist", Ambient::Grist),
    ("rinse", Ambient::Rinse),
    ("resonance", Ambient::Resonance),
    ("carillon", Ambient::Carillon),
    ("stacks", Ambient::Stacks),
    ("bunting", Ambient::Bunting),
    ("stillwater", Ambient::Stillwater),
    ("concourse", Ambient::Concourse),
    ("regatta", Ambient::Regatta),
    ("buoyancy", Ambient::Buoyancy),
    ("seine", Ambient::Seine),
    ("auger", Ambient::Auger),
    ("pennon", Ambient::Pennon),
    ("rainfall", Ambient::Rainfall),
    ("nightline", Ambient::Nightline),
    ("shoal", Ambient::Shoal),
    ("dunnage", Ambient::Dunnage),
    ("landfall", Ambient::Landfall),
    ("muster", Ambient::Muster),
    ("brood", Ambient::Brood),
    ("dispatch", Ambient::Dispatch),
    ("orchard", Ambient::Orchard),
    ("galley", Ambient::Galley),
    ("keel", Ambient::Keel),
    ("sounder", Ambient::Sounder),
    ("cantor", Ambient::Cantor),
    ("flashover", Ambient::Flashover),
    ("transfer", Ambient::Transfer),
    ("chit", Ambient::Chit),
    ("pinion", Ambient::Pinion),
    ("caldera", Ambient::Caldera),
    ("cascade", Ambient::Cascade),
    ("ward", Ambient::Ward),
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
        "\"Branchia\"",
        "\"branchiae\"",
        "\"gill\"",
        "\"Rainfall\"",
        "\"night shift\"",
        "\"night-shift\"",
        "\"galley_\"",
        "\"Keel\"",
        "\"nearfield\"",
        "\"sounder \"",
        "\"cantors\"",
        "\"flash-over\"",
        "\"wards\"",
        "\"Pelagia\"",
        "\"pelagiae\"",
        "\"hot-work\"",
        "\"jellyfish\"",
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

/// Stepping a style lands on the next one in [`Ambient::ALL`], and the last
/// wraps back to off, so `cycle_ambient_style` walks the whole list.
#[test]
fn every_style_steps_to_the_next_and_the_last_wraps_to_off() {
    for pair in Ambient::ALL.windows(2) {
        assert_eq!(pair[0].next(), pair[1], "{pair:?} does not step on");
    }
    let last = Ambient::ALL.last().copied().unwrap_or_default();
    assert_eq!(last.next(), Ambient::ALL[0], "the last style wraps");
    assert_eq!(Ambient::Off.next(), Ambient::ALL[1]);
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

/// `ambient_ornaments` spells its two values the way the file does, and a
/// config that never names it draws every part of a scene, as every config did
/// before the key existed.
#[test]
fn ambient_ornaments_default_to_all_and_parse_its_two_spellings() -> anyhow::Result<()> {
    use crate::AmbientOrnaments;
    for config in [
        Config::default(),
        Config::parse("")?,
        Config::parse(DEFAULT_CONFIG)?,
        Config::parse("[sidebar]\nambient = \"lock\"")?,
    ] {
        assert_eq!(
            config.sidebar_style.ambient_ornaments,
            AmbientOrnaments::All
        );
        assert_eq!(config.sidebar_style.ambient_ornaments.as_str(), "all");
    }
    for (spelling, ornaments) in [
        ("all", AmbientOrnaments::All),
        ("none", AmbientOrnaments::None),
    ] {
        assert_eq!(ornaments.as_str(), spelling);
        assert_eq!(
            Config::parse(&format!("[sidebar]\nambient_ornaments = \"{spelling}\""))?
                .sidebar_style
                .ambient_ornaments,
            ornaments
        );
    }
    assert_eq!(AmbientOrnaments::default(), AmbientOrnaments::All);
    Ok(())
}

#[test]
fn malformed_ambient_ornaments_are_refused() -> anyhow::Result<()> {
    for bad in [
        "\"every\"",
        "\"figures\"",
        "\"All\"",
        "\"None\"",
        "\"\"",
        "true",
        "0",
        "[]",
    ] {
        let parsed = Config::parse(&format!("[sidebar]\nambient_ornaments = {bad}"));
        assert!(parsed.is_err(), "{bad} parsed as {parsed:?}");
    }
    Ok(())
}
