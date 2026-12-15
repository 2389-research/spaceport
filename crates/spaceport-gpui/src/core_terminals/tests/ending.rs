// ABOUTME: Exercises closed-tab dispatch through private scripted Core sockets.
// ABOUTME: Controls retry time and waits only on worker completion signals.
use super::*;
use crate::{
    SpaceportWindow,
    browser::{Scope, Store},
    core_terminals::{
        self, Purpose,
        spawning::{Spawned, Spawning},
    },
};
use gpui::{TestAppContext, WindowHandle};
use serde_json::json;
use spaceport_backend::{RunState, TerminalId, TerminalInfo};
use spaceport_core_client::frame::{self, Kind};
use spaceport_panes::Panes;
use std::{
    io::Write,
    sync::mpsc,
    time::{Duration, Instant},
};
use tab_close::{HUB, open, window_on};

pub(super) fn poll_until_complete(cx: &mut TestAppContext, now: Instant) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while cx.update(|cx| {
        Store::update(cx, |store| {
            store.poll_endings(now);
            store.endings_in_flight() != 0
        })
    }) {
        assert!(Instant::now() < deadline, "the worker never completed");
        std::thread::yield_now();
    }
}

fn dispatch(cx: &mut TestAppContext, window: WindowHandle<SpaceportWindow>, now: Instant) -> usize {
    window
        .update(cx, |view, _, cx| {
            view.end_closed_core_terminals_at(now, cx);
            cx.global::<Store>().endings_in_flight()
        })
        .unwrap()
}

#[gpui::test]
fn only_the_origin_retries_and_worker_results_outlive_the_dispatching_window(
    cx: &mut TestAppContext,
) {
    let (first, key) = window_on(cx);
    let (second, _) = window_on(cx);
    let now = Instant::now();
    let closed = open(
        &key,
        Panes::single(TerminalId::new("t1").unwrap()),
        false,
        cx,
    );
    first
        .update(cx, |view, _, cx| {
            view.core_terminals
                .hub
                .set_unavailable_for_test(core_terminals::Error::NotInstalled);
            Store::update(cx, |store| store.close(closed));
        })
        .unwrap();
    assert_eq!(dispatch(cx, first, now), 0);
    let (other, _other_peer) = scripted_core::connect("hub-b");
    second
        .update(cx, |view, _, _| {
            view.core_terminals.hub.set_backend_for_test(other)
        })
        .unwrap();
    assert_eq!(dispatch(cx, second, now), 0);
    assert!(cx.update(|cx| cx.global::<Store>().has_ending()));

    let (backend, mut peer) = scripted_core::connect(HUB);
    for window in [first, second] {
        window
            .update(cx, |view, _, _| {
                view.core_terminals
                    .hub
                    .set_backend_for_test(backend.clone())
            })
            .unwrap();
    }
    assert_eq!(dispatch(cx, first, now), 1);
    assert_eq!(dispatch(cx, second, now), 1);
    let called = scripted_core::request(&mut peer);
    assert_eq!(called["method"], "terminal.kill");
    assert_eq!(called["params"]["terminal"], "t1");
    first
        .update(cx, |_, window, _| window.remove_window())
        .unwrap();
    scripted_core::refuse(&mut peer, &called);
    poll_until_complete(cx, now);
    assert!(cx.update(|cx| cx.global::<Store>().has_ending()));
    assert_eq!(dispatch(cx, second, now), 0);
    let retry = now + Duration::from_secs(1);
    assert_eq!(dispatch(cx, second, retry), 1);
    let next = scripted_core::request(&mut peer);
    assert_eq!(next["method"], "terminal.kill");
    assert_eq!(next["params"], called["params"]);
    let reply = json!({"jsonrpc":"2.0","id":next["id"],"error":{
        "code":-32000,"message":"already gone","data":{"kind":"not_found"}
    }});
    peer.write_all(&frame::encode(0, Kind::Data, &serde_json::to_vec(&reply).unwrap()).unwrap())
        .unwrap();
    poll_until_complete(cx, retry);
    assert!(!cx.update(|cx| cx.global::<Store>().has_ending()));
    cx.quit();
}

#[gpui::test]
fn repaired_spawns_use_the_returned_core_and_refuse_a_mismatched_group(cx: &mut TestAppContext) {
    let (window, key) = window_on(cx);
    let (scope, workspace) = key.parts();
    let (backend, _peer) = scripted_core::connect("replacement");
    let terminal = TerminalId::new("t1").unwrap();
    for purpose in [
        Purpose::Tab { scope, workspace },
        Purpose::Tab {
            scope: Scope::endpoint("local"),
            workspace: "legacy".into(),
        },
    ] {
        let legacy = matches!(
            purpose,
            Purpose::Tab {
                scope: Scope::Legacy(_),
                ..
            }
        );
        let (send, started) = mpsc::sync_channel(1);
        send.send(Spawned {
            replaced: Some(backend.clone()),
            result: Ok(TerminalInfo {
                agent: spaceport_client::protocol::AgentStatus::Unknown,
                cwd: None,
                foreground: None,
                id: terminal.clone(),
                labels: Default::default(),
                name: None,
                pid: None,
                state: RunState::Running,
                title: None,
            }),
        })
        .unwrap();
        let (report, receipt) = mpsc::sync_channel(1);
        window
            .update(cx, |view, window, cx| {
                view.core_terminals.spawning = Spawning::Running {
                    core: HUB.into(),
                    purpose,
                    started,
                    queued: Default::default(),
                    report: Some(report),
                };
                view.finish_started_core_terminal(window, cx);
            })
            .unwrap();
        if legacy {
            let created = receipt.try_recv().unwrap().unwrap();
            cx.update(|cx| {
                Store::update(cx, |store| {
                    assert_eq!(
                        store.terminal_core(created.tab, &terminal),
                        Some("replacement")
                    );
                    store.close(created.tab).unwrap();
                    assert!(store.claim_ending(HUB, Instant::now()).is_none());
                    assert!(store.claim_ending("replacement", Instant::now()).is_some());
                })
            });
        } else {
            assert!(matches!(
                receipt.try_recv(),
                Err(mpsc::TryRecvError::Disconnected)
            ));
            assert!(cx.update(|cx| {
                cx.try_global::<Store>()
                    .is_none_or(|store| store.in_core_group(&key).next().is_none())
            }));
        }
    }
    cx.quit();
}

#[gpui::test]
fn a_moved_legacy_pane_keeps_only_its_own_verified_core(cx: &mut TestAppContext) {
    let (window, _) = window_on(cx);
    let moving = TerminalId::new("t1").unwrap();
    let other = TerminalId::new("t2").unwrap();
    let target = TerminalId::new("t3").unwrap();
    let mut panes = Panes::single(moving.clone());
    panes
        .split(&moving, spaceport_panes::Axis::Row, other)
        .unwrap();
    window
        .update(cx, |view, window, cx| {
            let from = view.core_terminals.show_for_test(panes, false, vec![], cx);
            let to = view
                .core_terminals
                .show_for_test(Panes::single(target), false, vec![], cx);
            Store::update(cx, |store| store.record_terminal_core(from, &moving, HUB));
            assert!(view.move_core_pane(from, &moving, to, window, cx));
            Store::update(cx, |store| {
                store.close(from).unwrap();
                assert!(!store.has_ending());
                store.close(to).unwrap();
                let (id, _ack) = store.claim_ending(HUB, Instant::now()).unwrap();
                assert_eq!(id, moving);
                assert!(store.claim_ending(HUB, Instant::now()).is_none());
            });
        })
        .unwrap();
    cx.quit();
}
