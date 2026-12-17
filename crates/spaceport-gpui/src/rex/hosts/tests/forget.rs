//! A forgotten device takes its restore layout with it, and no other device's.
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

#[test]
fn forgetting_a_device_drops_the_layout_a_restart_would_open() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    save_in(dir, &host("lab", "Lab"))?;
    save_in(dir, &host("box", "Box"))?;
    // The layout record lives in the same state directory as the catalog, and
    // this is how a quit writes it.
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
        Mutation::Forget {
            target: "lab".into(),
        },
    )?;
    let record: Value = serde_json::from_slice(&fs::read(dir.join("rex-restore.json"))?)?;
    assert_eq!(record["devices"].as_array().map(Vec::len), Some(1));
    assert_eq!(record["devices"][0]["target"], json!("box"));
    Ok(())
}

#[test]
fn forgetting_leaves_a_record_that_names_another_device_as_it_was() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    save_in(dir, &host("lab", "Lab"))?;
    save_in(dir, &host("box", "Box"))?;
    spaceport_state_file::write(
        &dir.join("rex-restore.json"),
        &json!({
            "devices": [layout("box")],
            "saved_at": 7,
            "schema": "rex.restore.v1",
        }),
    )?;
    let before = fs::read(dir.join("rex-restore.json"))?;
    update_in(
        dir,
        Mutation::Forget {
            target: "lab".into(),
        },
    )?;
    assert_eq!(fs::read(dir.join("rex-restore.json"))?, before);
    Ok(())
}
