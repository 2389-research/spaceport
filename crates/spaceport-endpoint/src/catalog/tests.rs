#![allow(clippy::unwrap_used)]
use super::*;
use std::process::Command;

/// One saved SSH host, for the tests that only care which devices exist.
fn host(id: &str, enabled: bool) -> SavedHost {
    SavedHost {
        id: id.into(),
        label: id.into(),
        target: format!("user@{id}"),
        session: "default".into(),
        enabled,
    }
}

/// An edit whose outcome is unknown asks for a load now, not after the
/// usual wait, so the saved devices themselves answer it.
#[test]
fn a_reload_reads_the_saved_devices_on_the_next_poll() {
    let mut catalog = Catalog::new(&ConnectTarget::Local);
    catalog.next_poll = Instant::now() + Duration::from_secs(2);
    catalog.reload();
    assert!(catalog.next_poll <= Instant::now());
}

#[test]
fn explicit_socket_never_reads_shared_catalog() {
    let mut catalog = Catalog::new(&ConnectTarget::Socket("/unused.sock".into()));
    assert!(catalog.poll().is_none());
    assert!(catalog.pending.is_none());
    catalog.choose(LOCAL);
    assert!(catalog.queued_write.is_none());
    assert!(catalog.poll_write().is_none());
    assert!(catalog.writing.is_none());
    assert!(
        Catalog::new(&ConnectTarget::Session {
            name: "test".into(),
            development: true
        })
        .development
            == Some(true)
    );
}

#[test]
fn selection_writes_are_serialized_and_failure_keeps_the_ui_choice() {
    let mut catalog = Catalog::new(&ConnectTarget::Local);
    let (tx, rx) = mpsc::sync_channel(1);
    catalog.writing = Some(rx);
    catalog.choose("ssh:first");
    catalog.choose(LOCAL);
    catalog.choose("ssh:last");
    assert!(catalog.poll_write().is_none());
    assert!(catalog.writing.is_some());
    assert_eq!(catalog.queued_write, Some(Some("ssh:last".into())));
    // Simulate a failed worker without accessing the real user's state root.
    catalog.queued_write = None;
    tx.send(Err(std::io::Error::other("disk unavailable").into()))
        .unwrap();
    assert!(
        matches!(catalog.poll_write(), Some(Error::Worker(error)) if error.to_string() == "disk unavailable")
    );
    assert!(catalog.writing.is_none());
    assert_eq!(catalog.desired.as_deref(), Some("ssh:last"));
    assert!(!catalog.restore_pending);
}

#[test]
fn disconnected_catalog_and_selection_workers_clear_state_and_recover() {
    let mut catalog = Catalog::new(&ConnectTarget::Local);

    // Panicked/disconnected catalog worker clears `pending`, schedules next poll,
    // and surfaces an error instead of wedging future polls forever.
    let (tx, rx) = mpsc::sync_channel::<Result<CatalogUpdate>>(1);
    drop(tx);
    catalog.pending = Some(rx);
    let outcome = catalog.poll();
    assert!(
        matches!(
            outcome,
            Some(Err(Error::Worker(error))) if error.kind() == std::io::ErrorKind::BrokenPipe
        ),
        "disconnected catalog worker must report an error"
    );
    assert!(catalog.pending.is_none());
    assert!(catalog.next_poll > Instant::now());

    // Subsequent loads work normally once `pending` is cleared.
    let (tx, rx) = mpsc::sync_channel(1);
    tx.send(Ok(CatalogUpdate {
        hosts: vec![host("recovered", true)],
        wsl: Vec::new(),
        selection: None,
    }))
    .unwrap();
    catalog.pending = Some(rx);
    let recovered = catalog.poll().unwrap().unwrap();
    assert_eq!(recovered.hosts.len(), 1);
    assert_eq!(recovered.hosts[0].id, "recovered");
    assert!(catalog.pending.is_none());

    // Panicked/disconnected selection worker clears `writing` and reports error.
    let (tx, rx) = mpsc::sync_channel::<Result<()>>(1);
    drop(tx);
    catalog.writing = Some(rx);
    let write_error = catalog.poll_write();
    assert!(
        matches!(
            write_error,
            Some(Error::Worker(error)) if error.kind() == std::io::ErrorKind::BrokenPipe
        ),
        "disconnected selection worker must report an error"
    );
    assert!(catalog.writing.is_none());

    // Subsequent writes are not wedged.
    let (tx, rx) = mpsc::sync_channel(1);
    tx.send(Ok(())).unwrap();
    catalog.writing = Some(rx);
    assert!(catalog.poll_write().is_none());
    assert!(catalog.writing.is_none());
}

#[test]
fn desired_selection_is_client_local_and_catalog_changes_cancel_stale_restore() {
    let update = |enabled, selection| CatalogUpdate {
        hosts: vec![host("a", enabled)],
        wsl: Vec::new(),
        selection,
    };
    let mut first = Catalog::new(&ConnectTarget::Local);
    let mut second = Catalog::new(&ConnectTarget::Local);
    first.accept(&update(true, Some(Some("ssh:a".into()))));
    second.accept(&update(true, Some(Some("ssh:a".into()))));
    second.choose(LOCAL);
    first.accept(&update(true, Some(None)));
    assert_eq!(first.desired.as_deref(), Some("ssh:a"));
    assert!(first.restore_pending);
    assert_eq!(second.desired, None);
    first.accept(&update(false, None));
    assert_eq!(first.desired, None);
    assert!(!first.restore_pending);
    first.accept(&update(true, None));
    assert!(!first.restore_pending);
    let mut clicked = Catalog::new(&ConnectTarget::Local);
    clicked.choose(LOCAL);
    clicked.accept(&update(true, Some(Some("ssh:a".into()))));
    assert_eq!(
        clicked.desired, None,
        "late startup read cannot undo a click"
    );
    assert_eq!(clicked.queued_write, Some(None));
    second.choose("ssh:a");
    second.accept(&CatalogUpdate {
        hosts: vec![],
        wsl: Vec::new(),
        selection: None,
    });
    assert_eq!(second.desired, None);
}

#[test]
fn startup_catalog_leaves_private_old_container_file_byte_for_byte() {
    if let Some(path) = std::env::var_os("SPACEPORT_OLD_CONTAINER_FIXTURE") {
        let update = load(false, true).unwrap();
        assert!(update.hosts.is_empty());
        assert!(update.wsl.is_empty());
        assert_eq!(update.selection, Some(None));
        assert_eq!(devices(update.hosts, update.wsl).len(), 0);
        assert!(std::fs::metadata(path).unwrap().is_file());
        return;
    }
    let home = tempfile::tempdir().unwrap();
    let state = home.path().join("state").join("spaceport");
    std::fs::create_dir_all(&state).unwrap();
    let path = state.join("cloud-devices.json");
    let bytes =
        br#"{"version":1,"devices":[{"provider":"container","account":"local","id":"old","machine":"saved-machine","session":"saved-session","label":"Old Container","unknown":{"keep":true}}]}"#;
    std::fs::write(&path, bytes).unwrap();
    let test = format!(
        "{}::startup_catalog_leaves_private_old_container_file_byte_for_byte",
        module_path!()
    );
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", &test, "--nocapture"])
        .env("HOME", home.path())
        .env("XDG_CONFIG_HOME", home.path().join("config"))
        .env("XDG_STATE_HOME", home.path().join("state"))
        .env("SPACEPORT_OLD_CONTAINER_FIXTURE", &path)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}

mod storage_warning;
mod wsl;
