// ABOUTME: Checks that a tab closes when the program of its only pane ends.
// ABOUTME: Keeps a chat's pane and a failed screen, and hands the keyboard on.

use super::{
    ending, scripted_core,
    tab_close::{HUB, open, window_on},
};
use crate::{
    SpaceportWindow,
    browser::{Location, Store, TabId},
    chat::{Surface, tests::core_panes},
    core_terminals::{CoreTerminalView, TabPanes, layout, worker::Link},
};
use gpui::{AppContext as _, TestAppContext, WindowHandle};
use serde_json::json;
use spaceport_backend::TerminalId;
use spaceport_panes::{Axis, Panes};
use std::time::Instant;

fn id(name: &str) -> TerminalId {
    TerminalId::new(name).unwrap()
}

/// A tab of two panes, split across.
fn two_panes() -> Panes {
    let mut panes = Panes::single(id("t1"));
    panes.split(&id("t1"), Axis::Row, id("t2")).unwrap();
    panes
}

/// Draws `tab` as the window does, with a view for each of its panes.
fn show(
    window: &WindowHandle<SpaceportWindow>,
    tab: TabId,
    observe: bool,
    cx: &mut TestAppContext,
) {
    window
        .update(cx, |view, window, cx| {
            let panes = layout(tab, cx).unwrap().0.clone();
            let look = view.core_look();
            let painter = view.painter.clone();
            for terminal in panes.terminals() {
                let id = terminal.clone();
                let pane = cx.new(|cx| {
                    CoreTerminalView::new(
                        id,
                        Link::for_test(),
                        look.clone(),
                        painter.clone(),
                        observe,
                        cx,
                    )
                });
                view.core_terminals
                    .views
                    .insert((tab, terminal.clone()), pane);
            }
            view.core_terminals
                .tabs
                .insert(tab, TabPanes::new(panes.first().clone()));
            view.show_browser_tab(tab, window, cx);
        })
        .unwrap();
}

/// Reports the ending the worker of `terminal` gives when its program exits.
fn end(
    window: &WindowHandle<SpaceportWindow>,
    tab: TabId,
    terminal: &TerminalId,
    cx: &mut TestAppContext,
) {
    window
        .update(cx, |view, _, cx| {
            view.core_terminals.views[&(tab, terminal.clone())]
                .update(cx, |pane, cx| pane.end_for_test(cx));
        })
        .unwrap();
}

/// Reports why the worker of `terminal` could not show its screen.
fn fail(
    window: &WindowHandle<SpaceportWindow>,
    tab: TabId,
    terminal: &TerminalId,
    cx: &mut TestAppContext,
) {
    window
        .update(cx, |view, _, cx| {
            view.core_terminals.views[&(tab, terminal.clone())].update(cx, |pane, cx| {
                pane.fail_for_test("the Core refused the attach", cx)
            });
        })
        .unwrap();
}

fn tick(window: &WindowHandle<SpaceportWindow>, cx: &mut TestAppContext) {
    window
        .update(cx, |view, window, cx| view.poll_core_panes(window, cx))
        .unwrap();
}

/// The panes `tab` holds, or `None` when the tab is gone.
fn panes_of(tab: TabId, cx: &mut TestAppContext) -> Option<Panes> {
    cx.update(|cx| match &cx.global::<Store>().get(tab)?.location {
        Some(Location::CoreTerminal { panes, .. }) => Some(panes.clone()),
        other => panic!("a Core terminal tab, not {other:?}"),
    })
}

#[gpui::test]
fn a_single_pane_tab_closes_when_its_program_ends_without_ending_it_again(cx: &mut TestAppContext) {
    let (window, key) = window_on(cx);
    let (backend, mut peer) = scripted_core::connect(HUB);
    window
        .update(cx, |view, _, _| {
            view.core_terminals.hub.set_backend_for_test(backend)
        })
        .unwrap();
    let tab = open(&key, Panes::single(id("t1")), false, cx);
    show(&window, tab, false, cx);
    assert!(cx.update(|cx| cx.global::<Store>().terminal_core(tab, &id("t1")) == Some(HUB)));

    end(&window, tab, &id("t1"), cx);
    tick(&window, cx);
    assert_eq!(
        panes_of(tab, cx),
        None,
        "the tab of an ended program closes"
    );
    // The next tick drops the closed tab's pane and view, as it does for a
    // tab the user closed.
    window
        .update(cx, |view, _, cx| view.sync_core_views(cx))
        .unwrap();
    assert!(
        !window
            .read_with(cx, |view, _| view.core_terminals.tabs.contains_key(&tab))
            .unwrap()
    );

    // The close queues the terminal's end, and its read finds the program
    // already gone: one look at the Core, and no kill for a terminal that
    // ended on its own.
    let now = Instant::now();
    assert_eq!(ending::dispatch(cx, window, now), 1);
    let get = scripted_core::request(&mut peer);
    assert_eq!(get["method"], "terminal.get");
    assert_eq!(get["params"]["terminal"], "t1");
    scripted_core::answer(&mut peer, &get, json!({"address":"t1","state":"finished"}));
    ending::poll_until_complete(cx, now);
    assert!(
        !cx.update(|cx| cx.global::<Store>().has_ending()),
        "the finished terminal needed no kill"
    );
    cx.quit();
}

