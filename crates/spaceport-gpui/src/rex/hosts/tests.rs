// ABOUTME: Exercise Rex identity matching and private, atomic device storage.
// ABOUTME: Use explicit temporary directories for every read and write.
use super::*;
use serde_json::{Value, json};
use std::os::unix::fs::{PermissionsExt, symlink};

mod disable;
mod forget;
mod moved;
mod proposed;
mod readdress;
mod resolve;

fn probe() -> Value {
    json!({
        "account": "alex", "api_revision": 31, "host_id": "machine",
        "endpoint": "unix:///run/user/1000/rex/server.sock",
        "instance_id": "first-run", "rex_version": "1.0.1",
        "principal": {"kind": "peer", "transport": "unix", "uid": 1000, "gid": 10}
    })
}

fn host(target: &str, label: &str) -> Host {
    Host::new(target, label, &serde_json::to_vec(&probe()).unwrap()).unwrap()
}

#[test]
fn restart_accepts_a_fresh_instance_only_for_the_same_remote_identity() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path().join("state");
    assert!(load_from(&dir)?.is_empty());
    let saved = host("alex@lab", "Lab");
    save_in(&dir, &saved)?;
    let file = dir.join(FILE);
    assert_eq!(fs::metadata(&file)?.mode() & 0o077, 0);
    assert!(!fs::read_to_string(&file)?.contains("first-run"));
    let hosts = load_from(&dir)?;
    assert_eq!(hosts, [saved]);
    let mut next = probe();
    next["instance_id"] = json!("after-restart");
    hosts[0].verify(&serde_json::to_vec(&next)?)?;
    // A compatible upgrade can change the build and advertised maximum.
    // The control handshake still negotiates revision 31 on every connection.
    next["rex_version"] = json!("1.1.0-preview.4");
    next["api_revision"] = json!(69);
    hosts[0].verify(&serde_json::to_vec(&next)?)?;
    for (pointer, value) in [
        ("/api_revision", json!(30)),
        ("/host_id", json!("other")),
        ("/account", json!("pat")),
        ("/principal/uid", json!(1001)),
        ("/principal/gid", json!(12)),
        ("/endpoint", json!("unix:///other")),
        ("/principal/transport", json!("tcp")),
    ] {
        let mut changed = next.clone();
        *changed.pointer_mut(pointer).unwrap() = value;
        assert!(
            hosts[0].verify(&serde_json::to_vec(&changed)?).is_err(),
            "{pointer}"
        );
    }
    Ok(())
}

#[test]
fn reject_invalid_fields_before_saving() -> anyhow::Result<()> {
    let pin = serde_json::to_vec(&probe())?;
    assert!(Host::new("-V", "Lab", &pin).is_err());
    assert!(Host::new("lab", "Lab\u{202e}", &pin).is_err());
    assert!(Host::new("lab", &"x".repeat(1024), &pin).is_err());
    assert!(Host::new("lab", "Lab", b"{}").is_err());
    assert_eq!(Host::new("lab", " ", &pin)?.label, "lab");
    let alias = "a".repeat(300);
    assert!(ssh::valid_target(&alias));
    let saved = Host::new(&alias, "", &pin)?;
    assert_eq!(saved.target, alias);
    assert_eq!(saved.label, device_label("", &alias)?);
    Ok(())
}

#[test]
fn repeat_add_is_idempotent_and_conflicts_never_replace_records() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    let first = host("one", "One");
    let second = host("two", "Two");
    save_in(dir, &first)?;
    save_in(dir, &second)?;
    save_in(dir, &first)?;
    let mut changed = probe();
    changed["host_id"] = json!("swapped");
    for conflict in [
        host("one", "Other"),
        host("other", "One"),
        Host::new("one", "One", &serde_json::to_vec(&changed)?)?,
    ] {
        assert!(save_in(dir, &conflict).is_err());
    }
    assert_eq!(load_from(dir)?, [first, second]);
    Ok(())
}

