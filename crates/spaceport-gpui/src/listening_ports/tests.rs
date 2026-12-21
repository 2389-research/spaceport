// ABOUTME: Tests listening-port discovery, presentation, and SSH lifetimes.
// ABOUTME: Shares isolated child helpers for tunnel lifecycle tests.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use super::{
    Daemon, Key, ListeningPorts, Reading,
    scan::{Bind, COMMAND, Link, MAX_ARGS, MAX_PORTS, Origin, Port, Scan, parse},
};
use crate::Error;
#[cfg(unix)]
use crate::port_forward::{self, PortForwards};
use spaceport_client::ConnectTarget;
use spaceport_remote::Host;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

mod core_terminals;
mod en_xa;
mod excluded_processes;
mod forward_lookup;
#[cfg(unix)]
mod repeated_scans;
mod shell_errors;
mod ssh_links;
mod status_bar;
#[cfg(unix)]
mod tunnel_attempts;
mod wsl_hosts;

/// The ports one workspace was found with, whichever daemon it named.
fn of<'a>(scan: &'a Scan, workspace: &str) -> &'a [Port] {
    scan.workspaces
        .iter()
        .find(|(owner, _)| owner.workspace == workspace)
        .map(|(_, ports)| ports.as_slice())
        .unwrap()
}

fn remote(session: &str) -> Daemon {
    Daemon::of(&ConnectTarget::Ssh {
        target: "devbox".into(),
        session: session.into(),
    })
    .unwrap()
}

fn port(number: u16, bind: Bind, process: &str) -> Port {
    Port {
        number,
        bind,
        process: process.into(),
    }
}

#[test]
fn listeners_belong_to_the_workspace_their_process_names() {
    // lsof's addresses, as the macOS branch prints them.
    let ports = parse(
        "L 10 *:5173 node\n\
         L 10 [::1]:5173 node\n\
         L 11 127.0.0.1:3000 Google Chrome He\n\
         L 12 *:7000 ControlCenter\n\
         L 13 192.168.1.5:8080 python3\n\
         E 10 w7V\n\
         E 11 w7V\n\
         E 13 wE\n",
    )
    .unwrap();
    assert_eq!(
        of(&ports, "w7V"),
        [
            port(3000, Bind::Loopback, "Google Chrome He"),
            // Both sockets of one server are one port, the wider kept.
            port(5173, Bind::Any, "node"),
        ]
    );
    assert_eq!(
        of(&ports, "wE"),
        [port(
            8080,
            Bind::Address(IpAddr::V4(Ipv4Addr::new(192, 168, 1, 5))),
            "python3"
        )]
    );
    // A process started outside Herdr belongs to no workspace.
    assert_eq!(ports.workspaces.len(), 2);
}

#[test]
fn ss_addresses_parse_like_lsof_ones() {
    let ports = parse(
        "L 1 0.0.0.0:3000 node\n\
         L 1 [::]:3000 node\n\
         L 2 127.0.0.53%lo:53 resolved\n\
         L 3 [fe80::1%eth0]:9000 api\n\
         L 4 [::1]:4000 vite\n\
         E 1 w1\nE 2 w1\nE 3 w1\nE 4 w1\n",
    )
    .unwrap();
    let binds: Vec<(u16, Bind)> = of(&ports, "w1")
        .iter()
        .map(|port| (port.number, port.bind))
        .collect();
    assert_eq!(
        binds,
        [
            (53, Bind::Loopback),
            (3000, Bind::Any),
            (4000, Bind::Loopback),
            (
                9000,
                Bind::Address(IpAddr::V6(Ipv6Addr::new(0xfe80, 0, 0, 0, 0, 0, 0, 1)))
            ),
        ]
    );
}

#[test]
fn malformed_and_untrusted_lines_are_dropped() {
    let long = "w".repeat(65);
    let text = format!(
        "garbage\n\
         L x *:1 a\n\
         L 1 *:0 zero\n\
         L 1 *:70000 big\n\
         L 1 nohost dev\n\
         L 1 example.com:80 named\n\
         L 1 *:81 \x1b[31mred\x07\n\
         L 2 *:82 eq\n\
         L 3 *:83 long\n\
         E 1 w1\n\
         E 2 a=b\n\
         E 3 {long}\n\
         E y w1\n"
    );
    let ports = parse(&text).unwrap();
    assert_eq!(ports.workspaces.len(), 1);
    // Control characters are stripped from the name; the rest is display text.
    assert_eq!(of(&ports, "w1"), [port(81, Bind::Any, "[31mred")]);
}

