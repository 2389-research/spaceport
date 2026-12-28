// ABOUTME: Checks that closing one pane ends a terminal only where it runs.
// ABOUTME: Records each dispatch before worker startup and tests the worker separately.

use super::{
    scripted_core,
    tab_close::{HUB, open, window_on},
};
use crate::{
    SpaceportWindow,
    browser::{CoreGroupKey, Location, Scope, Store, TabId},
    chat::tests::core_panes,
    controls::Command,
    core_terminals::{
        TabPanes, layout,
        menu::{Action, Target},
        tabs::ending::{PANE_DISPATCHES, end_pane, ends_exact_live},
    },
    menu::Page,
};
use gpui::{KeyDownEvent, Keystroke, PlatformInput, TestAppContext, WindowHandle, point, px};
use serde_json::{Value, json};
use spaceport_backend::TerminalId;
use spaceport_panes::{Axis, Panes};
use std::os::unix::net::UnixStream;

fn id(name: &str) -> TerminalId {
    TerminalId::new(name).unwrap()
}

fn single(name: &str) -> Location {
    Location::CoreTerminal {
        panes: Panes::single(id(name)),
        observe: false,
        name: None,
    }
}

fn two_panes() -> Panes {
    let mut panes = Panes::single(id("t1"));
    panes.split(&id("t1"), Axis::Row, id("t2")).unwrap();
    panes
}

/// Shows `tab` in this window's tab map, so a pane command finds its tree.
fn shown(window: &WindowHandle<SpaceportWindow>, tab: TabId, cx: &mut TestAppContext) {
    window
        .update(cx, |view, _, cx| {
            let store = cx.try_global::<Store>().unwrap();
            let Some(Location::CoreTerminal { panes, .. }) = &store.get(tab).unwrap().location
            else {
                unreachable!("a Core terminal tab");
            };
            view.core_terminals
                .tabs
                .insert(tab, TabPanes::new(panes.first().clone()));
        })
        .unwrap();
}

/// Joins this window to a scripted Core named `HUB`.
fn joined(window: &WindowHandle<SpaceportWindow>, cx: &mut TestAppContext) -> UnixStream {
    let (backend, peer) = scripted_core::connect(HUB);
    window
        .update(cx, |view, _, _| {
            view.core_terminals.hub.set_backend_for_test(backend)
        })
        .unwrap();
    peer
}

/// Holds the pane-dispatch capture open across the keys a test presses, so
/// nothing can send an ending between one assertion and the next.
struct Captured;

impl Captured {
    fn open() -> Self {
        assert!(PANE_DISPATCHES.replace(Some(Vec::new())).is_none());
        Self
    }

    /// What was dispatched so far, leaving the capture open.
    fn since(&mut self) -> Vec<(String, TerminalId)> {
        PANE_DISPATCHES
            .replace(Some(Vec::new()))
            .unwrap_or_default()
    }
}

impl Drop for Captured {
    fn drop(&mut self) {
        PANE_DISPATCHES.set(None);
    }
}

fn capture_dispatches(close: impl FnOnce()) -> Vec<(String, TerminalId)> {
    let mut captured = Captured::open();
    close();
    captured.since()
}

fn key(typed: &'static str) -> KeyDownEvent {
    KeyDownEvent {
        keystroke: Keystroke::parse(typed).unwrap(),
        is_held: false,
        prefer_character_input: false,
    }
}

#[derive(Clone, Copy, Debug)]
enum Close {
    Keyboard,
    Menu,
}

