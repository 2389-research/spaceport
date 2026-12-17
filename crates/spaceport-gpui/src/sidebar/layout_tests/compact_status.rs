//! Checks the status slot of the built-in two-line agent row: Spaceport's own
//! word for the daemon's status, never its `state_labels` entry, with the idle
//! age left to the trailing badge.
use super::*;
use crate::config::{Density, LayoutMode};
use crate::preferences::AgentSort;
use crate::state::ConnectionStatus;

/// The layouts that paint the expanded agents panel, where the built-in row
/// shows its terminal metadata.
fn modes() -> impl IntoIterator<Item = LayoutMode> {
    [
        LayoutMode::from(Density::Comfortable),
        LayoutMode::Superset,
        LayoutMode::Orca,
        LayoutMode::Minimal,
    ]
}

const PANE: &str = "wAB:pX";

/// One agent the built-in row draws: a terminal title and a pane with a folder,
/// which is what puts the row on `TerminalRow`'s lines.
fn listing(title: &str) -> ClientShellSnapshot {
    let mut listing = snapshot(1);
    listing.agents.truncate(1);
    listing.agents[0].pane_id = PANE.into();
    listing.agents[0].tab_id = "t1".into();
    listing.agents[0].terminal_title_stripped = Some(title.into());
    listing.panes.push(ClientShellPane {
        pane_id: PANE.into(),
        workspace_id: "w0".into(),
        tab_id: "t1".into(),
        label: None,
        cwd: Some("/src/project".into()),
        foreground_cwd: Some("/src/project/spaceport".into()),
        focused: false,
        right_click_passthrough: false,
    });
    listing
}

/// Every painted text without the isolates that keep a number's digits in
/// order, so an age reads as `15m`.
fn painted_words(cx: &mut App) -> Vec<String> {
    cx.global::<TextProbes>()
        .0
        .keys()
        .map(|word| word.replace(['\u{2068}', '\u{2069}'], ""))
        .collect()
}

/// Leaves `listing`'s agent idle with a confirmed onset 15 minutes ago, which
/// is what gives its row an age to paint.
fn observe_idle_for_15m(live: &mut LiveState, listing: &mut ClientShellSnapshot) {
    let now = spaceport_client::agent_idle::now_ms();
    listing.agents[0].agent_status = AgentStatus::Working;
    live.idle_tracker.observe(listing, now - 1_000_000);
    listing.revision += 1;
    listing.agents[0].agent_status = AgentStatus::Idle;
    listing.agents[0].state_change_seq += 1;
    live.idle_tracker.observe(listing, now - 910_000);
}

#[gpui::test]
fn a_built_in_row_names_spaceports_own_word_not_the_state_label(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = fixture_window(window, cx);
        let mut listing = listing("Review queue");
        listing.agents[0].state_labels = vec![
            ("blocked".into(), "stuck".into()),
            ("working".into(), "deep in the mines".into()),
        ];
        view.live.status = ConnectionStatus::Connected;
        view.live.snapshot = Some(Arc::new(listing));
        view
    });
    cx.simulate_resize(size(px(800.), px(700.)));
    let labels = ["working", "blocked", "done", "stuck", "deep in the mines"];
    for mode in modes() {
        for (status, word) in [
            (AgentStatus::Working, "working"),
            (AgentStatus::Blocked, "blocked"),
            (AgentStatus::Done, "done"),
        ] {
            view.update(cx, |view, cx| {
                view.config.layout.mode = mode;
                view.config.show_agents_header = false;
                view.sidebar_width = Some(320.);
                if let Some(snapshot) = view.live.snapshot.as_mut() {
                    let listing = Arc::make_mut(snapshot);
                    listing.agents[0].agent_status = status;
                    listing.agents[0].state_change_seq += 1;
                }
                cx.notify();
            });
            let painted = cx.update(|window, cx| {
                cx.default_global::<TextProbes>().0.clear();
                full_draw(window, cx).clear(cx);
                let text = &cx.global::<TextProbes>().0;
                labels.map(|label| text.contains_key(label))
            });
            // The daemon's `state_labels` entry for this status exists and stays
            // out of the row, which shows the app's own word for it.
            assert_eq!(
                painted,
                labels.map(|label| label == word),
                "{mode:?} {status:?}"
            );
        }
    }
}

