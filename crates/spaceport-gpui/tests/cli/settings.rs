// ABOUTME: Runs the compiled CLI's settings commands against private config roots.
// ABOUTME: Proves the next agent visit choice is saved, read back and refused when damaged.
use super::*;

/// Runs `args` with `state`'s own home and config roots, so no command reads or
/// writes the machine's settings, and without the variables a Herdr pane sets.
fn isolated(args: &[&str], state: &std::path::Path) -> Output {
    warm_up();
    let child = Command::new(env!("CARGO_BIN_EXE_spaceport"))
        .args(args)
        .env("HOME", state.join("home"))
        .env("XDG_CONFIG_HOME", state.join("config"))
        .env("XDG_STATE_HOME", state)
        .env_remove("HERDR_SOCKET_PATH")
        .env_remove("HERDR_CLIENT_SOCKET_PATH")
        .env_remove("HERDR_WORKSPACE_ID")
        .env_remove("HERDR_PANE_ID")
        .env_remove("HC_TERMINAL_ID")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("launch the Cargo-built GUI binary");
    wait(child, args, COMMAND_LIMIT)
}

/// The next agent visit choice is saved by the command the app already has, no
/// running window needed, and the choice a person wrote is what the next start
/// reads. A word the loader would refuse never reaches the file.
#[test]
fn config_set_saves_the_next_agent_visit_choice() {
    let state = tempfile::Builder::new()
        .prefix("spcli-settings")
        .tempdir_in("/tmp")
        .unwrap();
    std::fs::create_dir(state.path().join("home")).unwrap();
    let local = state.path().join("config/spaceport/config.local.toml");

    let saved = isolated(&["config", "set", "agent_entry", "briefing"], state.path());
    assert_eq!(saved.status.code(), Some(0), "{saved:?}");
    let text = std::fs::read_to_string(&local).unwrap();
    assert!(text.contains("agent_entry = \"briefing\""), "{text}");

    let read = isolated(&["config", "get", "agent_entry", "--json"], state.path());
    assert_eq!(read.status.code(), Some(0), "{read:?}");
    let json: serde_json::Value = serde_json::from_slice(&read.stdout).unwrap();
    assert_eq!(json["value"], "briefing", "{json}");
    assert_eq!(json["source"], "local", "{json}");

    // A value Spaceport would not load is refused and the file left as it was.
    let refused = isolated(&["config", "set", "agent_entry", "instead"], state.path());
    assert_ne!(refused.status.code(), Some(0), "{refused:?}");
    assert!(
        String::from_utf8_lossy(&refused.stderr).contains("agent_entry"),
        "{refused:?}"
    );
    assert_eq!(std::fs::read_to_string(&local).unwrap(), text);
}