impl Close {
    fn dispatches(
        self,
        window: &WindowHandle<SpaceportWindow>,
        tab: TabId,
        cx: &mut TestAppContext,
    ) -> Vec<(String, TerminalId)> {
        let _peer = joined(window, cx);
        window
            .update(cx, |view, window, cx| {
                let terminal = id("t2");
                let (_, mirror) = layout(tab, cx).unwrap();
                let calls = capture_dispatches(|| match self {
                    Self::Keyboard => {
                        view.draw_core_view_for_test(tab, terminal.clone(), cx);
                        view.show_browser_tab(tab, window, cx);
                        let pane = &view.core_terminals.views[&(tab, terminal.clone())];
                        window.focus(&pane.read(cx).focus_handle().clone(), cx);
                        assert!(view.core_pane_command(Command::ClosePane, window, cx));
                    }
                    Self::Menu => {
                        let target = Target::Pane {
                            tab,
                            terminal: terminal.clone(),
                        };
                        view.open_core_menu(target, point(px(10.), px(10.)), window, cx);
                        assert_eq!(view.menu.page, Some(Page::CoreMenu));
                        view.activate_core_menu(Action::Close, window, cx);
                    }
                });
                // A driving pane asks before anything goes out, from the
                // shortcut and from its menu alike; a mirror ends nothing to
                // ask about.
                let calls = if mirror {
                    assert!(view.menu.page.is_none(), "{self:?} asked over a mirror");
                    calls
                } else {
                    assert!(
                        calls.is_empty(),
                        "{self:?} dispatched before confirmation: {calls:?}"
                    );
                    assert_eq!(view.menu.page, Some(Page::ConfirmClose), "{self:?}");
                    assert_eq!(
                        view.menu.close.as_ref().unwrap().core_pane(),
                        Some((tab, &terminal)),
                        "{self:?}"
                    );
                    assert!(layout(tab, cx).unwrap().0.contains(&terminal));
                    capture_dispatches(|| {
                        view.close_confirmation_key(&key("tab"), window, cx);
                        view.close_confirmation_key(&key("tab"), window, cx);
                        view.close_confirmation_key(&key("enter"), window, cx);
                    })
                };
                assert!(view.menu.page.is_none(), "{self:?} left its menu open");
                calls
            })
            .unwrap()
    }
}

fn check_tree(tab: TabId, removed: bool, cx: &mut TestAppContext) {
    cx.update(|cx| {
        let store = cx.global::<Store>();
        let Some(Location::CoreTerminal { panes, .. }) = &store.get(tab).unwrap().location else {
            panic!("a Core terminal tab");
        };
        assert!(panes.contains(&id("t1")));
        assert_eq!(panes.contains(&id("t2")), !removed);
        assert!(!store.has_ending(), "a pane close leaves nothing to retry");
    });
}

/// Runs the read on its own thread and answers the Core's one question, so the
/// join decides the outcome: nothing here waits on a quiet socket.
fn read_on_core(reply: Result<Value, ()>) -> bool {
    let (backend, mut peer) = scripted_core::connect(HUB);
    let terminal = id("t2");
    let worker = std::thread::spawn(move || ends_exact_live(backend.core(), &terminal));
    let get = scripted_core::request(&mut peer);
    assert_eq!(get["method"], "terminal.get");
    assert_eq!(get["params"]["terminal"], "t2");
    match reply {
        Ok(result) => scripted_core::answer(&mut peer, &get, result),
        Err(()) => scripted_core::refuse(&mut peer, &get),
    }
    worker.join().unwrap()
}

#[::std::prelude::v1::test]
fn a_pane_end_ends_only_a_live_exact_address() {
    for (reply, ends) in [
        (json!({"address": "t2", "state": "live"}), true),
        (json!({"address": "t2", "state": "finished"}), false),
        (json!({"address": "t2", "state": "other"}), false),
        (json!({"address": "t1", "state": "live"}), false),
    ] {
        assert_eq!(read_on_core(Ok(reply.clone())), ends, "{reply}");
    }
    assert!(!read_on_core(Err(())), "a Core that cannot answer");
}

#[::std::prelude::v1::test]
fn a_pane_end_sends_one_kill_and_never_retries_it() {
    for refused in [false, true] {
        let (backend, mut peer) = scripted_core::connect(HUB);
        let terminal = id("t2");
        let worker = std::thread::spawn(move || end_pane(backend.core(), &terminal));
        let get = scripted_core::request(&mut peer);
        assert_eq!(get["method"], "terminal.get");
        assert_eq!(get["params"]["terminal"], "t2");
        scripted_core::answer(&mut peer, &get, json!({"address": "t2", "state": "live"}));
        let kill = scripted_core::request(&mut peer);
        assert_eq!(kill["method"], "terminal.kill");
        assert_eq!(kill["params"]["terminal"], "t2");
        if refused {
            scripted_core::refuse(&mut peer, &kill);
        } else {
            scripted_core::answer(
                &mut peer,
                &kill,
                json!({"address": "t2", "state": "finished"}),
            );
        }
        // Joining is the whole outcome: one attempt, and nothing retried.
        worker.join().unwrap();
    }
}

