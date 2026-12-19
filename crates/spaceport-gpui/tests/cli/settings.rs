// ABOUTME: Runs the compiled CLI's settings commands against private config roots.
// ABOUTME: Proves the next agent visit choice and the sidebar's ambient style are
// ABOUTME: saved, read back, and refused when damaged.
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
        .tempdir()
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

/// The sidebar's ambient style is the `sidebar.ambient` key, read from the files
/// and saved by the command line: `get` reports the spelling in force — the
/// default when neither file names the key — a style the loader knows is
/// written, and an unknown one is refused with the file left as it was.
#[test]
fn config_set_saves_the_sidebar_ambient_style() {
    let state = tempfile::Builder::new()
        .prefix("spcli-ambient")
        .tempdir()
        .unwrap();
    std::fs::create_dir(state.path().join("home")).unwrap();
    let local = state.path().join("config/spaceport/config.local.toml");

    // Neither file names the key, so the spelling in force is the default.
    let unset = isolated(
        &["config", "get", "sidebar.ambient", "--json"],
        state.path(),
    );
    assert_eq!(unset.status.code(), Some(0), "{unset:?}");
    let json: serde_json::Value = serde_json::from_slice(&unset.stdout).unwrap();
    assert_eq!(json["value"], "off", "{json}");
    assert_eq!(json["source"], "default", "{json}");

    let saved = isolated(
        &["config", "set", "sidebar.ambient", "beacon"],
        state.path(),
    );
    assert_eq!(saved.status.code(), Some(0), "{saved:?}");
    let text = std::fs::read_to_string(&local).unwrap();
    assert!(text.contains("ambient = \"beacon\""), "{text}");

    let read = isolated(&["config", "get", "sidebar.ambient"], state.path());
    assert_eq!(read.status.code(), Some(0), "{read:?}");
    assert_eq!(String::from_utf8(read.stdout).unwrap().trim(), "\"beacon\"");

    // A style Spaceport would not load is refused and the file left as it was.
    let refused = isolated(
        &["config", "set", "sidebar.ambient", "sparkle"],
        state.path(),
    );
    assert_ne!(refused.status.code(), Some(0), "{refused:?}");
    assert!(
        String::from_utf8_lossy(&refused.stderr).contains("sidebar.ambient"),
        "{refused:?}"
    );
    assert_eq!(std::fs::read_to_string(&local).unwrap(), text);
}

/// The ambient scene's ornamentals are the `sidebar.ambient_ornaments` key, read
/// from the files and saved by the command line: `get` reports the spelling in
/// force — `all` when neither file names the key — `none` is written, and a
/// spelling the loader does not know is refused with the file left as it was.
#[test]
fn config_set_saves_the_sidebar_ambient_ornaments() {
    let state = tempfile::Builder::new()
        .prefix("spcli-ornaments")
        .tempdir()
        .unwrap();
    std::fs::create_dir(state.path().join("home")).unwrap();
    let local = state.path().join("config/spaceport/config.local.toml");

    // Neither file names the key, so the spelling in force is the default.
    let unset = isolated(
        &["config", "get", "sidebar.ambient_ornaments", "--json"],
        state.path(),
    );
    assert_eq!(unset.status.code(), Some(0), "{unset:?}");
    let json: serde_json::Value = serde_json::from_slice(&unset.stdout).unwrap();
    assert_eq!(json["value"], "all", "{json}");
    assert_eq!(json["source"], "default", "{json}");

    let saved = isolated(
        &["config", "set", "sidebar.ambient_ornaments", "none"],
        state.path(),
    );
    assert_eq!(saved.status.code(), Some(0), "{saved:?}");
    let text = std::fs::read_to_string(&local).unwrap();
    assert!(text.contains("ambient_ornaments = \"none\""), "{text}");

    let read = isolated(
        &["config", "get", "sidebar.ambient_ornaments"],
        state.path(),
    );
    assert_eq!(read.status.code(), Some(0), "{read:?}");
    assert_eq!(String::from_utf8(read.stdout).unwrap().trim(), "\"none\"");

    // A spelling Spaceport would not load is refused and the file left as it
    // was.
    let refused = isolated(
        &["config", "set", "sidebar.ambient_ornaments", "sparkle"],
        state.path(),
    );
    assert_ne!(refused.status.code(), Some(0), "{refused:?}");
    assert!(
        String::from_utf8_lossy(&refused.stderr).contains("sidebar.ambient_ornaments"),
        "{refused:?}"
    );
    assert_eq!(std::fs::read_to_string(&local).unwrap(), text);
}
