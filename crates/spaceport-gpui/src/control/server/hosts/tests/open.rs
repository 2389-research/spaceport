//! `ports open` answers a remote port only once its page opened, or with the
//! tunnel or forward that was to open it failing, never before.
use super::super::ports::{Connection, Opening, start_open, still_connecting, wait_open};
use super::*;
use crate::{
    listening_ports::{Bind, Key, Owner, Port, Scan},
    port_forward::State,
};
use spaceport_remote::Host;
use std::num::NonZeroU16;

/// A window showing workspace `w3` of a saved SSH host, whose scan found a
/// server on port 5173 that a click reaches through a tunnel.
fn ssh_window(cx: &mut TestAppContext) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    let (view, cx) = window(cx);
    cx.update(|_, cx| {
        view.update(cx, |view, _| {
            view.endpoints.push(crate::endpoint::Endpoint::new(
                "ssh:devbox".into(),
                "Devbox".into(),
                spaceport_client::ConnectTarget::Ssh {
                    target: "me@devbox".into(),
                    session: "default".into(),
                },
                true,
            ));
            view.selected_endpoint = 1;
            view.listening_ports
                .seed(Host::Ssh("me@devbox".into()), listing(&[5173]));
        })
    });
    (view, cx)
}

/// What a scan of the SSH host found: `ports` listening in workspace `w3`.
fn listing(ports: &[u16]) -> Scan {
    Scan {
        workspaces: [(
            Owner {
                workspace: "w3".into(),
                socket: String::new(),
            },
            ports
                .iter()
                .map(|&number| Port {
                    number,
                    bind: Bind::Any,
                    process: "node".into(),
                })
                .collect(),
        )]
        .into(),
        ..Scan::default()
    }
}

fn key(port: u16) -> Key {
    Key {
        target: "me@devbox".into(),
        address: None,
        port,
    }
}

/// `ports open`'s first step for `port` of workspace `w3`.
fn start(
    view: &Entity<SpaceportWindow>,
    cx: &mut VisualTestContext,
    port: u16,
) -> Result<Opening, Response> {
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            start_open(view, &caller(Some("w3")), port, window, cx)
        })
    })
}

/// `port` started, and what the request is left waiting on.
fn waiting(
    view: &Entity<SpaceportWindow>,
    cx: &mut VisualTestContext,
    port: u16,
) -> (Place, Connection) {
    match start(view, cx, port) {
        Ok(Opening::Waiting { place, connection }) => (place, connection),
        Ok(Opening::Answered(response)) | Err(response) => {
            panic!("port {port} answered rather than waited: {response:?}");
        }
    }
}

/// The request's next tick.
fn wait(
    view: &Entity<SpaceportWindow>,
    cx: &mut VisualTestContext,
    place: &Place,
    connection: &Connection,
) -> Option<Response> {
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            wait_open(view, place, connection, window, cx)
        })
    })
}

#[cfg(unix)]
#[gpui::test]
fn a_tunnelled_port_answers_once_its_page_opens(cx: &mut TestAppContext) {
    let (view, cx) = ssh_window(cx);
    // The attempt a second click finds running: nothing is spawned, and this
    // test completes it by hand.
    let attempt = cx.update(|_, cx| {
        view.update(cx, |view, _| {
            assert!(view.tunnels.begin(&key(5173)).is_some());
            view.tunnels.attempt(&key(5173)).unwrap()
        })
    });
    let (place, connection) = waiting(&view, cx, 5173);
    let Connection::Tunnel(tunnel) = &connection else {
        panic!("a listed remote port opens through a tunnel, not {connection:?}");
    };
    assert_eq!(*tunnel, key(5173));
    // Still connecting: not answered.
    assert_eq!(wait(&view, cx, &place, &connection), None);
    // The SSH child comes up at its local port: the page opens, and the
    // request answers only now.
    cx.update(|_, cx| {
        view.update(cx, |view, _| {
            let tunnel = crate::listening_ports::Tunnel::around(idle_child(), 40_517);
            assert_eq!(
                view.tunnels.finish(key(5173), &attempt, tunnel),
                Some(40_517)
            );
        })
    });
    let answered = wait(&view, cx, &place, &connection);
    let Some(Response::Done { message }) = answered else {
        panic!("expected the opened page, got {answered:?}");
    };
    assert!(message.contains("Opened port 5173"), "{message}");
    assert_eq!(cx.opened_url().as_deref(), Some("http://127.0.0.1:40517/"));
    // The fake child must not outlive the test.
    cx.update(|_, cx| {
        view.update(cx, |view, _| view.tunnels.close_all());
    });
}

