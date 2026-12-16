// ABOUTME: Checks that a tab closes when the program of its only pane ends.
// ABOUTME: Checks that an ended split pane leaves its tab and that a running one stays.

use super::{
    ending, scripted_core,
    tab_close::{HUB, open, window_on},
};
use crate::{
    SpaceportWindow,
    browser::{Location, Store, TabId},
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