#[test]
fn reject_unknown_invalid_duplicate_and_oversize_records_without_rewriting() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    let file = dir.join(FILE);
    let valid = host("lab", "Lab");
    let mut future = serde_json::to_value(&valid)?;
    future["extra"] = json!(true);
    let mut invalid = serde_json::to_value(&valid)?;
    invalid["target"] = json!("-V");
    let mut oversize = b"[]".to_vec();
    oversize.resize(MAX_BYTES as usize + 1, b' ');
    for bytes in [
        b"{".to_vec(),
        br#"[["alex",10,"machine","Lab","lab",1000]]"#.to_vec(),
        serde_json::to_vec(&[future])?,
        serde_json::to_vec(&[invalid])?,
        serde_json::to_vec(&[&valid, &valid])?,
        oversize,
    ] {
        fs::write(&file, &bytes)?;
        fs::set_permissions(&file, fs::Permissions::from_mode(0o600))?;
        assert!(load_from(dir).is_err());
        assert!(save_in(dir, &host("new", "New")).is_err());
        assert_eq!(fs::read(&file)?, bytes);
    }
    Ok(())
}

#[test]
fn full_catalog_preserves_all_saved_hosts() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    let mut records: Vec<_> = (0..MAX_HOSTS)
        .map(|i| host(&format!("lab{i}"), ""))
        .collect();
    spaceport_state_file::write(&dir.join(FILE), &records)?;
    assert!(save_in(dir, &host("extra", "Extra")).is_err());
    assert_eq!(load_from(dir)?, records);
    records.push(host("extra", "Extra"));
    spaceport_state_file::write(&dir.join(FILE), &records)?;
    assert!(matches!(load_from(dir), Err(Error::Limit)));
    Ok(())
}

#[test]
fn reject_links_and_shared_files() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    let file = dir.join(FILE);
    let other = dir.join("other");
    spaceport_state_file::write(&other, &[host("lab", "")])?;
    symlink(&other, &file)?;
    assert!(load_from(dir).is_err());
    assert!(save_in(dir, &host("new", "")).is_err());
    assert!(file.is_symlink());

    let shared = dir.join("shared");
    save_in(&shared, &host("lab", ""))?;
    fs::set_permissions(shared.join(FILE), fs::Permissions::from_mode(0o644))?;
    assert!(load_from(&shared).is_err());
    assert!(save_in(&shared, &host("new", "")).is_err());
    let writable = dir.join("writable");
    save_in(&writable, &host("lab", ""))?;
    fs::set_permissions(&writable, fs::Permissions::from_mode(0o770))?;
    assert!(matches!(load_from(&writable), Err(Error::UnsafePath)));
    assert!(matches!(
        save_in(&writable, &host("new", "")),
        Err(Error::UnsafePath)
    ));
    Ok(())
}

#[test]
fn simultaneous_saves_keep_both_targets() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    let one = host("one", "");
    let two = host("two", "");
    std::thread::scope(|scope| -> anyhow::Result<()> {
        let other = scope.spawn(|| save_in(dir, &two));
        save_in(dir, &one)?;
        other.join().unwrap()?;
        Ok(())
    })?;
    let mut saved = load_from(dir)?;
    saved.sort_by(|a, b| a.target.cmp(&b.target));
    assert_eq!(saved, [one, two]);
    Ok(())
}