#[test]
fn a_host_without_tools_says_so() {
    assert!(matches!(
        parse("N\n"),
        Err(Error::ListeningPorts(super::Error::Tool))
    ));
    // An idle host answers with nothing at all, which is no ports, not an error.
    assert_eq!(parse("\n").unwrap(), Scan::default());
}

#[test]
fn each_workspace_keeps_its_lowest_ports_only() {
    let mut text = String::new();
    for number in (1..=MAX_PORTS as u16 + 8).rev() {
        text.push_str(&format!("L 1 *:{} srv\n", 1000 + number));
    }
    text.push_str("E 1 w1\n");
    let ports = parse(&text).unwrap();
    let numbers: Vec<u16> = of(&ports, "w1").iter().map(|port| port.number).collect();
    assert_eq!(numbers.len(), MAX_PORTS);
    assert_eq!(numbers.first(), Some(&1001));
    assert!(numbers.windows(2).all(|pair| pair[0] < pair[1]));
}

#[test]
fn local_ports_open_where_they_listen() {
    let local = Origin::Local;
    let url = |port: &Port| match port.link(&local) {
        Some(Link::Page(url)) => Some(url.as_str().to_owned()),
        _ => None,
    };
    let any = port(3000, Bind::Any, "node");
    let loopback = port(5173, Bind::Loopback, "vite");
    let lan = port(
        8080,
        Bind::Address(IpAddr::V4(Ipv4Addr::new(10, 0, 0, 2))),
        "py",
    );
    let v6 = port(
        9000,
        Bind::Address(IpAddr::V6(Ipv6Addr::new(0xfd00, 0, 0, 0, 0, 0, 0, 2))),
        "api",
    );
    assert_eq!(url(&any).as_deref(), Some("http://localhost:3000/"));
    assert_eq!(url(&loopback).as_deref(), Some("http://localhost:5173/"));
    assert_eq!(url(&lan).as_deref(), Some("http://10.0.0.2:8080/"));
    assert_eq!(url(&v6).as_deref(), Some("http://[fd00::2]:9000/"));
    // A WSL distribution's ports are this machine's too.
    assert_eq!(Origin::new(&Host::Wsl("Ubuntu".into())), Origin::Local);
    assert_eq!(any.address(), "*:3000");
    assert_eq!(loopback.address(), "localhost:5173");
}

#[test]
fn only_a_different_scan_changes_what_is_shown() {
    let mut reading = Reading::default();
    let found = parse("L 1 *:3000 node\nE 1 w1\n").unwrap();
    assert!(reading.apply(Ok(found.clone())));
    assert!(!reading.apply(Ok(found.clone())));
    // A failed scan keeps the last ports and is not a change.
    assert!(
        !reading.apply(Err(super::Error::Scan(Box::new(
            spaceport_remote::host_shell::Error::Unreachable.into()
        ))
        .into()))
    );
    assert_eq!(reading.found, found);
    let error = reading.error.clone().unwrap();
    assert!(
        error.starts_with("Could not read listening ports"),
        "{error}"
    );
    assert!(error.contains("shell"), "the cause is kept: {error}");
    assert!(reading.apply(Ok(Scan::default())));
    assert_eq!(reading.error, None);
}

#[test]
fn seeded_hosts_are_looked_up_by_workspace_and_forgotten_when_dropped() {
    let mut ports = ListeningPorts::default();
    let daemon = remote("default");
    let host = daemon.host().clone();
    ports.seed(host.clone(), parse("L 1 *:3000 node\nE 1 w1\n").unwrap());
    assert_eq!(
        ports
            .get(&daemon, "w1")
            .map_or(0, |listed| listed.ports.len()),
        1
    );
    assert!(ports.get(&daemon, "w2").is_none());
    assert!(
        ports
            .get(&Daemon::of(&ConnectTarget::Local).unwrap(), "w1")
            .is_none()
    );
    // A host still wanted keeps its reading; no worker is started for it.
    assert!(!ports.poll([host.clone(), host.clone()]));
    assert_eq!(
        ports
            .get(&daemon, "w1")
            .map_or(0, |listed| listed.ports.len()),
        1
    );
    assert!(
        ports.poll(std::iter::empty()),
        "dropping shown ports is a change"
    );
    assert!(ports.get(&daemon, "w1").is_none());
    assert!(!ports.poll(std::iter::empty()));
}

