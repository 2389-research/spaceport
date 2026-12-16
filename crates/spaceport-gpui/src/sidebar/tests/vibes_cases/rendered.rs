// ABOUTME: Draws each case's sidebar and reads the tree a screen reader reads.
// ABOUTME: Names the rows GPUI built, not the helpers that named them.
//! The ten cases [`super`] reads, drawn: a frame of the real sidebar in a
//! headless GPUI window, with accessibility on, and the tree GPUI hands the
//! platform's adapter. Every name here comes from that tree, so a row that
//! paints a state without saying it fails here even when the functions behind
//! the row answer correctly.
//!
//! The window is put in the set's own `desktop_layout`, `configured-flat-single-host`:
//! configured agent rows (`usage.inline`) in one list, whose name is the
//! composition the set records. A default sidebar draws Herdr's terminal row
//! instead, which names the tab and directory; `super`'s
//! `the_default_row_names_the_tab_number_and_directory_not_the_workspace`
//! pins that difference and `docs/vibes-fixtures/desktop.md` keeps it as a
//! finding.
//!
//! What a headless frame cannot show stays out: the pixels a person sees, the
//! platform's own announcement of them, and the age of an idle row this client
//! did not watch turn idle.

use super::*;
use crate::sidebar::layout_tests::{fixture_window, full_draw};
use gpui::{TestAppContext, px, size};

/// The tree one drawn frame of the sidebar leaves for the platform's
/// accessibility adapter, with `snapshot` as the one listed host's daemon
/// input. `None` is a host that answered nothing.
fn drawn_tree(cx: &mut TestAppContext, snapshot: Option<ClientShellSnapshot>) -> serde_json::Value {
    let (_view, cx) = cx.add_window_view(|window, cx| {
        let mut view = fixture_window(window, cx);
        view.live.snapshot = snapshot.map(Arc::new);
        // A row whose configured lines are empty draws Herdr's own terminal
        // row, so the set's layout is asked for here by name.
        view.config.usage.inline = true;
        view.config.sidebar_layout.agents =
            toml::from_str(r#"rows = [["state_icon", "workspace"], ["agent", "state_text"]]"#)
                .unwrap();
        // One host's agents share one flat list: no section heading stands in
        // for a row, and no fold can close over the case's only agent.
        view.agent_sort = AgentSort::Grouped;
        view
    });
    cx.simulate_resize(size(px(800.), px(900.)));
    cx.run_until_parked();
    cx.simulate_accessibility_activation();
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .unwrap_or_else(|| panic!("accessibility was not activated"));
    serde_json::from_str(&tree)
        .unwrap_or_else(|error| panic!("the tree GPUI dumps is JSON: {error}"))
}

/// The same frame for one case of the set, by the name the fixture README uses.
fn drawn_case(cx: &mut TestAppContext, id: &str) -> serde_json::Value {
    drawn_tree(cx, daemon(&case(id)))
}

/// A drawn tree's nodes, by the id each list refers to them with.
fn tree_nodes(tree: &serde_json::Value) -> &serde_json::Map<String, serde_json::Value> {
    tree["nodes"]
        .as_object()
        .unwrap_or_else(|| panic!("the tree GPUI dumps holds nodes: {tree}"))
}

/// Every node of a drawn tree, in the order GPUI dumped them.
fn nodes(tree: &serde_json::Value) -> impl Iterator<Item = &serde_json::Value> {
    tree_nodes(tree).values()
}

/// The one node of `tree` a listener hears as `label`. Two are two
/// announcements of it.
fn named<'a>(tree: &'a serde_json::Value, label: &str) -> &'a serde_json::Value {
    let found = nodes(tree)
        .filter(|node| node["aria"]["label"] == label)
        .collect::<Vec<_>>();
    assert_eq!(found.len(), 1, "{label} is announced {} times", found.len());
    found[0]
}

/// The one list of `tree` a listener hears as `label`.
fn list<'a>(tree: &'a serde_json::Value, label: &str) -> &'a serde_json::Value {
    let found = nodes(tree)
        .filter(|node| node["aria"]["role"] == "List" && node["aria"]["label"] == label)
        .collect::<Vec<_>>();
    assert_eq!(found.len(), 1, "{label} lists {} times", found.len());
    found[0]
}

/// The names of the list items one list holds, in the order they are drawn.
fn item_names(tree: &serde_json::Value, list_node: &serde_json::Value) -> Vec<String> {
    let all = tree_nodes(tree);
    list_node["children"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|id| all.get(id.as_str()?))
        .filter_map(row_name)
        .collect()
}

/// One node's name, if it is a row.
fn row_name(node: &serde_json::Value) -> Option<String> {
    if node["aria"]["role"] != "ListItem" {
        return None;
    }
    node["aria"]["label"].as_str().map(str::to_owned)
}

/// The agent rows a drawn sidebar lists, in the order a listener hears them.
fn agent_rows(tree: &serde_json::Value) -> Vec<String> {
    item_names(tree, list(tree, &crate::i18n::fl!("sidebar-agents-label")))
}

/// The workspace rows a drawn sidebar lists, in the same order.
fn workspace_rows(tree: &serde_json::Value) -> Vec<String> {
    item_names(
        tree,
        list(tree, &crate::i18n::fl!("sidebar-workspaces-label")),
    )
}