#[test]
fn save_direct_and_local_devices_alongside_existing_ssh_records() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let address = "https://studio.example.ts.net";
    let mut direct = probe();
    direct["endpoint"] = json!(address);
    direct["principal"] = json!({"kind":"tailscale","transport":"tailscale","user_id":"u123"});
    let pin = serde_json::to_vec(&direct)?;
    let remote = Host::new(address, "Studio", &pin)?;
    let mut local = probe();
    local["endpoint"] = json!("unix:///private/tmp/rex.sock");
    let local_pin = serde_json::to_vec(&local)?;
    let here = Host::new("local://", "Here", &local_pin)?;
    let ssh = host("lab", "Lab");
    for host in [&ssh, &remote, &here] {
        save_in(dir.path(), host)?;
    }
    assert_eq!(load_from(dir.path())?, [ssh, remote.clone(), here.clone()]);
    remote.verify(&pin)?;
    here.verify(&local_pin)?;
    direct["principal"]["user_id"] = json!("u456");
    assert!(remote.verify(&serde_json::to_vec(&direct)?).is_err());
    assert!(Host::new("https://another.example.ts.net", "Wrong", &pin).is_err());
    assert!(here.verify(&pin).is_err());
    assert!(remote.verify(&local_pin).is_err());
    // A pin whose transport is not tailscale over the same HTTPS endpoint is
    // refused by name, and never saved as a direct device.
    let mut wrong = direct.clone();
    wrong["principal"] = json!({"kind":"peer","transport":"unix","uid":501,"gid":20});
    assert!(matches!(
        Host::new(address, "Studio", &serde_json::to_vec(&wrong)?),
        Err(Error::Probe(spaceport_rex_client::Error::Untrusted))
    ));
    Ok(())
}

/// A catalog saved before automatic connection existed: the records hold no
/// such field, so the choice cannot be on for them.
#[test]
fn older_records_read_as_no_automatic_connection() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    let saved = host("lab", "Lab");
    spaceport_state_file::write(&dir.join(FILE), std::slice::from_ref(&saved))?;
    let text = fs::read_to_string(dir.join(FILE))?;
    assert!(!text.contains("\"automatic\""));
    let loaded = load_from(dir)?;
    assert_eq!(loaded.as_slice(), std::slice::from_ref(&saved));
    assert!(!loaded[0].automatic);
    // Switching it on is what puts the field in the file, and only for the
    // device it was switched on for.
    let saved = update_in(
        dir,
        Mutation::SetAutomatic {
            on: true,
            target: "lab".into(),
        },
    )?;
    assert!(saved[0].automatic);
    assert!(fs::read_to_string(dir.join(FILE))?.contains("\"automatic\":true"));
    assert!(load_from(dir)?[0].automatic);
    Ok(())
}

#[test]
fn a_rename_changes_the_label_and_keeps_the_identity() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    let saved = host("lab", "Lab");
    save_in(dir, &saved)?;
    let renamed = update_in(
        dir,
        Mutation::Rename {
            label: "Test bench".into(),
            target: "lab".into(),
        },
    )?;
    assert_eq!(renamed.len(), 1);
    assert_eq!(renamed[0].label, "Test bench");
    assert_eq!(renamed[0].target, saved.target);
    assert_eq!(renamed[0].account, saved.account);
    assert_eq!(renamed[0].host_id, saved.host_id);
    assert_eq!(load_from(dir)?, renamed);
    // An empty name falls back to the address, as when saving one.
    let renamed = update_in(
        dir,
        Mutation::Rename {
            label: String::new(),
            target: "lab".into(),
        },
    )?;
    assert_eq!(renamed[0].label, "lab");
    Ok(())
}

#[test]
fn a_refused_change_leaves_the_saved_catalog_as_it_was() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    let one = host("one", "One");
    let two = host("two", "Two");
    save_in(dir, &one)?;
    save_in(dir, &two)?;
    let before = fs::read(dir.join(FILE))?;
    for (mutation, expected) in [
        (
            Mutation::Rename {
                label: "Two".into(),
                target: "one".into(),
            },
            "another device's label",
        ),
        (
            Mutation::Rename {
                label: "One\u{202e}".into(),
                target: "one".into(),
            },
            "a name with no bidi override",
        ),
        (
            Mutation::Rename {
                label: "One\nTwo".into(),
                target: "one".into(),
            },
            "a name with a control character",
        ),
        (
            Mutation::Forget {
                target: "three".into(),
            },
            "a device that is not saved",
        ),
        (
            Mutation::SetAutomatic {
                on: true,
                target: "three".into(),
            },
            "a device that is not saved",
        ),
    ] {
        assert!(update_in(dir, mutation).is_err(), "{expected}");
        assert_eq!(fs::read(dir.join(FILE))?, before, "{expected}");
    }
    assert_eq!(load_from(dir)?, [one, two]);
    Ok(())
}

