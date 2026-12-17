// ABOUTME: Verifies the screen reader output setting starts off and round trips.
// ABOUTME: Checks the flag is written under the `[features]` table it belongs to.
use super::*;
use crate::{Feature, Features, preferences::Preference};

#[test]
fn announcing_terminal_output_is_off_until_it_is_asked_for() -> anyhow::Result<()> {
    assert!(!Features::default().announce_output);
    assert!(!Config::parse("")?.features.announce_output);
    assert!(!Config::parse(DEFAULT_CONFIG)?.features.announce_output);
    assert!(
        !Config::parse("[features]\nacp_chats = true\n")?
            .features
            .announce_output
    );
    Ok(())
}

#[test]
fn the_announcement_setting_round_trips_through_personal_settings() -> anyhow::Result<()> {
    let temp = TempDirectory::new()?;
    let path = temp.0.join("config.local.toml");
    fs::write(&path, "theme = 'Nord' # keep\n")?;
    for value in [true, false] {
        Config::save_preference_path(Preference::Feature(Feature::AnnounceOutput, value), &path)?;
        let text = fs::read_to_string(&path)?;
        assert!(text.contains(&format!("announce_output = {value}")));
        assert!(text.contains("theme = 'Nord' # keep"));
        let parsed = Config::parse(&text)?;
        assert_eq!(parsed.features.announce_output, value);
        assert!(parsed.unknown_keys.is_empty());
    }
    Ok(())
}
