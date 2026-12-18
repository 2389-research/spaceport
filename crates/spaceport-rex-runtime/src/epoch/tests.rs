// ABOUTME: Check that each connection has its own generation and keeps it.
// ABOUTME: Drop a result whose device was replaced, even on the same address.
use super::*;

fn device(target: &str) -> DeviceKey {
    DeviceKey::new(target)
}

#[test]
fn each_connection_beginning_mints_its_own_generation() {
    let held = Epoch::begin(device("local://"));
    let replacing = Epoch::begin(device("local://"));
    assert!(held.carries(&held), "a connection carries its own epoch");
    // The same address opened again is another connection, so what the first
    // one delivers late is dropped.
    assert!(!held.carries(&replacing));
    assert!(!replacing.carries(&held));
}

#[test]
fn a_generation_belongs_to_the_device_that_began_it() {
    let lab = Epoch::begin(device("lab"));
    let office = Epoch::begin(device("office"));
    assert!(!lab.carries(&office));
    assert!(!office.carries(&lab));
}

#[test]
fn devices_opened_apart_never_share_a_generation() {
    let epochs: Vec<Epoch> = (0..64).map(|_| Epoch::begin(device("local://"))).collect();
    for (index, epoch) in epochs.iter().enumerate() {
        assert!(
            epochs
                .iter()
                .enumerate()
                .all(|(other, arriving)| index == other || !epoch.carries(arriving)),
            "two connections to one address shared a generation"
        );
    }
}