#[gpui::test]
fn a_mirror_tab_closes_with_the_terminal_it_watches_and_owns_no_end(cx: &mut TestAppContext) {
    let (window, key) = window_on(cx);
    let tab = open(&key, Panes::single(id("t1")), true, cx);
    show(&window, tab, true, cx);

    end(&window, tab, &id("t1"), cx);
    tick(&window, cx);
    assert_eq!(
        panes_of(tab, cx),
        None,
        "a mirror of an ended terminal closes"
    );
    assert!(
        !cx.update(|cx| cx.global::<Store>().has_ending()),
        "a mirror leaves no terminal to end"
    );
    cx.quit();
}

#[gpui::test]
fn an_ended_pane_of_a_split_leaves_its_tab_and_running_pane(cx: &mut TestAppContext) {
    let (window, key) = window_on(cx);
    let tab = open(&key, two_panes(), false, cx);
    show(&window, tab, false, cx);

    end(&window, tab, &id("t2"), cx);
    tick(&window, cx);
    let panes = panes_of(tab, cx).expect("the tab keeps its running pane");
    assert!(panes.contains(&id("t1")));
    assert!(!panes.contains(&id("t2")));
    assert!(!cx.update(|cx| cx.global::<Store>().has_ending()));
    cx.quit();
}

#[gpui::test]
fn a_split_whose_every_pane_ends_closes_its_tab(cx: &mut TestAppContext) {
    let (window, key) = window_on(cx);
    let tab = open(&key, two_panes(), false, cx);
    show(&window, tab, false, cx);

    end(&window, tab, &id("t1"), cx);
    end(&window, tab, &id("t2"), cx);
    tick(&window, cx);
    assert_eq!(
        panes_of(tab, cx),
        None,
        "the last pane to end closes the tab it was left in"
    );
    cx.quit();
}

#[gpui::test]
fn a_program_that_has_not_ended_keeps_its_tab_and_its_pane(cx: &mut TestAppContext) {
    let (window, key) = window_on(cx);
    let tab = open(&key, Panes::single(id("t1")), false, cx);
    show(&window, tab, false, cx);

    tick(&window, cx);
    let panes = panes_of(tab, cx).expect("a running program keeps its tab");
    assert_eq!(panes.terminals(), [&id("t1")]);
    assert!(
        window
            .read_with(cx, |view, _| view
                .core_terminals
                .views
                .contains_key(&(tab, id("t1"))))
            .unwrap(),
        "the running pane keeps its view"
    );
    cx.quit();
}

/// The key of the chat drawn over `terminal`'s pane.
fn chat_pane_id(view: &SpaceportWindow, terminal: &TerminalId) -> String {
    view.chats
        .panes()
        .find(|pane| pane.target.surface == Surface::Core(terminal.clone()))
        .map(|pane| pane.target.pane_id.clone())
        .expect("a chat is drawn over the terminal's pane")
}

/// Leaves the driving tab of the chat fixture holding only the chat's
/// terminal, with a view of it drawn, and answers the chat's key.
fn lone_chat_pane(view: &gpui::Entity<SpaceportWindow>, tab: TabId, cx: &mut gpui::App) -> String {
    assert_eq!(
        Store::update(cx, |store| store
            .edit_panes(tab, |panes| panes.remove(&id("t2")))),
        Some(true),
        "the shell leaves the chat alone in its tab"
    );
    view.update(cx, |view, cx| {
        view.draw_core_view_for_test(tab, id("t1"), cx)
    });
    chat_pane_id(view.read(cx), &id("t1"))
}

