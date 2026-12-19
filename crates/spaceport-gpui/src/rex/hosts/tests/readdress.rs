// ABOUTME: Check a saved device's new address replaces only the address.
// ABOUTME: Prove a record that answers as another server, or a taken address, leaves the old one.
use super::*;

/// The record a checked address answered as: the same account and server, so
/// only the way it is reached differs.
fn addressed(target: &str) -> Host {
    host(target, "Lab")
}

#[test]
fn a_checked_address_replaces_the_address_and_keeps_the_rest() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    let saved = host("lab", "Lab");
    save_in(dir, &saved)?;
    save_in(dir, &host("office", "Office"))?;
    update_in(
        dir,
        Mutation::SetAutomatic {
            on: true,
            target: "lab".into(),
        },
    )?;
    let checked = update_in(
        dir,
        Mutation::Readdress {
            // A readdress never renames, so a label the panel did not type is
            // not what the record takes.
            addressed: host("bench", "Bench"),
            target: "lab".into(),
        },
    )?;
    // The device keeps its place in the list, so the order Spaceport opens
    // saved devices in survives a changed address.
    let order = |hosts: &[Host]| hosts.iter().map(|h| h.target.clone()).collect::<Vec<_>>();
    assert_eq!(order(&checked), ["bench", "office"]);
    let record = &checked[0];
    assert_eq!(record.label, "Lab");
    assert_eq!(record.account, saved.account);
    assert_eq!(record.host_id, saved.host_id);
    assert_eq!(record.uid, saved.uid);
    // The new address proves it is the same Rex server, not that the person
    // wanted this one opened by itself: the preference saved for the old
    // address does not travel with the record.
    assert!(!record.automatic);
    // What the move does leave is one question: the next Connect is the
    // person's to answer, wherever it is asked from.
    assert!(record.unconfirmed);
    assert_eq!(load_from(dir)?, checked);
    // The old address names nothing now, so a device saved under it is gone
    // rather than reachable two ways.
    assert!(matches!(resolve_in(&checked, "lab"), Err(Error::Missing)));
    resolve_in(&checked, "bench")?;
    Ok(())
}

/// The Add Device form and a changed address ask one function what an address
/// is, so the panel cannot accept what the form would refuse.
#[test]
fn an_address_is_written_the_one_way_this_client_writes_one() -> anyhow::Result<()> {
    assert_eq!(address(" local ")?, "local://");
    assert_eq!(
        address("https://Studio.Example.ts.net/")?,
        "https://studio.example.ts.net"
    );
    assert_eq!(address("alex@lab")?, "alex@lab");
    assert_eq!(
        address("unix:///run/user/1000/rex/server.sock")?,
        "unix:///run/user/1000/rex/server.sock"
    );
    for refused in [
        "",
        "   ",
        "not an address\u{7}",
        "-V",
        "unix://../server.sock",
    ] {
        assert!(
            matches!(address(refused), Err(Error::Invalid)),
            "{refused:?} was taken as an address"
        );
    }
    Ok(())
}

#[test]
fn a_record_that_answers_as_another_server_is_refused() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    save_in(dir, &host("lab", "Lab"))?;
    let before = fs::read(dir.join(FILE))?;
    let mut other = probe();
    other["host_id"] = json!("another-machine");
    let elsewhere = Host::new("bench", "Lab", &serde_json::to_vec(&other)?)?;
    assert!(matches!(
        update_in(
            dir,
            Mutation::Readdress {
                addressed: elsewhere,
                target: "lab".into(),
            }
        ),
        Err(Error::Identity)
    ));
    // Another account on the same machine is another device too.
    let mut account = probe();
    account["account"] = json!("pat");
    let other_account = Host::new("bench", "Lab", &serde_json::to_vec(&account)?)?;
    assert!(matches!(
        update_in(
            dir,
            Mutation::Readdress {
                addressed: other_account,
                target: "lab".into(),
            }
        ),
        Err(Error::Identity)
    ));
    assert_eq!(fs::read(dir.join(FILE))?, before);
    // A refusal is no move: neither the launch preference nor the question a
    // move would raise changed.
    let kept = load_from(dir)?;
    assert!(!kept[0].automatic);
    assert!(!kept[0].unconfirmed);
    Ok(())
}