#[gpui::test]
fn a_machine_qualified_pane_ends_on_the_hub_that_lists_it(cx: &mut TestAppContext) {
    let (window, key) = window_on(cx);
    let mut panes = Panes::single(id("t7"));
    panes.split(&id("t7"), Axis::Row, id("box/t7")).unwrap();
    let tab = open(&key, panes, false, cx);
    shown(&window, tab, cx);
    let _peer = joined(&window, cx);
    let calls = capture_dispatches(|| {
        window
            .update(cx, |view, window, cx| {
                assert!(
                    view.close_core_pane(tab, &id("box/t7"), window, cx)
                        .is_some()
                );
            })
            .unwrap();
    });
    // The machine's terminal ends under the address that names it, on the one
    // Core that lists it; the local terminal of the same local ID stays.
    assert_eq!(calls, [(HUB.to_owned(), id("box/t7"))]);
    cx.update(|cx| {
        let store = cx.global::<Store>();
        let Some(Location::CoreTerminal { panes, .. }) = &store.get(tab).unwrap().location else {
            panic!("a Core terminal tab");
        };
        assert!(panes.contains(&id("t7")));
        assert!(!panes.contains(&id("box/t7")));
        assert!(!store.has_ending(), "a pane close leaves nothing to retry");
    });
}

#[gpui::test]
fn a_machine_scoped_groups_pane_ends_as_the_machine_names_it(cx: &mut TestAppContext) {
    let (window, key) = window_on(cx);
    let machine = CoreGroupKey::new(
        key.hub_core_id(),
        Some("box"),
        key.document_name(),
        key.group_id(),
    )
    .unwrap();
    let mut panes = Panes::single(id("t7"));
    panes.split(&id("t7"), Axis::Row, id("t9")).unwrap();
    let tab = open(&machine, panes, false, cx);
    shown(&window, tab, cx);
    let _peer = joined(&window, cx);
    let calls = capture_dispatches(|| {
        window
            .update(cx, |view, window, cx| {
                assert!(view.close_core_pane(tab, &id("t7"), window, cx).is_some());
            })
            .unwrap();
    });
    // The group's own `t7` is that machine's terminal, and ends under the
    // address Core lists it by.
    assert_eq!(calls, [(HUB.to_owned(), id("box/t7"))]);
    cx.update(|cx| {
        assert!(
            !cx.global::<Store>().has_ending(),
            "a pane close leaves nothing to retry"
        );
    });
}

#[gpui::test]
fn keyboard_and_menu_dispatch_only_for_a_driving_pane_on_the_joined_core(cx: &mut TestAppContext) {
    for close in [Close::Keyboard, Close::Menu] {
        for observe in [false, true] {
            let (window, key) = window_on(cx);
            let tab = open(&key, two_panes(), observe, cx);
            shown(&window, tab, cx);
            let calls = close.dispatches(&window, tab, cx);
            if observe {
                assert!(calls.is_empty(), "{close:?} mirror: {calls:?}");
            } else {
                assert_eq!(calls, [(HUB.to_owned(), id("t2"))], "{close:?}");
            }
            check_tree(tab, true, cx);
        }
    }
}

fn legacy_split(store: &mut Store, first: &str, core: Option<&str>) -> TabId {
    let scope = Scope::endpoint("other");
    let tab = match core {
        Some(core) => store.open_spawned(scope, "w", &id(first), core),
        None => store.open(scope, "w", Some(single(first)), None),
    }
    .unwrap();
    store
        .split_terminal(tab, &id(first), Axis::Row, &id("t2"), core)
        .unwrap()
        .unwrap();
    assert_eq!(store.terminal_core(tab, &id("t2")), core);
    tab
}

#[gpui::test]
fn confirmation_refuses_a_same_address_pane_whose_core_changed(cx: &mut TestAppContext) {
    for (original, replacement) in [
        (Some("hub-b"), Some(HUB)),
        (None, Some(HUB)),
        (Some(HUB), None),
    ] {
        let (window, _) = window_on(cx);
        let tab = cx.update(|cx| Store::update(cx, |store| legacy_split(store, "t1", original)));
        shown(&window, tab, cx);
        let _peer = joined(&window, cx);
        window
            .update(cx, |view, window, cx| {
                let terminal = id("t2");
                let calls = capture_dispatches(|| {
                    view.draw_core_view_for_test(tab, terminal.clone(), cx);
                    view.show_browser_tab(tab, window, cx);
                    let pane = &view.core_terminals.views[&(tab, terminal.clone())];
                    window.focus(&pane.read(cx).focus_handle().clone(), cx);
                    assert!(view.core_pane_command(Command::ClosePane, window, cx));
                    assert_eq!(view.menu.page, Some(Page::ConfirmClose));
                    assert_eq!(
                        view.menu.close.as_ref().unwrap().core_pane(),
                        Some((tab, &terminal))
                    );

                    // Another window replaces the pane before Enter confirms the close.
                    Store::update(cx, |store| {
                        assert_eq!(
                            store.edit_panes(tab, |panes| panes.remove(&terminal)),
                            Some(true)
                        );
                        let from = legacy_split(store, "t3", replacement);
                        assert!(store.move_terminal(from, &terminal, tab));
                        assert_eq!(store.terminal_core(tab, &terminal), replacement);
                    });
                    view.close_confirmation_key(&key("tab"), window, cx);
                    view.close_confirmation_key(&key("tab"), window, cx);
                    view.close_confirmation_key(&key("enter"), window, cx);
                });
                assert!(
                    calls.is_empty(),
                    "{original:?} to {replacement:?}: {calls:?}"
                );
                assert_eq!(view.menu.page, Some(Page::ConfirmClose));
                assert_eq!(
                    cx.global::<Store>().terminal_core(tab, &terminal),
                    replacement
                );
            })
            .unwrap();
        check_tree(tab, false, cx);
    }
}

