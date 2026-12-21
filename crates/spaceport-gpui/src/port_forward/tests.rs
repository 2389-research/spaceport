use super::*;

fn port(port: u16) -> NonZeroU16 {
    NonZeroU16::new(port).unwrap()
}

#[test]
fn reports_move_a_forward_to_listening_then_ended_and_say_so() {
    let mut forward = Forward {
        key: Key::manual("box", port(80)),
        origin: Origin::Manual,
        state: State::Starting,
        remembered: None,
        handle: None,
        tunnel: None,
        attempt: None,
    };
    assert_eq!(forward.url(), None);
    let notice = forward.apply(ForwardEvent::Listening { local_port: 10080 });
    assert_eq!(notice.text(), "Forwarding port 80 to 127.0.0.1:10080");
    assert_eq!(forward.state, State::Listening { local_port: 10080 });
    assert_eq!(forward.url().unwrap().as_str(), "http://127.0.0.1:10080/");

    let notice = forward.apply(ForwardEvent::Ended(spaceport_client::Error::ForwardSpawn(
        std::io::Error::new(std::io::ErrorKind::NotFound, "no ssh"),
    )));
    assert_eq!(
        notice.text(),
        "Port 80 forward ended: Could not start SSH for the port forward.: no ssh"
    );
    assert!(matches!(forward.state, State::Ended(_)));
    assert_eq!(forward.url(), None);
}

#[test]
fn a_running_port_is_not_forwarded_twice_but_an_ended_one_restarts() {
    let mut forwards = PortForwards::default();
    forwards.fixture("box", 3000, State::Starting);
    forwards.fixture("box", 4000, State::Ended("gone".into()));
    let never = || -> Result<PortForward> { unreachable!("must not start") };
    assert!(matches!(
        forwards.insert(&Key::manual("box", port(3000)), never),
        Err(crate::Error::PortForward(Error::Duplicate(3000)))
    ));
    // The ended entry is replaced by whatever the restart produced: here,
    // a failure to start, which leaves no entry behind.
    assert!(matches!(
        forwards.insert(&Key::manual("box", port(4000)), || Err(Error::Port.into())),
        Err(crate::Error::PortForward(Error::Port))
    ));
    assert_eq!(forwards.for_host("box").count(), 1);
    // The same port on another host is another forward.
    assert!(
        forwards
            .insert(
                &Key::manual("other", port(3000)),
                || Err(Error::Port.into())
            )
            .is_err()
    );
}

#[test]
fn the_number_of_forwards_is_bounded() {
    let mut forwards = PortForwards::default();
    for remote in 1..=LIMIT as u16 {
        forwards.fixture("box", remote, State::Starting);
    }
    assert!(matches!(
        forwards.insert(&Key::manual("box", port(9999)), || unreachable!()),
        Err(crate::Error::PortForward(Error::Limit(LIMIT)))
    ));
}

#[test]
fn stopping_removes_only_the_named_forward_and_hosts_that_leave_lose_theirs() {
    let mut forwards = PortForwards::default();
    forwards.fixture("box", 3000, State::Starting);
    forwards.fixture("box", 4000, State::Listening { local_port: 4000 });
    forwards.fixture("other", 3000, State::Starting);
    assert!(forwards.stop("box", port(3000)));
    assert!(!forwards.stop("box", port(3000)));
    let ports = |forwards: &PortForwards, host| {
        forwards
            .for_host(host)
            .map(|forward| forward.remote_port().get())
            .collect::<Vec<_>>()
    };
    assert_eq!(ports(&forwards, "box"), [4000]);
    assert!(!forwards.retain_hosts(|_| true));
    assert!(forwards.retain_hosts(|host| host == "other"));
    assert!(ports(&forwards, "box").is_empty());
    assert_eq!(ports(&forwards, "other"), [3000]);
    forwards.stop_all();
    assert!(ports(&forwards, "other").is_empty());
}

#[test]
fn only_a_running_forward_of_that_host_and_port_can_be_reused() {
    let mut forwards = PortForwards::default();
    forwards.fixture("box", 3000, State::Starting);
    forwards.fixture("box", 4000, State::Listening { local_port: 14_000 });
    forwards.fixture("box", 5000, State::Ended("gone".into()));
    assert_eq!(forwards.reuse("box", 3000), Some(Reuse::Starting));
    assert_eq!(
        forwards.reuse("box", 4000),
        Some(Reuse::Listening { local_port: 14_000 })
    );
    // An ended forward holds no port, and the local port is not the key.
    assert_eq!(forwards.reuse("box", 5000), None);
    assert_eq!(forwards.reuse("box", 14_000), None);
    assert_eq!(forwards.reuse("other", 4000), None);
    assert_eq!(forwards.reuse("box", 0), None);
}

