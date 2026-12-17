// ABOUTME: Run the compiled CLI's saved-device commands against a private state root.
// ABOUTME: Prove list, show, rename, automatic, move and forget agree without a running app.
use super::*;
use std::os::unix::fs::PermissionsExt;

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

/// Two saved devices and the layouts a quit left for them, written as the
/// state directory holds them. A record written by hand keeps the identity
/// fields the commands must leave alone.
fn catalog(state: &std::path::Path) -> std::path::PathBuf {
    let root = state.join("spaceport");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o700)).unwrap();
    let hosts = root.join("rex-hosts.json");
    std::fs::write(
        &hosts,
        r#"[
            {"account":"alex","automatic":false,"gid":10,"host_id":"machine","label":"Lab","target":"lab","uid":1000},
            {"account":"alex","gid":10,"host_id":"machine","label":"Box","target":"box","uid":1000}
        ]"#,
    )
    .unwrap();
    std::fs::set_permissions(&hosts, std::fs::Permissions::from_mode(0o600)).unwrap();
    let restore = root.join("rex-restore.json");
    std::fs::write(
        &restore,
        r#"{"devices":[
            {"pane":"b","pane_label":"docs","scroll":0,"tab":"w","target":"lab","workspace":"s","workspace_label":"studio"},
            {"pane":"c","pane_label":"tail","scroll":0,"tab":"w","target":"box","workspace":"s","workspace_label":"studio"}
        ],"saved_at":7,"schema":"rex.restore.v1"}"#,
    )
    .unwrap();
    std::fs::set_permissions(&restore, std::fs::Permissions::from_mode(0o600)).unwrap();
    hosts
}

/// A private state root with a home directory, which keeps this machine's
/// settings and saved devices out of every assertion.
fn root(prefix: &str) -> tempfile::TempDir {
    let state = tempfile::Builder::new().prefix(prefix).tempdir().unwrap();
    std::fs::create_dir(state.path().join("home")).unwrap();
    state
}

#[test]
fn device_commands_read_the_saved_catalog_without_the_app() {
    let state = root("spcli-devices-read");

    // Nothing saved yet is nothing to list.
    let empty = isolated(&["rex", "devices", "list"], state.path());
    assert_eq!(empty.status.code(), Some(4), "{empty:?}");
    assert!(
        String::from_utf8_lossy(&empty.stderr).contains("No Rex devices are saved"),
        "{empty:?}"
    );

    let hosts = catalog(state.path());
    let listed = isolated(&["rex", "devices", "list", "--json"], state.path());
    assert_eq!(listed.status.code(), Some(0), "{listed:?}");
    let rows = json(&listed);
    assert_eq!(rows[0]["label"], "Lab", "{rows}");
    assert_eq!(rows[0]["target"], "lab", "{rows}");
    assert_eq!(rows[0]["transport"], "ssh", "{rows}");
    assert_eq!(rows[0]["automatic"], false, "{rows}");
    assert_eq!(rows[1]["label"], "Box", "{rows}");

    // The label is a name; the address and the identity are what the device
    // is, and every one of them is printed apart.
    let shown = isolated(&["rex", "devices", "show", "Lab", "--json"], state.path());
    assert_eq!(shown.status.code(), Some(0), "{shown:?}");
    let device = json(&shown);
    assert_eq!(device["label"], "Lab", "{device}");
    assert_eq!(device["target"], "lab", "{device}");
    assert_eq!(device["account"], "alex", "{device}");
    assert_eq!(device["host_id"], "machine", "{device}");
    assert_eq!(device["uid"], 1000, "{device}");
    assert_eq!(device["gid"], 10, "{device}");

    // A name no record answers to is exit 5, and nothing is written.
    let before = std::fs::read_to_string(&hosts).unwrap();
    let missing = isolated(&["rex", "devices", "show", "Nobody"], state.path());
    assert_eq!(missing.status.code(), Some(5), "{missing:?}");
    assert_eq!(std::fs::read_to_string(&hosts).unwrap(), before);
}

#[test]
fn device_commands_change_one_saved_device_without_the_app() {
    let state = root("spcli-devices-change");
    let hosts = catalog(state.path());

    let renamed = isolated(
        &["rex", "devices", "rename", "Lab", "Test bench"],
        state.path(),
    );
    assert_eq!(renamed.status.code(), Some(0), "{renamed:?}");
    let saved = std::fs::read_to_string(&hosts).unwrap();
    assert!(saved.contains(r#""label":"Test bench""#), "{saved}");
    assert!(saved.contains(r#""target":"lab""#), "{saved}");
    assert!(saved.contains(r#""host_id":"machine""#), "{saved}");

    // A name another saved device answers to is refused, and the address and
    // identity of both stay exactly as they were.
    let conflict = isolated(
        &["rex", "devices", "rename", "box", "Test bench"],
        state.path(),
    );
    assert_eq!(conflict.status.code(), Some(1), "{conflict:?}");
    assert_eq!(std::fs::read_to_string(&hosts).unwrap(), saved);

    let automatic = isolated(
        &["rex", "devices", "automatic", "Test bench", "on"],
        state.path(),
    );
    assert_eq!(automatic.status.code(), Some(0), "{automatic:?}");
    let saved = std::fs::read_to_string(&hosts).unwrap();
    assert!(saved.contains(r#""automatic":true"#), "{saved}");

    let moved = isolated(&["rex", "devices", "move", "box", "up"], state.path());
    assert_eq!(moved.status.code(), Some(0), "{moved:?}");
    assert!(
        String::from_utf8_lossy(&moved.stdout).contains("Box is 1 of 2 in the saved list"),
        "{moved:?}"
    );
    // The top of the list has nothing to trade with, so the place it reports
    // is the one the device keeps.
    let held = isolated(&["rex", "devices", "move", "box", "up"], state.path());
    assert_eq!(held.status.code(), Some(0), "{held:?}");
    assert!(
        String::from_utf8_lossy(&held.stdout).contains("Box is 1 of 2 in the saved list"),
        "{held:?}"
    );
    let rows = json(&isolated(
        &["rex", "devices", "list", "--json"],
        state.path(),
    ));
    assert_eq!(rows[0]["target"], "box", "{rows}");

    // Forgetting removes the record and the layout a restart would have
    // opened for it, and leaves the other device's alone.
    let forgotten = isolated(&["rex", "devices", "forget", "Test bench"], state.path());
    assert_eq!(forgotten.status.code(), Some(0), "{forgotten:?}");
    let saved = std::fs::read_to_string(&hosts).unwrap();
    assert!(!saved.contains(r#""target":"lab""#), "{saved}");
    let restore = std::fs::read_to_string(state.path().join("spaceport/rex-restore.json")).unwrap();
    assert!(!restore.contains(r#""target":"lab""#), "{restore}");
    assert!(restore.contains(r#""target":"box""#), "{restore}");
}
