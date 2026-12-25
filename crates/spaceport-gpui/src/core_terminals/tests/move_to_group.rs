//! Checks a herdr-core pane moving into a tab of another Core group.
//! The document moves first, in one write, and the layout follows its answer.
#![cfg(unix)]

use super::scripted_core::{self, Document};
use crate::{
    SpaceportWindow,
    browser::{CoreGroupKey, Location, Store, TabId},
    core_terminals::{
        self, Start,
        menu::{Action, Target},
        workspace_document,
    },
    sidebar::layout_tests::fixture_core_window,
};
use gpui::{App, TestAppContext, WindowHandle, point, px};
use spaceport_backend::{RunState, TerminalId, TerminalInfo};
use spaceport_core_client::wire::Doc;
use spaceport_panes::{Axis, Panes};
use std::{
    collections::BTreeMap,
    os::unix::net::UnixStream,
    time::{Duration, Instant},
};
use uuid::Uuid;

/// The Core both groups belong to: one document, one machine.
const HUB: &str = "hub-a";
const ALPHA: u128 = 71;
const BETA: u128 = 72;
const GAMMA: u128 = 73;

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

fn group(n: u128) -> CoreGroupKey {
    CoreGroupKey::new(HUB, None, workspace_document::NAME, Uuid::from_u128(n)).unwrap()
}

fn uuid(n: u128) -> Uuid {
    Uuid::from_u128(n)
}

/// A group's panes, split left to right in the order they are named.
fn panes(names: &[&str]) -> Panes {
    let mut panes = Panes::single(id(names[0]));
    for (index, name) in names.iter().enumerate().skip(1) {
        panes
            .split(&id(names[index - 1]), Axis::Row, id(name))
            .unwrap();
    }
    panes
}

/// The document both groups are members of: `Alpha` counts `t1`, `Beta` and
/// `Gamma` count nothing.
fn document_value() -> serde_json::Value {
    serde_json::json!({"schema_version":1,"workspaces":[
        {"id":uuid(ALPHA),"label":"Alpha","members":[{"core_id":HUB,"terminal_id":"t1"}]},
        {"id":uuid(BETA),"label":"Beta"},
        {"id":uuid(GAMMA),"label":"Gamma"},
    ]})
}

/// The same document with `Beta` renamed by another window, a write behind it.
fn renamed_destination() -> serde_json::Value {
    serde_json::json!({"schema_version":1,"workspaces":[
        {"id":uuid(ALPHA),"label":"Alpha","members":[{"core_id":HUB,"terminal_id":"t1"}]},
        {"id":uuid(BETA),"label":"Beta changed elsewhere"},
        {"id":uuid(GAMMA),"label":"Gamma"},
    ]})
}

fn no_core(_: Start) -> Result<spaceport_core_client::CoreBackend, core_terminals::Error> {
    Err(core_terminals::Error::NotInstalled)
}

/// Opens a tab of `key`'s group holding `names` as panes, as a restored Core
/// tab is: the store keeps its tree and the window the pane in use.
fn open(
    key: &CoreGroupKey,
    names: &[&str],
    observe: bool,
    view: &mut SpaceportWindow,
    cx: &mut App,
) -> TabId {
    let tree = panes(names);
    let tab = Store::update(cx, |store| {
        store.open_core(
            key,
            Some(Location::CoreTerminal {
                panes: tree.clone(),
                observe,
                name: None,
            }),
        )
    })
    .unwrap();
    let infos = names.iter().map(|name| info(name)).collect();
    view.core_terminals.adopt_for_test(tab, &tree, infos);
    tab
}

/// A window showing group `Alpha`, with a two-pane tab there and a one-pane tab
/// in `Beta`, over `document`.
fn window_over(
    cx: &mut TestAppContext,
    document: Doc,
) -> (WindowHandle<SpaceportWindow>, TabId, TabId) {
    let window = cx.add_window(fixture_core_window);
    cx.update(|cx| {
        core_terminals::set_document_for_test_as(cx, HUB, document);
        // What the Core reports of the panes these tabs hold, which a move names.
        core_terminals::set_terminals_for_test(cx, vec![info("t1"), info("t2"), info("t3")]);
    });
    let (from, to) = window
        .update(cx, |view, _, cx| {
            view.core_terminals.hub.set_join_for_test(no_core);
            assert!(view.show_core_group(&group(ALPHA), cx));
            let from = open(&group(ALPHA), &["t1", "t2"], false, view, cx);
            let to = open(&group(BETA), &["t3"], false, view, cx);
            (from, to)
        })
        .unwrap();
    (window, from, to)
}