#[test]
fn a_listed_tunnel_is_not_listed_as_a_hand_started_forward() {
    let mut forwards = PortForwards::default();
    let key = Key {
        target: "box".into(),
        address: None,
        port: 3000,
    };
    assert!(forwards.start(&key, Origin::Listed).is_ok());
    assert!(forwards.for_host("box").next().is_none());
    let attempt = forwards.attempt_listed(&key).unwrap();
    assert_eq!(
        forwards.finish_listed(&key, &attempt, Tunnel::new(&attempt, 41_000)),
        Some(41_000)
    );
    // A clicked tunnel stays out of the host menu's hand-started list.
    assert!(forwards.for_host("box").next().is_none());
}

#[test]
fn a_listed_tunnel_ends_when_unlisted_while_a_hand_started_one_stays_ended() {
    let mut forwards = PortForwards::default();
    forwards.fixture("box", 8080, State::Ended("ssh exited".into()));
    let key = Key {
        target: "box".into(),
        address: None,
        port: 3000,
    };
    assert!(forwards.start(&key, Origin::Listed).is_ok());
    let attempt = forwards.attempt_listed(&key).unwrap();
    assert_eq!(
        forwards.finish_listed(&key, &attempt, Tunnel::new(&attempt, 41_000)),
        Some(41_000)
    );
    assert!(forwards.is_open_listed(&key));
    assert!(
        forwards.retain_listed(|_| false),
        "the open listed tunnel went away"
    );
    assert!(!forwards.is_open_listed(&key));
    assert!(forwards.attempt_listed(&key).is_none());
    let manual: Vec<_> = forwards
        .for_host("box")
        .map(|forward| (forward.remote_port().get(), forward.state().clone()))
        .collect();
    assert_eq!(manual, [(8080, State::Ended("ssh exited".into()))]);
}

#[test]
fn a_live_listed_tunnel_refuses_a_second_hand_started_forward() {
    let mut forwards = PortForwards::default();
    let key = Key {
        target: "box".into(),
        address: None,
        port: 3000,
    };
    assert!(forwards.start(&key, Origin::Listed).is_ok());
    assert!(matches!(
        forwards.insert(&Key::manual("box", port(3000)), || unreachable!()),
        Err(crate::Error::PortForward(Error::Duplicate(3000)))
    ));
    forwards.close_all_listed();
    // Once the listed attempt is gone, the hand-started forward starts.
    assert!(matches!(
        forwards.insert(&Key::manual("box", port(3000)), || Err(Error::Port.into())),
        Err(crate::Error::PortForward(Error::Port))
    ));
}

#[test]
fn hand_started_and_listed_forwards_share_one_bound() {
    let mut forwards = PortForwards::default();
    for remote in 1..=LIMIT as u16 {
        forwards.fixture("box", remote, State::Starting);
    }
    let key = Key {
        target: "box".into(),
        address: None,
        port: 9999,
    };
    assert!(matches!(
        forwards.start(&key, Origin::Listed),
        Err(crate::Error::PortForward(Error::Limit(LIMIT)))
    ));
}

#[test]
fn a_refused_listed_start_keeps_the_manual_ended_row() {
    let mut forwards = PortForwards::default();
    for remote in 1..=LIMIT as u16 {
        forwards.fixture("box", remote, State::Starting);
    }
    forwards.fixture("box", 9999, State::Ended("ssh exited".into()));
    let key = Key {
        target: "box".into(),
        address: None,
        port: 9999,
    };
    assert!(matches!(
        forwards.start(&key, Origin::Listed),
        Err(crate::Error::PortForward(Error::Limit(LIMIT)))
    ));
    let ended: Vec<_> = forwards
        .for_host("box")
        .filter(|forward| forward.remote_port().get() == 9999)
        .map(|forward| forward.state().clone())
        .collect();
    assert_eq!(ended, [State::Ended("ssh exited".into())]);
}

#[test]
fn a_listed_start_replaces_an_ended_hand_started_forward_of_the_same_key() {
    let mut forwards = PortForwards::default();
    forwards.fixture("box", 3000, State::Ended("ssh exited".into()));
    let key = Key {
        target: "box".into(),
        address: None,
        port: 3000,
    };
    assert!(forwards.start(&key, Origin::Listed).is_ok());
    assert!(forwards.for_host("box").next().is_none());
}

mod reuse;