#[gpui::test]
fn a_tunnelled_port_answers_when_its_tunnel_fails(cx: &mut TestAppContext) {
    let (view, cx) = ssh_window(cx);
    let attempt = cx.update(|_, cx| {
        view.update(cx, |view, _| {
            assert!(view.tunnels.begin(&key(5173)).is_some());
            view.tunnels.attempt(&key(5173)).unwrap()
        })
    });
    let (place, connection) = waiting(&view, cx, 5173);
    assert_eq!(wait(&view, cx, &place, &connection), None);
    cx.update(|_, cx| {
        view.update(cx, |view, _| {
            assert!(view.tunnels.fail(&key(5173), &attempt));
        })
    });
    let answered = wait(&view, cx, &place, &connection).unwrap();
    let Response::Error { code, message } = answered else {
        panic!("expected the failed tunnel, got {answered:?}");
    };
    assert_eq!(code, ErrorCode::Failed);
    assert_eq!(message, "No tunnel or forward opened port 5173 of Devbox");
    assert_eq!(cx.opened_url(), None);
}

#[gpui::test]
fn a_port_a_forward_already_reaches_is_answered_with_its_page(cx: &mut TestAppContext) {
    let (view, cx) = ssh_window(cx);
    cx.update(|_, cx| {
        view.update(cx, |view, _| {
            view.port_forwards
                .fixture("me@devbox", 5173, State::Listening { local_port: 40_002 });
        })
    });
    match start(&view, cx, 5173).unwrap() {
        Opening::Answered(Response::Done { message }) => {
            assert!(message.contains("Opened port 5173"), "{message}");
        }
        other => panic!("expected the forward's page, got {other:?}"),
    }
    assert_eq!(cx.opened_url().as_deref(), Some("http://127.0.0.1:40002/"));
}

#[gpui::test]
fn a_forward_still_starting_leaves_the_request_waiting(cx: &mut TestAppContext) {
    let (view, cx) = ssh_window(cx);
    // Port 8080 is not listed: only the hand-started forward reaches it.
    cx.update(|_, cx| {
        view.update(cx, |view, _| {
            view.port_forwards
                .fixture("me@devbox", 8080, State::Starting);
        })
    });
    let (place, connection) = waiting(&view, cx, 8080);
    match &connection {
        Connection::Forward { target, port } => {
            assert_eq!((target.as_str(), port.get()), ("me@devbox", 8080));
        }
        Connection::Tunnel(tunnel) => panic!("8080 opens through a tunnel, not {tunnel:?}"),
    }
    assert_eq!(wait(&view, cx, &place, &connection), None);
    assert_eq!(cx.opened_url(), None);
}

#[test]
fn a_port_still_connecting_answers_with_a_timeout_naming_its_connection() {
    let tunnel = Connection::Tunnel(key(5173));
    let Response::Error { code, message } = still_connecting(5173, &tunnel) else {
        panic!("a port still connecting was answered with a success");
    };
    assert_eq!(code, ErrorCode::Timeout);
    assert!(message.contains("tunnel of port 5173"), "{message}");
    let forward = Connection::Forward {
        target: "me@devbox".into(),
        port: NonZeroU16::new(5173).unwrap(),
    };
    let Response::Error { message, .. } = still_connecting(5173, &forward) else {
        panic!("a port still connecting was answered with a success");
    };
    assert!(message.contains("forward of port 5173"), "{message}");
}

/// A child standing in for the tunnel's `ssh`, which never exits on its own.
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
