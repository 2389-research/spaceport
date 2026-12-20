use super::*;
use crate::edit::spelled;
use crate::{ColorMode, Motion, SessionIdentity, StartingSize, Tint, Treatment};

/// The `[session_identity]` table as a valid non-default row, with `key` set
/// to `value`. Every other key keeps a value that is not its default, so a
/// fallback under test cannot hide behind a default that also reads back.
fn table(key: &str, value: &str) -> String {
    [
        ("color_mode", "\"tinted\""),
        ("enabled", "true"),
        ("motion", "\"still\""),
        ("starting_size", "\"tab\""),
        ("tint", "\"#ed4816\""),
        ("treatment", "12"),
    ]
    .into_iter()
    .filter(|(name, _)| *name != key)
    .chain(std::iter::once((key, value)))
    .fold("[session_identity]\n".to_owned(), |text, (name, value)| {
        format!("{text}{name} = {value}\n")
    })
}

#[test]
fn every_key_round_trips_through_the_managed_path() -> anyhow::Result<()> {
    let temp = TempDirectory::new()?;
    let local = temp.0.join("config-gpui.local.toml");
    let daemon = temp.0.join("absent.toml");
    fs::write(&local, "")?;
    let shown = SessionIdentity {
        color_mode: ColorMode::Tinted,
        enabled: true,
        motion: Motion::Still,
        starting_size: StartingSize::Tab,
        tint: Tint::Custom(0xed4816),
        treatment: Treatment::new(12).context("a treatment ID")?,
    };
    for (key, value) in [
        ("session_identity.enabled", toml_edit::Value::from(true)),
        ("session_identity.treatment", toml_edit::Value::from(12i64)),
        (
            "session_identity.starting_size",
            spelled(shown.starting_size)?,
        ),
        ("session_identity.color_mode", spelled(shown.color_mode)?),
        ("session_identity.tint", spelled(shown.tint)?),
        ("session_identity.motion", spelled(shown.motion)?),
    ] {
        assert!(
            Config::edit_key_at(&local, &daemon, key, Some(value))?,
            "{key}"
        );
    }
    let text = fs::read_to_string(&local)?;
    assert_eq!(Config::parse(&text)?.session_identity, shown);
    assert_eq!(Config::parse(&text)?.unknown_keys, Vec::<String>::new());
    // The writer spells the custom tint as the reader reads it back.
    assert!(text.contains("tint = \"#ed4816\""), "{text}");
    Ok(())
}

#[test]
fn a_config_without_the_table_shows_no_identity() -> anyhow::Result<()> {
    for config in [
        Config::default(),
        Config::parse("")?,
        Config::parse(DEFAULT_CONFIG)?,
        Config::parse("[session_identity]")?,
    ] {
        assert_eq!(config.session_identity, SessionIdentity::default());
        assert!(!config.session_identity.enabled);
        assert_eq!(config.session_identity.treatment, Treatment::CALLSIGN);
        assert_eq!(config.session_identity.treatment.id(), 1);
        assert_eq!(
            config.session_identity.starting_size,
            StartingSize::Expanded
        );
        assert_eq!(config.session_identity.color_mode, ColorMode::Full);
        assert_eq!(config.session_identity.tint, Tint::Theme);
        assert_eq!(config.session_identity.motion, Motion::System);
    }
    // The managed defaults document the table without turning anything on.
    assert!(DEFAULT_CONFIG.contains("# [session_identity]"));
    assert!(DEFAULT_CONFIG.contains("# enabled = false"));
    Ok(())
}

