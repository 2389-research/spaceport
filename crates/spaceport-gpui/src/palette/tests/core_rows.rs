// ABOUTME: Checks the herdr-core rows Go To lists and the fence a chosen one answers to.
// ABOUTME: Drives the one directory of core panes against the app's tab store.

use super::*;
use crate::{
    browser::{Location, Store, TabId},
    palette::go_to::core_row_ready,
    sidebar::layout_tests::fixture_core_window,
};
use gpui::{TestAppContext, WindowHandle};
use spaceport_backend::{RunState, TerminalId, TerminalInfo};
use spaceport_client::protocol::AgentStatus;
use spaceport_panes::{Axis, Panes};
use std::collections::BTreeMap;

fn id(name: &str) -> TerminalId {
    TerminalId::new(name).unwrap()
}

fn info(name: &str, agent: AgentStatus) -> TerminalInfo {
    TerminalInfo {
        agent,
        close_status: (agent != AgentStatus::Unknown).then_some(agent),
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

/// Opens `panes` as a herdr-core tab of the workspace the window shows, and
/// adopts it as a tick would: the store keeps the tree, the window the panes
/// and what herdr-core reports of them.
fn open(
    window: &WindowHandle<SpaceportWindow>,
    cx: &mut TestAppContext,
    panes: Panes,
    observe: bool,
    infos: Vec<TerminalInfo>,
) -> TabId {
    window
        .update(cx, |view, _, cx| {
            let (scope, workspace) = view.active_browser_key(cx).unwrap();
            let location = Location::CoreTerminal {
                panes: panes.clone(),
                observe,
                name: None,
            };
            let tab = Store::update(cx, |store| {
                store.open(scope, &workspace, Some(location), None)
            })
            .unwrap();
            view.core_terminals.adopt_for_test(tab, &panes, infos);
            tab
        })
        .unwrap()
}

/// The rows `core_entries` builds: each label, its badge, and the row it
/// nests under.
fn rows(
    window: &WindowHandle<SpaceportWindow>,
    cx: &mut TestAppContext,
) -> Vec<(String, String, Option<usize>)> {
    window
        .update(cx, |view, _, cx| {
            let mut entries = Vec::new();
            core_entries(view, cx, &mut entries);
            entries
                .into_iter()
                .map(|entry| (entry.label, entry.badge, entry.parent))
                .collect()
        })
        .unwrap()
}

/// What each core row aims at: the tab's store ID and, for a pane's row, the
/// pane it names.
fn aimed(
    window: &WindowHandle<SpaceportWindow>,
    cx: &mut TestAppContext,
) -> Vec<(u64, Option<String>)> {
    window
        .update(cx, |view, _, cx| {
            let mut entries = Vec::new();
            core_entries(view, cx, &mut entries);
            entries
                .into_iter()
                .map(|entry| match entry.action {
                    Action::Core { tab, terminal, .. } => (tab, terminal),
                    other => panic!("{:?} is no core row", other.identity()),
                })
                .collect()
        })
        .unwrap()
}

/// A window whose one host shows a focused workspace, so a core tab can open
/// in it as a restored strip's tabs do.
fn window(cx: &mut TestAppContext) -> WindowHandle<SpaceportWindow> {
    let window = cx.add_window(fixture_core_window);
    window
        .update(cx, |view, _, _| {
            view.live.snapshot = Some(Arc::new(snapshot()));
            *view.endpoints[0].live_mut() = view.live.clone();
        })
        .unwrap();
    window
}

/// The fence's answer for a row listed under `tab`, which is what choosing it
/// reaches.
fn ready(
    window: &WindowHandle<SpaceportWindow>,
    cx: &mut TestAppContext,
    tab: TabId,
    terminal: Option<&str>,
) -> crate::Result<Option<(TabId, TerminalId)>> {
    let terminal = terminal.map(str::to_owned);
    window
        .update(cx, |view, _, cx| {
            let endpoint = view.endpoints[view.selected_endpoint].id.clone();
            core_row_ready(&endpoint, u64::from(tab), terminal.as_deref(), view, cx)
        })
        .unwrap()
}

/// Moves `terminal` from `from` into `to`, as #402's move leaves the store:
/// it lands beside the target's first pane, then leaves the tab it was in.
/// The move page's own path is `core_terminals/tests/move_to_tab.rs`'s; the
/// fence below only reads what the store holds.
fn move_pane(cx: &mut TestAppContext, from: TabId, terminal: &str, to: TabId) {
    let terminal = id(terminal);
    cx.update(|cx| {
        Store::update(cx, |store| {
            let landed = store.edit_panes(to, |panes| {
                let beside = panes.first().clone();
                panes.split(&beside, Axis::Row, terminal.clone())
            });
            assert!(matches!(landed, Some(Ok(()))), "the pane lands");
            let left = store.edit_panes(from, |panes| panes.remove(&terminal));
            assert_eq!(left, Some(true), "and leaves the tab it was in");
        });
    });
}

/// Whether a group of the window shows `tab`.
fn shows(window: &WindowHandle<SpaceportWindow>, cx: &mut TestAppContext, tab: TabId) -> bool {
    window
        .update(cx, |view, _, cx| view.group_shows_page(tab, cx))
        .unwrap()
}

/// A window showing a split tab and a second tab, with a mirror beside them.
fn fixture(cx: &mut TestAppContext) -> (WindowHandle<SpaceportWindow>, TabId, TabId, TabId) {
    let window = window(cx);
    let mut split = Panes::single(id("t1"));
    split.split(&id("t1"), Axis::Row, id("t2")).unwrap();
    let driven = open(
        &window,
        cx,
        split,
        false,
        vec![
            info("t1", AgentStatus::Working),
            info("t2", AgentStatus::Unknown),
        ],
    );
    let second = open(
        &window,
        cx,
        Panes::single(id("t3")),
        false,
        vec![info("t3", AgentStatus::Unknown)],
    );
    let mirror = open(
        &window,
        cx,
        Panes::single(id("m1")),
        true,
        vec![info("m1", AgentStatus::Unknown)],
    );
    (window, driven, second, mirror)
}

#[gpui::test]
fn go_to_lists_each_core_tab_then_the_panes_it_drives(cx: &mut TestAppContext) {
    let (window, _, _, _) = fixture(cx);
    let terminal = fl!("browser-tab-terminal");
    let tab = fl!("palette-go-to-tab");
    let pane = fl!("palette-go-to-terminal");
    assert_eq!(
        rows(&window, cx),
        [
            (terminal.clone(), tab.clone(), None),
            ("t1".to_owned(), fl!("palette-go-to-working"), Some(0)),
            ("t2".to_owned(), pane.clone(), Some(0)),
            (terminal, tab, None),
            ("t3".to_owned(), pane, Some(3)),
        ],
        "each pane nests under the tab that holds it, and no mirror is listed"
    );
}

#[gpui::test]
fn a_core_row_aims_at_its_tab_and_at_its_pane_when_it_names_one(cx: &mut TestAppContext) {
    let (window, driven, second, _) = fixture(cx);
    assert_eq!(
        aimed(&window, cx),
        [
            (u64::from(driven), None),
            (u64::from(driven), Some("t1".to_owned())),
            (u64::from(driven), Some("t2".to_owned())),
            (u64::from(second), None),
            (u64::from(second), Some("t3".to_owned())),
        ]
    );
}

#[gpui::test]
fn a_core_row_answers_the_tab_and_the_pane_it_lists(cx: &mut TestAppContext) {
    let (window, driven, second, _) = fixture(cx);
    assert!(matches!(
        ready(&window, cx, driven, Some("t1")),
        Ok(Some((tab, terminal))) if tab == driven && terminal.as_str() == "t1"
    ));
    assert!(matches!(ready(&window, cx, driven, None), Ok(None)));
    // A terminal no tab holds is gone.
    assert!(matches!(
        ready(&window, cx, driven, Some("gone")),
        Err(crate::Error::Palette(Error::DestinationRemoved))
    ));
    // A tab another window closed is gone, and so is one of its panes.
    cx.update(|cx| Store::update(cx, |store| store.close(second)));
    assert!(matches!(
        ready(&window, cx, second, None),
        Err(crate::Error::Palette(Error::TabRemoved))
    ));
    // Another host's row is not this window's to reach.
    window
        .update(cx, |view, _, cx| {
            let ready = core_row_ready("ssh:elsewhere", u64::from(driven), None, view, cx);
            assert!(matches!(
                ready,
                Err(crate::Error::Palette(Error::HostUnavailable))
            ));
        })
        .unwrap();
}

#[gpui::test]
fn a_row_listed_under_the_tab_a_pane_left_follows_it_to_its_new_tab(cx: &mut TestAppContext) {
    let (window, driven, second, mirror) = fixture(cx);
    move_pane(cx, driven, "t1", second);
    // The row is still the one listed under the tab the pane has left.
    assert!(matches!(
        ready(&window, cx, driven, Some("t1")),
        Ok(Some((tab, terminal))) if tab == second && terminal.as_str() == "t1"
    ));
    // A mirror watching the pane is not a second home to choose between:
    // the mirror is reopened watching the pane, the way a mirror is opened.
    cx.update(|cx| {
        Store::update(cx, |store| {
            store
                .edit_panes(mirror, |panes: &mut Panes| {
                    *panes = Panes::single(id("t1"));
                    Ok::<(), spaceport_panes::Error>(())
                })
                .unwrap()
                .unwrap();
        });
    });
    assert!(matches!(
        ready(&window, cx, driven, Some("t1")),
        Ok(Some((tab, _))) if tab == second
    ));
    // And a pane the tab it was listed under still holds is reached there.
    assert!(matches!(
        ready(&window, cx, driven, Some("t2")),
        Ok(Some((tab, _))) if tab == driven
    ));
}

#[gpui::test]
fn choosing_a_row_whose_pane_moved_shows_the_tab_that_holds_it(cx: &mut TestAppContext) {
    let (window, driven, second, _) = fixture(cx);
    move_pane(cx, driven, "t1", second);
    // The window is on the tab the row names, as it was when the row was listed.
    window
        .update(cx, |view, window, cx| {
            view.show_browser_tab(driven, window, cx);
        })
        .unwrap();
    assert!(shows(&window, cx, driven));
    window
        .update(cx, |view, window, cx| {
            view.open_palette(Filter::All, window, cx);
            // The pane has moved since the row was listed, so the row still
            // aims at the tab it left.
            let endpoint = view.endpoints[view.selected_endpoint].id.clone();
            let stale = Action::Core {
                endpoint,
                tab: u64::from(driven),
                terminal: Some("t1".to_owned()),
            };
            view.activate_palette(stale, window, cx);
        })
        .unwrap();
    assert!(
        window
            .read_with(cx, |view, _| view.menu.page.is_none())
            .unwrap()
    );
    assert!(
        shows(&window, cx, second),
        "the tab holding the pane is the one shown"
    );
    assert!(!shows(&window, cx, driven), "not the tab the row named");
}

#[gpui::test]
fn an_opened_palette_lists_a_pane_under_the_tab_it_moved_into(cx: &mut TestAppContext) {
    let (window, driven, second, _) = fixture(cx);
    move_pane(cx, driven, "t1", second);
    // Rows are built from the store as it is when the palette opens, so the
    // pane is listed where it lives now rather than where it was listed.
    window
        .update(cx, |view, window, cx| {
            view.open_palette(Filter::All, window, cx);
        })
        .unwrap();
    cx.run_until_parked();
    let aimed: Vec<(u64, Option<String>)> = window
        .update(cx, |view, _, _| {
            let palette = view.menu.palette.as_ref().unwrap();
            palette
                .entries
                .iter()
                .filter_map(|entry| match &entry.action {
                    Action::Core { tab, terminal, .. } => Some((*tab, terminal.clone())),
                    _ => None,
                })
                .collect()
        })
        .unwrap();
    assert!(
        aimed.contains(&(u64::from(second), Some("t1".to_owned()))),
        "the moved pane is listed under the tab that holds it: {aimed:?}"
    );
    assert!(
        !aimed.contains(&(u64::from(driven), Some("t1".to_owned()))),
        "and no row still aims at the tab it left: {aimed:?}"
    );
}

#[gpui::test]
fn a_core_agent_row_is_found_by_its_status_word(cx: &mut TestAppContext) {
    let (window, _, _, _) = fixture(cx);
    // The query matches in English, the way a Herdr 1 agent row's keywords do.
    let found = |window: &WindowHandle<SpaceportWindow>, cx: &mut TestAppContext, query: &str| {
        window
            .update(cx, |view, _, cx| {
                let mut entries = Vec::new();
                core_entries(view, cx, &mut entries);
                let query = search::Query::parse(query);
                let candidates: Vec<_> = (0..entries.len()).collect();
                let mut matcher = search::matcher();
                let hits = search::rank(&entries, candidates, &query, &mut matcher);
                hits.into_iter().map(|hit| hit.index).collect::<Vec<_>>()
            })
            .unwrap()
    };
    assert!(
        !found(&window, cx, "working").is_empty(),
        "the core agent row is found by its status word"
    );
    assert!(
        !found(&window, cx, "t1").is_empty(),
        "the core agent row is found by its terminal id"
    );
    assert!(
        found(&window, cx, "zzznope").is_empty(),
        "nothing matches a query no row carries"
    );
}
