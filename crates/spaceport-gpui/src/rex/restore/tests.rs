// ABOUTME: Exercise the saved Rex layout: what a quit records, and what a fresh roster may open.
// ABOUTME: Use explicit temporary directories and rosters for every read, write and check.
use super::*;
use crate::rex::tests::surface;
use serde_json::{Value, json};
use spaceport_control_protocol::protocol::rex::Failure;
use std::os::unix::fs::PermissionsExt;

mod disabled;
mod focus;
mod forced_exit;
mod forget;
mod live;
mod merge;

fn probe() -> Value {
    json!({
        "account": "alex", "api_revision": 31, "host_id": "machine",
        "endpoint": "unix:///run/user/1000/rex/server.sock",
        "instance_id": "first-run", "rex_version": "1.0.1",
        "principal": {"kind": "peer", "transport": "unix", "uid": 1000, "gid": 10}
    })
}

pub(crate) fn host(target: &str, automatic: bool) -> Host {
    let mut host = Host::new(target, "Lab", &serde_json::to_vec(&probe()).unwrap()).unwrap();
    host.automatic = automatic;
    host
}

/// Two sessions, each with its own window, so a record can be checked against
/// a roster that still has one device's place and has lost another's.
pub(crate) fn roster(session_label: &str, pane_label: &str) -> Observation {
    let block = |id: &str, label: &str, layer: &str| {
        json!({
            "block_id": id, "label": label, "creator_name": "com.superlogical.terminal",
            "window_id": "w", "layer_id": layer,
            "status": {"records":[
                {"effective_app":"pi","state":"idle","updated_at":"now"}
            ]}
        })
    };
    let bytes = serde_json::to_vec(&json!({
        "account":"guest","api_revision":31,"endpoint":"unix:///demo",
        "host_id":"host","instance_id":"i","rex_version":"1.0.1",
        "principal":{"uid":22,"gid":1,"kind":"peer","transport":"unix"},
        "sessions":[
            {"session_id":"s","label":session_label,"member_count":1,"revision":3,"blocks":[
                block("a", "shell", "l"), block("b", pane_label, "m")
            ]},
            {"session_id":"t","label":"logs","member_count":1,"revision":1,"blocks":[
                block("c", "tail", "l")
            ]}
        ]
    }))
    .unwrap();
    Observation::prepare(&spaceport_rex_client::Roster::decode(&bytes).unwrap()).unwrap()
}

/// A device whose server restarted with no sessions at all, which is what an
/// offline device and a fresh server both look like to this reader.
fn empty_roster() -> Observation {
    let bytes = serde_json::to_vec(&json!({
        "account":"guest","api_revision":31,"endpoint":"unix:///demo",
        "host_id":"host","instance_id":"i","rex_version":"1.0.1",
        "principal":{"uid":22,"gid":1,"kind":"peer","transport":"unix"},
        "sessions":[]
    }))
    .unwrap();
    Observation::prepare(&spaceport_rex_client::Roster::decode(&bytes).unwrap()).unwrap()
}

pub(crate) fn saved(target: &str) -> Saved {
    Saved {
        pane: "b".into(),
        pane_label: "docs".into(),
        scroll: 0,
        tab: "w".into(),
        target: target.into(),
        workspace: "s".into(),
        workspace_label: "studio".into(),
    }
}

pub(crate) fn saved_record(devices: Vec<Saved>) -> Record {
    Record {
        devices,
        saved_at: 7,
        schema: SCHEMA.into(),
    }
}

pub(crate) fn key(pane: &str) -> Key {
    ("s".into(), pane.into())
}

/// A live device with a verified roster, its keyboard in pane `pane`.
fn live(target: &str, observation: Observation, pane: &str, cx: &mut App) {
    let mut monitor = Monitor {
        device: Some(target.into()),
        ..Monitor::default()
    };
    monitor.publish(observation);
    assert!(monitor.select(&key(pane), surface()));
    monitor.register(cx);
}

