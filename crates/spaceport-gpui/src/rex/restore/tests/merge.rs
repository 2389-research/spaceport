//! Reconcile the layout a quit captured with catalog edits another process made.
//! Prove a readdress, a forget and a switch survive the save, and that a plain
//! save still writes exactly what a replace did.
use super::*;

/// A catalog row under its own name, so one directory can hold more than one.
fn row(target: &str, label: &str, automatic: bool) -> Host {
    let mut host = Host::new(target, label, &serde_json::to_vec(&probe()).unwrap()).unwrap();
    host.automatic = automatic;
    host
}

/// The catalog another process saved, written by the module that owns it.
fn catalog(dir: &Path, hosts: &[Host]) -> anyhow::Result<()> {
    for host in hosts {
        crate::rex::hosts::save_in(dir, host)?;
    }
    Ok(())
}

#[test]
fn a_quit_after_a_readdress_keeps_the_moved_layout_and_drops_the_old_address() -> anyhow::Result<()>
{
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    // `rex devices readdress` moved the record to the new address and left the
    // catalog naming only that one, while the app connected at the old.
    let mut moved = saved("lab@new");
    moved.scroll = 40;
    save_in(dir, &saved_record(vec![moved.clone()]))?;
    catalog(dir, &[row("lab@new", "Lab", true)])?;
    merge_in(dir, &saved_record(vec![saved("lab@old")]))?;
    assert_eq!(
        load_from(dir)?
            .unwrap_or_else(|| panic!("the save wrote no record"))
            .devices,
        [moved]
    );
    Ok(())
}

#[test]
fn a_quit_after_a_forget_does_not_write_the_layout_back() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    // The command pruned the forgotten device's layout and dropped its row.
    save_in(dir, &saved_record(vec![saved("lab"), saved("box")]))?;
    assert!(forget_in(dir, "lab")?);
    catalog(dir, &[row("box", "Box", true)])?;
    // The running app still holds the device it loaded at startup.
    merge_in(dir, &saved_record(vec![saved("lab"), saved("box")]))?;
    assert_eq!(
        load_from(dir)?
            .unwrap_or_else(|| panic!("the save wrote no record"))
            .devices,
        [saved("box")]
    );
    Ok(())
}

#[test]
fn the_arrangement_the_app_saw_wins_over_the_record_for_the_same_target() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    catalog(dir, &[row("lab", "Lab", true)])?;
    // What the previous quit left, and where the pane was when this one ran.
    let mut previous = saved("lab");
    previous.pane = "a".into();
    previous.scroll = 2;
    save_in(dir, &saved_record(vec![previous]))?;
    let mut arrangement = saved("lab");
    arrangement.pane = "c".into();
    arrangement.scroll = 25;
    arrangement.workspace = "other".into();
    merge_in(dir, &saved_record(vec![arrangement.clone()]))?;
    assert_eq!(
        load_from(dir)?
            .unwrap_or_else(|| panic!("the save wrote no record"))
            .devices,
        [arrangement]
    );
    Ok(())
}

#[test]
fn a_save_with_no_edit_elsewhere_writes_what_a_replace_always_did() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let plain = tempfile::tempdir()?;
    let dir = temp.path();
    let captured = saved_record(vec![saved("lab")]);
    catalog(dir, &[row("lab", "Lab", true)])?;
    // The record the previous quit of this same pane left behind.
    save_in(dir, &captured)?;
    merge_in(dir, &captured)?;
    let merged = load_from(dir)?.unwrap_or_else(|| panic!("the save wrote no record"));
    assert_eq!(merged.devices, captured.devices);
    // The file is the one a replace of that layout writes, stamped once.
    let replaced = Record {
        devices: captured.devices.clone(),
        saved_at: merged.saved_at,
        schema: SCHEMA.to_owned(),
    };
    save_in(plain.path(), &replaced)?;
    assert_eq!(
        fs::read(dir.join(FILE))?,
        fs::read(plain.path().join(FILE))?
    );
    Ok(())
}

