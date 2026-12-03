// ABOUTME: Checks a herdr-core pane's sidebar row lists its terminal's ports.
// ABOUTME: Drives the chips line a Herdr workspace row carries, keyed by terminal.

use crate::{
    SpaceportWindow,
    browser::{Location, Store, TabId},
    core_terminals::TabPanes,
    sidebar::layout_tests::fixture_core_window,
};
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, px, size};
use spaceport_backend::TerminalId;
use spaceport_client::protocol::ClientShellSnapshot;
use spaceport_panes::Panes;
use std::sync::Arc;

fn id(name: &str) -> TerminalId {
    TerminalId::new(name).unwrap()
}

/// Gives the fixture the focused workspace a live daemon always reports: the
/// sidebar lists the panes of that workspace alone.
fn focus_workspace(cx: &mut VisualTestContext, view: &Entity<SpaceportWindow>, workspace: &str) {
    cx.update(|_, cx| {
        view.update(cx, |view, _| {
            let Some(snapshot) = &view.live.snapshot else {
                return;
            };
            let mut focused = ClientShellSnapshot::clone(snapshot);
            focused.focused_workspace_id = Some(workspace.to_owned());
            view.live.snapshot = Some(Arc::new(focused));
        })
    });
}

/// Opens one herdr-core tab of `panes` in the workspace the sidebar shows, as
/// a restored tab is: the store keeps its tree, and the window the pane in use.
fn open_tab(cx: &mut VisualTestContext, view: &Entity<SpaceportWindow>, panes: Panes) -> TabId {
    let active = panes.first().clone();
    let (scope, workspace) = cx
        .update(|_, cx| view.read(cx).active_browser_key(cx))
        .unwrap();
    let tab = cx
        .update(|_, cx| {
            Store::update(cx, |store| {
                store.open(
                    scope,
                    &workspace,
                    Some(Location::CoreTerminal {
                        panes,
                        observe: false,
                        name: None,
                    }),
                    None,
                )
            })
        })
        .unwrap();
    cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            view.core_terminals.tabs.insert(tab, TabPanes::new(active));
            cx.notify();
        });
    });
    tab
}

/// What this computer's scan found, as the scanner would have answered it.
fn seed(cx: &mut VisualTestContext, view: &Entity<SpaceportWindow>, scan: &str) {
    cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            view.listening_ports.seed(
                spaceport_remote::Host::Local,
                crate::listening_ports::parse(scan).unwrap(),
            );
            cx.notify();
        })
    });
    draw(cx);
}

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
}

/// A window whose sidebar draws the workspace its core panes are listed in.
fn window(cx: &mut TestAppContext) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    let (view, cx) = cx.add_window_view(fixture_core_window);
    cx.simulate_resize(size(px(800.), px(900.)));
    focus_workspace(cx, &view, "w0");
    draw(cx);
    (view, cx)
}

#[gpui::test]
fn a_core_panes_row_lists_the_ports_its_own_programs_listen_on(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    seed(
        cx,
        &view,
        "L 1 *:3000 node\nC 1 t1\nL 2 127.0.0.1:5173 vite\nC 2 t2\n",
    );
    let tab = open_tab(cx, &view, Panes::single(id("t1")));
    let row = cx
        .debug_bounds(format!("core-sidebar-{}-t1", u64::from(tab)).leak())
        .expect("the pane's row is drawn");
    let line = cx
        .debug_bounds("core-ports-t1")
        .expect("its own programs' ports are listed under it");
    // The line rides under the row as a Herdr workspace's does, and holds the
    // ports this terminal's programs listen on and no other terminal's.
    assert_eq!(line.top(), row.bottom());
    let chip = cx
        .debug_bounds("port-core-t1-3000")
        .expect("its port is a chip");
    assert!(chip.left() > row.left() && chip.right() <= row.right());
    assert!(cx.debug_bounds("port-core-t1-5173").is_none());
    assert!(cx.debug_bounds("port-core-t2-5173").is_none());
    // A core terminal belongs to no endpoint's workspace: the system handler
    // opens its page, and the window stays as it was.
    cx.simulate_click(chip.center(), Modifiers::none());
    assert_eq!(cx.opened_url().as_deref(), Some("http://localhost:3000/"));
}

#[gpui::test]
fn a_terminal_that_listens_on_nothing_draws_no_line(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    let tab = open_tab(cx, &view, Panes::single(id("t1")));
    draw(cx);
    assert!(
        cx.debug_bounds(format!("core-sidebar-{}-t1", u64::from(tab)).leak())
            .is_some(),
        "the pane's own row is still there"
    );
    assert!(cx.debug_bounds("core-ports-t1").is_none());
    seed(cx, &view, "L 1 *:3000 node\nC 1 t1\n");
    assert!(cx.debug_bounds("core-ports-t1").is_some());
    assert!(cx.debug_bounds("port-core-t1-3000").is_some());
    // Turning the feature off takes the line away again.
    cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            view.config.show_listening_ports = false;
            cx.notify();
        })
    });
    draw(cx);
    assert!(cx.debug_bounds("core-ports-t1").is_none());
    assert!(cx.debug_bounds("port-core-t1-3000").is_none());
}