#[test]
fn a_malformed_tint_is_refused_and_the_accent_stands_in() -> anyhow::Result<()> {
    for value in [
        "\"teal\"",
        "\"#12345\"",
        "\"2a3350\"",
        "\"\"",
        "\"Theme\"",
        "3",
    ] {
        let config = Config::parse(&table("tint", value))?;
        assert_eq!(config.session_identity.tint, Tint::Theme, "{value}");
        // The rest of the table still reads.
        assert!(config.session_identity.enabled, "{value}");
        assert_eq!(config.session_identity.treatment.id(), 12, "{value}");
        assert_eq!(
            config.session_identity.starting_size,
            StartingSize::Tab,
            "{value}"
        );
        assert_eq!(
            config.session_identity.color_mode,
            ColorMode::Tinted,
            "{value}"
        );
        assert_eq!(config.session_identity.motion, Motion::Still, "{value}");
        assert_eq!(config.unknown_keys, Vec::<String>::new(), "{value}");
    }
    for (value, tint) in [
        ("\"theme\"", Tint::Theme),
        ("\"#ed4816\"", Tint::Custom(0xed4816)),
        ("\"#ABC\"", Tint::Custom(0xaabbcc)),
    ] {
        assert_eq!(
            Config::parse(&table("tint", value))?.session_identity.tint,
            tint,
            "{value}"
        );
    }
    Ok(())
}

#[test]
fn an_unknown_key_survives_a_load_and_save() -> anyhow::Result<()> {
    let temp = TempDirectory::new()?;
    let local = temp.0.join("config-gpui.local.toml");
    let daemon = temp.0.join("absent.toml");
    fs::write(
        &local,
        "[session_identity]\nenabled = false\nfuture_key = \"keep\"\n",
    )?;
    let config = Config::parse(&fs::read_to_string(&local)?)?;
    assert_eq!(config.unknown_keys, ["session_identity.future_key"]);
    assert!(Config::edit_key_at(
        &local,
        &daemon,
        "theme",
        Some(parse_value("\"Nord\""))
    )?);
    let text = fs::read_to_string(&local)?;
    assert!(text.contains("future_key = \"keep\""), "{text}");
    assert!(text.contains("theme = \"Nord\""), "{text}");
    let config = Config::parse(&text)?;
    assert!(!config.session_identity.enabled);
    assert_eq!(config.theme, "Nord");
    Ok(())
}

#[test]
fn a_treatment_outside_the_ids_shows_callsign() -> anyhow::Result<()> {
    for value in ["0", "76", "300", "-1", "1.5", "\"callsign\"", "true"] {
        assert_eq!(
            Config::parse(&table("treatment", value))?
                .session_identity
                .treatment,
            Treatment::CALLSIGN,
            "{value}"
        );
    }
    for id in [1, 2, 37, 75] {
        let config = Config::parse(&table("treatment", &id.to_string()))?;
        assert_eq!(config.session_identity.treatment.id(), id, "{id}");
    }
    assert_eq!(Treatment::MIN, 1);
    assert_eq!(Treatment::MAX, 75);
    assert_eq!(Treatment::new(0), None);
    assert_eq!(Treatment::new(76), None);
    assert_eq!(Treatment::default(), Treatment::CALLSIGN);
    Ok(())
}

#[test]
fn a_spelling_outside_its_set_shows_the_documented_default() -> anyhow::Result<()> {
    for value in ["\"folded\"", "\"Expanded\"", "\"EXPANDED\"", "\"\"", "1"] {
        assert_eq!(
            Config::parse(&table("starting_size", value))?
                .session_identity
                .starting_size,
            StartingSize::Expanded,
            "{value}"
        );
    }
    for value in ["\"duotone\"", "\"mono\"", "\"Full\"", "\"\"", "true"] {
        assert_eq!(
            Config::parse(&table("color_mode", value))?
                .session_identity
                .color_mode,
            ColorMode::Full,
            "{value}"
        );
    }
    for value in ["\"animate\"", "\"System\"", "\"\"", "0"] {
        assert_eq!(
            Config::parse(&table("motion", value))?
                .session_identity
                .motion,
            Motion::System,
            "{value}"
        );
    }
    // Every documented spelling reads as the value it names.
    for (value, read) in [
        ("\"expanded\"", StartingSize::Expanded),
        ("\"tab\"", StartingSize::Tab),
    ] {
        assert_eq!(
            Config::parse(&table("starting_size", value))?
                .session_identity
                .starting_size,
            read,
            "{value}"
        );
    }
    for (value, read) in [
        ("\"full\"", ColorMode::Full),
        ("\"monochrome\"", ColorMode::Monochrome),
        ("\"tinted\"", ColorMode::Tinted),
    ] {
        assert_eq!(
            Config::parse(&table("color_mode", value))?
                .session_identity
                .color_mode,
            read,
            "{value}"
        );
    }
    for (value, read) in [("\"system\"", Motion::System), ("\"still\"", Motion::Still)] {
        assert_eq!(
            Config::parse(&table("motion", value))?
                .session_identity
                .motion,
            read,
            "{value}"
        );
    }
    Ok(())
}