#[gpui::test]
fn an_idle_built_in_row_keeps_its_word_and_gives_the_age_to_the_badge(
    cx: &mut gpui::TestAppContext,
) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = fixture_window(window, cx);
        let mut listing = listing("Review queue");
        listing.agents[0].state_labels = vec![("idle".into(), "Ready".into())];
        observe_idle_for_15m(&mut view.live, &mut listing);
        view.live.status = ConnectionStatus::Connected;
        view.live.snapshot = Some(Arc::new(listing));
        view.agent_sort = AgentSort::Grouped;
        view
    });
    cx.simulate_resize(size(px(800.), px(700.)));
    for mode in modes() {
        view.update(cx, |view, cx| {
            view.config.layout.mode = mode;
            view.config.show_agents_header = false;
            view.sidebar_width = Some(320.);
            cx.notify();
        });
        cx.update(|window, cx| {
            cx.default_global::<TextProbes>().0.clear();
            full_draw(window, cx).clear(cx);
            let painted = painted_words(cx);
            assert!(
                painted.iter().any(|word| word == "idle"),
                "{mode:?}: {painted:?}"
            );
            assert!(
                !painted.iter().any(|word| word == "Ready"),
                "{mode:?}: {painted:?}"
            );
            assert!(
                painted.iter().any(|word| word == "15m"),
                "{mode:?}: {painted:?}"
            );
            // The age paints once, in the badge outside the token line.
            assert!(
                !painted.iter().any(|word| word.starts_with("idle · ")),
                "{mode:?}: {painted:?}"
            );
        });
        // The badge is keyed by the pane id.
        assert!(cx.debug_bounds("idle-age-wAB:pX").is_some(), "{mode:?}");
    }
}

#[gpui::test]
fn an_idle_heading_supplies_the_word_the_built_in_row_leaves_out(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = fixture_window(window, cx);
        let mut listing = listing("Review queue");
        observe_idle_for_15m(&mut view.live, &mut listing);
        view.live.status = ConnectionStatus::Connected;
        view.live.snapshot = Some(Arc::new(listing));
        view.agent_sort = AgentSort::Priority;
        view
    });
    cx.simulate_resize(size(px(800.), px(700.)));
    // The heading says the word, so the row leaves it out whether the
    // integration named this status or left it to the app's own word.
    for label in [None, Some("⏳ 3 subagents (worker)")] {
        view.update(cx, |view, cx| {
            if let Some(snapshot) = view.live.snapshot.as_mut() {
                let agent = &mut Arc::make_mut(snapshot).agents[0];
                agent.state_labels = label
                    .map(|label| vec![("idle".to_owned(), label.to_owned())])
                    .unwrap_or_default();
            }
            cx.notify();
        });
        for mode in modes() {
            view.update(cx, |view, cx| {
                view.config.layout.mode = mode;
                view.config.show_agents = true;
                view.config.agents_placement = crate::config::AgentsPlacement::Panel;
                view.sidebar_width = Some(320.);
                cx.notify();
            });
            cx.update(|window, cx| {
                cx.default_global::<TextProbes>().0.clear();
                full_draw(window, cx).clear(cx);
                let painted = painted_words(cx);
                assert!(
                    !painted.iter().any(|word| word == "idle"),
                    "{label:?} {mode:?}: {painted:?}"
                );
                assert!(
                    !painted.iter().any(|word| word.contains("subagents")),
                    "{label:?} {mode:?}: {painted:?}"
                );
                assert!(
                    painted.iter().any(|word| word == "15m"),
                    "{label:?} {mode:?}: {painted:?}"
                );
            });
        }
    }
}
