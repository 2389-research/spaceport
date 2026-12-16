// ABOUTME: Checks that closing a herdr-core tab ends its terminals, not a mirror's.
// ABOUTME: Checks that a reconnect attaches every pane again, asking for its scrollback.
#![cfg(unix)]

use super::scripted_core::{self, refuse, request};
use crate::{
    SpaceportWindow,
    browser::{CoreGroupKey, Location, Store, TabId},
    core_terminals::{self, Start},
    sidebar::layout_tests::fixture_core_window,
};
use gpui::{TestAppContext, WindowHandle};
use spaceport_backend::TerminalId;
use spaceport_core_client::wire::Doc;
use spaceport_panes::{Axis, Panes};
use std::os::unix::net::UnixStream;
use uuid::Uuid;

pub(super) const HUB: &str = "hub-a";

fn id(name: &str) -> TerminalId {
    TerminalId::new(name).unwrap()
}

fn no_core(_: Start) -> Result<spaceport_core_client::CoreBackend, core_terminals::Error> {
    Err(core_terminals::Error::NotInstalled)
}

fn panes(names: &[&str]) -> Panes {
    let mut panes = Panes::single(id(names[0]));
    for (index, name) in names.iter().enumerate().skip(1) {
        panes
            .split(&id(names[index - 1]), Axis::Row, id(name))
            .unwrap();
    }
    panes
}

/// The document a Core of `HUB` reports, holding the one group.
fn document(group: Uuid) -> Doc {
    Doc {
        value: serde_json::json!({"schema_version":1,"workspaces":[
            {"id":group,"label":"Core group"}
        ]}),
        version: 3,
    }
}

/// A window showing the Core group, its hub never dialling a Core.
pub(super) fn window_on(cx: &mut TestAppContext) -> (WindowHandle<SpaceportWindow>, CoreGroupKey) {
    let group = Uuid::from_u128(71);
    let key = CoreGroupKey::new(HUB, None, "spaceport", group).unwrap();
    let window = cx.add_window(fixture_core_window);
    cx.update(|cx| core_terminals::set_document_for_test_as(cx, HUB, document(group)));
    window
        .update(cx, |view, _, cx| {
            view.core_terminals.hub.set_join_for_test(no_core);
            assert!(view.show_core_group(&key, cx));
        })
        .unwrap();
    (window, key)
}

pub(super) fn open(
    key: &CoreGroupKey,
    panes: Panes,
    observe: bool,
    cx: &mut TestAppContext,
) -> TabId {
    cx.update(|cx| {
        Store::update(cx, |store| {
            store.open_core(
                key,
                Some(Location::CoreTerminal {
                    panes,
                    observe,
                    name: None,
                }),
            )
        })
        .unwrap()
    })
}

fn tick(window: &WindowHandle<SpaceportWindow>, cx: &mut TestAppContext) {
    window
        .update(cx, |view, window, cx| view.poll_core_terminals(window, cx))
        .unwrap();
}

/// The terminals the window sends `terminal.kill` for, once it has sent
/// `count` of them. Calls the test cannot answer are refused so that their
/// workers end rather than wait.
fn kills(peer: &mut UnixStream, count: usize) -> Vec<TerminalId> {
    let mut killed = Vec::new();
    while killed.len() < count {
        let called = request(peer);
        if called["method"] == "terminal.get" {
            scripted_core::answer(
                peer,
                &called,
                serde_json::json!({"address":called["params"]["terminal"],"state":"live"}),
            );
            continue;
        }
        if called["method"] == "terminal.kill" {
            let name = called["params"]["terminal"].as_str().unwrap().to_owned();
            scripted_core::answer(
                peer,
                &called,
                serde_json::json!({"address":name,"state":"finished"}),
            );
            killed.push(TerminalId::new(&name).unwrap());
            continue;
        }
        refuse(peer, &called);
    }
    killed
}

/// The history each attach asked the Core to paint first.
fn attached(peer: &mut UnixStream, count: usize) -> Vec<u64> {
    let mut history = Vec::new();
    while history.len() < count {
        let called = request(peer);
        if called["method"] == "terminal.attach" {
            history.push(called["params"]["history"].as_u64().unwrap_or(0));
        }
        refuse(peer, &called);
    }
    history
}