/// Every case draws the rows it says it draws, and each row's name is the parts
/// the case records: the row a person hears is the row the sidebar drew.
#[gpui::test]
fn a_drawn_row_announces_the_parts_its_case_records(cx: &mut TestAppContext) {
    for case in cases() {
        let id = case["id"].as_str().unwrap();
        let drawn = drawn_case(cx, id);
        let rows = agent_rows(&drawn);
        let expected = case["expect"]["agent_rows"].as_u64().unwrap() as usize;
        assert_eq!(rows.len(), expected, "{id}: {rows:?}");
        if rows.is_empty() {
            continue;
        }
        assert_eq!(rows, vec![spoken(&recorded_parts(&case))], "{id}");
    }
}

/// The blocked case draws its agent's own words for the state, spoken as the
/// row's state, and never the app's word for the status beside them.
#[gpui::test]
fn a_blocked_rows_drawn_name_keeps_the_agents_own_words(cx: &mut TestAppContext) {
    let case = case("blocked");
    let drawn = drawn_case(cx, "blocked");
    let rows = agent_rows(&drawn);
    assert_eq!(rows, vec![spoken(&recorded_parts(&case))]);
    let daemon = daemon(&case).unwrap();
    let agent = &daemon.agents[0];
    let app_word = status_text(agent.agent_status);
    let own = state_label(agent, &app_word).into_owned();
    assert_ne!(own, app_word);
    // Whole spoken parts, the granularity a listener hears: the row's state is
    // the agent's own words and the app's word for the status is not a part.
    let parts = recorded_parts(&case);
    assert!(
        parts.contains(&own),
        "the drawn name says the agent's own words: {parts:?}"
    );
    assert!(
        !parts.contains(&app_word),
        "the app's word for the status is not one of the parts: {parts:?}"
    );
    // The row stays one list item, and it is the selected one: the agent is
    // focused and its host is the listed one.
    let row = named(&drawn, &rows[0]);
    assert_eq!(row["aria"]["role"], "ListItem");
    assert_eq!(
        row["aria"]["selected"].as_bool(),
        Some(true),
        "the focused agent's row is the selected one"
    );
}

/// An agent with no brand artwork is drawn with the generic mark and still
/// named: the mark decorates the row and never names it.
#[gpui::test]
fn an_unbranded_agents_drawn_row_still_names_the_agent_and_its_state(cx: &mut TestAppContext) {
    let case = case("unbranded");
    let drawn = drawn_case(cx, "unbranded");
    let rows = agent_rows(&drawn);
    assert_eq!(rows, vec![spoken(&recorded_parts(&case))]);
    let name = case["expect"]["agent_name"].as_str().unwrap();
    let word = case["expect"]["state_word"].as_str().unwrap();
    let parts = recorded_parts(&case);
    assert!(
        parts.iter().any(|part| part.as_str() == name),
        "the generic mark decorates the name, it does not replace it: {parts:?}"
    );
    assert!(
        parts.iter().any(|part| part.as_str() == word),
        "the drawn row still says the state: {parts:?}"
    );
}

/// A long right-to-left name is drawn as one name: whole, once, and with no
/// direction control, since a listener hears the row's text and not its
/// drawing.
#[gpui::test]
fn a_long_right_to_left_name_is_drawn_once_and_unmirrored(cx: &mut TestAppContext) {
    let case = case("long-right-to-left-name");
    let drawn = drawn_case(cx, "long-right-to-left-name");
    let rows = agent_rows(&drawn);
    assert_eq!(rows, vec![spoken(&recorded_parts(&case))]);
    let name = case["expect"]["agent_name"].as_str().unwrap();
    assert_eq!(rows[0].matches(name).count(), 1, "{rows:?}");
    assert_eq!(
        rows[0].matches(direction_control).count(),
        0,
        "a name carries no direction control: {rows:?}"
    );
    assert!(
        !rows[0].contains('…'),
        "the name is not shortened for the drawing: {rows:?}"
    );
}

/// The idle case's drawn row says its state and no age: this client times an
/// idle row it watched turn idle, and the set's snapshot carries no
/// observation. The age stays a gap in `desktop.md`.
#[gpui::test]
fn an_idle_rows_drawn_name_carries_no_age(cx: &mut TestAppContext) {
    let case = case("idle");
    let drawn = drawn_case(cx, "idle");
    let rows = agent_rows(&drawn);
    assert_eq!(rows, vec![spoken(&recorded_parts(&case))]);
    assert!(!rows[0].contains('·'), "no age beside the state: {rows:?}");
}

/// A pane with no agent projection leaves no agent row at all, and its
/// workspace's row names the place.
#[gpui::test]
fn an_empty_roster_leaves_the_workspace_row_to_name_the_place(cx: &mut TestAppContext) {
    let case = case("missing-state");
    let drawn = drawn_case(cx, "missing-state");
    assert_eq!(agent_rows(&drawn), Vec::<String>::new());
    assert_eq!(workspace_rows(&drawn), recorded_parts(&case));
}

/// A host that answered nothing lists no agent row: an absent roster is never
/// read as a row of some state.
#[gpui::test]
fn a_host_that_answered_nothing_draws_no_agent_row(cx: &mut TestAppContext) {
    let case = case("offline");
    assert!(daemon(&case).is_none());
    let drawn = drawn_case(cx, "offline");
    assert_eq!(agent_rows(&drawn), Vec::<String>::new());
}

/// The stale case draws the row the live one draws: the desktop's snapshot
/// carries no observation time, so the drawn row cannot say anything else.
#[gpui::test]
fn a_stale_case_draws_the_row_the_live_one_draws(cx: &mut TestAppContext) {
    let live = agent_rows(&drawn_case(cx, "working"));
    let stale = agent_rows(&drawn_case(cx, "stale"));
    assert_eq!(stale, live);
    assert_eq!(stale, vec![spoken(&recorded_parts(&case("stale")))]);
}