#[test]
fn unrelated_tables_are_unchanged_after_a_save() -> anyhow::Result<()> {
    let temp = TempDirectory::new()?;
    let local = temp.0.join("config-gpui.local.toml");
    let daemon = temp.0.join("absent.toml");
    let before = "# personal\ntheme = 'Nord' # keep\n\n[notifications]\nenabled = false # mine\nposition = \"top-left\" # corner\n\n[bell]\nsound = true\n";
    fs::write(&local, before)?;
    assert!(Config::edit_key_at(
        &local,
        &daemon,
        "session_identity.enabled",
        Some(toml_edit::Value::from(true))
    )?);
    let after = fs::read_to_string(&local)?;
    for line in [
        "# personal",
        "theme = 'Nord' # keep",
        "[notifications]",
        "enabled = false # mine",
        "position = \"top-left\" # corner",
        "[bell]",
        "sound = true",
    ] {
        assert!(after.contains(line), "{line:?} left {after}");
    }
    let unrelated = |text: &str| {
        let mut table: toml::Table = text.parse().expect("a TOML table");
        table.remove("session_identity");
        table
    };
    assert_eq!(unrelated(&after), unrelated(before));
    assert!(Config::parse(&after)?.session_identity.enabled);
    Ok(())
}

#[test]
fn loading_the_table_writes_nothing() -> anyhow::Result<()> {
    let temp = TempDirectory::new()?;
    let path = temp.0.join("config.toml");
    let local = path.with_extension("local.toml");
    let daemon = temp.0.join("absent-daemon.toml");
    // A newer build's spelling reads as the documented default in memory, and
    // is left on disk exactly as it was written.
    let text = "[session_identity]\nenabled = true\ntreatment = 42\ncolor_mode = \"duotone\"\n";
    fs::write(&local, text)?;
    for config in [
        Config::load_startup_path(&path, &daemon)?,
        Config::parse_loaded(text, &Daemon::default())?,
    ] {
        assert!(config.session_identity.enabled);
        assert_eq!(config.session_identity.treatment.id(), 42);
        assert_eq!(config.session_identity.color_mode, ColorMode::Full);
    }
    assert_eq!(fs::read_to_string(&local)?, text);
    assert_eq!(fs::read_dir(&temp.0)?.count(), 1);
    Ok(())
}

/// The command line and the Settings writer check an edit the way loading
/// checks the file, so a value this build would silently replace is refused
/// before it reaches the disk.
#[test]
fn the_writer_refuses_a_value_the_app_would_replace() -> anyhow::Result<()> {
    let temp = TempDirectory::new()?;
    let local = temp.0.join("config-gpui.local.toml");
    let daemon = temp.0.join("absent.toml");
    fs::write(&local, "")?;
    for (key, value) in [
        ("session_identity.enabled", "'yes'"),
        ("session_identity.treatment", "90"),
        ("session_identity.starting_size", "'folded'"),
        ("session_identity.color_mode", "'duotone'"),
        ("session_identity.tint", "'teal'"),
        ("session_identity.motion", "'animate'"),
    ] {
        let error = Config::edit_key_at(&local, &daemon, key, Some(parse_value(value)))
            .err()
            .with_context(|| format!("{key} = {value} was written"))?;
        assert!(
            matches!(error, Error::SessionIdentity(_)),
            "{key}: {error:?}"
        );
        assert_eq!(fs::read_to_string(&local)?, "", "{key}");
    }
    Ok(())
}
