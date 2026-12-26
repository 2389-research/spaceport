// ABOUTME: Drives the pinned tab through the desktop's real group and focus listeners.
// ABOUTME: Duplicate agent names across workspaces must never redirect the Terminal action.
use super::surface::{draw, surface_snapshot, window_with};
use super::*;
use crate::NavigationTarget;
use gpui::{Modifiers, TestAppContext, px, size};
use spaceport_settings::{AgentEntry, Config};

fn sample() -> ClientShellSnapshot {
    let mut snapshot = surface_snapshot(&[
        ("busy", "Claude", AgentStatus::Working, 1),
        ("wait", "Claude", AgentStatus::Blocked, 2),
        ("other", "Claude", AgentStatus::Blocked, 3),
    ]);
    snapshot.focused_workspace_id = Some("w0".into());
    snapshot.agents[0].title = Some("Run the checks".into());
    snapshot.agents[1].title = Some("Review the release".into());
    snapshot.agents[2].title = Some("Other workspace only".into());
    snapshot.agents[2].workspace_id = "w1".into();
    snapshot.panes[2].workspace_id = "w1".into();
    snapshot
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let bounds = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing {selector}"));
    cx.simulate_click(bounds.center(), Modifiers::default());
    cx.run_until_parked();
    draw(cx);
}

#[gpui::test]
fn pinned_tab_shows_only_this_workspace_and_opens_the_waiting_pane(cx: &mut TestAppContext) {
    let entry = Config::parse("agent_entry = 'workspace'")
        .unwrap()
        .agent_entry;
    let (view, cx) = cx.add_window_view(|window, cx| window_with(entry, sample(), window, cx));
    cx.simulate_resize(size(px(1100.), px(720.)));
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    draw(cx);
    let before = cx.debug_bounds("tab-t0").unwrap();
    assert!(cx.debug_bounds("workspace-briefing-tab").unwrap().left() < before.left());
    click(cx, "workspace-briefing-tab");
    assert!(cx.debug_bounds("tab-t0").is_some());
    assert!(cx.debug_bounds("briefing-surface").is_some());
    let tree = drawn_tree(cx);
    // The global sidebar deliberately shows all workspaces. Only Briefing
    // rows announce the explicit Terminal shortcut.
    assert!(cx.debug_bounds("workspace-briefing-row-1").is_some());
    assert!(cx.debug_bounds("workspace-briefing-row-2").is_none());
    let rows = nodes(&tree)
        .filter(|node| {
            node["aria"]["role"] == "ListItem"
                && node["aria"]["keyboard_shortcut"] == keys::OPEN_TERMINAL
        })
        .filter_map(|node| node["aria"]["label"].as_str())
        .filter(|name| name.contains("Review the release") || name.contains("Other workspace only"))
        .collect::<Vec<_>>();
    assert!(rows.iter().any(|name| name.contains("Review the release")));
    assert!(
        rows.iter()
            .all(|name| !name.contains("Other workspace only"))
    );
    view.read_with(cx, |view, _| assert_eq!(view.pending_navigation, None));
    click(cx, "workspace-briefing-row-0");
    click(cx, "briefing-mark-reviewed");
    assert!(cx.debug_bounds("workspace-briefing-row-0").is_some());
    view.read_with(cx, |view, _| {
        let unread = |pane| {
            view.endpoints[0]
                .briefing_status(true, pane, OBSERVED_MS)
                .unwrap()
                .status()
                .unread()
        };
        assert_eq!(unread("wait"), 0);
        assert_eq!(unread("busy"), 1);
    });
    click(cx, "briefing-terminal");
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.pending_navigation,
            Some(NavigationTarget::Pane("wait".into()))
        )
    });
    assert!(cx.debug_bounds("briefing-surface").is_none());
}

#[gpui::test]
fn existing_and_agent_briefing_keep_the_old_strip(cx: &mut TestAppContext) {
    for entry in [AgentEntry::Existing, AgentEntry::Briefing] {
        let (_view, cx) = cx.add_window_view(|window, cx| window_with(entry, sample(), window, cx));
        draw(cx);
        assert!(cx.debug_bounds("tab-t0").is_some());
        assert!(cx.debug_bounds("workspace-briefing-tab").is_none());
    }
}