#[gpui::test]
fn an_ended_agent_keeps_the_pane_its_chat_is_drawn_over(cx: &mut TestAppContext) {
    let (view, _stream, _program, cx) = core_panes::attached(cx);
    cx.update(|window, cx| {
        let tab = core_panes::tab(core_panes::DRIVEN, cx);
        let pane_id = lone_chat_pane(&view, tab, cx);
        view.update(cx, |view, cx| {
            view.core_terminals.views[&(tab, id("t1"))].update(cx, |pane, cx| pane.end_for_test(cx))
        });
        view.update(cx, |view, cx| view.poll_core_panes(window, cx));
        assert!(
            !cx.global::<Store>().has_ending(),
            "a kept pane ends nothing"
        );
        let shown = view.read(cx);
        let chat = shown.chats.pane(&pane_id).expect("the chat's tab stayed");
        assert!(
            chat.composer.is_some(),
            "the composer the next prompt restarts the agent from lives"
        );
        assert!(
            !shown.chats.raw(&pane_id),
            "the pane still shows the chat, not only its terminal"
        );
        assert!(
            shown.core_chat_focus(tab, &id("t1"), window, cx).is_some(),
            "the chat still takes the keyboard"
        );
        assert_eq!(
            layout(tab, cx).map(|(panes, _)| panes.len()),
            Some(1),
            "the pane stays in its tab"
        );
    });
}

#[gpui::test]
fn a_pane_switched_back_to_its_terminal_still_closes_when_its_agent_ends(cx: &mut TestAppContext) {
    let (view, _stream, _program, cx) = core_panes::attached(cx);
    cx.update(|window, cx| {
        let tab = core_panes::tab(core_panes::DRIVEN, cx);
        let pane_id = lone_chat_pane(&view, tab, cx);
        assert!(view.update(cx, |view, _| view.chats.set_raw(&pane_id, true)));
        view.update(cx, |view, cx| {
            view.core_terminals.views[&(tab, id("t1"))].update(cx, |pane, cx| pane.end_for_test(cx))
        });
        view.update(cx, |view, cx| view.poll_core_panes(window, cx));
        assert!(
            cx.global::<Store>().get(tab).is_none(),
            "a pane showing only its terminal closes its tab"
        );
    });
}

#[gpui::test]
fn the_tab_beside_an_ended_pane_takes_the_keyboard(cx: &mut TestAppContext) {
    let (window, key) = window_on(cx);
    let gone = open(&key, Panes::single(id("t1")), false, cx);
    let kept = open(&key, Panes::single(id("t3")), false, cx);
    show(&window, kept, false, cx);
    show(&window, gone, false, cx);

    end(&window, gone, &id("t1"), cx);
    tick(&window, cx);
    assert_eq!(panes_of(gone, cx), None, "the ended tab closes");
    assert_eq!(
        window
            .update(cx, |view, window, cx| view
                .core_terminals
                .focused_pane(window, cx))
            .unwrap(),
        Some((kept, id("t3"))),
        "the tab beside it has the keyboard, not the gone tab's view"
    );
    cx.quit();
}

#[gpui::test]
fn a_screen_that_failed_to_show_keeps_its_tab_while_an_ended_one_closes(cx: &mut TestAppContext) {
    let (window, key) = window_on(cx);
    let failed = open(&key, Panes::single(id("t1")), false, cx);
    let ended = open(&key, Panes::single(id("t3")), false, cx);
    show(&window, failed, false, cx);
    show(&window, ended, false, cx);

    fail(&window, failed, &id("t1"), cx);
    end(&window, ended, &id("t3"), cx);
    tick(&window, cx);
    assert!(
        panes_of(failed, cx).is_some(),
        "a failure is shown in its tab, so the tab stays"
    );
    assert_eq!(
        panes_of(ended, cx),
        None,
        "the ended program closes its tab"
    );
    cx.quit();
}

/// A chat whose agent ended for good draws no chat over its terminal, so the
/// pane is only a terminal and closes when its program ends.
#[gpui::test]
fn a_chat_that_ended_for_good_closes_its_tab_when_its_terminal_ends(cx: &mut TestAppContext) {
    let (view, mut stream, program, cx) = core_panes::attached(cx);
    let tab = cx.update(|_, cx| core_panes::tab(core_panes::DRIVEN, cx));
    let pane_id = cx.update(|_, cx| lone_chat_pane(&view, tab, cx));
    // A permanent end: no agent restarts on the next prompt, so the pane
    // falls back to drawing its terminal alone.
    crate::chat::tests::send(
        &mut stream,
        &spaceport_chat_protocol::ServerMessage::Bye {
            reason: spaceport_chat_protocol::ByeReason::Version { supported: 0 },
        },
    );
    crate::chat::tests::wait_until(|| {
        crate::chat::tests::overlay::poll(&view, &program, cx);
        view.read_with(cx, |view, _| {
            view.chats
                .pane(&pane_id)
                .is_some_and(|pane| !pane.available())
        })
    });
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.core_terminals.views[&(tab, id("t1"))].update(cx, |pane, cx| pane.end_for_test(cx))
        });
        view.update(cx, |view, cx| view.poll_core_panes(window, cx));
        assert!(
            cx.global::<Store>().get(tab).is_none(),
            "a pane no longer drawn over a live chat closes its tab"
        );
        assert!(
            !cx.global::<Store>().has_ending(),
            "the ended pane ends nothing"
        );
    });
}
