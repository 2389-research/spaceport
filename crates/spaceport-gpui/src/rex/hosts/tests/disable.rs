//! A disabled device stays saved, opens nothing, and comes back as it was.
use super::*;

/// One device's saved layout, as the quit that wrote the record left it.
fn layout(target: &str) -> Value {
    json!({
        "pane": "b",
        "pane_label": "docs",
        "scroll": 0,
        "tab": "w",
        "target": target,
        "workspace": "s",
        "workspace_label": "studio",
    })
}

/// The layout record a quit leaves in the catalog's own directory.
fn restore(dir: &Path) -> anyhow::Result<Value> {
    Ok(serde_json::from_slice(&fs::read(
        dir.join("rex-restore.json"),
    )?)?)
}

#[test]
fn a_disabled_device_pauses_its_automatic_connection_and_keeps_the_record() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    let saved = host("lab", "Lab");
    save_in(dir, &saved)?;
    update_in(
        dir,
        Mutation::SetAutomatic {
            on: true,
            target: "lab".into(),
        },
    )?;
    assert_eq!(automatic_targets(dir)?, ["lab"]);
    let disabled = update_in(
        dir,
        Mutation::SetEnabled {
            on: false,
            target: "lab".into(),
        },
    )?;
    // The record is still the device it was: the switch decides whether
    // Spaceport may open it, never who it is.
    assert_eq!(disabled.len(), 1);
    assert!(!disabled[0].enabled);
    assert_eq!(disabled[0].target, saved.target);
    assert_eq!(disabled[0].account(), saved.account());
    assert_eq!(disabled[0].host_id(), saved.host_id());
    // The automatic preference is kept and no longer in force, so no launch,
    // restore or watch treats this device as one that connects by itself.
    assert!(disabled[0].automatic);
    assert!(!disabled[0].automatic_active());
    assert!(automatic_targets(dir)?.is_empty());
    assert_eq!(load_from(dir)?, disabled);
    let enabled = update_in(
        dir,
        Mutation::SetEnabled {
            on: true,
            target: "lab".into(),
        },
    )?;
    assert!(enabled[0].enabled);
    assert!(enabled[0].automatic_active());
    assert_eq!(automatic_targets(dir)?, ["lab"]);
    assert_eq!(load_from(dir)?, enabled);
    Ok(())
}

#[test]
fn the_switch_is_written_only_when_it_says_something() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    let saved = host("lab", "Lab");
    save_in(dir, &saved)?;
    // An enabled device is the file it always was, so an upgrade rewrites
    // nothing and every reader of the old shape still reads this one.
    let text = fs::read_to_string(dir.join(FILE))?;
    assert!(!text.contains("\"enabled\""), "{text}");
    update_in(
        dir,
        Mutation::SetEnabled {
            on: false,
            target: "lab".into(),
        },
    )?;
    assert!(
        fs::read_to_string(dir.join(FILE))?.contains("\"enabled\":false"),
        "a disabled device did not record the switch"
    );
    update_in(
        dir,
        Mutation::SetEnabled {
            on: true,
            target: "lab".into(),
        },
    )?;
    let text = fs::read_to_string(dir.join(FILE))?;
    assert!(!text.contains("\"enabled\""), "{text}");
    assert_eq!(load_from(dir)?, [saved]);
    Ok(())
}

/// A catalog saved before the switch existed: the records hold no such field,
/// so nothing an upgrade does disables a device.
#[test]
fn an_older_record_reads_as_enabled() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    let saved = host("lab", "Lab");
    spaceport_state_file::write(&dir.join(FILE), std::slice::from_ref(&saved))?;
    let loaded = load_from(dir)?;
    assert_eq!(loaded, std::slice::from_ref(&saved));
    assert!(loaded[0].enabled);
    assert_eq!(automatic_targets(dir)?, Vec::<String>::new());
    Ok(())
}

#[test]
fn disabling_a_device_drops_the_layout_a_restart_would_open() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    save_in(dir, &host("lab", "Lab"))?;
    save_in(dir, &host("box", "Box"))?;
    spaceport_state_file::write(
        &dir.join("rex-restore.json"),
        &json!({
            "devices": [layout("lab"), layout("box")],
            "saved_at": 7,
            "schema": "rex.restore.v1",
        }),
    )?;
    update_in(
        dir,
        Mutation::SetEnabled {
            on: false,
            target: "lab".into(),
        },
    )?;
    // A disabled device is never restored, so the layout it left can open
    // nowhere; the other device's stays exactly as it was.
    let record = restore(dir)?;
    assert_eq!(record["devices"].as_array().map(Vec::len), Some(1));
    assert_eq!(record["devices"][0]["target"], json!("box"));
    // Switching it back on saves nothing back: the pane it left is gone.
    update_in(
        dir,
        Mutation::SetEnabled {
            on: true,
            target: "lab".into(),
        },
    )?;
    assert_eq!(restore(dir)?, record);
    Ok(())
}

#[test]
fn the_switch_is_not_a_server_identity() -> anyhow::Result<()> {
    let mut saved = host("alex@lab", "Lab");
    saved.enabled = false;
    assert!(saved.same_device(&host("alex@lab", "Renamed")));
    assert!(!saved.same_device(&host("other", "Lab")));
    saved.verify(&serde_json::to_vec(&probe())?)?;
    // A moved address is still the same device, and moving it is not a reason
    // to start opening one that was switched off.
    let readdressed = saved.readdressed(host("alex@bench", "Lab"))?;
    assert!(!readdressed.enabled);
    assert!(!readdressed.automatic);
    Ok(())
}