#[gpui::test]
fn closing_or_switching_from_briefing_never_closes_the_hidden_terminal(cx: &mut TestAppContext) {
    let (view, cx) =
        cx.add_window_view(|window, cx| window_with(AgentEntry::Workspace, sample(), window, cx));
    cx.simulate_resize(size(px(1080.), px(700.)));
    draw(cx);
    click(cx, "workspace-briefing-tab");
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.run_command(crate::controls::Command::CloseTab, window, cx)
                .unwrap();
            // A daemon without pane.clear would surface a refusal if the
            // command reached the hidden pane's handler.
            view.live.supports_pane_clear = false;
            view.run_command(crate::controls::Command::ClearPane, window, cx)
                .unwrap();
            assert!(view.briefing_surface.is_some());
            assert!(view.menu.page.is_none());
            assert!(view.pending_navigation.is_none());
        })
    });
    click(cx, "tab-t0");
    assert!(cx.debug_bounds("briefing-surface").is_none());
    click(cx, "workspace-briefing-tab");
    cx.simulate_keystrokes("escape");
    draw(cx);
    assert!(cx.debug_bounds("briefing-surface").is_none());
    assert!(cx.debug_bounds("workspace-briefing-tab").is_some());
}

#[gpui::test]
fn a_workspace_remembers_its_tab_but_a_daemon_restart_does_not(cx: &mut TestAppContext) {
    let mut first = sample();
    let mut second = first.workspaces[0].clone();
    second.workspace_id = "w1".into();
    second.label = "relay".into();
    second.focused = false;
    first.workspaces.push(second);
    let (view, cx) = cx.add_window_view(|window, cx| {
        window_with(AgentEntry::Workspace, first.clone(), window, cx)
    });
    cx.simulate_resize(size(px(1100.), px(720.)));
    draw(cx);
    click(cx, "workspace-briefing-tab");
    let mut switch = |id: &str, boot: &str, cx: &mut VisualTestContext| {
        first.focused_workspace_id = Some(id.into());
        first.boot_id = boot.into();
        first.revision += 1;
        for ws in &mut first.workspaces {
            ws.focused = ws.workspace_id == id;
        }
        view.update(cx, |view, cx| {
            view.endpoints[0]
                .read_snapshot_for_test(first.clone())
                .unwrap();
            view.live.snapshot = Some(std::sync::Arc::new(first.clone()));
            cx.notify();
        });
        draw(cx);
    };
    switch("w1", "boot-briefing", cx);
    assert!(cx.debug_bounds("briefing-surface").is_none());
    switch("w0", "boot-briefing", cx);
    assert!(cx.debug_bounds("briefing-surface").is_some());
    switch("w1", "boot-briefing", cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.visit_agent("local", "wait", window, cx))
    });
    switch("w0", "boot-briefing", cx);
    assert!(
        cx.debug_bounds("briefing-surface").is_none(),
        "an explicit agent visit must beat a saved tab"
    );
    click(cx, "workspace-briefing-tab");
    switch("w0", "restarted", cx);
    assert!(cx.debug_bounds("briefing-surface").is_none());
}

#[gpui::test]
fn mismatched_pane_cannot_open_another_workspace(cx: &mut TestAppContext) {
    let mut listing = sample();
    listing.panes[1].workspace_id = "w1".into();
    listing.panes[1].tab_id = "t1".into();
    listing.tabs[1].workspace_id = "w1".into();
    let mut second = listing.workspaces[0].clone();
    second.workspace_id = "w1".into();
    second.active_tab_id = "t1".into();
    second.focused = false;
    listing.workspaces.push(second);
    let (_view, cx) =
        cx.add_window_view(|window, cx| window_with(AgentEntry::Workspace, listing, window, cx));
    draw(cx);
    click(cx, "workspace-briefing-tab");
    assert!(cx.debug_bounds("workspace-briefing-row-0").is_some());
    assert!(cx.debug_bounds("workspace-briefing-row-1").is_none());
    assert!(cx.debug_bounds("workspace-briefing-partial").is_some());
    assert!(cx.debug_bounds("briefing-review-context").is_none());
    assert!(cx.debug_bounds("briefing-summarize").is_none());
}

#[gpui::test]
fn workspace_summary_counts_only_reports_in_scope(cx: &mut TestAppContext) {
    let (_view, cx) =
        cx.add_window_view(|window, cx| window_with(AgentEntry::Workspace, sample(), window, cx));
    cx.simulate_accessibility_activation();
    draw(cx);
    click(cx, "workspace-briefing-tab");
    let tree = drawn_tree(cx);
    assert_eq!(announced(&tree, "1 waiting · 1 working · 0 finished"), 1);
}

#[gpui::test]
fn offline_workspace_keeps_the_report_without_queuing_a_terminal(cx: &mut TestAppContext) {
    let (view, cx) =
        cx.add_window_view(|window, cx| window_with(AgentEntry::Workspace, sample(), window, cx));
    draw(cx);
    click(cx, "workspace-briefing-tab");
    click(cx, "workspace-briefing-row-0");
    view.update(cx, |view, cx| {
        view.endpoints[0].live_mut().status = crate::state::ConnectionStatus::AwaitingSnapshot;
        cx.notify();
    });
    draw(cx);
    cx.simulate_keystrokes(keys::OPEN_TERMINAL);
    draw(cx);
    view.read_with(cx, |view, _| {
        assert!(view.workspace_briefing_open());
        assert!(view.pending_navigation.is_none());
    });
    assert!(cx.debug_bounds("briefing-terminal").is_none());
    assert!(cx.debug_bounds("workspace-briefing-row-0").is_some());
}