#[gpui::test]
async fn a_device_behind_the_one_on_screen_keeps_its_own_pane(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| {
        cx.set_global(RexDevices::with_hosts(vec![host("lab", true)]));
        // A shared window shows Herdr, or another device, while this one keeps
        // the selection its user left it on.
        let mut monitor = Monitor::alongside_herdr();
        monitor.device = Some("lab".into());
        monitor.publish(roster("studio", "docs"));
        assert!(monitor.select(&key("b"), surface()));
        // A device moves behind another with its selection intact, which is
        // what `Monitor::foreground` leaves when it swaps in the next device.
        monitor.view = crate::rex::View::Herdr;
        assert!(!monitor.visible());
        monitor.register(cx);
        assert_eq!(capture(cx).devices, [saved("lab")]);
    });
}

#[gpui::test]
async fn a_clean_quit_records_the_pane_the_user_was_in(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| {
        cx.set_global(RexDevices::with_hosts(vec![host("lab", true)]));
        live("lab", roster("studio", "docs"), "b", cx);
        let record = capture(cx);
        assert_eq!(record.devices, [saved("lab")]);
        // A save records only the verified IDs and labels: no terminal
        // contents, no pending keys, no secrets and no connection ticket.
        assert_eq!(
            serde_json::to_value(&record).unwrap(),
            json!({
                "schema":"rex.restore.v1","saved_at":record.saved_at,
                "devices":[{"pane":"b","pane_label":"docs","tab":"w","target":"lab",
                    "workspace":"s","workspace_label":"studio"}]
            })
        );
    });
}

#[gpui::test]
async fn a_device_with_automatic_off_or_a_lost_roster_is_not_recorded(
    cx: &mut gpui::TestAppContext,
) {
    cx.update(|cx| {
        cx.set_global(RexDevices::with_hosts(vec![host("lab", false)]));
        live("lab", roster("studio", "docs"), "b", cx);
        assert!(capture(cx).devices.is_empty());
        // A device that stopped being live is not what the next launch opens.
        cx.set_global(RexDevices::with_hosts(vec![host("lab", true)]));
        Monitor::current_mut(cx).fail(Failure::AuthorizationDenied);
        assert!(capture(cx).devices.is_empty());
    });
}

#[test]
fn a_torn_or_foreign_record_is_nothing_to_restore() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    let complete = serde_json::to_vec(&saved_record(vec![saved("lab")]))?;
    // The write is a replace, so a forced exit leaves either the whole
    // previous record or none: every prefix of a new one is refused.
    for torn in [complete[..complete.len() / 2].to_vec(), b"{".to_vec()] {
        fs::write(dir.join(FILE), &torn)?;
        fs::set_permissions(dir.join(FILE), fs::Permissions::from_mode(0o600))?;
        assert!(load_from(dir).is_err());
    }
    let mut unknown = serde_json::to_value(saved_record(vec![saved("lab")]))?;
    unknown["devices"][0]["contents"] = json!("secret");
    let mut private = serde_json::to_value(saved_record(vec![saved("lab")]))?;
    private["devices"][0]["ticket"] = json!("t");
    for foreign in [unknown, private] {
        fs::write(dir.join(FILE), serde_json::to_vec(&foreign)?)?;
        assert!(load_from(dir).is_err());
    }
    // A directory that does not exist yet holds nothing, which is not an error.
    assert_eq!(load_from(&dir.join("state"))?, None);
    Ok(())
}

#[test]
fn a_previous_schema_is_refused_rather_than_guessed() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    let mut older = serde_json::to_value(saved_record(vec![saved("lab")]))?;
    older["schema"] = json!("rex.restore.v0");
    fs::write(dir.join(FILE), serde_json::to_vec(&older)?)?;
    fs::set_permissions(dir.join(FILE), fs::Permissions::from_mode(0o600))?;
    assert!(matches!(load_from(dir), Err(Error::Unsupported)));
    // A record with no schema at all is a shape this version never wrote.
    older.as_object_mut().unwrap().remove("schema");
    fs::write(dir.join(FILE), serde_json::to_vec(&older)?)?;
    assert!(matches!(load_from(dir), Err(Error::Corrupt)));
    Ok(())
}

