// ABOUTME: Checks a herdr-core pane moving between the tabs of its group.
// ABOUTME: Drives the window's own move page against the app's tab store.

use crate::{
    SpaceportWindow,
    browser::{Location, Store, TabId},
    core_terminals::menu::{Action, Target},
    sidebar::layout_tests::fixture_core_window,
};
use gpui::{App, Modifiers, TestAppContext, WindowHandle, point, px, size};
use spaceport_backend::{RunState, TerminalId, TerminalInfo};
use spaceport_panes::{Axis, Panes};
use std::collections::BTreeMap;

fn id(name: &str) -> TerminalId {
    TerminalId::new(name).unwrap()
}

fn info(name: &str) -> TerminalInfo {
    TerminalInfo {
        agent: spaceport_client::protocol::AgentStatus::Unknown,
        child_agents: None,
        cwd: None,
        foreground: None,
        id: id(name),
        labels: BTreeMap::new(),
        name: Some(name.to_owned()),
        pid: None,
        state: RunState::Running,
        title: None,
    }
}

/// The two tabs these tests move panes between, in the view that shows them: a
/// two-pane tab and a one-pane tab of one workspace, as a restored strip is.
fn two_tabs(view: &mut SpaceportWindow, cx: &mut App) -> (TabId, TabId) {
    let mut panes = Panes::single(id("t1"));
    panes.split(&id("t1"), Axis::Row, id("t2")).unwrap();
    let from = view
        .core_terminals
        .show_for_test(panes, false, vec![info("t1"), info("t2")], cx);
    let to =
        view.core_terminals
            .show_for_test(Panes::single(id("t3")), false, vec![info("t3")], cx);
    (from, to)
}

/// A window showing those two tabs, as a restored strip is: the store keeps
/// each tree, the window its pane in use.
fn fixture(cx: &mut TestAppContext) -> (WindowHandle<SpaceportWindow>, TabId, TabId) {
    let window = cx.add_window(fixture_core_window);
    let (from, to) = window.update(cx, |view, _, cx| two_tabs(view, cx)).unwrap();
    (window, from, to)
}

/// A mirror tab of the same workspace, watching one terminal.
fn mirror(window: &WindowHandle<SpaceportWindow>, cx: &mut TestAppContext) -> TabId {
    window
        .update(cx, |view, _, cx| {
            view.core_terminals
                .show_for_test(Panes::single(id("w1")), true, vec![info("w1")], cx)
        })
        .unwrap()
}

/// `tab`'s panes as the store holds them.
fn panes(tab: TabId, cx: &App) -> Vec<String> {
    let store = cx.global::<Store>();
    let Some(Location::CoreTerminal { panes, .. }) = &store.get(tab).unwrap().location else {
        panic!("{tab} is no herdr-core tab");
    };
    panes
        .terminals()
        .into_iter()
        .map(ToString::to_string)
        .collect()
}

/// The pane the window shows in `tab`.
fn active(window: &WindowHandle<SpaceportWindow>, cx: &mut TestAppContext, tab: TabId) -> String {
    window
        .update(cx, |view, _, _| {
            view.core_terminals
                .tabs
                .get(&tab)
                .map(|shown| shown.active.to_string())
                .unwrap_or_default()
        })
        .unwrap()
}

fn move_pane(
    window: &WindowHandle<SpaceportWindow>,
    cx: &mut TestAppContext,
    from: TabId,
    terminal: &str,
    to: TabId,
) -> bool {
    window
        .update(cx, |view, window, cx| {
            view.move_core_pane(from, &id(terminal), to, window, cx)
        })
        .unwrap()
}

#[gpui::test]
fn a_pane_moves_into_the_other_tab_beside_its_first_pane(cx: &mut TestAppContext) {
    let (window, from, to) = fixture(cx);
    assert!(move_pane(&window, cx, from, "t1", to));
    cx.update(|cx| {
        assert_eq!(
            panes(from, cx),
            ["t2"],
            "the tab it left keeps its other pane"
        );
        assert_eq!(
            panes(to, cx),
            ["t3", "t1"],
            "it lands beside the first pane"
        );
    });
    // The window shows the tab that took it, with the moved pane in use; the
    // tab it left falls back to the pane beside the one that went.
    assert_eq!(active(&window, cx, to), "t1");
    assert_eq!(active(&window, cx, from), "t2");
}

#[gpui::test]
fn the_last_pane_of_a_tab_stays_where_it_is(cx: &mut TestAppContext) {
    let (window, from, to) = fixture(cx);
    assert!(
        !move_pane(&window, cx, to, "t3", from),
        "a tab always shows one pane"
    );
    cx.update(|cx| {
        assert_eq!(panes(from, cx), ["t1", "t2"]);
        assert_eq!(panes(to, cx), ["t3"]);
    });
}