#[test]
fn a_device_another_process_turned_off_is_not_written_back() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    save_in(dir, &saved_record(vec![saved("lab")]))?;
    // `rex devices automatic lab off` while the app still holds it as on. The
    // record names the device the capture does, so the stale capture speaks
    // for it and it is not kept.
    catalog(dir, &[row("lab", "Lab", false), row("box", "Box", true)])?;
    merge_in(dir, &saved_record(vec![saved("lab")]))?;
    assert!(
        load_from(dir)?
            .unwrap_or_else(|| panic!("the save wrote no record"))
            .devices
            .is_empty()
    );
    Ok(())
}

#[test]
fn a_merge_is_one_atomic_replace_and_orders_the_merged_record() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    save_in(dir, &saved_record(vec![saved("lab@new")]))?;
    catalog(dir, &[row("lab@new", "Lab", true)])?;
    let captured = saved_record(vec![saved("lab@old")]);
    merge_in(dir, &captured)?;
    let merged = load_from(dir)?.unwrap_or_else(|| panic!("the save wrote no record"));
    assert_eq!(merged.devices, [saved("lab@new")]);
    // The save stamps the merged record rather than reusing either input.
    assert!(merged.saved_at > captured.saved_at);
    // A private record, and no sibling left beside it: the write was the one
    // atomic replace a save always was.
    assert_eq!(fs::metadata(dir.join(FILE))?.mode() & 0o077, 0);
    assert_eq!(fs::read_dir(dir)?.count(), 2);
    Ok(())
}

#[test]
fn a_torn_record_is_replaced_rather_than_refused() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    catalog(dir, &[row("lab", "Lab", true)])?;
    fs::write(dir.join(FILE), b"{")?;
    fs::set_permissions(dir.join(FILE), fs::Permissions::from_mode(0o600))?;
    merge_in(dir, &saved_record(vec![saved("lab")]))?;
    assert_eq!(
        load_from(dir)?
            .unwrap_or_else(|| panic!("the save wrote no record"))
            .devices,
        [saved("lab")]
    );
    Ok(())
}

#[gpui::test]
async fn a_device_the_app_saw_live_at_the_old_address_follows_the_catalog(
    cx: &mut gpui::TestAppContext,
) {
    cx.update(|cx| {
        // The app verified and watched the device at the address the command
        // has since moved the catalog away from.
        cx.set_global(RexDevices::with_hosts(vec![host("lab@old", true)]));
        live("lab@old", roster("studio", "docs"), "b", cx);
        let captured = capture(cx);
        assert_eq!(captured.devices, [saved("lab@old")]);
        let temp = tempfile::tempdir().unwrap();
        catalog(temp.path(), &[row("lab@new", "Lab", true)]).unwrap();
        merge_in(temp.path(), &captured).unwrap();
        // Its own evidence for a target nothing opens by itself does not keep
        // the entry the move left behind.
        let written = load_from(temp.path())
            .unwrap()
            .unwrap_or_else(|| panic!("the save wrote no record"));
        assert!(written.devices.is_empty());
    });
}

#[test]
fn a_merge_past_the_record_ceiling_keeps_the_captured_panes() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    // A full catalog where every device was on screen this run, over a record
    // left by the run before: the two together do not fit the record.
    let previous: Vec<Saved> = (0..MAX_DEVICES)
        .map(|n| saved(&format!("gone{n}")))
        .collect();
    save_in(dir, &saved_record(previous))?;
    let mut rows = Vec::new();
    let mut captured = Vec::new();
    for n in 0..MAX_DEVICES {
        rows.push(row(&format!("lab{n}"), &format!("Lab{n}"), true));
        captured.push(saved(&format!("lab{n}")));
    }
    catalog(dir, &rows)?;
    merge_in(dir, &saved_record(captured.clone()))?;
    // Everything the app watched is saved; the older entries go, rather than
    // the save failing and leaving no layout at all.
    assert_eq!(
        load_from(dir)?
            .unwrap_or_else(|| panic!("the save wrote no record"))
            .devices,
        captured
    );
    Ok(())
}
