// ABOUTME: Run the compiled CLI's preset commands against a private state root.
// ABOUTME: Prove add, edit, show, validate and remove agree without a running app.
use super::*;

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

fn json(output: &Output) -> serde_json::Value {
    serde_json::from_slice(&output.stdout).expect("a JSON document")
}

#[test]
fn preset_commands_save_preview_and_remove_without_the_app() {
    let state = tempfile::Builder::new()
        .prefix("spcli-presets")
        .tempdir()
        .unwrap();
    std::fs::create_dir(state.path().join("home")).unwrap();
    let file = state.path().join("spaceport/rex-presets.json");

    let added = isolated(
        &[
            "rex",
            "preset",
            "add",
            "spaceport",
            "--device",
            "Lab",
            "--directory",
            "/Users/alex/My Project",
            "--agent",
            "claude",
            "--arg",
            "--model",
            "--arg",
            "opus 4",
            "--env",
            "SPACEPORT_ENV",
        ],
        state.path(),
    );
    assert_eq!(added.status.code(), Some(0), "{added:?}");
    let saved = std::fs::read_to_string(&file).unwrap();
    assert!(saved.contains("\"/Users/alex/My Project\""), "{saved}");
    assert!(saved.contains("\"--model\""), "{saved}");
    assert!(saved.contains("\"SPACEPORT_ENV\""), "{saved}");
    assert!(
        !saved.contains("="),
        "no environment value reaches the file"
    );

    let listed = isolated(&["rex", "preset", "list", "--json"], state.path());
    assert_eq!(listed.status.code(), Some(0), "{listed:?}");
    let rows = json(&listed);
    assert_eq!(rows[0]["name"], "spaceport", "{rows}");
    assert_eq!(rows[0]["device"], "Lab", "{rows}");
    assert_eq!(rows[0]["layout"], "single", "{rows}");

    // No saved device answers to Lab in this empty catalog, so the preview
    // resolves nothing and refuses the stale binding.
    let shown = isolated(
        &["rex", "preset", "show", "spaceport", "--json"],
        state.path(),
    );
    assert_eq!(shown.status.code(), Some(0), "{shown:?}");
    let preview = json(&shown);
    assert_eq!(preview["device"], serde_json::Value::Null, "{preview}");
    assert_eq!(preview["arguments"], 2, "{preview}");
    assert_eq!(preview["steps"][0]["name"], "workspace", "{preview}");
    assert!(
        preview["problems"]
            .as_array()
            .unwrap()
            .iter()
            .any(|problem| problem.as_str().unwrap().contains("No saved Rex device")),
        "{preview}"
    );

    let refused = isolated(&["rex", "preset", "validate", "spaceport"], state.path());
    assert_eq!(refused.status.code(), Some(1), "{refused:?}");
    assert!(
        String::from_utf8_lossy(&refused.stderr).contains("No saved Rex device"),
        "{refused:?}"
    );

    // A duplicate is refused and the original stays as it was.
    let duplicate = isolated(
        &["rex", "preset", "add", "spaceport", "--device", "Other"],
        state.path(),
    );
    assert_eq!(duplicate.status.code(), Some(1), "{duplicate:?}");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), saved);

    let edited = isolated(
        &["rex", "preset", "edit", "spaceport", "--device", "Lab"],
        state.path(),
    );
    assert_eq!(edited.status.code(), Some(0), "{edited:?}");
    let shown = isolated(
        &["rex", "preset", "show", "spaceport", "--json"],
        state.path(),
    );
    let preview = json(&shown);
    assert_eq!(preview["directory"], serde_json::Value::Null, "{preview}");
    assert_eq!(preview["arguments"], 0, "{preview}");

    let removed = isolated(&["rex", "preset", "remove", "spaceport"], state.path());
    assert_eq!(removed.status.code(), Some(0), "{removed:?}");
    let empty = isolated(&["rex", "preset", "list"], state.path());
    assert_eq!(empty.status.code(), Some(4), "{empty:?}");
    assert!(
        String::from_utf8_lossy(&empty.stderr).contains("No project presets"),
        "{empty:?}"
    );
}
