// ABOUTME: Check that a connect only opens the record the catalog still holds.
// ABOUTME: A rename keeps the device; an address move or a forget withdraws it.
use super::*;

/// The identity every saved device in these tests holds. Nothing here dials
/// it: an SSH device's pin names its listener, and `Host::new` checks only
/// that form.
fn identity() -> Vec<u8> {
    serde_json::json!({
        "account":"alex","api_revision":31,"endpoint":"unix:///run/user/1000/rex/server.sock",
        "host_id":"machine","instance_id":"fixture","rex_version":"1.0.1",
        "principal":{"uid":1000,"gid":10,"kind":"peer","transport":"unix"}
    })
    .to_string()
    .into_bytes()
}

fn saved(target: &str, label: &str) -> Host {
    Host::new(target, label, &identity()).unwrap_or_else(|_| panic!("invalid fixture identity"))
}

/// The record a connect answered from is the catalog's while the address and
/// identity it was dialed from still stand as a saved device. A rename or an
/// automatic switch is the client's and leaves the device the same; a moved
/// address or a forgotten device withdraws it.
#[test]
fn a_connect_opens_only_the_record_the_catalog_still_holds() {
    let dialed = saved("lab", "Lab");
    let held = Devices::with_hosts(vec![dialed.clone()]);
    assert!(
        still_saved(&held, &dialed),
        "the record that was dialed is the catalog's"
    );

    let mut renamed = held.hosts.clone();
    renamed[0].label = "Renamed".into();
    assert!(
        still_saved(&Devices::with_hosts(renamed), &dialed),
        "a rename is a label only and keeps the device"
    );

    let mut automatic = saved("lab", "Lab");
    automatic.automatic = true;
    assert!(
        still_saved(&Devices::with_hosts(vec![automatic]), &dialed),
        "an automatic switch leaves the device the same"
    );
}

/// A readdress that committed while the connect ran replaced the record with
/// one at the new address, and a forget removed it: neither authorizes the
/// old address any more, so its answer must not put it back in the catalog.
#[test]
fn a_moved_or_forgotten_record_does_not_authorize_the_old_address() {
    let dialed = saved("lab", "Lab");
    let moved = Devices::with_hosts(vec![saved("bench", "Lab")]);
    assert!(
        !still_saved(&moved, &dialed),
        "a record that moved to another address no longer names this one"
    );
    let forgotten = Devices::with_hosts(Vec::new());
    assert!(
        !still_saved(&forgotten, &dialed),
        "a forgotten device authorizes no connect"
    );
}
