// ABOUTME: Run the compiled CLI's saved-device commands against a private state root.
// ABOUTME: Prove saved-device commands answer and change the catalog without the app.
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

/// A catalog holding the record a readdress leaves, written as the app writes
/// it, beside one nobody moved. The question is in the file the app reads, so
/// this command is how a caller learns that the next Connect asks.
fn moved_and_plain(state: &std::path::Path) -> std::path::PathBuf {
    let root = state.join("spaceport");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o700)).unwrap();
    let hosts = root.join("rex-hosts.json");
    std::fs::write(
        &hosts,
        r#"[
            {"account":"alex","gid":10,"host_id":"machine","label":"Lab","target":"bench","uid":1000,"unconfirmed":true},
            {"account":"alex","gid":10,"host_id":"machine","label":"Box","target":"box","uid":1000}
        ]"#,
    )
    .unwrap();
    std::fs::set_permissions(&hosts, std::fs::Permissions::from_mode(0o600)).unwrap();
    hosts
}

#[test]
fn show_reports_a_connect_the_person_still_has_to_confirm() {
    let state = root("spcli-devices-confirm");
    moved_and_plain(state.path());

    // The device a readdress moved: the connection it kept is off, and the
    // next Connect is the person's to answer. No command answers it for them.
    let moved = isolated(&["rex", "devices", "show", "Lab"], state.path());
    assert_eq!(moved.status.code(), Some(0), "{moved:?}");
    let text = String::from_utf8_lossy(&moved.stdout);
    assert!(text.contains("automatic  off"), "{text}");
    assert!(
        text.contains(
            "next connect  unconfirmed: the address moved, so the app asks before it dials"
        ),
        "{text}"
    );
    let device = json(&isolated(
        &["rex", "devices", "show", "Lab", "--json"],
        state.path(),
    ));
    assert_eq!(device["unconfirmed"], true, "{device}");
    assert_eq!(device["target"], "bench", "{device}");

    // A device nobody moved says nothing about a question, and a reading of
    // this machine's older records says the same: the field is the pending
    // one, so a record written before it existed reads as answered.
    let plain = isolated(&["rex", "devices", "show", "Box"], state.path());
    assert_eq!(plain.status.code(), Some(0), "{plain:?}");
    let text = String::from_utf8_lossy(&plain.stdout);
    assert!(!text.contains("next connect"), "{text}");
    let device = json(&isolated(
        &["rex", "devices", "show", "Box", "--json"],
        state.path(),
    ));
    assert_eq!(device["unconfirmed"], false, "{device}");
}

