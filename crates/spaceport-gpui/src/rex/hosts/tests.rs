// ABOUTME: Exercise Rex identity matching and private, atomic device storage.
// ABOUTME: Use explicit temporary directories for every read and write.
use super::*;
use serde_json::{Value, json};
use std::os::unix::fs::{PermissionsExt, symlink};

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
    for (pointer, value) in [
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
    Ok(())
}