#[cfg(briefing_model)]
#[gpui::test]
fn summary_requires_a_complete_current_workspace_and_review(cx: &mut TestAppContext) {
    let (view, cx) =
        cx.add_window_view(|window, cx| window_with(AgentEntry::Workspace, sample(), window, cx));
    draw(cx);
    click(cx, "workspace-briefing-tab");
    assert!(cx.debug_bounds("briefing-summarize").is_none());
    click(cx, "briefing-review-context");
    assert!(cx.debug_bounds("briefing-summarize").is_some());
    click(cx, "briefing-context-close");
    assert!(cx.debug_bounds("briefing-summarize").is_none());
    click(cx, "briefing-review-context");
    assert!(cx.debug_bounds("briefing-summary-cancel").is_none());
    click(cx, "briefing-summarize");
    assert!(cx.debug_bounds("briefing-summary-cancel").is_some());
    click(cx, "briefing-summary-cancel");
    assert!(cx.debug_bounds("briefing-review-context").is_some());
    view.update(cx, |view, cx| {
        view.endpoints[0].live_mut().status = crate::state::ConnectionStatus::AwaitingSnapshot;
        cx.notify();
    });
    draw(cx);
    assert!(cx.debug_bounds("briefing-summarize").is_none());
    assert!(cx.debug_bounds("workspace-briefing-row-0").is_some());
}

#[gpui::test]
fn overview_parks_the_workspace_and_drops_private_results(cx: &mut TestAppContext) {
    use spaceport_control_protocol::ActivityPanel;
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = window_with(AgentEntry::Workspace, sample(), window, cx);
        view.config.sidebar_style.activity_bar = true;
        view
    });
    draw(cx);
    click(cx, "workspace-briefing-tab");
    let change = |cx: &mut VisualTestContext, panel| {
        cx.update(|window, cx| {
            view.update(cx, |view, cx| view.show_activity_panel(panel, window, cx))
        });
        draw(cx);
    };
    #[cfg(briefing_model)]
    click(cx, "briefing-review-context");
    change(cx, ActivityPanel::Overview);
    view.read_with(cx, |view, _| {
        assert_eq!(view.activity_section(), Some(ActivityPanel::Overview));
        assert!(!view.workspace_briefing_open());
    });
    change(cx, ActivityPanel::Workspaces);
    assert!(cx.debug_bounds("workspace-briefing-row-0").is_some());
    #[cfg(briefing_model)]
    assert!(cx.debug_bounds("briefing-review-context").is_some());
}

#[cfg(briefing_model)]
#[gpui::test]
fn summary_keeps_keyboard_focus_for_cancel_and_escape(cx: &mut TestAppContext) {
    let (_view, cx) =
        cx.add_window_view(|window, cx| window_with(AgentEntry::Workspace, sample(), window, cx));
    draw(cx);
    click(cx, "workspace-briefing-tab");
    let enter = |cx: &mut VisualTestContext| {
        cx.simulate_keystrokes("enter");
        cx.update(|window, cx| {
            window.dispatch_event(
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent {
                    keystroke: spaceport_keymap::parse_keystroke("enter").unwrap(),
                }),
                cx,
            );
        });
        draw(cx);
    };
    cx.simulate_keystrokes("tab");
    draw(cx);
    enter(cx);
    assert!(cx.debug_bounds("briefing-summarize").is_some());
    enter(cx);
    assert!(cx.debug_bounds("briefing-summary-cancel").is_some());
    enter(cx);
    assert!(cx.debug_bounds("briefing-review-context").is_some());
    cx.simulate_keystrokes("escape");
    draw(cx);
    assert!(cx.debug_bounds("briefing-surface").is_none());
}

#[gpui::test]
fn a_local_pane_with_a_foreign_agent_makes_the_counts_incomplete(cx: &mut TestAppContext) {
    let mut listing = sample();
    listing.agents[1].workspace_id = "w1".into();
    listing.agents[1].tab_id = "t1".into();
    let (_view, cx) =
        cx.add_window_view(|window, cx| window_with(AgentEntry::Workspace, listing, window, cx));
    draw(cx);
    click(cx, "workspace-briefing-tab");
    assert!(cx.debug_bounds("workspace-briefing-partial").is_some());
    assert!(cx.debug_bounds("briefing-review-context").is_none());
    assert!(cx.debug_bounds("briefing-summarize").is_none());
    assert!(cx.debug_bounds("workspace-briefing-row-0").is_some());
}