#[test]
fn an_address_another_saved_device_answers_to_is_refused() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    save_in(dir, &host("lab", "Lab"))?;
    save_in(dir, &host("office", "Office"))?;
    update_in(
        dir,
        Mutation::SetAutomatic {
            on: true,
            target: "lab".into(),
        },
    )?;
    let before = fs::read(dir.join(FILE))?;
    assert!(matches!(
        update_in(
            dir,
            Mutation::Readdress {
                addressed: addressed("office"),
                target: "lab".into(),
            }
        ),
        Err(Error::Conflict)
    ));
    assert_eq!(fs::read(dir.join(FILE))?, before);
    // The device the move was refused for still opens by itself, and nothing
    // asks about a Connect the person never made.
    assert!(load_from(dir)?[0].automatic);
    assert!(!load_from(dir)?[0].unconfirmed);
    // The label stays taken as well: a readdress never renames, so a checked
    // record whose label is another device's is still a conflict on the target
    // it would replace.
    assert_eq!(load_from(dir)?.len(), 2);
    Ok(())
}

/// A device that is no longer saved, and an address that is not one, are both
/// refused before anything is dialed.
#[test]
fn a_change_is_refused_before_it_dials_when_it_cannot_be_one() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    save_in(dir, &host("lab", "Lab"))?;
    let before = fs::read(dir.join(FILE))?;
    assert!(matches!(
        readdress_at(dir, "gone", "bench"),
        Err(Error::Missing)
    ));
    assert!(matches!(
        readdress_at(dir, "lab", "not an address\u{7}"),
        Err(Error::Invalid)
    ));
    assert_eq!(fs::read(dir.join(FILE))?, before);
    Ok(())
}

#[test]
fn a_checked_address_for_a_device_that_is_gone_is_refused() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    save_in(dir, &host("lab", "Lab"))?;
    let before = fs::read(dir.join(FILE))?;
    assert!(matches!(
        update_in(
            dir,
            Mutation::Readdress {
                addressed: addressed("bench"),
                target: "gone".into(),
            }
        ),
        Err(Error::Missing)
    ));
    assert_eq!(fs::read(dir.join(FILE))?, before);
    Ok(())
}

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
fn a_readdress_moves_the_layout_a_restart_would_open() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    save_in(dir, &host("lab", "Lab"))?;
    save_in(dir, &host("box", "Box"))?;
    spaceport_state_file::write(
        &dir.join("rex-restore.json"),
        &json!({
            "devices": [layout("lab"), layout("bench"), layout("box")],
            "saved_at": 7,
            "schema": "rex.restore.v1",
        }),
    )?;
    update_in(
        dir,
        Mutation::Readdress {
            addressed: addressed("bench"),
            target: "lab".into(),
        },
    )?;
    let record: Value = serde_json::from_slice(&fs::read(dir.join("rex-restore.json"))?)?;
    let targets: Vec<&str> = record["devices"]
        .as_array()
        .map(|devices| {
            devices
                .iter()
                .filter_map(|saved| saved["target"].as_str())
                .collect()
        })
        .unwrap_or_else(|| panic!("the layout record holds devices"));
    // The device's own entry moved to the address it answers at now; the
    // entry that already named the new address was the same server's and
    // gave way to it, and another device's layout is untouched.
    assert_eq!(targets, vec!["bench", "box"]);
    Ok(())
}

#[test]
fn a_readdress_leaves_a_layout_record_that_names_another_device_as_it_was() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    save_in(dir, &host("lab", "Lab"))?;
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
        Mutation::Readdress {
            addressed: addressed("bench"),
            target: "lab".into(),
        },
    )?;
    assert_eq!(fs::read(dir.join("rex-restore.json"))?, before);
    Ok(())
}

