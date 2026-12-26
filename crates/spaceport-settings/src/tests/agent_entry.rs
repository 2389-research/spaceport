use super::*;
use crate::preferences::Preference;

#[test]
fn agent_visits_keep_the_existing_navigation_until_chosen() -> anyhow::Result<()> {
    assert_eq!(Config::default().agent_entry, AgentEntry::Existing);
    for text in ["", DEFAULT_CONFIG] {
        assert_eq!(Config::parse(text)?.agent_entry, AgentEntry::Existing);
    }
    Ok(())
}

#[test]
fn agent_entry_names_read_back_and_anything_else_is_refused() -> anyhow::Result<()> {
    for entry in [AgentEntry::Existing, AgentEntry::Briefing] {
        let text = format!("agent_entry = \"{}\"", entry.name());
        assert_eq!(Config::parse(&text)?.agent_entry, entry);
    }
    // A value this build does not know refuses the whole file, so no visit
    // can take a Briefing entry on a guess: the defaults that show instead
    // keep the existing navigation.
    for text in [
        "agent_entry = \"instead\"",
        "agent_entry = true",
        "agent_entry = 1",
    ] {
        assert!(Config::parse(text).is_err(), "{text} loaded");
    }
    Ok(())
}

#[test]
fn terminal_and_restoration_bypass_the_briefing_entry() {
    for visit in [AgentVisit::Terminal, AgentVisit::Restoration] {
        assert!(!AgentEntry::Existing.opens_briefing(visit), "{visit:?}");
        assert!(!AgentEntry::Briefing.opens_briefing(visit), "{visit:?}");
    }
    assert!(!AgentEntry::Existing.opens_briefing(AgentVisit::Selection));
    assert!(AgentEntry::Briefing.opens_briefing(AgentVisit::Selection));
}

#[test]
fn the_config_command_sets_agent_entry_and_refuses_anything_else() -> anyhow::Result<()> {
    let temp = TempDirectory::new()?;
    let path = temp.0.join("config.toml");
    let local = path.with_extension("local.toml");
    let daemon = temp.0.join("absent.toml");
    let original = "theme = 'Nord' # keep\n";
    fs::write(&local, original)?;
    // What `spaceport config set agent_entry briefing` writes.
    assert!(Config::edit_key_at(
        &local,
        &daemon,
        "agent_entry",
        Some(parse_value("briefing"))
    )?);
    let edited = format!("{original}agent_entry = \"briefing\"\n");
    assert_eq!(fs::read_to_string(&local)?, edited);
    assert_eq!(
        Config::effective_value_at(&path, "agent_entry")?,
        Some((toml::Value::String("briefing".into()), Layer::Local))
    );
    assert_eq!(
        Config::check_files_at(&path, &daemon)?.agent_entry,
        AgentEntry::Briefing
    );
    // A value the loader would refuse is refused before it is written.
    assert!(
        Config::edit_key_at(&local, &daemon, "agent_entry", Some(parse_value("instead"))).is_err()
    );
    assert_eq!(fs::read_to_string(&local)?, edited);
    // Unset falls back to the shipped default, existing navigation.
    assert!(Config::edit_key_at(&local, &daemon, "agent_entry", None)?);
    assert_eq!(fs::read_to_string(&local)?, original);
    assert_eq!(
        Config::effective_value_at(&path, "agent_entry")?,
        Some((toml::Value::String("existing".into()), Layer::Default))
    );
    Ok(())
}

#[test]
fn the_settings_writer_keeps_the_rest_of_the_file() -> anyhow::Result<()> {
    let temp = TempDirectory::new()?;
    let path = temp.0.join("local.toml");
    let original = "# personal\nagent_entry = \"existing\" # choice\n[terminal]\nsize = 16\n";
    fs::write(&path, original)?;
    Config::save_preference_path(Preference::AgentEntry(AgentEntry::Briefing), &path)?;
    assert_eq!(
        fs::read_to_string(&path)?,
        original.replace("existing", "briefing")
    );
    Ok(())
}

#[test]
fn workspace_briefing_keeps_agent_clicks_direct() -> anyhow::Result<()> {
    let entry = Config::parse("agent_entry = 'workspace'")?.agent_entry;
    assert_eq!(entry.name(), "workspace");
    assert!(!entry.opens_briefing(AgentVisit::Selection));
    Ok(())
}
