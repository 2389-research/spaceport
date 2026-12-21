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

/// A listed study draws its own pair while an unlisted one draws the theme's,
/// and the global resolves the same way: `ambient_colours = "own"` gives every
/// style its own pair whatever the list says.
#[test]
fn a_listed_study_draws_its_own_while_an_unlisted_one_draws_the_theme() -> anyhow::Result<()> {
    use crate::AmbientColours;
    let listed = Config::parse("[sidebar]\nambient_colour_studies = [\"strata\"]")?;
    let style = &listed.sidebar_style;
    assert_eq!(
        style.ambient_colours_for(Ambient::Strata),
        AmbientColours::Own
    );
    assert_eq!(
        style.ambient_colours_for(Ambient::Fold),
        AmbientColours::Theme
    );
    let own = Config::parse("[sidebar]\nambient_colours = \"own\"")?;
    for style in Ambient::ALL {
        assert_eq!(
            own.sidebar_style.ambient_colours_for(*style),
            AmbientColours::Own,
            "{style:?}"
        );
    }
    let own_and_listed = Config::parse(
        "[sidebar]\nambient_colours = \"own\"\nambient_colour_studies = [\"strata\"]",
    )?;
    for style in Ambient::ALL {
        assert_eq!(
            own_and_listed.sidebar_style.ambient_colours_for(*style),
            AmbientColours::Own,
            "{style:?}"
        );
    }
    Ok(())
}

/// A config that never names `ambient_colour_studies` draws exactly what it
/// drew before: the absent key makes every style the theme's, and with
/// `ambient_colours = "own"` the list stays empty and every style is own.
#[test]
fn a_config_without_the_list_draws_exactly_what_it_drew_before() -> anyhow::Result<()> {
    use crate::AmbientColours;
    for config in [
        Config::default(),
        Config::parse("")?,
        Config::parse(DEFAULT_CONFIG)?,
        Config::parse("[sidebar]\nambient = \"strata\"")?,
    ] {
        assert!(config.sidebar_style.ambient_colour_studies.is_empty());
        for style in Ambient::ALL {
            assert_eq!(
                config.sidebar_style.ambient_colours_for(*style),
                AmbientColours::Theme,
                "{style:?}"
            );
        }
    }
    let own = Config::parse("[sidebar]\nambient_colours = \"own\"")?;
    assert!(own.sidebar_style.ambient_colour_studies.is_empty());
    for style in Ambient::ALL {
        assert_eq!(
            own.sidebar_style.ambient_colours_for(*style),
            AmbientColours::Own,
            "{style:?}"
        );
    }
    Ok(())
}

/// A spelling the loader does not know fails the file with the study it named,
/// and a value that is not a list of names fails it too.
#[test]
fn an_unknown_ambient_colour_study_is_refused() -> anyhow::Result<()> {
    use crate::ambient_colours;
    let Err(error) = Config::parse("[sidebar]\nambient_colour_studies = [\"strata\", \"sparkle\"]")
    else {
        anyhow::bail!("an unknown study was accepted");
    };
    assert!(
        matches!(
            error,
            Error::AmbientColours(ambient_colours::Error::InvalidAmbientColourStudies { ref study })
                if study == "sparkle"
        ),
        "{error:?}"
    );
    for bad in ["\"strata\"", "[\"Strata\"]", "[3]", "true"] {
        let parsed = Config::parse(&format!("[sidebar]\nambient_colour_studies = {bad}"));
        assert!(parsed.is_err(), "{bad} parsed as {parsed:?}");
    }
    let empty = Config::parse("[sidebar]\nambient_colour_studies = []")?;
    assert!(empty.sidebar_style.ambient_colour_studies.is_empty());
    Ok(())
}