#[test]
fn the_saved_order_is_what_the_list_and_startup_read() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    for target in ["one", "two", "three"] {
        save_in(dir, &host(target, ""))?;
    }
    let order = |hosts: &[Host]| hosts.iter().map(|h| h.target.clone()).collect::<Vec<_>>();
    let moved = update_in(
        dir,
        Mutation::Move {
            target: "three".into(),
            up: true,
        },
    )?;
    assert_eq!(order(&moved), ["one", "three", "two"]);
    let moved = update_in(
        dir,
        Mutation::Move {
            target: "three".into(),
            up: true,
        },
    )?;
    assert_eq!(order(&moved), ["three", "one", "two"]);
    assert_eq!(order(&load_from(dir)?), ["three", "one", "two"]);
    // The ends hold: a first device cannot move up and a last cannot move
    // down, and the catalog stays as it was.
    for (target, up) in [("three", true), ("two", false)] {
        let same = update_in(
            dir,
            Mutation::Move {
                target: target.into(),
                up,
            },
        )?;
        assert_eq!(order(&same), ["three", "one", "two"]);
    }
    let down = update_in(
        dir,
        Mutation::Move {
            target: "three".into(),
            up: false,
        },
    )?;
    assert_eq!(order(&down), ["one", "three", "two"]);
    Ok(())
}

#[test]
fn forgetting_removes_only_that_device() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    let one = host("one", "One");
    let two = host("two", "Two");
    save_in(dir, &one)?;
    save_in(dir, &two)?;
    let left = update_in(
        dir,
        Mutation::Forget {
            target: "one".into(),
        },
    )?;
    assert_eq!(left.as_slice(), std::slice::from_ref(&two));
    assert_eq!(load_from(dir)?, [two]);
    Ok(())
}

#[test]
fn simultaneous_changes_keep_both_devices() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    save_in(dir, &host("one", "One"))?;
    save_in(dir, &host("two", "Two"))?;
    std::thread::scope(|scope| -> anyhow::Result<()> {
        let other = scope.spawn(|| {
            update_in(
                dir,
                Mutation::SetAutomatic {
                    on: true,
                    target: "two".into(),
                },
            )
        });
        update_in(
            dir,
            Mutation::Rename {
                label: "Bench".into(),
                target: "one".into(),
            },
        )?;
        other
            .join()
            .unwrap_or_else(|_| panic!("the other change panicked"))?;
        Ok(())
    })?;
    let saved = load_from(dir)?;
    assert_eq!(saved[0].label, "Bench");
    assert!(saved[1].automatic);
    Ok(())
}

#[test]
fn the_state_directory_holds_one_catalog_and_herdr_keeps_its_own() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    // A saved device list another program keeps beside ours is never read,
    // rewritten or removed.
    let foreign = dir.join("catalog.json");
    fs::write(&foreign, br#"{"devices":[{"id":"penso@box"}]}"#)?;
    save_in(dir, &host("lab", "Lab"))?;
    update_in(
        dir,
        Mutation::Rename {
            label: "Bench".into(),
            target: "lab".into(),
        },
    )?;
    assert_eq!(read_hosts(dir)?.len(), 1);
    assert_eq!(fs::read(&foreign)?, br#"{"devices":[{"id":"penso@box"}]}"#);
    Ok(())
}

#[test]
fn automatic_connection_preference_is_not_a_server_identity() -> anyhow::Result<()> {
    let mut saved = host("alex@lab", "Lab");
    saved.automatic = true;
    assert!(saved.same_device(&host("alex@lab", "Renamed")));
    assert!(!saved.same_device(&host("other", "Lab")));
    saved.verify(&serde_json::to_vec(&probe())?)?;
    let mut other = probe();
    other["host_id"] = json!("different");
    assert!(saved.verify(&serde_json::to_vec(&other)?).is_err());
    Ok(())
}
