use super::*;
use crate::preferences::Preference;

#[test]
fn idle_icon_rejects_unknown_names_and_non_strings() {
    for bad in [
        "'Moon'",
        "'unknown'",
        "''",
        "true",
        "0",
        "['moon']",
        "{ moon = {} }",
    ] {
        assert!(
            Config::parse(&format!("agent_idle_icon = {bad}")).is_err(),
            "{bad}"
        );
    }
}

#[test]
fn idle_age_opt_out_is_a_boolean_setting() -> anyhow::Result<()> {
    assert!(Config::default().show_agent_idle_age);
    assert!(Config::parse("")?.show_agent_idle_age);
    assert!(Config::parse(DEFAULT_CONFIG)?.show_agent_idle_age);
    let hidden = Config::parse("show_agent_idle_age = false")?;
    assert!(!hidden.show_agent_idle_age);
    assert_eq!(hidden.quiet_after, QuietAfter::OneDay);
    assert!(hidden.unknown_keys.is_empty());
    assert!(Config::parse("show_agent_idle_age = 0").is_err());
    Ok(())
}

#[test]
fn idle_icon_defaults_to_moon_and_round_trips_while_ages_are_hidden() -> anyhow::Result<()> {
    for config in [
        Config::default(),
        Config::parse("")?,
        Config::parse(DEFAULT_CONFIG)?,
    ] {
        assert_eq!(config.agent_idle_icon, AgentIdleIcon::Moon);
    }
    let temp = TempDirectory::new()?;
    let path = temp.0.join("config.local.toml");
    fs::write(&path, "agent_idle_icon = 'moon' # keep\n")?;
    Config::save_preference_path(Preference::ShowAgentIdleAge(false), &path)?;
    for &icon in AgentIdleIcon::ALL {
        Config::save_preference_path(Preference::AgentIdleIcon(icon), &path)?;
        let text = fs::read_to_string(&path)?;
        assert!(text.contains(&format!("agent_idle_icon = \"{}\" # keep", icon.as_str())));
        let config = Config::parse(&text)?;
        assert_eq!(config.agent_idle_icon, icon);
        assert!(!config.show_agent_idle_age);
        assert!(config.unknown_keys.is_empty());
    }
    Config::save_preference_path(Preference::AgentIdleIcon(AgentIdleIcon::None), &path)?;
    Config::save_preference_path(Preference::ShowAgentIdleAge(true), &path)?;
    let config = Config::parse(&fs::read_to_string(&path)?)?;
    assert!(config.show_agent_idle_age);
    assert_eq!(config.agent_idle_icon, AgentIdleIcon::None);
    Ok(())
}