/// The real step against this machine's own tools: a socket this test holds
/// is listed with this process's id.
#[cfg(unix)]
#[test]
fn this_machine_lists_a_socket_this_process_holds() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let number = listener.local_addr().unwrap().port();
    let mut shell = super::local_shell().unwrap();
    let output = shell.run(COMMAND, super::STEP_TIMEOUT).unwrap();
    if output.stdout.lines().any(|line| line == "N") {
        // Neither ss nor lsof here; parse must say so rather than show nothing.
        assert!(matches!(
            parse(&output.stdout),
            Err(Error::ListeningPorts(super::Error::Tool))
        ));
        return;
    }
    let expected = format!("L {} 127.0.0.1:{number} ", std::process::id());
    assert!(
        output
            .stdout
            .lines()
            .any(|line| line.starts_with(&expected)),
        "{expected:?} missing from {:?}",
        output.stdout
    );
    parse(&output.stdout).unwrap();
}

#[test]
fn listeners_name_the_daemon_whose_pane_started_them() {
    let ports = parse(
        "L 1 *:3000 node\n\
         L 2 *:4000 vite\n\
         L 3 *:5000 api\n\
         E 1 w1 /home/me/.config/herdr/sessions/my work/herdr.sock\n\
         E 2 w2 \n\
         E 3 w3 /bad\u{7}/herdr.sock\n",
    )
    .unwrap();
    let socket = |workspace: &str| {
        ports
            .workspaces
            .keys()
            .find(|owner| owner.workspace == workspace)
            .map(|owner| owner.socket.as_str())
    };
    // Paths may hold spaces; the socket is the rest of the line.
    assert_eq!(
        socket("w1"),
        Some("/home/me/.config/herdr/sessions/my work/herdr.sock")
    );
    assert_eq!(socket("w2"), Some(""));
    assert_eq!(socket("w3"), Some(""), "control characters are not a path");
}

#[test]
fn two_sessions_on_one_host_keep_their_own_ports() {
    let mut ports = ListeningPorts::default();
    let found = parse(
        "L 1 *:3000 web\n\
         L 2 *:4000 api\n\
         L 3 *:5000 old\n\
         E 1 w1 /home/me/.config/herdr/herdr.sock\n\
         E 2 w1 /home/me/.config/herdr/sessions/work/herdr.sock\n\
         E 3 w9\n",
    )
    .unwrap();
    ports.seed(Host::Ssh("devbox".into()), found);
    let numbers = |daemon: &Daemon, workspace: &str| -> Vec<u16> {
        ports
            .get(daemon, workspace)
            .map(|listed| listed.ports.iter().map(|port| port.number).collect())
            .unwrap_or_default()
    };
    // One workspace id in two sessions: each session sees only its own.
    assert_eq!(numbers(&remote("default"), "w1"), [3000]);
    assert_eq!(numbers(&remote("work"), "w1"), [4000]);
    assert!(numbers(&remote("other"), "w1").is_empty());
    // A pane that did not name its daemon is shown to any of them.
    assert_eq!(numbers(&remote("work"), "w9"), [5000]);
}

#[cfg(unix)]
#[test]
fn a_local_daemon_owns_the_api_socket_beside_its_client_socket() {
    let daemon = Daemon::of(&ConnectTarget::Socket(
        "/cfg/herdr/sessions/work/herdr-client.sock".into(),
    ))
    .unwrap();
    assert!(daemon.owns("/cfg/herdr/sessions/work/herdr.sock"));
    assert!(!daemon.owns("/cfg/herdr/herdr.sock"));
    assert!(!daemon.owns("/cfg/herdr-dev/sessions/work/herdr.sock"));
    assert!(daemon.owns(""));
    let custom = Daemon::of(&ConnectTarget::Socket("/run/x/dev-client.sock".into())).unwrap();
    assert!(custom.owns("/run/x/dev.sock"));
    assert!(!custom.owns("/run/x/herdr.sock"));
}

