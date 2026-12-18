// ABOUTME: Checks that Spaceport shares presence only as an explicit boolean preference.
// ABOUTME: Covers the default, the managed file, and a key that is not a boolean.
use super::*;

#[test]
fn sharing_requires_a_boolean_setting() {
    assert!(Config::parse("share_enabled = 'yes'").is_err());
}

#[test]
fn sharing_is_off_unless_requested_and_independent_of_rex() -> anyhow::Result<()> {
    assert!(!Config::default().share_enabled);
    for text in ["", DEFAULT_CONFIG, "rex_enabled = true"] {
        assert!(!Config::parse(text)?.share_enabled);
    }
    let config = Config::parse("rex_enabled = false\nshare_enabled = true")?;
    assert!(config.share_enabled);
    assert!(!config.rex_enabled);
    Ok(())
}
