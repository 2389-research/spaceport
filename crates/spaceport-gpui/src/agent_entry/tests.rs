use super::*;
use spaceport_settings::AgentEntry;
use std::fs;

/// The overrides a person's file holds after `spaceport config set agent_entry
/// VALUE`, which is what a restart reads.
fn choosing(entry: AgentEntry) -> String {
    format!("agent_entry = \"{}\"\n", entry.name())
}

/// The settings files one launch reads, from `dir`'s overrides beside an absent
/// daemon file, as `Config` loads them before any window draws.
fn launched(dir: &tempfile::TempDir) -> Result<Config, crate::config::Error> {
    Config::check_files_at(
        &dir.path().join("config.toml"),
        &dir.path().join("daemon-view.toml"),
    )
}

#[test]
fn an_installation_that_has_not_chosen_keeps_the_agents_pane() -> anyhow::Result<()> {
    // Missing is normal: a window that loaded its defaults and one that loaded
    // an empty file both keep the navigation the app has always used, whether
    // or not this build could draw a Briefing.
    for config in [Config::default(), Config::parse("")?] {
        assert_eq!(config.agent_entry, AgentEntry::Existing);
        for briefing_drawn in [false, true] {
            for visit in [
                AgentVisit::Selection,
                AgentVisit::Terminal,
                AgentVisit::Restoration,
            ] {
                assert!(
                    opens_pane(&config, visit, briefing_drawn),
                    "{visit:?} with briefing_drawn = {briefing_drawn}"
                );
            }
        }
    }
    Ok(())
}

#[test]
fn a_briefing_selection_opens_the_briefing_once_a_window_draws_one() -> anyhow::Result<()> {
    let config = Config::parse(&choosing(AgentEntry::Briefing))?;
    // A window that draws the Briefing sends the selection there…
    assert!(!opens_pane(&config, AgentVisit::Selection, true));
    // …and this build draws the roster, so the selection opens Briefing
    // instead of the pane the row opened before the choice existed.
    assert!(!opens_pane(&config, AgentVisit::Selection, BRIEFING_DRAWN));
    // A build that draws none still keeps the pane as the rollout's fallback.
    assert!(opens_pane(&config, AgentVisit::Selection, false));
    Ok(())
}

#[test]
fn an_explicit_terminal_shortcut_bypasses_the_choice() -> anyhow::Result<()> {
    for entry in [AgentEntry::Existing, AgentEntry::Briefing] {
        let config = Config::parse(&choosing(entry))?;
        for briefing_drawn in [false, true] {
            assert!(
                opens_pane(&config, AgentVisit::Terminal, briefing_drawn),
                "{entry:?} with briefing_drawn = {briefing_drawn}"
            );
        }
    }
    Ok(())
}

#[test]
fn a_window_restored_at_launch_opens_what_it_showed() -> anyhow::Result<()> {
    for entry in [AgentEntry::Existing, AgentEntry::Briefing] {
        let config = Config::parse(&choosing(entry))?;
        for briefing_drawn in [false, true] {
            assert!(
                opens_pane(&config, AgentVisit::Restoration, briefing_drawn),
                "{entry:?} with briefing_drawn = {briefing_drawn}"
            );
        }
    }
    Ok(())
}

#[test]
fn a_restart_reads_the_choice_the_file_holds() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let local = dir.path().join("config.local.toml");
    // A first launch writes the overrides seed and chooses nothing, so its
    // selection opens the pane even where a Briefing could be drawn.
    fs::write(&local, "")?;
    let unchosen = launched(&dir)?;
    assert_eq!(unchosen.agent_entry, AgentEntry::Existing);
    assert!(opens_pane(&unchosen, AgentVisit::Selection, true));

    // The next launch reads the choice the file holds, with no state carried
    // over from the one before it.
    fs::write(&local, choosing(AgentEntry::Briefing))?;
    let chosen = launched(&dir)?;
    assert_eq!(chosen.agent_entry, AgentEntry::Briefing);
    assert!(!opens_pane(&chosen, AgentVisit::Selection, true));

    // Turning it back off is the same read: the selection returns to the pane
    // without touching the session the window already shows.
    fs::write(&local, choosing(AgentEntry::Existing))?;
    let restored = launched(&dir)?;
    assert_eq!(restored.agent_entry, AgentEntry::Existing);
    assert!(opens_pane(&restored, AgentVisit::Selection, true));
    Ok(())
}

#[test]
fn a_damaged_choice_keeps_the_existing_navigation() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let local = dir.path().join("config.local.toml");
    let damaged = "agent_entry = \"instead\"\n";
    fs::write(&local, damaged)?;
    // A word this build does not know refuses the file rather than guessing at
    // one of the two behaviors, so the launch that meets it draws the defaults.
    assert!(
        matches!(launched(&dir), Err(crate::config::Error::Path { .. })),
        "a damaged choice loaded"
    );
    let drawn = Config::default();
    for briefing_drawn in [false, true] {
        assert!(opens_pane(&drawn, AgentVisit::Selection, briefing_drawn));
    }
    // Deciding rewrites nothing: the build that stored a word this one cannot
    // read still reads what it wrote.
    assert_eq!(fs::read_to_string(&local)?, damaged);
    Ok(())
}
