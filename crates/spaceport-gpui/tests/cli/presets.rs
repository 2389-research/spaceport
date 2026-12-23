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

/// A private state root holding one saved preset that asks for a directory, an
/// agent, its arguments and environment references, none of which Rex revision
/// 31 creates. No saved device answers to its binding, so it resolves to none.
fn unsupported_preset() -> (tempfile::TempDir, std::path::PathBuf) {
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
    (state, file)
}

#[test]
fn preset_commands_save_preview_and_remove_without_the_app() {
    let (state, file) = unsupported_preset();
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

#[test]
fn a_launch_refuses_an_unsupported_preset_before_looking_for_the_app() {
    let (state, file) = unsupported_preset();
    let launched = isolated(&["rex", "preset", "launch", "spaceport"], state.path());
    // Exit 1 rather than 3: no window was asked, so nothing reached a device
    // and nothing was created.
    assert_eq!(launched.status.code(), Some(1), "{launched:?}");
    let stderr = String::from_utf8_lossy(&launched.stderr).into_owned();
    assert!(stderr.contains("spaceport cannot launch yet"), "{stderr}");
    assert!(stderr.contains("project directory"), "{stderr}");
    assert!(!stderr.contains("--model"), "argument text stays out");
    // The refusal changed nothing on disk.
    assert!(
        std::fs::read_to_string(&file)
            .unwrap()
            .contains("\"spaceport\""),
        "the preset file is as it was"
    );
}

/// A private state root holding one saved device and a shell-only preset bound
/// to it: the one shape Rex revision 31 creates, on a device that need not be
/// online for the binding to resolve.
fn launchable_preset() -> tempfile::TempDir {
    use std::os::unix::fs::PermissionsExt;

    let state = tempfile::Builder::new()
        .prefix("spcli-presets-device")
        .tempdir()
        .unwrap();
    std::fs::create_dir(state.path().join("home")).unwrap();
    let root = state.path().join("spaceport");
    std::fs::create_dir(&root).unwrap();
    std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o700)).unwrap();
    let hosts = root.join("rex-hosts.json");
    std::fs::write(
        &hosts,
        r#"[{"account":"alex","host_id":"machine","label":"Lab","target":"alex@lab","uid":1000,"gid":10}]"#,
    )
    .unwrap();
    std::fs::set_permissions(&hosts, std::fs::Permissions::from_mode(0o600)).unwrap();
    let added = isolated(
        &["rex", "preset", "add", "spaceport", "--device", "Lab"],
        state.path(),
    );
    assert_eq!(added.status.code(), Some(0), "{added:?}");
    state
}

#[test]
fn a_saved_device_binding_resolves_without_connecting() {
    let state = launchable_preset();
    // Resolution reads the saved catalog only: the device may be offline.
    let shown = isolated(
        &["rex", "preset", "show", "spaceport", "--json"],
        state.path(),
    );
    assert_eq!(shown.status.code(), Some(0), "{shown:?}");
    let preview = json(&shown);
    assert_eq!(preview["device"], "Lab", "{preview}");
    assert_eq!(preview["problems"], serde_json::json!([]), "{preview}");

    let validated = isolated(&["rex", "preset", "validate", "spaceport"], state.path());
    assert_eq!(validated.status.code(), Some(0), "{validated:?}");
    assert!(
        String::from_utf8_lossy(&validated.stdout)
            .contains("asks only for steps this client supports"),
        "{validated:?}"
    );

    // The binding resolves and asks only for the single shell Rex revision 31
    // creates, so this launch reaches for the app instead of refusing, and
    // exits 3 because nobody is running one.
    let unlaunched = isolated(&["rex", "preset", "launch", "spaceport"], state.path());
    assert_eq!(unlaunched.status.code(), Some(3), "{unlaunched:?}");
    assert!(
        String::from_utf8_lossy(&unlaunched.stderr).contains("Spaceport is not running"),
        "{unlaunched:?}"
    );
}

#[test]
fn a_missing_directory_or_agent_is_refused_and_nothing_is_written() {
    let state = tempfile::Builder::new()
        .prefix("spcli-presets-local")
        .tempdir()
        .unwrap();
    std::fs::create_dir(state.path().join("home")).unwrap();
    let file = state.path().join("spaceport/rex-presets.json");
    // An absolute directory under the temp state dir that no run creates, so
    // the expectation does not depend on what exists on the machine running it.
    let nowhere = state.path().join("nowhere/My Project");
    let directory = nowhere.to_str().unwrap().to_owned();
    let missing_directory =
        format!("The project directory {directory} does not exist on this machine");
    let missing_agent =
        "No agent spaceport-no-such-agent-1628 is on PATH or at the path given on this machine";

    let added = isolated(
        &[
            "rex",
            "preset",
            "add",
            "spaceport",
            "--device",
            "Lab",
            "--directory",
            &directory,
            "--agent",
            "spaceport-no-such-agent-1628",
        ],
        state.path(),
    );
    assert_eq!(added.status.code(), Some(0), "{added:?}");
    let saved = std::fs::read(&file).unwrap();

    let shown = isolated(
        &["rex", "preset", "show", "spaceport", "--json"],
        state.path(),
    );
    assert_eq!(shown.status.code(), Some(0), "{shown:?}");
    let preview = json(&shown);
    let problems: Vec<&str> = preview["problems"]
        .as_array()
        .unwrap()
        .iter()
        .map(|problem| problem.as_str().unwrap())
        .collect();
    assert!(problems.contains(&missing_directory.as_str()), "{preview}");
    assert!(problems.contains(&missing_agent), "{preview}");

    let refused = isolated(&["rex", "preset", "validate", "spaceport"], state.path());
    assert_eq!(refused.status.code(), Some(1), "{refused:?}");
    let message = String::from_utf8_lossy(&refused.stderr).to_string();
    assert!(message.contains(&missing_directory), "{refused:?}");
    assert!(message.contains(missing_agent), "{refused:?}");
    assert_eq!(
        std::fs::read(&file).unwrap(),
        saved,
        "validate writes nothing"
    );

    let removed = isolated(&["rex", "preset", "remove", "spaceport"], state.path());
    assert_eq!(removed.status.code(), Some(0), "{removed:?}");
}