#[gpui::test]
fn a_mirror_takes_no_pane_and_gives_none_up(cx: &mut TestAppContext) {
    let (window, from, _) = fixture(cx);
    let mirror = mirror(&window, cx);
    assert!(!move_pane(&window, cx, from, "t1", mirror));
    // A mirror only watches what it shows, so its pane cannot leave either.
    assert!(!move_pane(&window, cx, mirror, "w1", from));
    cx.update(|cx| {
        assert_eq!(panes(from, cx), ["t1", "t2"]);
        assert_eq!(panes(mirror, cx), ["w1"]);
    });
}

#[gpui::test]
fn the_menu_offers_a_move_only_with_somewhere_to_go(cx: &mut TestAppContext) {
    let (window, from, to) = fixture(cx);
    let target = Target::Pane {
        tab: from,
        terminal: id("t1"),
    };
    let offered = |window: &WindowHandle<SpaceportWindow>, cx: &mut TestAppContext| {
        window
            .update(cx, |view, _, cx| {
                view.core_menu_actions(&target, cx)
                    .contains(&Action::MoveToTab)
            })
            .unwrap()
    };
    assert!(
        offered(&window, cx),
        "a split tab with another to hand a pane to"
    );
    // Closing the only other tab leaves the move nowhere to go.
    cx.update(|cx| Store::update(cx, |store| store.close(to)));
    assert!(!offered(&window, cx));
    // A lone pane has no move: its tab would be left showing nothing.
    window
        .update(cx, |view, _, cx| {
            let lone = Target::Pane {
                tab: to,
                terminal: id("t3"),
            };
            assert!(
                !view
                    .core_menu_actions(&lone, cx)
                    .contains(&Action::MoveToTab)
            );
        })
        .unwrap();
}

#[gpui::test]
fn the_move_page_lists_the_groups_other_tabs(cx: &mut TestAppContext) {
    let (window, from, to) = fixture(cx);
    mirror(&window, cx);
    window
        .update(cx, |view, _, cx| {
            let rows = |tab: TabId, terminal: &str, cx: &App| {
                view.core_move_rows(tab, &id(terminal), cx)
                    .into_iter()
                    .map(|(tab, _)| tab)
                    .collect::<Vec<_>>()
            };
            assert_eq!(
                rows(from, "t1", cx),
                [to],
                "the mirror only watches, so it takes no pane"
            );
            assert_eq!(rows(to, "t3", cx), [from]);
        })
        .unwrap();
}

/// The Move to Tab row alone opens the page with the pane it moves still
/// behind it, and the page's keys act on that pane.
#[gpui::test]
fn the_move_row_opens_the_page_over_the_pane_it_moves(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_core_window);
    let (from, to) = cx.update(|_, cx| view.update(cx, |view, cx| two_tabs(view, cx)));
    cx.simulate_resize(size(px(900.), px(700.)));
    let target = Target::Pane {
        tab: from,
        terminal: id("t1"),
    };
    let row = cx.update(|window, cx| {
        let row = view.update(cx, |view, cx| {
            let row = view
                .core_menu_actions(&target, cx)
                .iter()
                .position(|action| *action == Action::MoveToTab)
                .expect("a split tab with another tab offers the move");
            view.open_core_menu(target.clone(), point(px(10.), px(10.)), window, cx);
            row
        });
        window.draw(cx).clear(cx);
        row
    });
    let row = cx
        .debug_bounds(format!("core-menu-{row}").leak())
        .expect("the menu lists the move row")
        .center();
    cx.simulate_click(row, Modifiers::default());
    cx.update(|window, cx| {
        view.update(cx, |view, _| {
            assert_eq!(view.menu.page, Some(crate::menu::Page::MoveCorePane));
            assert!(
                view.menu.core.is_some(),
                "the page keeps the pane it moves behind it"
            );
        });
        window.draw(cx).clear(cx);
    });
    assert!(
        cx.debug_bounds("core-move-0").is_some(),
        "the page lists the tabs the pane can move to"
    );
    // The page's keys are alive: the first row moves the pane into its tab.
    cx.simulate_keystrokes("down enter");
    cx.update(|_, cx| {
        assert_eq!(panes(from, cx), ["t2"], "the tab it left keeps its pane");
        assert_eq!(panes(to, cx), ["t3", "t1"], "it lands in the tab it chose");
    });
}

#[gpui::test]
fn the_move_page_moves_the_menu_pane_into_the_row_it_picks(cx: &mut TestAppContext) {
    let (window, from, to) = fixture(cx);
    window
        .update(cx, |view, window, cx| {
            view.open_core_menu(
                Target::Pane {
                    tab: from,
                    terminal: id("t1"),
                },
                point(px(10.), px(10.)),
                window,
                cx,
            );
            view.open_core_move(cx);
            assert_eq!(view.menu.page, Some(crate::menu::Page::MoveCorePane));
            view.pick_core_move(to, window, cx);
            assert_eq!(view.menu.page, None, "choosing a tab closes the menu");
        })
        .unwrap();
    cx.update(|cx| {
        assert_eq!(panes(from, cx), ["t2"]);
        assert_eq!(panes(to, cx), ["t3", "t1"]);
    });
}
