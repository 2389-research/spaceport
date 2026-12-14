// ABOUTME: Checks that Spaceport reads Rex only as an explicit boolean preference.
// ABOUTME: Covers the managed file, an existing Core configuration and invalid edits.
use super::*;

#[test]
fn rex_requires_a_boolean_setting() {
    assert!(Config::parse("rex_enabled = 'yes'").is_err());
}

#[test]
fn rex_is_independent_of_core_and_off_unless_requested() -> anyhow::Result<()> {
    assert!(!Config::default().rex_enabled);
    for text in ["", DEFAULT_CONFIG, "herdr_core_enabled = true"] {
        assert!(!Config::parse(text)?.rex_enabled);
    }
    let config = Config::parse("herdr_core_enabled = false\nrex_enabled = true")?;
    assert!(config.rex_enabled);
    assert!(!config.herdr_core_enabled);
    Ok(())
}