#[gpui::test]
fn keyboard_and_menu_reject_unproven_and_other_core_panes(cx: &mut TestAppContext) {
    for close in [Close::Keyboard, Close::Menu] {
        for core in [Some(HUB), Some("hub-b"), None] {
            let (window, _) = window_on(cx);
            let tab = cx.update(|cx| Store::update(cx, |store| legacy_split(store, "t1", core)));
            shown(&window, tab, cx);
            let calls = close.dispatches(&window, tab, cx);
            if core == Some(HUB) {
                assert_eq!(calls, [(HUB.to_owned(), id("t2"))], "{close:?}");
            } else {
                assert!(calls.is_empty(), "{close:?} on {core:?}: {calls:?}");
            }
            check_tree(tab, true, cx);
        }
    }
}

#[gpui::test]
fn a_focused_chat_closes_its_pane_without_ending_an_unproven_terminal(cx: &mut TestAppContext) {
    let (view, _stream, _program, cx) = core_panes::attached(cx);
    let (backend, _peer) = scripted_core::connect(HUB);
    cx.update(|window, cx| {
        let tab = core_panes::tab(core_panes::DRIVEN, cx);
        view.update(cx, |view, cx| {
            view.core_terminals.hub.set_backend_for_test(backend);
            let terminal = id("t1");
            assert_eq!(cx.global::<Store>().terminal_core(tab, &terminal), None);
            let focus = view.core_chat_focus(tab, &terminal, window, cx).unwrap();
            window.focus(&focus, cx);
            assert_eq!(view.focused_core_chat(window, cx), Some((tab, terminal)));
            let calls = capture_dispatches(|| {
                assert!(view.core_pane_command(Command::ClosePane, window, cx));
            });
            assert!(calls.is_empty(), "{calls:?}");
            assert!(view.menu.page.is_none());
            let (panes, _) = layout(tab, cx).unwrap();
            assert!(!panes.contains(&id("t1")));
            assert!(panes.contains(&id("t2")));
            assert!(!cx.global::<Store>().has_ending());
        });
    });
}

