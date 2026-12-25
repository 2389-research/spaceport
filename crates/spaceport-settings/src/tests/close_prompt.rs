// ABOUTME: Pins how the close prompt settings are named, saved and defaulted.
// ABOUTME: Holds the on/off values older files hold to the behavior they had.
use super::*;
use crate::{ClosePrompt, preferences::Preference};

#[test]
fn close_prompts_are_named_and_keep_their_defaults() -> anyhow::Result<()> {
    for config in [
        Config::default(),
        Config::parse("")?,
        Config::parse(DEFAULT_CONFIG)?,
    ] {
        assert_eq!(config.confirm_close_pane, ClosePrompt::Always);
        assert_eq!(config.confirm_close_tab, ClosePrompt::WhenBusy);
    }
    for (prompt, name) in [
        (ClosePrompt::WhenBusy, "when-busy"),
        (ClosePrompt::Always, "always"),
        (ClosePrompt::Never, "never"),
    ] {
        let config = Config::parse(&format!(
            "confirm_close_pane = '{name}'\nconfirm_close_tab = '{name}'"
        ))?;
        assert_eq!(config.confirm_close_pane, prompt);
        assert_eq!(config.confirm_close_tab, prompt);
    }
    for key in ["confirm_close_pane", "confirm_close_tab"] {
        for bad in ["'false'", "'true'", "'Always'", "''", "0", "[]"] {
            assert!(Config::parse(&format!("{key} = {bad}")).is_err(), "{bad}");
        }
    }
    Ok(())
}

/// A tab set to `true` has only ever asked for a busy agent, and a pane set to
/// `true` has always asked.
#[test]
fn on_and_off_keep_what_they_meant() -> anyhow::Result<()> {
    let off = Config::parse("confirm_close_pane = false\nconfirm_close_tab = false")?;
    assert_eq!(off.confirm_close_pane, ClosePrompt::Never);
    assert_eq!(off.confirm_close_tab, ClosePrompt::Never);
    let on = Config::parse("confirm_close_pane = true\nconfirm_close_tab = true")?;
    assert_eq!(on.confirm_close_pane, ClosePrompt::Always);
    assert_eq!(on.confirm_close_tab, ClosePrompt::WhenBusy);
    Ok(())
}

#[test]
fn saving_a_choice_replaces_an_on_or_off_value_in_place() -> anyhow::Result<()> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("config.toml");
    fs::write(
        &path,
        "confirm_close_pane = true # mine\nconfirm_close_tab = false\n",
    )?;
    Config::save_preference_path(Preference::ConfirmClosePane(ClosePrompt::WhenBusy), &path)?;
    assert_eq!(
        fs::read_to_string(&path)?,
        "confirm_close_pane = \"when-busy\" # mine\nconfirm_close_tab = false\n",
        "a setting nobody changed keeps the value it had"
    );
    Ok(())
}
