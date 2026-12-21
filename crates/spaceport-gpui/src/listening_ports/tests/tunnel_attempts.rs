// ABOUTME: Tests tunnel attempt fencing and lifecycle ownership.
// ABOUTME: Uses exact owned children to verify cancellation and cleanup.

use super::*;
use crate::port_forward::Origin;

fn key(port: u16) -> Key {
    Key {
        target: "devbox.invalid".into(),
        address: None,
        port,
    }
}

/// Every path that cancels an attempt before a second click starts one.
const CANCELLATIONS: &[fn(&mut PortForwards, &Key)] = &[
    |forwards, key| {
        forwards.close_listed(key);
    },
    |forwards, _| {
        forwards.retain_listed(|_| false);
    },
    |forwards, _| forwards.close_all_listed(),
];

#[test]
fn a_closed_attempts_result_is_dropped_for_its_replacement() {
    for cancel in CANCELLATIONS {
        let mut forwards = PortForwards::default();
        let key = key(5173);
        assert!(forwards.start_scripted(&key, Some(41_010)).is_ok());
        cancel(&mut forwards, &key);
        assert!(forwards.start_scripted(&key, Some(41_011)).is_ok());
        let reports = forwards.poll();
        assert!(matches!(
            reports.as_slice(),
            [port_forward::Report::ListedListening {
                local_port: 41_011,
                ..
            }]
        ));
        assert_eq!(forwards.live_local(&key), Some(41_011));
    }
}

#[cfg(unix)]
#[test]
fn a_replaced_open_tunnel_is_killed_when_its_replacement_listens() {
    let mut forwards = PortForwards::default();
    let key = key(5173);
    let first = idle_child();
    let first_pid = first.id();
    forwards.finish_listed_handle(&key, first, 41_010);
    assert_eq!(forwards.live_local(&key), Some(41_010));

    let failed = forwards.start_scripted(&key, None).unwrap();
    assert_eq!(failed, Some(41_010));
    assert!(forwards.poll().len() == 1, "the failed retry reports");
    assert_eq!(forwards.live_local(&key), Some(41_010));

    let replacement = forwards.start_scripted(&key, Some(41_011)).unwrap();
    assert_eq!(replacement, Some(41_010));
    assert!(forwards.poll().len() == 1);
    assert!(
        gone(first_pid),
        "the replaced tunnel outlived its replacement"
    );
    assert_eq!(forwards.live_local(&key), Some(41_011));
}

#[test]
fn opening_attempts_are_bounded_and_release_capacity_after_cancellation() {
    let mut forwards = PortForwards::default();
    for port in 10000..10032 {
        assert!(forwards.start_scripted(&key(port), Some(port)).is_ok());
    }
    assert!(
        matches!(
            forwards.start_scripted(&key(11000), Some(11000)),
            Err(Error::PortForward(port_forward::Error::Limit(_)))
        ),
        "an attempt over the limit was accepted"
    );
    assert!(forwards.close_listed(&key(10000)));
    assert!(forwards.start_scripted(&key(11000), Some(11000)).is_ok());
}

#[test]
fn a_listed_start_does_not_replace_a_live_hand_started_forward() {
    let mut forwards = PortForwards::default();
    let key = key(5173);
    forwards.fixture(
        "devbox.invalid",
        5173,
        port_forward::State::Listening { local_port: 41_010 },
    );
    assert!(matches!(
        forwards.start_scripted(&key, Some(41_011)),
        Err(Error::PortForward(port_forward::Error::Duplicate(_)))
    ));
    assert!(matches!(
        forwards.start(&key, Origin::Listed),
        Err(Error::PortForward(port_forward::Error::Duplicate(_)))
    ));
}
