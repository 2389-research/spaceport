//! Which forward a click on a remote port finds, given its state and whether
//! its SSH child still runs. One table serves both origins, so the lookup
//! needs no separate reuse type.

use super::*;

fn manual(port: u16) -> Key {
    Key::manual("box", self::port(port))
}

fn listed(port: u16) -> Key {
    Key {
        target: "box".into(),
        address: None,
        port,
    }
}

#[test]
fn a_starting_forward_is_offered_whether_hand_started_or_listed() {
    let mut forwards = PortForwards::default();
    forwards.fixture("box", 3000, State::Starting);
    assert_eq!(forwards.starting(&manual(3000)), Some(Origin::Manual));
    assert_eq!(forwards.live_local(&manual(3000)), None);

    assert!(forwards.start_scripted(&listed(4000), Some(41_000)).is_ok());
    assert_eq!(forwards.starting(&listed(4000)), Some(Origin::Listed));
    assert_eq!(forwards.live_local(&listed(4000)), None);
}

#[test]
fn a_listening_forward_is_offered_only_while_its_child_runs() {
    let mut forwards = PortForwards::default();
    forwards.fixture("box", 4000, State::Listening { local_port: 14_000 });
    assert_eq!(forwards.live_local(&manual(4000)), Some(14_000));
    assert_eq!(forwards.local_port(&manual(4000)), Some(14_000));
    assert_eq!(forwards.starting(&manual(4000)), None);
}

#[test]
fn an_ended_forward_is_never_offered() {
    let mut forwards = PortForwards::default();
    forwards.fixture("box", 5000, State::Ended("gone".into()));
    assert_eq!(forwards.live_local(&manual(5000)), None);
    assert_eq!(forwards.local_port(&manual(5000)), None);
    assert_eq!(forwards.starting(&manual(5000)), None);
}

#[test]
fn a_local_port_is_not_a_key_and_another_host_is_another_forward() {
    let mut forwards = PortForwards::default();
    forwards.fixture("box", 4000, State::Listening { local_port: 14_000 });
    assert_eq!(forwards.live_local(&manual(14_000)), None);
    assert_eq!(forwards.local_port(&manual(14_000)), None);
    assert_eq!(forwards.live_local(&Key::manual("other", port(4000))), None);
    assert_eq!(
        forwards.local_port(&Key {
            target: "box".into(),
            address: None,
            port: 0,
        }),
        None
    );
}

#[test]
fn a_listed_tunnel_is_offered_by_its_own_key() {
    let mut forwards = PortForwards::default();
    let key = listed(4000);
    assert!(forwards.start_scripted(&key, Some(41_000)).is_ok());
    assert_eq!(forwards.live_local(&key), None);
    assert!(forwards.poll().len() == 1);
    assert_eq!(forwards.live_local(&key), Some(41_000));
    assert_eq!(forwards.local_port(&key), Some(41_000));
    assert_eq!(forwards.live_listed(&key), Some(41_000));
    // Another address is another key.
    let bound = Key {
        target: "box".into(),
        address: Some(std::net::Ipv4Addr::new(10, 0, 0, 2).into()),
        port: 4000,
    };
    assert_eq!(forwards.live_listed(&bound), None);
    assert_eq!(forwards.live_local(&bound), None);
}

#[cfg(unix)]
#[test]
fn a_dead_child_is_not_offered() {
    let mut forwards = PortForwards::default();
    forwards.forwards.push(Forward {
        key: manual(4000),
        origin: Origin::Manual,
        state: State::Listening { local_port: 14_000 },
        remembered: None,
        handle: Some(PortForward::fixture(None, std::iter::empty())),
        attempt: None,
        scripted: None,
    });
    assert_eq!(forwards.live_local(&manual(4000)), None);
    assert_eq!(forwards.local_port(&manual(4000)), None);

    let key = listed(5000);
    forwards.forwards.push(Forward {
        key: key.clone(),
        origin: Origin::Listed,
        state: State::Listening { local_port: 15_000 },
        remembered: Some(15_000),
        handle: Some(PortForward::fixture(None, std::iter::empty())),
        attempt: None,
        scripted: None,
    });
    assert_eq!(forwards.live_local(&key), None);
    assert!(!forwards.is_open_listed(&key));
}

fn port(port: u16) -> NonZeroU16 {
    NonZeroU16::new(port).unwrap()
}
