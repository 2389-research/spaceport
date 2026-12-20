// ABOUTME: Tests SSH link addresses and remembered tunnel port preferences.
// ABOUTME: Keeps remote binding identity explicit across port scans.
//! A remote port opens through an SSH tunnel on this machine's loopback,
//! on its own number when that is free.

use super::*;
use crate::port_forward::{Origin as ForwardOrigin, PortForwards};

fn key(port: u16, address: Option<IpAddr>) -> Key {
    Key {
        target: "me@devbox".into(),
        address,
        port,
    }
}

#[test]
fn every_remote_port_opens_through_a_tunnel() {
    let remote = Origin::new(&Host::Ssh("me@devbox".into()));
    let lan = IpAddr::V4(Ipv4Addr::new(100, 64, 0, 8));
    let v6 = IpAddr::V6(Ipv6Addr::new(0xfd00, 0, 0, 0, 0, 0, 0, 2));
    // Wildcard and loopback servers are dialled at the remote's localhost,
    // never at the address SSH reaches the host by.
    for bind in [Bind::Loopback, Bind::Any] {
        assert_eq!(
            port(5173, bind, "vite").link(&remote),
            Some(Link::Tunnel(key(5173, None)))
        );
    }
    // A server bound to one address is dialled there, through SSH.
    for address in [lan, v6] {
        assert_eq!(
            port(8080, Bind::Address(address), "py").link(&remote),
            Some(Link::Tunnel(key(8080, Some(address))))
        );
    }
    assert_eq!(Link::Tunnel(key(5173, None)).label(), ":5173");
}

#[test]
fn a_first_tunnel_prefers_the_servers_own_port() {
    let mut forwards = PortForwards::default();
    assert_eq!(
        forwards
            .start(&key(5173, None), ForwardOrigin::Listed)
            .unwrap()
            .preferred(),
        Some(5173)
    );
    // A privileged port moves up as the host menu's Forward port moves it.
    assert_eq!(
        forwards
            .start(&key(80, None), ForwardOrigin::Listed)
            .unwrap()
            .preferred(),
        Some(10080)
    );
    forwards.close_all_listed();
}

#[cfg(unix)]
#[test]
fn a_port_another_remote_port_last_used_is_not_preferred() {
    let mut forwards = PortForwards::default();
    let first = key(3000, None);
    let second = key(41000, None);
    assert!(forwards.start(&first, ForwardOrigin::Listed).is_ok());
    // 3000 was taken here, so the first remote port got 41000.
    assert_eq!(
        forwards.finish_listed(
            &first,
            &forwards.attempt_listed(&first).unwrap(),
            tunnel::Tunnel::around(idle_child(), 41000)
        ),
        Some(41000)
    );
    assert!(forwards.close_listed(&first));
    // A page may still show the first server at 41000.
    assert_eq!(
        forwards
            .start(&second, ForwardOrigin::Listed)
            .unwrap()
            .preferred(),
        None
    );
    assert!(forwards.fail_listed(&second, &forwards.attempt_listed(&second).unwrap()));
    // The first keeps its remembered port.
    assert_eq!(
        forwards
            .start(&first, ForwardOrigin::Listed)
            .unwrap()
            .preferred(),
        Some(41000)
    );
    forwards.close_all_listed();
}

#[test]
fn a_tunnel_lasts_only_while_its_port_listens_at_the_address_it_dials() {
    let mut ports = ListeningPorts::default();
    let host = Host::Ssh("me@devbox".into());
    ports.seed(host.clone(), parse("L 1 *:5173 vite\nE 1 w1\n").unwrap());
    assert!(ports.tunnels_to(&key(5173, None)));
    assert!(!ports.tunnels_to(&key(5174, None)));
    let lan = IpAddr::V4(Ipv4Addr::new(10, 0, 0, 2));
    assert!(!ports.tunnels_to(&key(5173, Some(lan))));
    // The server restarts bound to one address: the old tunnel's key is gone.
    ports.seed(host, parse("L 1 10.0.0.2:5173 vite\nE 1 w1\n").unwrap());
    assert!(!ports.tunnels_to(&key(5173, None)));
    assert!(ports.tunnels_to(&key(5173, Some(lan))));
    // Another host's ports never keep this one's tunnel.
    let other = Key {
        target: "devbox2".into(),
        ..key(5173, Some(lan))
    };
    assert!(!ports.tunnels_to(&other));
}
