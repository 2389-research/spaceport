// ABOUTME: Checks stand-in shell recovery when a Core connection drops.
// ABOUTME: Scripts the running shell's reuse and fresh attachment on a private socket.

use super::*;
use crate::{
    SpaceportWindow,
    core_terminals::{Error, fallback::Fallback},
    sidebar::layout_tests::fixture_core_window,
};
use gpui::{TestAppContext, WindowHandle};
use serde_json::json;
use spaceport_backend::{AgentStatus, RunState, TerminalId, TerminalInfo};
use spaceport_core_client::{CoreBackend, frame};
use std::{
    io::Write,
    os::unix::net::UnixStream,
    time::{Duration, Instant},
};

fn connected(cx: &mut TestAppContext) -> (WindowHandle<SpaceportWindow>, CoreBackend, UnixStream) {
    let window = cx.add_window(fixture_core_window);
    let (backend, peer) = scripted_core::connect("hub-a");
    window
        .update(cx, |view, _, _| {
            view.live.missing_installation = true;
            view.core_terminals
                .hub
                .set_join_for_test(|_| Err(Error::NotInstalled));
            view.core_terminals
                .hub
                .set_backend_for_test(backend.clone());
        })
        .unwrap();
    (window, backend, peer)
}

/// The shell survived the lost connection, so Core refuses a second one.
fn answer_running_shell(peer: &mut UnixStream) {
    let run = scripted_core::request(peer);
    assert_eq!(run["method"], "terminal.run");
    assert_eq!(run["params"]["name"], "herdr-ui");
    let reply = json!({
        "jsonrpc": "2.0", "id": run["id"],
        "error": {"code": -1, "message": "already running", "data": {"kind": "name_taken"}}
    });
    peer.write_all(
        &frame::encode(0, frame::Kind::Data, &serde_json::to_vec(&reply).unwrap()).unwrap(),
    )
    .unwrap();
    let list = scripted_core::request(peer);
    assert_eq!(list["method"], "terminal.list");
    scripted_core::answer(
        peer,
        &list,
        json!({"terminals": [
            {"address": "t6", "name": "herdr-ui", "state": "live"}
        ]}),
    );
}

#[gpui::test]
fn a_shown_shell_reattaches_after_core_loss(cx: &mut TestAppContext) {
    let (window, backend, peer) = connected(cx);
    let old = window
        .update(cx, |view, _, cx| {
            let info = TerminalInfo {
                agent: AgentStatus::Idle,
                close_status: Some(AgentStatus::Idle),
                cwd: None,
                foreground: None,
                id: TerminalId::new("t6").unwrap(),
                labels: Default::default(),
                name: Some("herdr-ui".into()),
                pid: None,
                state: RunState::Running,
                title: None,
            };
            view.show_core_shell_for_test(info, cx);
            view.core_fallback_view().unwrap().entity_id()
        })
        .unwrap();
    scripted_core::lose(&backend, peer);
    window
        .update(cx, |view, window, cx| {
            view.poll_core_terminals(window, cx);
            assert!(matches!(view.core_terminals.fallback, Fallback::Off));
            assert!(view.core_fallback_view().is_none());
        })
        .unwrap();

    let (rejoined, mut peer) = scripted_core::connect("hub-a");
    window
        .update(cx, |view, _, cx| {
            // A fresh connection after the loss, as the next tick's join would make.
            view.core_terminals.hub.set_backend_for_test(rejoined);
            view.poll_core_fallback(cx);
            assert!(matches!(
                view.core_terminals.fallback,
                Fallback::Starting(_)
            ));
        })
        .unwrap();
    answer_running_shell(&mut peer);
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let shell = window
            .update(cx, |view, _, cx| {
                view.poll_core_fallback(cx);
                view.core_fallback_view()
            })
            .unwrap();
        if let Some(shell) = shell {
            assert_ne!(shell.entity_id(), old);
            break;
        }
        assert!(Instant::now() < deadline, "the shell was not shown again");
        std::thread::yield_now();
    }
    let attach = scripted_core::request(&mut peer);
    assert_eq!(attach["method"], "terminal.attach");
    assert_eq!(attach["params"]["terminal"], "t6");
    scripted_core::answer(
        &mut peer,
        &attach,
        json!({
            "channel": 1, "terminal": {"address": "t6", "name": "herdr-ui", "state": "live"}
        }),
    );
    window
        .update(cx, |view, _, cx| {
            view.live.missing_installation = false;
            view.poll_core_fallback(cx);
            assert!(matches!(view.core_terminals.fallback, Fallback::Off));
        })
        .unwrap();
}

#[gpui::test]
fn core_loss_keeps_a_pending_shell_start(cx: &mut TestAppContext) {
    let (window, backend, peer) = connected(cx);
    let (_send, receive) = std::sync::mpsc::sync_channel(1);
    window
        .update(cx, |view, _, _| {
            view.core_terminals.fallback = Fallback::Starting(receive);
        })
        .unwrap();
    scripted_core::lose(&backend, peer);
    window
        .update(cx, |view, window, cx| {
            view.poll_core_terminals(window, cx);
            assert!(matches!(
                view.core_terminals.fallback,
                Fallback::Starting(_)
            ));
        })
        .unwrap();
}