/// A spelling written twice is listed once, at its first place, and the list
/// keeps the order the file wrote.
#[test]
fn duplicate_study_spellings_collapse() -> anyhow::Result<()> {
    use crate::{AmbientColourStudies, ambient_colours};
    let config = Config::parse(
        "[sidebar]\nambient_colour_studies = [\"strata\", \"ward\", \"strata\", \"fold\"]",
    )?;
    assert_eq!(
        config.sidebar_style.ambient_colour_studies,
        [Ambient::Strata, Ambient::Ward, Ambient::Fold]
    );
    let parsed =
        AmbientColourStudies::parse(["strata".to_owned(), "ward".to_owned(), "strata".to_owned()])?;
    assert_eq!(parsed.as_spellings(), ["strata", "ward"]);
    assert_eq!(
        parsed.iter().copied().collect::<Vec<_>>(),
        [Ambient::Strata, Ambient::Ward]
    );
    assert!(parsed.contains(Ambient::Strata));
    assert!(!parsed.contains(Ambient::Fold));
    let mut studies = parsed.into_vec();
    ambient_colours::toggle(&mut studies, Ambient::Strata);
    assert_eq!(studies, [Ambient::Ward]);
    ambient_colours::toggle(&mut studies, Ambient::Strata);
    assert_eq!(studies, [Ambient::Ward, Ambient::Strata]);
    Ok(())
}

/// A non-study style is accepted in the list and stays inert: every study the
/// list does not name still draws the theme's pair, and whether a style has a
/// study is the sidebar layer's to say.
#[test]
fn a_style_without_a_study_in_the_list_draws_the_theme_anyway() -> anyhow::Result<()> {
    use crate::AmbientColours;
    let config = Config::parse(
        "[sidebar]\nambient_colour_studies = [\"off\", \"beacon\", \"garden\", \"weather\"]",
    )?;
    let style = &config.sidebar_style;
    assert_eq!(
        style.ambient_colour_studies,
        [
            Ambient::Off,
            Ambient::Beacon,
            Ambient::Garden,
            Ambient::Weather
        ]
    );
    for study in [Ambient::Strata, Ambient::Fold, Ambient::Ward] {
        assert_eq!(
            style.ambient_colours_for(study),
            AmbientColours::Theme,
            "{study:?}"
        );
    }
    Ok(())
}

/// The list survives a write and a reload, and an empty list writes no key at
/// all: the file holds only the table header.
#[test]
fn the_list_survives_save_and_reload() -> anyhow::Result<()> {
    use crate::Preference;
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("local.toml");
    fs::write(&path, "")?;
    Config::save_preference_path(
        Preference::SidebarAmbientColourStudies(vec![Ambient::Strata, Ambient::Ward]),
        &path,
    )?;
    let text = fs::read_to_string(&path)?;
    assert_eq!(
        text,
        "[sidebar]\nambient_colour_studies = [\"strata\", \"ward\"]\n"
    );
    assert_eq!(
        Config::parse(&text)?.sidebar_style.ambient_colour_studies,
        [Ambient::Strata, Ambient::Ward]
    );
    Config::save_preference_path(Preference::SidebarAmbientColourStudies(Vec::new()), &path)?;
    let text = fs::read_to_string(&path)?;
    assert_eq!(text, "[sidebar]\n", "an empty list removes the key");
    assert!(
        Config::parse(&text)?
            .sidebar_style
            .ambient_colour_studies
            .is_empty()
    );
    Ok(())
}

/// Writing another `[sidebar]` key over a file holding the study list leaves
/// the list and its comment exactly as they were: the targeted writer touches
/// only the key it was asked for, keeping toml_edit's decor on the array.
#[test]
fn writing_ambient_colours_keeps_the_study_list_and_its_comment() -> anyhow::Result<()> {
    use crate::{AmbientColours, Preference};
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("local.toml");
    fs::write(
        &path,
        "[sidebar]\nambient_colour_studies = [\"strata\"] # mine\n",
    )?;
    Config::save_preference_path(
        Preference::SidebarAmbientColours(AmbientColours::Theme),
        &path,
    )?;
    let text = fs::read_to_string(&path)?;
    assert_eq!(
        text,
        "[sidebar]\nambient_colour_studies = [\"strata\"] # mine\nambient_colours = \"theme\"\n"
    );
    let config = Config::parse(&text)?;
    assert_eq!(
        config.sidebar_style.ambient_colour_studies,
        [Ambient::Strata],
        "the list still loads with its comment intact"
    );
    assert_eq!(config.sidebar_style.ambient_colours, AmbientColours::Theme);
    Ok(())
}