fn fixture(cx: &mut TestAppContext) -> (WindowHandle<SpaceportWindow>, TabId, TabId) {
    window_over(
        cx,
        Doc {
            value: document_value(),
            version: 3,
        },
    )
}

/// A scripted Core's end of the socket, and the document it holds.
struct Scripted {
    peer: UnixStream,
    document: Document,
}

/// The same window, its hub answering through a scripted Core that holds the
/// same document at the same version.
fn fixture_with_core(
    cx: &mut TestAppContext,
) -> (WindowHandle<SpaceportWindow>, TabId, TabId, Scripted) {
    let (window, from, to) = fixture(cx);
    let (backend, peer) = scripted_core::connect(HUB);
    window
        .update(cx, |view, _, _| {
            view.core_terminals.hub.set_backend_for_test(backend)
        })
        .unwrap();
    let document = Document::new(document_value(), 3);
    (window, from, to, Scripted { peer, document })
}

/// `tab`'s panes as the store holds them.
fn panes_of(tab: TabId, cx: &App) -> Vec<String> {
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

/// The tabs the move page offers for `terminal` of `tab`, in row order.
fn rows(
    window: &WindowHandle<SpaceportWindow>,
    cx: &mut TestAppContext,
    tab: TabId,
    terminal: &str,
) -> Vec<TabId> {
    window
        .update(cx, |view, _, cx| {
            view.core_move_rows(tab, &id(terminal), cx)
                .into_iter()
                .map(|(tab, _)| tab)
                .collect()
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

/// Opens the move page over `terminal` of `tab`, as the pane menu's Move row
/// does.
fn open_move_page(
    window: &WindowHandle<SpaceportWindow>,
    cx: &mut TestAppContext,
    tab: TabId,
    terminal: &str,
) {
    window
        .update(cx, |view, window, cx| {
            let target = Target::Pane {
                tab,
                terminal: id(terminal),
            };
            view.open_core_menu(target, point(px(10.), px(10.)), window, cx);
            view.open_core_move(cx);
            assert_eq!(view.menu.page, Some(crate::menu::Page::MoveCorePane));
        })
        .unwrap();
}

fn pick(window: &WindowHandle<SpaceportWindow>, cx: &mut TestAppContext, to: TabId) {
    window
        .update(cx, |view, window, cx| view.pick_core_move(to, window, cx))
        .unwrap();
}

/// Applies the answer the edit worker sent back.
fn settle(window: &WindowHandle<SpaceportWindow>, cx: &mut TestAppContext) {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let done = window
            .update(cx, |view, window, cx| {
                view.poll_core_workspace_edit(window, cx);
                !view.core_workspace_edit_pending()
            })
            .unwrap();
        if done {
            return;
        }
        // Only a worker that never answers reads this bound.
        assert!(
            Instant::now() < deadline,
            "the document write never settled"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn flash(window: &WindowHandle<SpaceportWindow>, cx: &mut TestAppContext) -> String {
    window
        .update(cx, |view, _, _| {
            view.flash
                .as_ref()
                .map(|(flash, _)| flash.text.to_string())
                .unwrap_or_default()
        })
        .unwrap()
}

#[gpui::test]
fn a_pane_moves_into_a_tab_of_another_group(cx: &mut TestAppContext) {
    let (window, from, to) = fixture(cx);
    assert!(move_pane(&window, cx, from, "t1", to));
    cx.update(|cx| {
        assert_eq!(
            panes_of(from, cx),
            ["t2"],
            "the tab it left keeps its other pane"
        );
        assert_eq!(
            panes_of(to, cx),
            ["t3", "t1"],
            "it lands beside the first pane"
        );
    });
    assert_eq!(active(&window, cx, to), "t1");
    assert_eq!(active(&window, cx, from), "t2");
    window
        .update(cx, |view, _, _| {
            assert_eq!(
                view.selected_core_group(),
                Some(&group(BETA)),
                "the window shows the group the pane landed in"
            );
        })
        .unwrap();
}

#[gpui::test]
fn a_moved_pane_keeps_its_view_and_its_worker(cx: &mut TestAppContext) {
    let (window, from, to) = fixture(cx);
    let before = window
        .update(cx, |view, _, cx| {
            view.draw_core_view_for_test(from, id("t1"), cx);
            view.core_terminals
                .views
                .get(&(from, id("t1")))
                .map(|view| view.entity_id())
        })
        .unwrap();
    assert!(move_pane(&window, cx, from, "t1", to));
    let after = window
        .update(cx, |view, _, _| {
            assert!(
                !view.core_terminals.views.contains_key(&(from, id("t1"))),
                "the view left the tab it was drawn in"
            );
            view.core_terminals
                .views
                .get(&(to, id("t1")))
                .map(|view| view.entity_id())
        })
        .unwrap();
    assert_eq!(
        after, before,
        "the pane keeps its view, and the worker with it"
    );
}

#[gpui::test]
fn a_mirror_group_is_not_a_destination(cx: &mut TestAppContext) {
    let (window, from, _) = fixture(cx);
    // A mirror tab of a third group only watches what it shows.
    let mirror = window
        .update(cx, |view, _, cx| {
            open(&group(GAMMA), &["m1"], true, view, cx)
        })
        .unwrap();
    window
        .update(cx, |view, window, cx| {
            assert!(
                !view
                    .core_move_rows(from, &id("t1"), cx)
                    .iter()
                    .any(|(tab, _)| *tab == mirror),
                "a mirror takes no pane"
            );
            view.open_core_menu(
                Target::Pane {
                    tab: from,
                    terminal: id("t1"),
                },
                point(px(10.), px(10.)),
                window,
                cx,
            );
            view.pick_core_move(mirror, window, cx);
            assert!(
                !view.core_workspace_edit_pending(),
                "a pick the layout refuses writes no document"
            );
        })
        .unwrap();
    assert!(flash(&window, cx).contains("Could not move"));
    cx.update(|cx| assert_eq!(panes_of(from, cx), ["t1", "t2"]));
}

#[gpui::test]
fn a_group_with_no_driven_tab_is_not_a_destination(cx: &mut TestAppContext) {
    let (window, from, to) = fixture(cx);
    // `Gamma` is in the document and holds no tab of this window's.
    assert_eq!(
        rows(&window, cx, from, "t1"),
        [to],
        "the one driven tab of another group"
    );
    // A tab another window closed is no place either, and writes nothing.
    open_move_page(&window, cx, from, "t1");
    pick(&window, cx, TabId::test(4242));
    window
        .update(cx, |view, _, _| {
            assert!(!view.core_workspace_edit_pending());
        })
        .unwrap();
    assert!(flash(&window, cx).contains("Could not move"));
}

#[gpui::test]
fn the_last_pane_of_a_tab_is_not_offered(cx: &mut TestAppContext) {
    let (window, _, to) = fixture(cx);
    window
        .update(cx, |view, _, cx| {
            let target = Target::Pane {
                tab: to,
                terminal: id("t3"),
            };
            assert!(
                !view
                    .core_menu_actions(&target, cx)
                    .contains(&Action::MoveToTab),
                "a tab showing one pane keeps it"
            );
        })
        .unwrap();
}

#[gpui::test]
fn a_pane_its_group_does_not_count_offers_no_cross_group_row(cx: &mut TestAppContext) {
    // The document does not list `t1` in `Alpha`, so there is no member to move
    // and the sidebar's + row is the way in.
    let window = cx.add_window(fixture_core_window);
    cx.update(|cx| {
        core_terminals::set_document_for_test_as(
            cx,
            HUB,
            Doc {
                value: serde_json::json!({"schema_version":1,"workspaces":[
                    {"id":uuid(ALPHA),"label":"Alpha"},
                    {"id":uuid(BETA),"label":"Beta"},
                ]}),
                version: 3,
            },
        );
    });
    let from = window
        .update(cx, |view, _, cx| {
            view.core_terminals.hub.set_join_for_test(no_core);
            assert!(view.show_core_group(&group(ALPHA), cx));
            let from = open(&group(ALPHA), &["t1", "t2"], false, view, cx);
            // A second group's tab would be the cross-group row the filter
            // withholds, so the assertion is not trivially true.
            let _beta = open(&group(BETA), &["t3"], false, view, cx);
            from
        })
        .unwrap();
    assert_eq!(
        rows(&window, cx, from, "t1"),
        [] as [TabId; 0],
        "no member in the group, so no cross-group row: the + row is the way in"
    );
}

#[gpui::test]
fn the_move_page_names_another_groups_tab_by_its_group(cx: &mut TestAppContext) {
    let (window, from, to) = fixture(cx);
    let beside = window
        .update(cx, |view, _, cx| {
            open(&group(ALPHA), &["t9"], false, view, cx)
        })
        .unwrap();
    cx.update(|cx| {
        Store::update(cx, |store| {
            store.named(beside, Some("Logs"));
            store.named(to, Some("Build"));
        });
    });
    let labels = window
        .update(cx, |view, _, cx| view.core_move_rows(from, &id("t1"), cx))
        .unwrap();
    assert_eq!(
        labels,
        [
            (beside, "Logs".to_owned()),
            (to, "Beta\u{a0}\u{203a}\u{a0}Build".to_owned()),
        ],
        "this group's rows read the tab alone, and another's names its group"
    );
}

#[gpui::test]
fn a_stale_document_offers_only_this_groups_tabs(cx: &mut TestAppContext) {
    let (window, from, to) = fixture(cx);
    let beside = window
        .update(cx, |view, _, cx| {
            open(&group(ALPHA), &["t9"], false, view, cx)
        })
        .unwrap();
    assert_eq!(rows(&window, cx, from, "t1"), [beside, to]);
    cx.update(core_terminals::set_document_stale_for_test);
    assert_eq!(
        rows(&window, cx, from, "t1"),
        [beside],
        "a stale document offers this group's tabs alone"
    );
}

#[gpui::test]
fn picking_a_cross_group_row_writes_the_document_before_it_moves(cx: &mut TestAppContext) {
    let (window, from, to, mut scripted) = fixture_with_core(cx);
    open_move_page(&window, cx, from, "t1");
    pick(&window, cx, to);
    let called = scripted_core::answer_document(&mut scripted.peer, &mut scripted.document);
    assert_eq!(called, "doc.set", "one document write");
    let (version, written) = scripted.document.writes[0].clone();
    assert_eq!(version, 3, "written over the version the page read");
    let written = workspace_document::Document::read(written).unwrap();
    let members = |group: Uuid| {
        written
            .workspaces()
            .iter()
            .find(|row| row.id == group)
            .map(|row| {
                row.members
                    .iter()
                    .map(|member| member.terminal_id.clone())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    };
    assert_eq!(members(uuid(ALPHA)), Vec::<String>::new());
    assert_eq!(members(uuid(BETA)), ["t1"]);
    // The document has moved and the pane has not: the layout waits.
    cx.update(|cx| {
        assert_eq!(panes_of(from, cx), ["t1", "t2"]);
        assert_eq!(panes_of(to, cx), ["t3"]);
    });
    window
        .update(cx, |view, _, _| {
            assert_eq!(view.selected_core_group(), Some(&group(ALPHA)));
        })
        .unwrap();
    settle(&window, cx);
}

#[gpui::test]
fn a_confirmed_move_lays_the_pane_out_and_shows_its_group(cx: &mut TestAppContext) {
    let (window, from, to, mut scripted) = fixture_with_core(cx);
    open_move_page(&window, cx, from, "t1");
    pick(&window, cx, to);
    let called = scripted_core::answer_document(&mut scripted.peer, &mut scripted.document);
    assert_eq!(called, "doc.set");
    settle(&window, cx);
    cx.update(|cx| {
        assert_eq!(panes_of(from, cx), ["t2"]);
        assert_eq!(panes_of(to, cx), ["t3", "t1"]);
    });
    assert_eq!(active(&window, cx, to), "t1");
    window
        .update(cx, |view, _, _| {
            assert_eq!(
                view.selected_core_group(),
                Some(&group(BETA)),
                "the window shows the group the pane landed in"
            );
        })
        .unwrap();
}

#[gpui::test]
fn a_cross_group_move_sends_no_terminal_request(cx: &mut TestAppContext) {
    let (window, from, to, mut scripted) = fixture_with_core(cx);
    open_move_page(&window, cx, from, "t1");
    pick(&window, cx, to);
    let called = scripted_core::answer_document(&mut scripted.peer, &mut scripted.document);
    assert_eq!(called, "doc.set", "the only request is the document");
    settle(&window, cx);
    assert!(
        scripted_core::maybe_request(&mut scripted.peer).is_none(),
        "no terminal.run, terminal.kill or terminal.attach was sent"
    );
    cx.update(|cx| {
        assert_eq!(panes_of(from, cx), ["t2"]);
        assert_eq!(panes_of(to, cx), ["t3", "t1"]);
    });
}

#[gpui::test]
fn a_refused_move_leaves_the_pane_where_it_was(cx: &mut TestAppContext) {
    let (window, from, to, mut scripted) = fixture_with_core(cx);
    // Another window renamed the destination group: the write is stale, and the
    // reread shows the rename, so the move is refused at that position.
    scripted.document = Document::new(renamed_destination(), 4);
    open_move_page(&window, cx, from, "t1");
    pick(&window, cx, to);
    let called = scripted_core::answer_document(&mut scripted.peer, &mut scripted.document);
    assert_eq!(called, "doc.set", "the stale write");
    let called = scripted_core::answer_document(&mut scripted.peer, &mut scripted.document);
    assert_eq!(called, "doc.get", "the reread the refusal needs");
    settle(&window, cx);
    assert!(
        scripted.document.writes.is_empty(),
        "the refused write is not kept"
    );
    cx.update(|cx| {
        assert_eq!(panes_of(from, cx), ["t1", "t2"]);
        assert_eq!(panes_of(to, cx), ["t3"]);
    });
    window
        .update(cx, |view, _, _| {
            assert_eq!(view.selected_core_group(), Some(&group(ALPHA)));
        })
        .unwrap();
    assert!(
        flash(&window, cx).contains(&uuid(BETA).to_string()),
        "the refusal names the group that changed"
    );
}

#[gpui::test]
fn a_stale_at_submit_cross_group_pick_flashes(cx: &mut TestAppContext) {
    let (window, from, to, mut scripted) = fixture_with_core(cx);
    open_move_page(&window, cx, from, "t1");
    // The observation goes stale between the page opening and the pick.
    cx.update(core_terminals::set_document_stale_for_test);
    pick(&window, cx, to);
    window
        .update(cx, |view, _, _| {
            assert!(!view.core_workspace_edit_pending(), "nothing was submitted");
        })
        .unwrap();
    assert!(
        flash(&window, cx).contains("not current"),
        "the menu is gone, so the reason shows on the window"
    );
    assert!(
        scripted_core::maybe_request(&mut scripted.peer).is_none(),
        "the Core was asked nothing"
    );
}

#[gpui::test]
fn a_destination_tab_closed_in_the_one_tick_window_flashes(cx: &mut TestAppContext) {
    let (window, from, to, mut scripted) = fixture_with_core(cx);
    open_move_page(&window, cx, from, "t1");
    pick(&window, cx, to);
    let called = scripted_core::answer_document(&mut scripted.peer, &mut scripted.document);
    assert_eq!(called, "doc.set");
    // The destination tab closes in the tick the write took, after the document
    // has confirmed it and before the layout applies it.
    cx.update(|cx| Store::update(cx, |store| store.close(to)));
    settle(&window, cx);
    assert!(
        flash(&window, cx).contains("Could not move"),
        "the window says the layout could not follow the write"
    );
    cx.update(|cx| {
        assert_eq!(
            panes_of(from, cx),
            ["t1", "t2"],
            "the pane stays where it is"
        );
    });
}

#[gpui::test]
fn a_same_group_move_survives_a_stale_observation(cx: &mut TestAppContext) {
    let (window, from, _beta) = fixture(cx);
    let beside = window
        .update(cx, |view, _, cx| {
            open(&group(ALPHA), &["t9"], false, view, cx)
        })
        .unwrap();
    cx.update(core_terminals::set_document_stale_for_test);
    // Both tabs are of one group, so the switch the move ends with is the
    // group already shown; a stale observation must not fail a move that
    // succeeded.
    assert!(
        move_pane(&window, cx, from, "t1", beside),
        "the pane moved, whatever the observation reads"
    );
    assert!(
        flash(&window, cx).is_empty(),
        "a same-group move under a stale observation does not flash"
    );
}