#[gpui::test]
fn closing_a_core_tab_ends_its_terminals_and_leaves_a_mirror_watching(cx: &mut TestAppContext) {
    let (window, key) = window_on(cx);
    let (backend, mut peer) = scripted_core::connect(HUB);
    window
        .update(cx, |view, _, _| {
            view.core_terminals.hub.set_backend_for_test(backend)
        })
        .unwrap();
    let driving = open(&key, panes(&["t1", "t2"]), false, cx);
    let mirror = open(&key, Panes::single(id("m1")), true, cx);
    // Each tab attaches its panes, which the fixture Core refuses.
    tick(&window, cx);
    assert_eq!(
        attached(&mut peer, 3),
        [scripted_core::SCROLLBACK as u64; 3],
        "two panes and the mirror attached"
    );

    // A mirror stops watching: it leaves no terminal to end.
    window
        .update(cx, |view, window, cx| {
            view.close_browser_tab(mirror, window, cx)
        })
        .unwrap();
    tick(&window, cx);
    assert!(
        !cx.update(|cx| cx.global::<Store>().has_ending()),
        "a closed mirror leaves nothing to end"
    );

    window
        .update(cx, |view, window, cx| {
            view.close_browser_tab(driving, window, cx)
        })
        .unwrap();
    tick(&window, cx);
    let mut ended = kills(&mut peer, 2);
    super::ending::poll_until_complete(cx, std::time::Instant::now());
    ended.sort_unstable();
    assert_eq!(ended, [id("t1"), id("t2")], "one kill per pane of the tab");
    assert!(
        !cx.update(|cx| cx.global::<Store>().has_ending()),
        "and nothing else was left to end"
    );
    // Neither a closed terminal tab nor a mirror is offered for reopening.
    let reopenable = cx.update(|cx| {
        let (scope, workspace) = key.parts();
        cx.global::<Store>()
            .peek_closed(&scope, &workspace)
            .cloned()
    });
    assert!(
        reopenable.is_none(),
        "a closed terminal tab has nothing to reopen"
    );
    cx.quit();
}

#[gpui::test]
fn a_reconnect_attaches_every_pane_again_asking_for_the_scrollback(cx: &mut TestAppContext) {
    let (window, key) = window_on(cx);
    let (first, mut first_peer) = scripted_core::connect(HUB);
    window
        .update(cx, |view, _, _| {
            view.core_terminals.hub.set_backend_for_test(first)
        })
        .unwrap();
    let tab = open(&key, panes(&["t1", "t2"]), false, cx);
    tick(&window, cx);
    let before = attached(&mut first_peer, 2);
    assert_eq!(before, [scripted_core::SCROLLBACK as u64; 2]);

    // The connection drops, and the same boot answers again.
    window
        .update(cx, |view, _, _| {
            scripted_core::lose(view.core_terminals.hub.backend().unwrap(), first_peer);
        })
        .unwrap();
    tick(&window, cx);
    let (second, mut second_peer) = scripted_core::connect(HUB);
    // The same boot reports the group the window shows again.
    cx.update(|cx| core_terminals::set_document_for_test_as(cx, HUB, document(key.group_id())));
    window
        .update(cx, |view, _, cx| {
            view.core_terminals.hub.set_backend_for_test(second);
            assert!(view.show_core_group(&key, cx));
        })
        .unwrap();
    tick(&window, cx);

    let after = attached(&mut second_peer, 2);
    assert_eq!(after, before, "the scrollback asked for did not change");
    let kept = cx.update(
        |cx| match &cx.global::<Store>().get(tab).unwrap().location {
            Some(Location::CoreTerminal { panes, .. }) => panes.len(),
            other => panic!("a Core tab, not {other:?}"),
        },
    );
    assert_eq!(kept, 2, "the tab keeps its panes across the reconnect");
    cx.quit();
}

#[gpui::test]
fn an_unavailable_core_keeps_the_close_for_its_next_join(cx: &mut TestAppContext) {
    let (window, key) = window_on(cx);
    let driving = open(&key, panes(&["t1"]), false, cx);
    window
        .update(cx, |view, _, cx| {
            // An outage says nothing about whether the terminal is still running.
            view.core_terminals
                .hub
                .set_unavailable_for_test(core_terminals::Error::NotInstalled);
            Store::update(cx, |store| store.close(driving));
            assert!(cx.global::<Store>().has_ending(), "its terminal queued");
            view.end_closed_core_terminals(cx);
            assert!(cx.global::<Store>().has_ending(), "kept for a later join");
        })
        .unwrap();
    cx.quit();
}