/// A catalog saved before the question existed: the records hold no such
/// field, so an upgrade asks nobody anything. Answering a Connect is what
/// writes the field out, and the record that carries it reads as confirmed.
#[test]
fn a_record_saved_before_the_question_reads_as_confirmed() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    save_in(dir, &host("lab", "Lab"))?;
    let text = fs::read_to_string(dir.join(FILE))?;
    assert!(!text.contains("unconfirmed"), "{text}");
    assert!(!load_from(dir)?[0].unconfirmed);
    // The answer a person gives is cleared from the catalog, not written into
    // it: an answered record is indistinguishable from one never asked.
    let answered = update_in(
        dir,
        Mutation::ConfirmConnect {
            target: "lab".into(),
        },
    )?;
    assert!(!answered[0].unconfirmed);
    assert_eq!(load_from(dir)?, answered);
    assert!(!fs::read_to_string(dir.join(FILE))?.contains("unconfirmed"));
    Ok(())
}

/// What a readdress writes is what the next launch reads: the file says the
/// question is open, and the record it loads asks the same.
#[test]
fn a_readdressed_record_reads_back_as_pending() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    save_in(dir, &host("lab", "Lab"))?;
    update_in(
        dir,
        Mutation::SetAutomatic {
            on: true,
            target: "lab".into(),
        },
    )?;
    let moved = update_in(
        dir,
        Mutation::Readdress {
            addressed: addressed("bench"),
            target: "lab".into(),
        },
    )?;
    let text = fs::read_to_string(dir.join(FILE))?;
    assert!(text.contains("\"unconfirmed\":true"), "{text}");
    assert!(!text.contains("\"automatic\":true"), "{text}");
    assert_eq!(load_from(dir)?, moved);
    let record = &moved[0];
    assert_eq!(record.target, "bench");
    assert!(record.unconfirmed);
    assert!(!record.automatic);
    Ok(())
}

/// The launch opens only the devices that are turned on, so a record the move
/// turned off stays off until the person answers the Connect it left: turning
/// it back on first would make the next launch the thing that acts on the move.
/// Turning it off is nothing to refuse, and an answered record is an ordinary
/// device again.
#[test]
fn a_pending_record_cannot_be_turned_back_on() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    save_in(dir, &host("lab", "Lab"))?;
    save_in(dir, &host("office", "Office"))?;
    update_in(
        dir,
        Mutation::SetAutomatic {
            on: true,
            target: "lab".into(),
        },
    )?;
    update_in(
        dir,
        Mutation::Readdress {
            addressed: addressed("bench"),
            target: "lab".into(),
        },
    )?;
    let before = fs::read(dir.join(FILE))?;
    assert!(matches!(
        update_in(
            dir,
            Mutation::SetAutomatic {
                on: true,
                target: "bench".into(),
            }
        ),
        Err(Error::Unconfirmed)
    ));
    assert_eq!(fs::read(dir.join(FILE))?, before);
    let record = &load_from(dir)?[0];
    assert!(!record.automatic);
    assert!(record.unconfirmed);
    // Another device's switch still takes its answer, and off is never
    // refused: only turning a pending record on is.
    assert!(
        update_in(
            dir,
            Mutation::SetAutomatic {
                on: true,
                target: "office".into(),
            }
        )?[1]
            .automatic
    );
    update_in(
        dir,
        Mutation::SetAutomatic {
            on: false,
            target: "bench".into(),
        },
    )?;
    update_in(
        dir,
        Mutation::ConfirmConnect {
            target: "bench".into(),
        },
    )?;
    let answered = update_in(
        dir,
        Mutation::SetAutomatic {
            on: true,
            target: "bench".into(),
        },
    )?;
    assert!(answered[0].automatic);
    assert!(!answered[0].unconfirmed);
    Ok(())
}