#[test]
fn an_invalid_or_public_file_is_refused_and_never_rewritten() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    let file = dir.join(FILE);
    save_in(dir, &saved_record(vec![saved("lab")]))?;
    let complete = fs::read(&file)?;
    assert_eq!(fs::metadata(&file)?.mode() & 0o077, 0);
    // A record the writer would refuse leaves the file on disk as it was.
    let mut invalid = saved("lab");
    invalid.pane = " b".into();
    assert!(matches!(
        save_in(dir, &saved_record(vec![invalid])),
        Err(Error::Invalid)
    ));
    let duplicate = saved_record(vec![saved("lab"), saved("lab")]);
    assert!(matches!(save_in(dir, &duplicate), Err(Error::Duplicate)));
    let crowded = saved_record(
        (0..=MAX_DEVICES)
            .map(|n| saved(&format!("lab{n}")))
            .collect(),
    );
    assert!(matches!(save_in(dir, &crowded), Err(Error::Limit)));
    assert_eq!(fs::read(&file)?, complete);
    // The replace is atomic and leaves no sibling behind.
    assert_eq!(fs::read_dir(dir)?.count(), 1);
    // A file another account could read is not one this app trusts.
    fs::set_permissions(&file, fs::Permissions::from_mode(0o644))?;
    assert!(matches!(load_from(dir), Err(Error::UnsafePath)));
    fs::remove_file(&file)?;
    fs::create_dir(&file)?;
    assert!(matches!(load_from(dir), Err(Error::UnsafePath)));
    Ok(())
}

#[test]
fn a_saved_layout_round_trips_with_and_without_a_scroll_anchor() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    let mut scrolled = saved("lab");
    scrolled.scroll = 40;
    let record = saved_record(vec![saved("one"), scrolled]);
    save_in(dir, &record)?;
    assert_eq!(load_from(dir)?, Some(record));
    let text = fs::read_to_string(dir.join(FILE))?;
    // The live bottom is the default, so it is not written.
    assert!(text.contains("\"scroll\":40"));
    assert_eq!(text.matches("\"scroll\"").count(), 1);
    Ok(())
}

#[test]
fn each_device_resumes_on_its_own_roster() {
    let record = saved_record(vec![saved("lab"), saved("bench")]);
    // An offline device has no roster at all, so both are told the pane is
    // gone rather than being handed the other's terminal.
    let offline = empty_roster();
    assert_eq!(record.resume("lab", &offline), Resume::Missing);
    assert_eq!(record.resume("bench", &offline), Resume::Missing);
    // A device the record never named restores nothing at all.
    assert_eq!(
        record.resume("loft", &roster("studio", "docs")),
        Resume::None
    );
    let online = roster("studio", "docs");
    assert_eq!(
        record.resume("lab", &online),
        Resume::Open {
            key: key("b"),
            scroll: 0
        }
    );
    let mut scrolled = saved("lab");
    scrolled.scroll = 12;
    assert_eq!(
        saved_record(vec![scrolled]).resume("lab", &online),
        Resume::Open {
            key: key("b"),
            scroll: 12
        }
    );
}

#[test]
fn reused_ids_are_refused_instead_of_opened() {
    let record = saved_record(vec![saved("lab")]);
    // A restarted server that reused the session ID for another workspace
    // answers to another label. Nothing opens in its place.
    assert_eq!(
        record.resume("lab", &roster("other-project", "docs")),
        Resume::Replaced
    );
    // The same workspace and window, but the block the record names now
    // belongs to a different terminal.
    assert_eq!(
        record.resume("lab", &roster("studio", "build")),
        Resume::Replaced
    );
    // A label the server reported as empty is no evidence either way, so the
    // IDs alone decide.
    let mut unlabelled = saved("lab");
    unlabelled.pane_label.clear();
    assert_eq!(
        saved_record(vec![unlabelled]).resume("lab", &roster("studio", "build")),
        Resume::Open {
            key: key("b"),
            scroll: 0
        }
    );
    // A recorded window the roster does not have is a pane that left its tab.
    let mut moved = saved("lab");
    moved.tab = "elsewhere".into();
    assert_eq!(
        saved_record(vec![moved]).resume("lab", &roster("studio", "docs")),
        Resume::Missing
    );
}
