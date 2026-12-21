//! `ports open` answers a remote port only once its page opened, or with the
//! tunnel or forward that was to open it failing, never before.
use super::super::ports::{Connection, Opening, start_open, still_connecting, wait_open};
use super::*;
use crate::{
    listening_ports::{Bind, Key, Link, Owner, Port, Scan, ScriptedTunnel},
    port_forward::State,
};
use spaceport_remote::Host;
use std::num::NonZeroU16;

/// A window showing workspace `w3` of a saved SSH host, whose scan found a
/// server on port 5173 that a click reaches through a tunnel.
fn ssh_window(cx: &mut TestAppContext) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    let (view, cx) = window(cx);
    cx.cx
        .update(|cx| cx.set_global(ScriptedTunnel(Some(40_517))));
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

/// One window tick polling the forward table, as the app's frame timer does.
fn tick(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.update_port_forwards(window, cx);
        })
    });
}

#[gpui::test]
fn a_tunnelled_port_opens_once_across_completion_and_the_control_watch(cx: &mut TestAppContext) {
    let (view, cx) = ssh_window(cx);
    let (place, connection) = waiting(&view, cx, 5173);
    assert_eq!(wait(&view, cx, &place, &connection), None);
    assert_eq!(cx.opened_url(), None);
    tick(&view, cx);
    // GPUI's test platform remembers only its last URL. Mark the boundary
    // between the completion callback and the watch to detect a second open.
    let callback = cx.opened_url();
    cx.cx.update(|cx| cx.open_url("about:blank"));
    let answered = wait(&view, cx, &place, &connection);
    let Some(Response::Done { message }) = answered else {
        panic!("expected the opened page, got {answered:?}");
    };
    assert!(message.contains("Opened port 5173"), "{message}");
    let watch = cx.opened_url();
    let opens = [callback.as_deref(), watch.as_deref()]
        .into_iter()
        .flatten()
        .filter(|url| *url != "about:blank")
        .collect::<Vec<_>>();
    assert_eq!(opens, ["http://127.0.0.1:40517/"]);
}

#[gpui::test]
fn a_click_opens_its_tunnel_without_a_control_watch(cx: &mut TestAppContext) {
    let (view, cx) = ssh_window(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.open_port_link("ssh:devbox", "w3", &Link::Tunnel(key(5173)), window, cx);
        });
    });
    tick(&view, cx);
    assert_eq!(cx.opened_url().as_deref(), Some("http://127.0.0.1:40517/"));
}

#[gpui::test]
fn a_watch_shares_a_pending_click_but_a_later_request_opens_again(cx: &mut TestAppContext) {
    let (view, cx) = ssh_window(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.open_port_link("ssh:devbox", "w3", &Link::Tunnel(key(5173)), window, cx);
        });
    });
    let (place, connection) = waiting(&view, cx, 5173);
    tick(&view, cx);
    assert_eq!(cx.opened_url().as_deref(), Some("http://127.0.0.1:40517/"));
    cx.cx.update(|cx| cx.open_url("about:blank"));
    assert!(matches!(
        wait(&view, cx, &place, &connection),
        Some(Response::Done { .. })
    ));
    assert_eq!(cx.opened_url().as_deref(), Some("about:blank"));
    assert!(matches!(
        start(&view, cx, 5173),
        Ok(Opening::Answered(Response::Done { .. }))
    ));
    assert_eq!(cx.opened_url().as_deref(), Some("http://127.0.0.1:40517/"));
}

#[gpui::test]
fn a_watch_does_not_report_another_endpoints_page(cx: &mut TestAppContext) {
    let (view, cx) = ssh_window(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.open_port_link("local", "w3", &Link::Tunnel(key(5173)), window, cx);
        });
    });
    let (place, connection) = waiting(&view, cx, 5173);
    cx.update(|_, cx| {
        view.update(cx, |view, _| {
            // The endpoint the watch names is no longer the one this window shows.
            view.endpoints[1].id = "ssh:other".into();
            view.selected_endpoint = 0;
        })
    });
    tick(&view, cx);
    assert_eq!(cx.opened_url().as_deref(), Some("http://127.0.0.1:40517/"));
    let response = wait(&view, cx, &place, &connection).unwrap();
    assert_eq!(error_code(&response), Some(ErrorCode::Failed));
}

#[gpui::test]
fn a_cancelled_attempt_does_not_consume_its_replacements_page(cx: &mut TestAppContext) {
    let (view, cx) = ssh_window(cx);
    let (place, old) = waiting(&view, cx, 5173);
    cx.update(|_, cx| {
        view.update(cx, |view, _| {
            assert!(view.port_forwards.close_listed(&key(5173)))
        })
    });
    let (_, current) = waiting(&view, cx, 5173);
    assert_eq!(
        error_code(&wait(&view, cx, &place, &old).unwrap()),
        Some(ErrorCode::Failed)
    );
    tick(&view, cx);
    assert!(matches!(
        wait(&view, cx, &place, &current),
        Some(Response::Done { .. })
    ));
    assert_eq!(cx.opened_url().as_deref(), Some("http://127.0.0.1:40517/"));
}

#[gpui::test]
fn a_listed_port_waiting_on_a_forward_names_the_forward_on_timeout(cx: &mut TestAppContext) {
    let (view, cx) = ssh_window(cx);
    cx.update(|_, cx| {
        view.update(cx, |view, _| {
            view.port_forwards
                .fixture("me@devbox", 5173, State::Starting);
        });
    });
    let (place, connection) = waiting(&view, cx, 5173);
    assert_eq!(wait(&view, cx, &place, &connection), None);
    let Response::Error { code, message } = still_connecting(5173, &connection) else {
        panic!("a port still connecting was answered with a success");
    };
    assert_eq!(code, ErrorCode::Timeout);
    assert!(message.contains("forward of port 5173"), "{message}");
    assert_eq!(cx.opened_url(), None);
}

#[gpui::test]
fn a_tunnelled_port_answers_when_its_tunnel_fails(cx: &mut TestAppContext) {
    let (view, cx) = ssh_window(cx);
    cx.cx.update(|cx| cx.set_global(ScriptedTunnel(None)));
    let (place, connection) = waiting(&view, cx, 5173);
    assert_eq!(wait(&view, cx, &place, &connection), None);
    tick(&view, cx);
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

#[cfg(unix)]
#[gpui::test]
fn a_port_open_joins_a_listed_tunnel_already_open_for_its_key(cx: &mut TestAppContext) {
    let (view, cx) = ssh_window(cx);
    // Port 8080 is not in this workspace's scan; a listed tunnel already
    // holds its key from another workspace's click.
    let listed = key(8080);
    cx.update(|_, cx| {
        view.update(cx, |view, _| {
            let child = std::process::Command::new("/bin/sh")
                .args(["-c", "exec sleep 600"])
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()
                .unwrap();
            view.port_forwards
                .finish_listed_handle(&listed, child, 40_018);
            assert!(view.port_forwards.is_open_listed(&listed));
        })
    });
    match start(&view, cx, 8080).unwrap() {
        Opening::Answered(Response::Done { message }) => {
            assert!(message.contains("Opened port 8080"), "{message}");
        }
        other => panic!("expected the listed tunnel's page, got {other:?}"),
    }
    assert_eq!(cx.opened_url().as_deref(), Some("http://127.0.0.1:40517/"));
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

#[gpui::test]
fn a_port_still_connecting_answers_with_a_timeout_naming_its_connection(cx: &mut TestAppContext) {
    let (view, cx) = ssh_window(cx);
    let (_, tunnel) = waiting(&view, cx, 5173);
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