#[cfg(briefing_model)]
#[gpui::test]
fn reviewed_context_expires_even_if_a_title_changes_without_a_status_change(
    cx: &mut TestAppContext,
) {
    let mut snapshot = sample();
    let (view, cx) = cx.add_window_view(|window, cx| {
        window_with(AgentEntry::Workspace, snapshot.clone(), window, cx)
    });
    draw(cx);
    click(cx, "workspace-briefing-tab");
    assert!(cx.debug_bounds("briefing-summarize").is_none());
    click(cx, "briefing-review-context");
    assert!(cx.debug_bounds("briefing-summarize").is_some());
    snapshot.agents[1].title = Some("A different task".into());
    snapshot.revision += 1;
    view.update(cx, |view, cx| {
        view.endpoints[0]
            .read_snapshot_for_test(snapshot.clone())
            .unwrap();
        view.live.snapshot = Some(std::sync::Arc::new(snapshot));
        cx.notify();
    });
    draw(cx);
    assert!(cx.debug_bounds("briefing-summarize").is_none());
    assert!(cx.debug_bounds("briefing-review-context").is_some());
}

#[cfg(all(briefing_model, feature = "integration-test"))]
#[gpui::test]
fn context_requires_the_attached_program_and_expires_on_replacement(cx: &mut TestAppContext) {
    const PROGRAM: &str = "0123456789abcdef0123456789abcdef";
    let mut snapshot = sample();
    snapshot.agents[1].tokens = vec![(spaceport_chat_protocol::TOKEN.into(), PROGRAM.into())];
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = window_with(AgentEntry::Workspace, snapshot, window, cx);
        view.attach_briefing_sample("wait", PROGRAM).unwrap();
        view
    });
    cx.simulate_accessibility_activation();
    draw(cx);
    click(cx, "workspace-briefing-tab");
    click(cx, "briefing-review-context");
    let tree = drawn_tree(cx);
    let review = nodes(&tree)
        .filter_map(|node| node["aria"]["label"].as_str())
        .find(|label| label.contains("Prompt · Check the preview"))
        .unwrap();
    assert!(review.contains("Smoke checks passed. I haven't tested the updater."));
    assert!(review.contains("Should I test the updater before release?"));
    assert!(!review.contains(PROGRAM) && !review.contains("fixture-session"));
    assert!(!review.contains("Other workspace only"));
    use spaceport_chat_protocol::{Change, EntryId, ServerMessage};
    let change = |cx: &mut VisualTestContext, change| {
        view.update(cx, |view, cx| {
            let chat = view.chats.pane_mut("wait").unwrap();
            let mut cursor = chat.session.since().unwrap();
            cursor.seq += 1;
            chat.session
                .receive(ServerMessage::Change { change, cursor })
                .unwrap();
            cx.notify();
        });
        draw(cx);
    };
    change(cx, Change::Clients { count: 2 });
    assert!(cx.debug_bounds("briefing-summarize").is_some());
    change(
        cx,
        Change::Append {
            id: EntryId(2),
            text: " Update in progress.".into(),
        },
    );
    assert!(cx.debug_bounds("briefing-summarize").is_none());
    click(cx, "briefing-review-context");
    view.update(cx, |view, cx| {
        view.attach_briefing_sample("wait", "abcdef0123456789abcdef0123456789")
            .unwrap();
        cx.notify();
    });
    draw(cx);
    assert!(cx.debug_bounds("briefing-summarize").is_none());
    click(cx, "briefing-review-context");
    let tree = drawn_tree(cx);
    assert!(
        !nodes(&tree)
            .filter_map(|node| node["aria"]["label"].as_str())
            .any(|label| label.contains("Smoke checks passed"))
    );
}

#[cfg(briefing_model)]
#[gpui::test]
fn four_agent_names_without_excerpts_do_not_make_a_summary(cx: &mut TestAppContext) {
    let mut snapshot = surface_snapshot(&[
        ("one", "codex", AgentStatus::Working, 3),
        ("two", "codex", AgentStatus::Working, 1),
        ("three", "claude", AgentStatus::Working, 2),
        ("four", "codex", AgentStatus::Working, 7),
    ]);
    snapshot.focused_workspace_id = Some("w0".into());
    for agent in &mut snapshot.agents {
        agent.agent = agent.name.clone();
        agent.title = None;
    }
    let (_, cx) =
        cx.add_window_view(|window, cx| window_with(AgentEntry::Workspace, snapshot, window, cx));
    cx.simulate_accessibility_activation();
    draw(cx);
    click(cx, "workspace-briefing-tab");
    click(cx, "briefing-review-context");
    assert!(cx.debug_bounds("briefing-summarize").is_none());
    assert!(cx.debug_bounds("briefing-summary-hide").is_some());
    assert_eq!(
        announced(
            &drawn_tree(cx),
            "No readable terminal text, verified replies or task titles yet."
        ),
        1
    );
}