/// The command line is the other way to reach the combination the launch must
/// never see: a record whose address moved and whose automatic connection was
/// turned back on. The answer belongs to the person, so the switch waits for
/// it, on the record it moved and no other.
#[test]
fn a_moved_device_cannot_be_switched_on_from_the_command_line() {
    let state = root("spcli-devices-confirm-automatic");
    let hosts = moved_and_plain(state.path());
    let before = std::fs::read_to_string(&hosts).unwrap();
    let refused = isolated(&["rex", "devices", "automatic", "Lab", "on"], state.path());
    assert_eq!(refused.status.code(), Some(1), "{refused:?}");
    assert!(
        String::from_utf8_lossy(&refused.stderr)
            .contains("next Connect has to be confirmed in the app"),
        "{refused:?}"
    );
    assert_eq!(std::fs::read_to_string(&hosts).unwrap(), before);

    let plain = isolated(&["rex", "devices", "automatic", "Box", "on"], state.path());
    assert_eq!(plain.status.code(), Some(0), "{plain:?}");
    assert!(
        std::fs::read_to_string(&hosts)
            .unwrap()
            .contains(r#""automatic":true"#)
    );
}

/// A saved device can be kept without being opened: it stays listed, its
/// automatic connection pauses rather than turning off, and the layout a
/// restart would have opened leaves with it.
#[test]
fn device_commands_keep_a_saved_device_without_opening_it() {
    let state = root("spcli-devices-disable");
    let hosts = catalog(state.path());

    let automatic = isolated(&["rex", "devices", "automatic", "Lab", "on"], state.path());
    assert_eq!(automatic.status.code(), Some(0), "{automatic:?}");
    let disabled = isolated(&["rex", "devices", "disable", "Lab"], state.path());
    assert_eq!(disabled.status.code(), Some(0), "{disabled:?}");
    let saved = std::fs::read_to_string(&hosts).unwrap();
    assert!(saved.contains(r#""enabled":false"#), "{saved}");
    // The preference is kept and does not act until the device is enabled.
    assert!(saved.contains(r#""automatic":true"#), "{saved}");
    let restore = std::fs::read_to_string(state.path().join("spaceport/rex-restore.json")).unwrap();
    assert!(!restore.contains(r#""target":"lab""#), "{restore}");
    assert!(restore.contains(r#""target":"box""#), "{restore}");

    // The listing names the switch, and never claims a paused automatic
    // connection still opens the device.
    let listed = isolated(&["rex", "devices", "list"], state.path());
    let text = String::from_utf8_lossy(&listed.stdout);
    assert!(
        text.contains("Lab  lab  disabled  automatic on (paused)"),
        "{text}"
    );
    let rows = json(&isolated(
        &["rex", "devices", "list", "--json"],
        state.path(),
    ));
    assert_eq!(rows[0]["enabled"], false, "{rows}");
    assert_eq!(rows[0]["automatic"], true, "{rows}");

    let shown = isolated(&["rex", "devices", "show", "Lab"], state.path());
    let text = String::from_utf8_lossy(&shown.stdout);
    assert!(text.contains("enabled  off"), "{text}");
    assert!(
        text.contains("automatic  on (paused: the device is disabled)"),
        "{text}"
    );
    let device = json(&isolated(
        &["rex", "devices", "show", "Lab", "--json"],
        state.path(),
    ));
    assert_eq!(device["enabled"], false, "{device}");
    // The switch is the client's alone: who the device is stays as it was.
    assert_eq!(device["account"], "alex", "{device}");
    assert_eq!(device["host_id"], "machine", "{device}");

    // An enabled device writes the record it always did, and saving back no
    // layout: only a quit that watched the device live records one.
    let enabled = isolated(&["rex", "devices", "enable", "Lab"], state.path());
    assert_eq!(enabled.status.code(), Some(0), "{enabled:?}");
    let saved = std::fs::read_to_string(&hosts).unwrap();
    assert!(!saved.contains(r#""enabled""#), "{saved}");
    let listed = isolated(&["rex", "devices", "list"], state.path());
    let text = String::from_utf8_lossy(&listed.stdout);
    assert!(text.contains("Lab  lab  automatic"), "{text}");
    let shown = isolated(&["rex", "devices", "show", "Box"], state.path());
    let text = String::from_utf8_lossy(&shown.stdout);
    assert!(text.contains("enabled  on"), "{text}");
}

/// A proposal is the one device command that asks the running app, so with no
/// app it is the transport exit 3 and the saved catalog is untouched.
#[test]
fn a_proposed_device_without_the_running_app_exits_3_and_changes_nothing() {
    let state = root("spcli-devices-propose");
    let hosts = catalog(state.path());
    let before = std::fs::read_to_string(&hosts).unwrap();
    let output = isolated(
        &[
            "rex",
            "devices",
            "propose",
            "alex@lab",
            "--label",
            "Lab",
            "--expected-host-id",
            "machine",
            "--expected-account",
            "alex",
            "--json",
        ],
        state.path(),
    );
    assert_eq!(output.status.code(), Some(3), "{output:?}");
    assert_eq!(json(&output)["error"]["code"], "not_running");
    assert_eq!(std::fs::read_to_string(&hosts).unwrap(), before);
}
