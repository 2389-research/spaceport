// ABOUTME: Exercises closed-tab dispatch through private scripted Core sockets.
// ABOUTME: Controls retry time and waits only on worker completion signals.
use super::*;
use crate::{
    SpaceportWindow,
    browser::{CoreGroupKey, Scope, Store},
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

pub(super) fn poll_until_complete(cx: &mut TestAppContext, now: Instant) -> usize {
    let mut revoked = 0;
    let deadline = Instant::now() + Duration::from_secs(5);
    while cx.update(|cx| {
        Store::update(cx, |store| {
            revoked += store.poll_endings(now);
            store.endings_in_flight() != 0
        })
    }) {
        assert!(Instant::now() < deadline, "the worker never completed");
        std::thread::yield_now();
    }
    revoked
}

pub(super) fn dispatch(
    cx: &mut TestAppContext,
    window: WindowHandle<SpaceportWindow>,
    now: Instant,
) -> usize {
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
    let called = verified_kill(&mut peer);
    assert_eq!(called["method"], "terminal.kill");
    assert_eq!(called["params"]["terminal"], "t1");
    first
        .update(cx, |_, window, _| window.remove_window())
        .unwrap();
    refuse_kind(&mut peer, &called, "unavailable");
    poll_until_complete(cx, now);
    assert!(cx.update(|cx| cx.global::<Store>().has_ending()));
    assert_eq!(dispatch(cx, second, now), 0);
    let retry = now + Duration::from_secs(1);
    assert_eq!(dispatch(cx, second, retry), 1);
    let next = verified_kill(&mut peer);
    assert_eq!(next["method"], "terminal.kill");
    assert_eq!(next["params"], called["params"]);
    refuse_kind(&mut peer, &next, "not_found");
    poll_until_complete(cx, retry);
    assert!(!cx.update(|cx| cx.global::<Store>().has_ending()));
    cx.quit();
}

#[gpui::test]
fn finished_spawns_use_their_queued_core_and_refuse_a_mismatched_group(cx: &mut TestAppContext) {
    let (window, key) = window_on(cx);
    let (scope, workspace) = key.parts();
    let (backend, _peer) = scripted_core::connect("hub-b");
    window
        .update(cx, |view, _, _| {
            view.core_terminals.hub.set_backend_for_test(backend);
        })
        .unwrap();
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
            result: Ok(TerminalInfo {
                agent: spaceport_client::protocol::AgentStatus::Unknown,
                close_status: None,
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
                    core: "hub-b".into(),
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
                    assert_eq!(store.terminal_core(created.tab, &terminal), Some("hub-b"));
                    store.close(created.tab).unwrap();
                    assert!(store.claim_ending(HUB, Instant::now()).is_none());
                    assert!(store.claim_ending("hub-b", Instant::now()).is_some());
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
            let from = Store::update(cx, |store| {
                let tab = store
                    .open_spawned(Scope::endpoint("test"), "w", &moving, HUB)
                    .unwrap();
                store.edit_panes(tab, |tree| *tree = panes.clone());
                tab
            });
            view.core_terminals.adopt_for_test(from, &panes, vec![]);
            let to = view
                .core_terminals
                .show_for_test(Panes::single(target), false, vec![], cx);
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

#[gpui::test]
fn a_restored_legacy_driver_attaches_only_panes_owned_by_this_core(cx: &mut TestAppContext) {
    let window = cx.add_window(crate::sidebar::layout_tests::fixture_core_window);
    let (backend, mut peer) = scripted_core::connect("hub-b");
    window
        .update(cx, |view, _, cx| {
            std::sync::Arc::make_mut(view.live.snapshot.as_mut().unwrap()).focused_workspace_id =
                Some("w0".into());
            let (scope, workspace) = view.browser_key().unwrap();
            let a = TerminalId::new("t1").unwrap();
            let b = TerminalId::new("t2").unwrap();
            let mut panes = Panes::single(a.clone());
            panes
                .split(&a, spaceport_panes::Axis::Row, b.clone())
                .unwrap();
            let saved = json!({
                "tabs":[{"id":7,"scope":scope,"workspace_id":workspace,"title":"Legacy",
                    "location":{"kind":"core_terminal","panes":panes}}],
                "legacy_owners":[
                    {"tab":7,"terminal":"t1","core":HUB},
                    {"tab":7,"terminal":"t2","core":"hub-b"}
                ]
            });
            let store = Store::restored_for_test(&serde_json::to_vec(&saved).unwrap()).unwrap();
            let tab = store.tabs().next().unwrap().id;
            cx.set_global(store);
            view.core_terminals.hub.set_backend_for_test(backend);
            view.sync_core_views(cx);
            assert!(!view.core_terminals.views.contains_key(&(tab, a)));
            assert!(view.core_terminals.views.contains_key(&(tab, b)));
        })
        .unwrap();
    let call = scripted_core::request(&mut peer);
    assert_eq!(call["method"], "terminal.attach");
    assert_eq!(call["params"]["terminal"], "t2");
    scripted_core::refuse(&mut peer, &call);
    cx.quit();
}

#[gpui::test]
fn a_machine_qualified_member_ends_on_its_hub_under_its_own_address(cx: &mut TestAppContext) {
    let (window, key) = window_on(cx);
    let now = Instant::now();
    let local = TerminalId::new("t7").unwrap();
    let qualified = TerminalId::new("box/t7").unwrap();
    let local_tab = open(&key, Panes::single(local.clone()), false, cx);
    let remote = open(&key, Panes::single(qualified.clone()), false, cx);
    let (backend, mut peer) = scripted_core::connect(HUB);
    window
        .update(cx, |view, _, cx| {
            view.core_terminals.hub.set_backend_for_test(backend);
            Store::update(cx, |store| store.close(remote));
        })
        .unwrap();
    assert_eq!(dispatch(cx, window, now), 1);
    let get = scripted_core::request(&mut peer);
    assert_eq!(get["method"], "terminal.get");
    assert_eq!(get["params"]["terminal"], "box/t7");
    scripted_core::answer(&mut peer, &get, json!({"address":"box/t7","state":"live"}));
    let kill = scripted_core::request(&mut peer);
    assert_eq!(kill["method"], "terminal.kill");
    assert_eq!(kill["params"]["terminal"], "box/t7");
    scripted_core::answer(
        &mut peer,
        &kill,
        json!({"address":"box/t7","state":"finished"}),
    );
    poll_until_complete(cx, now);
    assert!(!cx.update(|cx| cx.global::<Store>().has_ending()));
    // The group's own terminal of the same local ID is another terminal, and
    // still running.
    assert!(cx.update(|cx| cx.global::<Store>().get(local_tab).is_some()));
    window
        .update(cx, |_, _, cx| {
            Store::update(cx, |store| store.close(local_tab))
        })
        .unwrap();
    assert_eq!(dispatch(cx, window, now), 1);
    let get = scripted_core::request(&mut peer);
    assert_eq!(get["method"], "terminal.get");
    assert_eq!(get["params"]["terminal"], "t7");
    scripted_core::answer(&mut peer, &get, json!({"address":"t7","state":"live"}));
    let kill = scripted_core::request(&mut peer);
    assert_eq!(kill["method"], "terminal.kill");
    assert_eq!(kill["params"]["terminal"], "t7");
    scripted_core::answer(&mut peer, &kill, json!({"address":"t7","state":"finished"}));
    poll_until_complete(cx, now);
    assert!(!cx.update(|cx| cx.global::<Store>().has_ending()));
    cx.quit();
}

#[gpui::test]
fn a_machine_scoped_groups_tab_ends_under_the_machines_name(cx: &mut TestAppContext) {
    let (window, key) = window_on(cx);
    let now = Instant::now();
    let local = TerminalId::new("t7").unwrap();
    let machine = CoreGroupKey::new(
        key.hub_core_id(),
        Some("box"),
        key.document_name(),
        key.group_id(),
    )
    .unwrap();
    // The group on this Core holds a terminal of the same local ID.
    let here = open(&key, Panes::single(local.clone()), false, cx);
    let there = open(&machine, Panes::single(local.clone()), false, cx);
    let (backend, mut peer) = scripted_core::connect(HUB);
    window
        .update(cx, |view, _, cx| {
            view.core_terminals.hub.set_backend_for_test(backend);
            Store::update(cx, |store| store.close(there));
        })
        .unwrap();
    assert_eq!(dispatch(cx, window, now), 1);
    let get = scripted_core::request(&mut peer);
    assert_eq!(get["method"], "terminal.get");
    // The machine-scoped group's `t7` is that machine's terminal, which Core
    // lists under the machine's name.
    assert_eq!(get["params"]["terminal"], "box/t7");
    scripted_core::answer(&mut peer, &get, json!({"address":"box/t7","state":"live"}));
    let kill = scripted_core::request(&mut peer);
    assert_eq!(kill["method"], "terminal.kill");
    assert_eq!(kill["params"]["terminal"], "box/t7");
    scripted_core::answer(
        &mut peer,
        &kill,
        json!({"address":"box/t7","state":"finished"}),
    );
    poll_until_complete(cx, now);
    assert!(!cx.update(|cx| cx.global::<Store>().has_ending()));
    assert!(cx.update(|cx| cx.global::<Store>().get(here).is_some()));
    cx.quit();
}

fn pending(
    cx: &mut TestAppContext,
) -> (
    WindowHandle<SpaceportWindow>,
    CoreGroupKey,
    std::os::unix::net::UnixStream,
) {
    let (window, key) = window_on(cx);
    let closed = open(
        &key,
        Panes::single(TerminalId::new("t1").unwrap()),
        false,
        cx,
    );
    let (backend, peer) = scripted_core::connect(HUB);
    window
        .update(cx, |view, _, cx| {
            view.core_terminals.hub.set_backend_for_test(backend);
            Store::update(cx, |store| store.close(closed));
        })
        .unwrap();
    (window, key, peer)
}

fn lookup(peer: &mut std::os::unix::net::UnixStream) -> serde_json::Value {
    let call = scripted_core::request(peer);
    assert_eq!(call["method"], "terminal.get");
    assert_eq!(call["params"]["terminal"], "t1");
    call
}

fn verified_kill(peer: &mut std::os::unix::net::UnixStream) -> serde_json::Value {
    let get = lookup(peer);
    scripted_core::answer(peer, &get, json!({"address":"t1","state":"live"}));
    let call = scripted_core::request(peer);
    assert_eq!(call["method"], "terminal.kill");
    assert_eq!(call["params"]["terminal"], "t1");
    call
}

#[gpui::test]
fn a_live_kill_result_is_revalidated_before_a_retry(cx: &mut TestAppContext) {
    let (window, _, mut peer) = pending(cx);
    let now = Instant::now();
    assert_eq!(dispatch(cx, window, now), 1);
    let first = verified_kill(&mut peer);
    scripted_core::answer(&mut peer, &first, json!({"address":"t1","state":"live"}));
    poll_until_complete(cx, now);
    assert!(cx.update(|cx| cx.global::<Store>().has_ending()));
    assert_eq!(dispatch(cx, window, now), 0);
    let retry = now + Duration::from_secs(1);
    assert_eq!(dispatch(cx, window, retry), 1);
    let second = verified_kill(&mut peer);
    scripted_core::answer(
        &mut peer,
        &second,
        json!({"address":"t1","state":"finished"}),
    );
    poll_until_complete(cx, retry);
    assert!(!cx.update(|cx| cx.global::<Store>().has_ending()));
    cx.quit();
}

#[gpui::test]
fn reopening_during_lookup_revokes_the_attempt_even_if_closed_again(cx: &mut TestAppContext) {
    let (window, key, mut peer) = pending(cx);
    let now = Instant::now();
    assert_eq!(dispatch(cx, window, now), 1);
    let get = lookup(&mut peer);
    let again = open(
        &key,
        Panes::single(TerminalId::new("t1").unwrap()),
        false,
        cx,
    );
    cx.update(|cx| Store::update(cx, |store| store.close(again)));
    scripted_core::answer(&mut peer, &get, json!({"address":"t1","state":"live"}));
    poll_until_complete(cx, now);
    assert_eq!(dispatch(cx, window, now), 1);
    let fresh = verified_kill(&mut peer);
    scripted_core::answer(
        &mut peer,
        &fresh,
        json!({"address":"t1","state":"finished"}),
    );
    poll_until_complete(cx, now);
    assert!(!cx.update(|cx| cx.global::<Store>().has_ending()));
    cx.quit();
}

fn refuse_kind(peer: &mut std::os::unix::net::UnixStream, call: &serde_json::Value, kind: &str) {
    let reply = json!({"jsonrpc":"2.0","id":call["id"],"error":{
        "code":-32000,"message":"fixture","data":{"kind":kind}
    }});
    peer.write_all(&frame::encode(0, Kind::Data, &serde_json::to_vec(&reply).unwrap()).unwrap())
        .unwrap();
}

#[gpui::test]
fn an_absent_or_finished_address_never_receives_a_kill(cx: &mut TestAppContext) {
    for absent in [true, false] {
        let (window, _, mut peer) = pending(cx);
        let now = Instant::now();
        assert_eq!(dispatch(cx, window, now), 1);
        let request = lookup(&mut peer);
        if absent {
            refuse_kind(&mut peer, &request, "not_found");
        } else {
            scripted_core::answer(
                &mut peer,
                &request,
                json!({"address":"t1","state":"finished"}),
            );
        }
        assert_eq!(poll_until_complete(cx, now), 0);
        assert!(!cx.update(|cx| cx.global::<Store>().has_ending()));
    }
    cx.quit();
}

#[gpui::test]
fn identity_failures_and_permanent_refusals_revoke_without_ack_or_retry(cx: &mut TestAppContext) {
    for request in [lookup, verified_kill] {
        for response in ["mismatch", "denied", "unclassified"] {
            let (window, _, mut peer) = pending(cx);
            let now = Instant::now();
            assert_eq!(dispatch(cx, window, now), 1);
            let call = request(&mut peer);
            match response {
                "mismatch" => scripted_core::answer(
                    &mut peer,
                    &call,
                    json!({"address":"t2","name":"t1","state":"finished"}),
                ),
                "denied" => refuse_kind(&mut peer, &call, "permission_denied"),
                _ => scripted_core::refuse(&mut peer, &call),
            }
            assert_eq!(poll_until_complete(cx, now), 1);
            assert!(!cx.update(|cx| cx.global::<Store>().has_ending()));
            assert_eq!(dispatch(cx, window, now + Duration::from_secs(60)), 0);
        }
    }
    cx.quit();
}
