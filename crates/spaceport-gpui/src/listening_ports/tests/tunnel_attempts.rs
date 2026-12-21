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

fn start(forwards: &mut PortForwards, key: &Key) -> tunnel::Attempt {
    assert!(forwards.start(key, Origin::Listed).is_ok());
    forwards.attempt_listed(key).unwrap()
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
fn a_stale_failure_leaves_the_replacement_attempt_wanted() {
    for cancel in CANCELLATIONS {
        let mut forwards = PortForwards::default();
        let key = key(5173);
        let old = start(&mut forwards, &key);
        cancel(&mut forwards, &key);
        let current = start(&mut forwards, &key);
        assert!(
            !forwards.fail_listed(&key, &old),
            "stale failure consumed attempt B"
        );
        current.adopt(idle_child());
        assert_eq!(
            forwards.finish_listed(&key, &current, tunnel::Tunnel::new(&current, 41010)),
            Some(41010)
        );
        assert_eq!(forwards.local_listed(&key), Some(41010));
        assert!(!forwards.fail_listed(&key, &old));
        assert_eq!(forwards.local_listed(&key), Some(41010));
    }
}

#[test]
fn a_stale_success_is_reaped_and_leaves_the_replacement_wanted() {
    for cancel in CANCELLATIONS {
        for complete_current_first in [false, true] {
            let mut forwards = PortForwards::default();
            let key = key(5173);
            let old = start(&mut forwards, &key);
            let child = idle_child();
            let old_pid = child.id();
            old.adopt(child);
            let late = tunnel::Tunnel::new(&old, 41010);
            cancel(&mut forwards, &key);
            let current = start(&mut forwards, &key);
            if complete_current_first {
                current.adopt(idle_child());
                assert_eq!(
                    forwards.finish_listed(&key, &current, tunnel::Tunnel::new(&current, 41011)),
                    Some(41011)
                );
            }
            assert_eq!(
                forwards.finish_listed(&key, &old, late),
                None,
                "stale success consumed attempt B"
            );
            assert!(gone(old_pid));
            if !complete_current_first {
                current.adopt(idle_child());
                assert_eq!(
                    forwards.finish_listed(&key, &current, tunnel::Tunnel::new(&current, 41011)),
                    Some(41011)
                );
            }
            assert_eq!(forwards.local_listed(&key), Some(41011));
        }
    }
}

#[test]
fn a_retry_keeps_the_open_tunnel_until_its_replacement_succeeds() {
    let mut forwards = PortForwards::default();
    let key = key(5173);
    let first = start(&mut forwards, &key);
    let child = idle_child();
    let first_pid = child.id();
    first.adopt(child);
    assert_eq!(
        forwards.finish_listed(&key, &first, tunnel::Tunnel::new(&first, 41010)),
        Some(41010)
    );
    let failed = start(&mut forwards, &key);
    assert_eq!(forwards.local_listed(&key), Some(41010));
    assert!(forwards.fail_listed(&key, &failed));
    assert_eq!(forwards.local_listed(&key), Some(41010));
    let replacement = start(&mut forwards, &key);
    replacement.adopt(idle_child());
    assert_eq!(
        forwards.finish_listed(&key, &replacement, tunnel::Tunnel::new(&replacement, 41011)),
        Some(41011)
    );
    assert!(gone(first_pid));
    assert_eq!(forwards.local_listed(&key), Some(41011));
}

#[test]
fn opening_attempts_are_bounded_and_release_capacity_after_cancellation() {
    let mut forwards = PortForwards::default();
    for port in 10000..10032 {
        start(&mut forwards, &key(port));
    }
    assert!(
        matches!(
            forwards.start(&key(11000), Origin::Listed),
            Err(Error::PortForward(port_forward::Error::Limit(_)))
        ),
        "an attempt over the limit was accepted"
    );
    assert!(forwards.close_listed(&key(10000)));
    assert!(forwards.start(&key(11000), Origin::Listed).is_ok());
}