#[gpui::test]
fn a_chat_cannot_end_a_proven_pane_before_the_shortcuts_confirmation(cx: &mut TestAppContext) {
    let (view, _stream, _program, cx) = core_panes::attached_drawn(cx);
    let (backend, _peer) = scripted_core::connect(HUB);
    let tab = cx.update(|window, cx| {
        crate::bind_keys(cx);
        let tab = core_panes::tab(core_panes::DRIVEN, cx);
        view.update(cx, |view, cx| {
            view.core_terminals.hub.set_backend_for_test(backend);
            let terminal = id("t1");
            Store::update(cx, |store| {
                store.prove_terminal_for_test(tab, &terminal, HUB)
            });
            assert_eq!(
                cx.global::<Store>().terminal_core(tab, &terminal),
                Some(HUB)
            );
            // attached() starts on t2 with no terminal views. The composer
            // is mounted alongside t1's terminal, not by focus alone, and it
            // only joins the window's keys once the window draws the tab.
            assert!(view.core_terminals.set_active(tab, terminal.clone(), cx));
            view.draw_core_view_for_test(tab, terminal.clone(), cx);
            view.draw_core_view_for_test(tab, id("t2"), cx);
            view.show_browser_tab(tab, window, cx);
            let focus = view.core_chat_focus(tab, &terminal, window, cx).unwrap();
            window.focus(&focus, cx);
        });
        crate::sidebar::layout_tests::full_draw(window, cx).clear(cx);
        assert!(window.is_action_available(
            &crate::RunCommand {
                command: Command::ClosePane,
            },
            cx,
        ));
        assert_eq!(
            view.read(cx).focused_core_chat(window, cx),
            Some((tab, id("t1")))
        );
        tab
    });
    let shortcut = crate::controls::platform_default("cmd-w");
    let mut dispatched = Captured::open();
    // The shortcut itself, not the command it runs: a chat that swallowed it
    // would leave no dialog here.
    cx.simulate_keystrokes(shortcut);
    assert!(
        dispatched.since().is_empty(),
        "a chat ended a proven pane without asking"
    );
    cx.update(|_, cx| {
        let shown = view.read(cx);
        assert!(shown.menu.page == Some(Page::ConfirmClose));
        assert_eq!(
            shown.menu.close.as_ref().unwrap().core_pane(),
            Some((tab, &id("t1")))
        );
    });
    // The repeats a held key sends cannot confirm on the user's behalf.
    cx.update(|window, cx| {
        let _ = window.dispatch_event(
            PlatformInput::KeyDown(KeyDownEvent {
                is_held: true,
                ..key(shortcut)
            }),
            cx,
        );
    });
    assert!(
        dispatched.since().is_empty(),
        "a held repeat ended the pane"
    );
    cx.update(|_, cx| {
        assert!(view.read(cx).menu.page == Some(Page::ConfirmClose));
        assert!(layout(tab, cx).unwrap().0.contains(&id("t1")));
    });
    // Cancelling closes only the dialog: the composer takes the keys back and
    // the pane keeps running.
    cx.simulate_keystrokes("escape");
    assert!(dispatched.since().is_empty(), "a cancel ended the pane");
    cx.update(|window, cx| {
        let shown = view.read(cx);
        assert!(shown.menu.page.is_none(), "the dialog is gone");
        assert_eq!(
            shown.focused_core_chat(window, cx),
            Some((tab, id("t1"))),
            "the composer it asked from keeps the keys"
        );
        assert!(layout(tab, cx).unwrap().0.contains(&id("t1")));
    });
    // Asking again and confirming still ends the pane.
    cx.simulate_keystrokes(shortcut);
    cx.update(|_, cx| {
        assert!(view.read(cx).menu.page == Some(Page::ConfirmClose));
    });
    // Tab walks Cancel, the checkbox and Close; Enter on Close confirms.
    cx.simulate_keystrokes("tab tab enter");
    assert_eq!(dispatched.since(), [(HUB.to_owned(), id("t1"))]);
    cx.update(|_, cx| {
        let store = cx.global::<Store>();
        let Some(Location::CoreTerminal { panes, .. }) = &store.get(tab).unwrap().location else {
            panic!("a Core terminal tab");
        };
        assert!(!panes.contains(&id("t1")));
        assert!(panes.contains(&id("t2")));
        assert!(!store.has_ending(), "a pane close leaves nothing to retry");
    });
}

#[gpui::test]
fn a_menu_whose_pane_disappeared_cannot_dispatch_or_close_the_tab(cx: &mut TestAppContext) {
    let (window, key) = window_on(cx);
    let tab = open(&key, two_panes(), false, cx);
    shown(&window, tab, cx);
    let _peer = joined(&window, cx);
    window
        .update(cx, |view, window, cx| {
            let target = Target::Pane {
                tab,
                terminal: id("t2"),
            };
            view.open_core_menu(target, point(px(10.), px(10.)), window, cx);
            assert_eq!(view.menu.page, Some(Page::CoreMenu));
            let removed = Store::update(cx, |store| {
                store.edit_panes(tab, |panes| panes.remove(&id("t2")))
            });
            assert_eq!(removed, Some(true));
            let calls = capture_dispatches(|| view.activate_core_menu(Action::Close, window, cx));
            assert!(calls.is_empty(), "{calls:?}");
        })
        .unwrap();
    check_tree(tab, true, cx);
}

#[gpui::test]
fn the_menu_cannot_end_a_proven_pane_when_removal_fails(cx: &mut TestAppContext) {
    let (window, key) = window_on(cx);
    let tab = open(&key, two_panes(), false, cx);
    // The store still proves this pane, but the window has no tree to remove it from.
    let calls = Close::Menu.dispatches(&window, tab, cx);
    assert!(calls.is_empty(), "{calls:?}");
    check_tree(tab, false, cx);
}
