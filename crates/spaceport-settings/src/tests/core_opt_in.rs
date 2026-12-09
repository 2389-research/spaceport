// ABOUTME: Checks the Core default and the saved opt-out that overrides it.
// ABOUTME: Exercises the real configuration parser and targeted preference writer.
use super::*;
use crate::preferences::Preference;

#[test]
fn core_runs_unless_the_file_turns_it_off() -> anyhow::Result<()> {
    for text in ["", DEFAULT_CONFIG, "herdr_2_terminals = true"] {
        assert!(Config::parse(text)?.herdr_core_enabled);
    }
    assert!(Config::default().herdr_core_enabled);
    assert!(Config::parse("herdr_core_enabled = true")?.herdr_core_enabled);
    assert!(Config::parse("herdr_core_enabled = 'yes'").is_err());
    Ok(())
}

/// D79 flips the default; a saved `false` still disables Core.
#[test]
fn explicit_false_still_turns_core_off() -> anyhow::Result<()> {
    assert!(!Config::parse("herdr_core_enabled = false")?.herdr_core_enabled);
    let root = TempDirectory::new()?;
    let path = root.0.join("config.local.toml");
    fs::write(&path, "herdr_2_terminals = true\n")?;
    Config::save_preference_path(Preference::HerdrCoreEnabled(false), &path)?;
    let config = Config::parse(&fs::read_to_string(&path)?)?;
    assert!(!config.herdr_core_enabled);
    assert!(config.herdr_2_terminals);
    Ok(())
}

#[test]
fn core_opt_in_round_trips_without_changing_other_preferences() -> anyhow::Result<()> {
    let root = TempDirectory::new()?;
    let path = root.0.join("config.local.toml");
    fs::write(&path, "# personal\nherdr_2_terminals = true # retained\n")?;
    for enabled in [false, true] {
        Config::save_preference_path(Preference::HerdrCoreEnabled(enabled), &path)?;
        let text = fs::read_to_string(&path)?;
        let config = Config::parse(&text)?;
        assert_eq!(config.herdr_core_enabled, enabled);
        assert!(config.herdr_2_terminals);
        assert!(text.contains("# personal") && text.contains("# retained"));
    }
    Ok(())
}