/// A child that runs until killed, standing in for an SSH master.
#[cfg(unix)]
fn idle_child() -> std::process::Child {
    std::process::Command::new("/bin/sh")
        .args(["-c", "exec sleep 600"])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap()
}

/// Whether `pid` has exited and been reaped, waiting a bounded while for the
/// reaper thread.
#[cfg(unix)]
fn gone(pid: u32) -> bool {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while std::time::Instant::now() < deadline {
        let alive = std::process::Command::new("/bin/kill")
            .args(["-0", &pid.to_string()])
            .stderr(std::process::Stdio::null())
            .status()
            .is_ok_and(|status| status.success());
        if !alive {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    false
}

#[cfg(unix)]
fn listed(port: u16) -> Key {
    Key {
        target: "devbox".into(),
        address: None,
        port,
    }
}

#[cfg(unix)]
#[test]
fn tunnels_close_with_their_port_and_never_open_twice() {
    let key = listed(5173);
    let mut forwards = PortForwards::default();
    assert_eq!(
        forwards.start_scripted(&key, Some(41_000)).unwrap(),
        Some(5173),
        "the server's own number first"
    );
    assert!(
        matches!(
            forwards.start_scripted(&key, Some(41_000)),
            Err(Error::PortForward(port_forward::Error::Duplicate(_)))
        ),
        "one attempt at a time"
    );
    let child = idle_child();
    let pid = child.id();
    forwards.finish_listed_handle(&key, child, 41_000);
    assert_eq!(forwards.live_local(&key), Some(41_000));
    // A retry while the tunnel is open keeps it until the replacement listens
    // or fails, and prefers the same local port.
    assert_eq!(forwards.start_scripted(&key, None).unwrap(), Some(41_000));
    assert_eq!(
        forwards.poll().len(),
        1,
        "the replacement attempt's failure reports"
    );
    assert_eq!(forwards.live_local(&key), Some(41_000));
    // The port stops listening: its tunnel's child is killed and reaped.
    forwards.retain_listed(|_| false);
    assert_eq!(forwards.listed_len(), 0);
    assert!(gone(pid), "the tunnel's child outlived it");
}

#[cfg(unix)]
#[test]
fn a_tunnel_can_be_closed_by_hand_and_reopens_on_its_old_port() {
    let (mine, other) = (listed(5173), listed(5174));
    let mut forwards = PortForwards::default();
    let (child, kept) = (idle_child(), idle_child());
    let (pid, kept_pid) = (child.id(), kept.id());
    forwards.finish_listed_handle(&mine, child, 41_005);
    forwards.finish_listed_handle(&other, kept, 41_006);
    assert!(forwards.is_open_listed(&mine));

    assert!(forwards.close_listed(&mine));

    assert!(!forwards.is_open_listed(&mine));
    assert!(gone(pid), "the closed tunnel's child outlived it");
    assert!(forwards.is_open_listed(&other), "other tunnels stay open");
    assert!(!gone(kept_pid));
    assert!(!forwards.close_listed(&mine), "nothing left to close");
    assert_eq!(
        forwards.start_scripted(&mine, Some(41_007)).unwrap(),
        Some(41_005)
    );
    forwards.close_all_listed();
}

#[cfg(unix)]
#[test]
fn closing_a_tunnel_still_opening_drops_its_result() {
    let key = listed(8081);
    let mut forwards = PortForwards::default();
    assert!(forwards.start_scripted(&key, Some(41_007)).is_ok());
    assert!(forwards.close_listed(&key));
    assert!(forwards.poll().is_empty());
    assert!(!forwards.is_open_listed(&key));
    assert!(!forwards.is_opening_listed(&key));
}

#[cfg(unix)]
#[test]
fn closing_all_kills_a_tunnel_that_is_still_connecting() {
    let key = listed(3002);
    let mut forwards = PortForwards::default();
    let child = idle_child();
    let pid = child.id();
    forwards.insert_listed_attempt(key.clone(), child);
    assert!(forwards.is_opening_listed(&key));

    forwards.close_all_listed();

    assert!(gone(pid), "the connecting child outlived close_all");
    assert!(!forwards.is_opening_listed(&key));
    assert!(
        forwards.poll().is_empty(),
        "nobody waits for the cancelled attempt"
    );
}

#[cfg(unix)]
#[test]
fn closing_a_connecting_port_by_hand_or_when_it_unlists_kills_its_child() {
    for by_hand in [true, false] {
        let key = listed(3003);
        let mut forwards = PortForwards::default();
        let child = idle_child();
        let pid = child.id();
        forwards.insert_listed_attempt(key.clone(), child);

        if by_hand {
            assert!(forwards.close_listed(&key));
        } else {
            assert!(
                !forwards.retain_listed(|_| false),
                "no open tunnel went away"
            );
        }

        assert!(gone(pid), "by_hand={by_hand}");
        assert!(!forwards.is_opening_listed(&key));
    }
}

#[cfg(unix)]
#[test]
fn closing_all_tunnels_kills_every_child() {
    let (open, opening) = (listed(3000), listed(3001));
    let mut forwards = PortForwards::default();
    let open_child = idle_child();
    let open_pid = open_child.id();
    forwards.finish_listed_handle(&open, open_child, 41_003);
    let attempt_child = idle_child();
    let attempt_pid = attempt_child.id();
    forwards.insert_listed_attempt(opening.clone(), attempt_child);

    forwards.close_all_listed();

    assert_eq!(forwards.listed_len(), 0);
    assert!(gone(open_pid), "the open tunnel's child outlived close_all");
    assert!(gone(attempt_pid), "the opening child outlived close_all");
    assert_eq!(
        forwards.start_scripted(&open, Some(41_004)).unwrap(),
        Some(3000),
        "no stale local port kept"
    );
    forwards.close_all_listed();
}

#[cfg(unix)]
#[test]
fn retain_reports_when_a_dead_tunnel_is_pruned() {
    let key = listed(9001);
    let mut forwards = PortForwards::default();
    let mut child = idle_child();
    child.kill().unwrap();
    child.wait().unwrap();
    forwards.insert_listed(key.clone(), child, 41_008);
    assert!(
        forwards.retain_listed(|_| true),
        "the redraw must be requested"
    );
    assert!(!forwards.is_open_listed(&key));
    assert!(!forwards.retain_listed(|_| true), "nothing more changed");
}

#[cfg(unix)]
#[test]
fn a_tunnel_finished_after_its_port_closed_is_dropped() {
    let key = listed(8080);
    let mut forwards = PortForwards::default();
    let child = idle_child();
    let pid = child.id();
    forwards.insert_listed_attempt(key.clone(), child);
    assert!(!forwards.retain_listed(|_| false));
    assert!(gone(pid));
    assert!(forwards.poll().is_empty());
    assert_eq!(forwards.live_local(&key), None);
}

#[cfg(unix)]
#[test]
fn a_dead_tunnel_is_forgotten() {
    let key = listed(9000);
    let mut forwards = PortForwards::default();
    let mut child = idle_child();
    child.kill().unwrap();
    child.wait().unwrap();
    forwards.insert_listed(key.clone(), child, 41_002);
    assert_eq!(forwards.live_local(&key), None);
    assert_eq!(forwards.listed_len(), 0);
}

#[cfg(unix)]
#[test]
fn a_local_port_is_never_handed_back_to_a_previous_remote_port() {
    let (first, second) = (listed(3000), listed(4000));
    let mut forwards = PortForwards::default();
    let child = idle_child();
    let pid = child.id();
    forwards.finish_listed_handle(&first, child, 41_000);
    // The first tunnel dies; its local port is reused by the second.
    let killed = std::process::Command::new("/bin/kill")
        .args(["-9", &pid.to_string()])
        .status()
        .unwrap();
    assert!(killed.success());
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while forwards.live_local(&first).is_some() {
        assert!(
            std::time::Instant::now() < deadline,
            "the child never exited"
        );
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(forwards.start_scripted(&second, Some(41_000)).is_ok());
    assert!(forwards.poll().len() == 1);
    assert_eq!(forwards.live_local(&second), Some(41_000));
    // Reopening the first must not prefer the port now showing the second.
    assert_eq!(
        forwards.start_scripted(&first, Some(41_001)).unwrap(),
        Some(3000)
    );
    forwards.retain_listed(|_| false);
}
