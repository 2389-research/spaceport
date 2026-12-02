// ABOUTME: Checks the swap and Equalize Splits commands on a Core tab's panes.
// ABOUTME: Covers both through the window's command, against the app's store.

use crate::{
    SpaceportWindow,
    browser::{CoreGroupKey, Location, Store, TabId},
    controls::Command,
    core_terminals::{self, CoreTerminalView, Error, Start, worker::Link},
    sidebar::layout_tests::fixture_core_window,
};
use gpui::{AppContext as _, TestAppContext, WindowHandle};
use spaceport_backend::TerminalId;
use spaceport_core_client::wire::Doc;
use spaceport_panes::{Axis, Direction, Panes};
use uuid::Uuid;

fn id(name: &str) -> TerminalId {
    TerminalId::new(name).unwrap()
}

fn no_core(_: Start) -> Result<spaceport_core_client::CoreBackend, Error> {
    Err(Error::NotInstalled)
}

/// The panes the app's store holds for `tab`.
fn stored(tab: TabId, cx: &mut TestAppContext) -> Panes {
    cx.update(
        |cx| match &cx.global::<Store>().get(tab).unwrap().location {
            Some(Location::CoreTerminal { panes, .. }) => panes.clone(),
            other => panic!("a Core tab, not {other:?}"),
        },
    )
}

/// The terminals `panes` holds, in the order the tree does.
fn order(panes: &Panes) -> Vec<String> {
    (panes.terminals())
        .into_iter()
        .map(ToString::to_string)
        .collect()
}

/// A window showing one Core tab of `panes`, with a view for each pane and
/// the keyboard on the first, joined to no real Core.
fn tabbed(cx: &mut TestAppContext, panes: Panes) -> (WindowHandle<SpaceportWindow>, TabId) {
    let group = Uuid::from_u128(73);
    let key = CoreGroupKey::new("hub-a", None, "spaceport", group).unwrap();
    let terminals: Vec<TerminalId> = panes.terminals().into_iter().cloned().collect();
    let tab = cx.update(|cx| {
        core_terminals::set_document_for_test_as(
            cx,
            "hub-a",
            Doc {
                value: serde_json::json!({"schema_version":1,"workspaces":[
                    {"id":group,"label":"Core group"}
                ]}),
                version: 3,
            },
        );
        Store::update(cx, |store| {
            store.open_core(
                &key,
                Some(Location::CoreTerminal {
                    panes,
                    observe: false,
                    name: None,
                }),
            )
        })
        .unwrap()
    });
    let window = cx.add_window(fixture_core_window);
    window
        .update(cx, |view, window, cx| {
            view.core_terminals.hub.set_join_for_test(no_core);
            assert!(view.show_core_group(&key, cx));
            view.poll_core_terminals(window, cx);
        })
        .unwrap();
    window
        .update(cx, |view, window, cx| {
            let mut first = None;
            for terminal in terminals {
                let pane = cx.new(|cx| {
                    CoreTerminalView::new(
                        terminal.clone(),
                        Link::for_test(),
                        view.core_look(),
                        view.painter.clone(),
                        false,
                        cx,
                    )
                });
                first.get_or_insert(pane.clone());
                view.core_terminals.views.insert((tab, terminal), pane);
            }
            view.show_browser_tab(tab, window, cx);
            let first = first.unwrap();
            window.focus(&first.read(cx).focus_handle().clone(), cx);
        })
        .unwrap();
    window
        .update(cx, |view, window, cx| view.poll_core_terminals(window, cx))
        .unwrap();
    (window, tab)
}

#[gpui::test]
fn swap_trades_a_core_tabs_panes_and_lifts_the_zoom(cx: &mut TestAppContext) {
    let mut panes = Panes::single(id("t1"));
    panes.split(&id("t1"), Axis::Row, id("t2")).unwrap();
    let (window, tab) = tabbed(cx, panes);
    window
        .update(cx, |view, window, cx| {
            assert_eq!(
                view.core_terminals.focused_pane(window, cx),
                Some((tab, id("t1")))
            );
            view.core_terminals
                .tabs
                .get_mut(&tab)
                .unwrap()
                .set_zoom(Some(id("t1")));
            assert!(view.core_pane_command(Command::SwapRight, window, cx));
            // The keyboard stays on the pane that moved, and the zoom it
            // was behind lifts so the trade shows.
            let shown = &view.core_terminals.tabs[&tab];
            assert_eq!(shown.active, id("t1"));
            assert!(!shown.zoom.is_open());
        })
        .unwrap();
    assert_eq!(order(&stored(tab, cx)), ["t2", "t1"]);
    // The pane in use is on the right now, so it trades back with its new
    // neighbor.
    window
        .update(cx, |view, window, cx| {
            assert!(view.core_pane_command(Command::SwapLeft, window, cx));
        })
        .unwrap();
    assert_eq!(order(&stored(tab, cx)), ["t1", "t2"]);
}

#[gpui::test]
fn equalize_splits_evens_a_core_tabs_panes(cx: &mut TestAppContext) {
    // t1 | t2 | t3 in a row, narrowed at the first split.
    let mut panes = Panes::single(id("t1"));
    panes.split(&id("t1"), Axis::Row, id("t2")).unwrap();
    panes.split(&id("t2"), Axis::Row, id("t3")).unwrap();
    panes.resize(&id("t1"), Direction::Right);
    let (window, tab) = tabbed(cx, panes);
    window
        .update(cx, |view, window, cx| {
            assert!(view.core_pane_command(Command::EqualizeSplits, window, cx));
        })
        .unwrap();
    let widths: Vec<f32> = (stored(tab, cx).rects())
        .into_iter()
        .map(|(_, rect)| rect.width)
        .collect();
    for width in widths {
        assert!((width - 1. / 3.).abs() < 0.01, "{width}");
    }
}
