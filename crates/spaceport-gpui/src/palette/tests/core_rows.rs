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
fn a_core_row_is_refused_once_its_tab_or_pane_is_gone(cx: &mut TestAppContext) {
    let (window, driven, second, _) = fixture(cx);
    let ready = |window: &WindowHandle<SpaceportWindow>,
                 cx: &mut TestAppContext,
                 tab: TabId,
                 terminal: Option<&str>| {
        window
            .update(cx, |view, _, cx| {
                let endpoint = view.endpoints[view.selected_endpoint].id.clone();
                core_row_ready(&endpoint, u64::from(tab), terminal, view, cx)
            })
            .unwrap()
    };
    let found = ready(&window, cx, driven, Some("t1"));
    assert!(matches!(found, Ok(Some(terminal)) if terminal.as_str() == "t1"));
    assert!(matches!(ready(&window, cx, driven, None), Ok(None)));
    assert!(
        matches!(
            ready(&window, cx, driven, Some("t3")),
            Err(crate::Error::Palette(Error::DestinationRemoved))
        ),
        "another tab's pane is not this tab's"
    );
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
