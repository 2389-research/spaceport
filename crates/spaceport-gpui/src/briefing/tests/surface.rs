// ABOUTME: Drives the Briefing roster surface in a real Spaceport window.
// ABOUTME: Pins stable-key selection, ages, each stated case and the Terminal target.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use super::*;
use crate::{
    NavigationTarget, SpaceportWindow, ago,
    briefing::{history::MAX_SESSIONS, keys::OPEN_TERMINAL},
    sidebar::layout_tests::{fixture_window, full_draw},
    state::ConnectionStatus,
};
use gpui::{
    Bounds, Context, Entity, Modifiers, Pixels, TestAppContext, VisualTestContext, Window, px, size,
};
use spaceport_client::protocol::{AgentStatus as Status, ClientShellPane};
use spaceport_settings::AgentEntry;
use std::sync::Arc;

/// The time the surface draws its rows at, after the reading this test took.
pub(super) const DRAWN_AFTER_MS: u64 = 90_000;

/// One snapshot listing `agents` in the daemon's order: a pane, the caller's
/// name for the session, the status it reported and its own sequence. Each
/// pane is held in the fixture's workspace and tab, so the verified open checks
/// the place the way a live snapshot does.
pub(in crate::briefing) fn surface_snapshot(
    agents: &[(&str, &str, Status, u64)],
) -> ClientShellSnapshot {
    let mut snapshot = crate::sidebar::layout_tests::snapshot(1);
    snapshot.boot_id = "boot-briefing".into();
    snapshot.revision = 7;
    let template = snapshot.agents.first().cloned().expect("the fixture agent");
    snapshot.agents = agents
        .iter()
        .map(|&(pane, name, status, sequence)| {
            let mut agent = template.clone();
            agent.pane_id = pane.into();
            agent.workspace_id = "w0".into();
            agent.tab_id = "t0".into();
            agent.name = Some(name.into());
            agent.display_agent = None;
            agent.agent = Some("claude".into());
            agent.agent_status = status;
            agent.state_change_seq = sequence;
            agent
        })
        .collect();
    snapshot.panes = agents
        .iter()
        .map(|&(pane, ..)| ClientShellPane {
            pane_id: pane.into(),
            workspace_id: "w0".into(),
            tab_id: "t0".into(),
            label: None,
            cwd: None,
            foreground_cwd: None,
            focused: false,
            right_click_passthrough: false,
        })
        .collect();
    snapshot
}

/// The window one surface test drives: one connected local host whose agents
/// panel and Briefing roster both hold `listing`.
pub(in crate::briefing) fn window_with(
    entry: AgentEntry,
    listing: ClientShellSnapshot,
    window: &mut Window,
    cx: &mut Context<SpaceportWindow>,
) -> SpaceportWindow {
    crate::bind_keys(cx);
    let mut view = fixture_window(window, cx);
    view.endpoints[0]
        .read_snapshot_for_test(listing.clone())
        .expect("the endpoint's Briefing roster read the snapshot");
    view.live.snapshot = Some(Arc::new(listing));
    view.live.status = ConnectionStatus::Connected;
    view.config.agent_entry = entry;
    view
}

/// Opens the roster surface for pane `pane` and pins its clock to the reading
/// the fixture took, one and a half minutes later.
pub(super) fn open_surface(view: &Entity<SpaceportWindow>, pane: &str, cx: &mut VisualTestContext) {
    let observed = view.read_with(cx, |view, _| {
        view.endpoints[0]
            .briefing_observed_at_for_test()
            .expect("the fixture reading is in hand")
    });
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.visit_agent("local", pane, window, cx);
            view.set_briefing_clock_for_test(observed + DRAWN_AFTER_MS);
        });
    });
}

/// Draw one full frame.
pub(in crate::briefing) fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
}

/// The bounds of a drawn element, or a panic naming what was expected.
fn drawn(cx: &mut VisualTestContext, selector: &'static str, what: &str) -> Bounds<Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("{what} is drawn"))
}

/// Whether the accessibility tree marks the node `label` as selected.
pub(super) fn selected(tree: &Value, label: &str) -> bool {
    named(tree, label)["aria"]["selected"].as_bool() == Some(true)
}

#[gpui::test]
fn a_selected_duplicate_name_row_opens_its_own_exact_terminal(cx: &mut TestAppContext) {
    let listing = surface_snapshot(&[
        ("p0", "Mira", Status::Working, 4),
        ("p1", "Mira", Status::Blocked, 11),
    ]);
    let (view, cx) =
        cx.add_window_view(|window, cx| window_with(AgentEntry::Briefing, listing, window, cx));
    cx.simulate_resize(size(px(900.), px(600.)));
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    open_surface(&view, "p0", cx);
    draw(cx);
    draw(cx);

    let tree = drawn_tree(cx);
    let working = spoken("Mira", &fl!("briefing-attention-working"), DRAWN_AFTER_MS);
    let waiting = spoken("Mira", &fl!("briefing-attention-waiting"), DRAWN_AFTER_MS);
    assert_eq!(named(&tree, &working)["aria"]["role"], "ListItem");
    assert_eq!(named(&tree, &waiting)["aria"]["role"], "ListItem");
    assert!(selected(&tree, &working), "the clicked row is chosen");
    assert!(
        !selected(&tree, &waiting),
        "its same-named neighbour is not"
    );
    assert!(
        named(
            &tree,
            &fl!("briefing-terminal-label", name = "Mira", host = "Local")
        )["aria"]["role"]
            == "Button",
        "the Terminal target names the agent and its device"
    );
    assert_eq!(
        named(
            &tree,
            &fl!("briefing-terminal-label", name = "Mira", host = "Local")
        )["aria"]["keyboard_shortcut"],
        OPEN_TERMINAL,
        "the Terminal target announces the chord that opens it"
    );
    assert_eq!(
        named(&tree, &working)["aria"]["keyboard_shortcut"],
        OPEN_TERMINAL,
        "every row announces the chord that opens its terminal"
    );
    assert_eq!(
        named(&tree, &fl!("briefing-surface-label", host = "Local"))["aria"]["role"],
        "Group",
        "the surface names the device it reads"
    );
    // A key is an address, not a name: no drawn label reads one out.
    for node in nodes(&tree) {
        let Some(label) = node["aria"]["label"].as_str() else {
            continue;
        };
        for key in ["p0", "p1", "boot-briefing"] {
            assert!(!label.contains(key), "{label} reads out {key}");
        }
    }

    // Picking the second row selects that exact session and opens nothing.
    let second = drawn(cx, "briefing-roster-row-1", "the second row");
    cx.simulate_click(second.center(), Modifiers::default());
    cx.run_until_parked();
    draw(cx);
    let tree = drawn_tree(cx);
    assert!(selected(&tree, &waiting), "the second row is chosen");
    assert!(!selected(&tree, &working), "the first row is not");
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.pending_navigation, None,
            "selecting a row never opens its terminal"
        );
        assert!(view.briefing_surface.is_some());
    });

    // The Terminal control is the separate explicit target.
    let terminal = drawn(cx, "briefing-terminal", "the Terminal control");
    cx.simulate_click(terminal.center(), Modifiers::default());
    cx.run_until_parked();
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.pending_navigation,
            Some(NavigationTarget::Pane("p1".into())),
            "Terminal opens the pane of the selected row, not its neighbour's"
        );
        assert!(
            view.briefing_surface.is_none(),
            "opening Terminal returns the body to the terminal"
        );
    });
}

#[gpui::test]
fn a_device_that_listed_no_agent_states_it_and_offers_no_terminal(cx: &mut TestAppContext) {
    let listing = surface_snapshot(&[]);
    let (view, cx) =
        cx.add_window_view(|window, cx| window_with(AgentEntry::Briefing, listing, window, cx));
    cx.simulate_resize(size(px(900.), px(600.)));
    cx.simulate_accessibility_activation();
    open_surface(&view, "p0", cx);
    draw(cx);
    draw(cx);

    assert!(
        cx.debug_bounds("briefing-roster-empty").is_some(),
        "a device with no agent is stated"
    );
    assert!(
        cx.debug_bounds("briefing-roster-row-0").is_none(),
        "a device with no agent draws no row"
    );
    assert!(
        cx.debug_bounds("briefing-terminal").is_none(),
        "no row chosen means no Terminal target"
    );
    assert!(
        cx.debug_bounds("briefing-close").is_some(),
        "the surface still returns to the terminal"
    );
    let tree = drawn_tree(cx);
    named(&tree, &fl!("briefing-list-empty-this-machine"));
}

#[gpui::test]
fn a_retained_reading_states_the_link_is_down_and_refuses_terminal(cx: &mut TestAppContext) {
    let listing = surface_snapshot(&[("p0", "Mira", Status::Working, 4)]);
    let (view, cx) =
        cx.add_window_view(|window, cx| window_with(AgentEntry::Briefing, listing, window, cx));
    cx.simulate_resize(size(px(900.), px(600.)));
    cx.simulate_accessibility_activation();
    open_surface(&view, "p0", cx);
    // The daemon's link is not answering, so the reading in hand is what the
    // device last reported rather than what it says now.
    view.update(cx, |view, _| {
        view.endpoints[0].live_mut().status = ConnectionStatus::AwaitingSnapshot;
    });
    draw(cx);
    draw(cx);

    assert!(
        cx.debug_bounds("briefing-roster-retained").is_some(),
        "the stopped link is stated beside the rows it kept"
    );
    let tree = drawn_tree(cx);
    assert_eq!(
        announced(&tree, &fl!("briefing-retained")),
        2,
        "the roster and the detail both state the retained reading"
    );
    named(
        &tree,
        &spoken("Mira", &fl!("briefing-attention-working"), DRAWN_AFTER_MS),
    );

    // The link kept no snapshot to verify the place against, so the verified
    // open refuses and the surface states why.
    view.update(cx, |view, _| {
        view.endpoints[0].live_mut().snapshot = None;
    });
    draw(cx);
    let terminal = drawn(cx, "briefing-terminal", "the Terminal control");
    cx.simulate_click(terminal.center(), Modifiers::default());
    cx.run_until_parked();
    draw(cx);
    let tree = drawn_tree(cx);
    named(&tree, &fl!("briefing-open-unverified"));
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.pending_navigation, None,
            "an offline reading opens no pane"
        );
        assert!(
            view.briefing_surface.is_some(),
            "the refusal leaves the surface in hand"
        );
    });
}

#[gpui::test]
fn a_restarted_daemon_leaves_the_old_selection_stale_and_distinct(cx: &mut TestAppContext) {
    let before = surface_snapshot(&[("p0", "Mira", Status::Working, 4)]);
    let (view, cx) =
        cx.add_window_view(|window, cx| window_with(AgentEntry::Briefing, before, window, cx));
    cx.simulate_resize(size(px(900.), px(600.)));
    cx.simulate_accessibility_activation();
    open_surface(&view, "p0", cx);
    draw(cx);
    draw(cx);

    // Another daemon boot lists the same pane id as a fresh session.
    let mut after = surface_snapshot(&[("p0", "Mira", Status::Idle, 1)]);
    after.boot_id = "boot-v2".into();
    after.revision = 1;
    view.update(cx, |view, cx| {
        let observed = view.endpoints[0]
            .read_snapshot_for_test(after.clone())
            .expect("the restarted daemon's reading");
        view.set_briefing_clock_for_test(observed + DRAWN_AFTER_MS);
        view.live.snapshot = Some(Arc::new(after));
        cx.notify();
    });
    draw(cx);
    draw(cx);

    assert!(
        cx.debug_bounds("briefing-roster-refused").is_some(),
        "the stale selection is stated instead of moved to the replacement"
    );
    assert!(
        cx.debug_bounds("briefing-terminal").is_none(),
        "no Terminal target is offered for a stale selection"
    );
    let tree = drawn_tree(cx);
    named(&tree, &fl!("briefing-chosen-missing"));
    view.read_with(cx, |view, _| {
        assert_eq!(view.pending_navigation, None);
        assert!(view.briefing_surface.is_some());
    });
}

#[gpui::test]
fn escape_closes_the_surface_without_navigating_or_writing_input(cx: &mut TestAppContext) {
    let listing = surface_snapshot(&[("p0", "Mira", Status::Working, 4)]);
    let (view, cx) =
        cx.add_window_view(|window, cx| window_with(AgentEntry::Briefing, listing, window, cx));
    cx.simulate_resize(size(px(900.), px(600.)));
    cx.update(|window, _| window.activate_window());
    let (generation, snapshot) = view.read_with(cx, |view, _| {
        (
            view.endpoints[0].briefing_attachment().generation(),
            view.live.snapshot.clone(),
        )
    });
    open_surface(&view, "p0", cx);
    draw(cx);
    draw(cx);
    assert!(cx.debug_bounds("briefing-surface").is_some());

    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    draw(cx);

    assert!(
        cx.debug_bounds("briefing-surface").is_none(),
        "Escape returns to the terminal it covered"
    );
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.pending_navigation, None,
            "closing Briefing queues no focus request"
        );
        assert_eq!(
            view.endpoints[0].briefing_attachment().generation(),
            generation
        );
        assert!(Arc::ptr_eq(
            &view.live.snapshot.clone().unwrap(),
            &snapshot.clone().unwrap()
        ));
    });
}

#[gpui::test]
fn a_dialog_keeps_briefing_closed_and_a_blocked_terminal_states_why(cx: &mut TestAppContext) {
    let listing = surface_snapshot(&[("p0", "Mira", Status::Working, 4)]);
    let (view, cx) =
        cx.add_window_view(|window, cx| window_with(AgentEntry::Briefing, listing, window, cx));
    cx.simulate_resize(size(px(900.), px(600.)));
    cx.simulate_accessibility_activation();

    // A dialog owns the window's attention, so no Briefing surface opens under
    // it and no navigation is queued.
    view.update(cx, |view, cx| {
        view.menu.page = Some(crate::menu::Page::Keybinds);
        cx.notify();
    });
    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.visit_agent("local", "p0", window, cx));
    });
    view.read_with(cx, |view, _| {
        assert!(view.briefing_surface.is_none());
        assert_eq!(view.pending_navigation, None);
    });

    // An open surface keeps its rows when a dialog blocks Terminal, and states
    // that no terminal opened rather than vanishing silently.
    view.update(cx, |view, cx| {
        view.menu.page = None;
        cx.notify();
    });
    open_surface(&view, "p0", cx);
    draw(cx);
    draw(cx);
    view.update(cx, |view, cx| {
        view.menu.page = Some(crate::menu::Page::Keybinds);
        cx.notify();
    });
    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.open_briefing_terminal(window, cx));
    });
    view.read_with(cx, |view, _| {
        assert!(view.briefing_surface.is_some());
        assert_eq!(view.pending_navigation, None);
    });
    view.update(cx, |view, cx| {
        view.menu.page = None;
        cx.notify();
    });
    draw(cx);
    let tree = drawn_tree(cx);
    named(&tree, &fl!("briefing-open-blocked"));
}

/// How many unread changes this connection still holds for `pane`.
pub(super) fn unread(
    view: &Entity<SpaceportWindow>,
    cx: &mut VisualTestContext,
    pane: &str,
) -> usize {
    view.read_with(cx, |view, _| {
        let observed = view.endpoints[0]
            .briefing_observed_at_for_test()
            .expect("the fixture reading is in hand");
        view.endpoints[0]
            .briefing_status(true, pane, observed + DRAWN_AFTER_MS)
            .expect("the fixture reading names the pane once")
            .status()
            .unread()
    })
}

/// Click the control at `selector` and let the window process the click.
fn click(cx: &mut VisualTestContext, selector: &'static str, what: &str) {
    let bounds = drawn(cx, selector, what);
    cx.simulate_click(bounds.center(), Modifiers::default());
    cx.run_until_parked();
}

/// A window with two sessions both named Mira, the first chosen and its detail
/// drawn.
pub(super) fn open_two_mira_surface(
    cx: &mut TestAppContext,
) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    let listing = surface_snapshot(&[
        ("p0", "Mira", Status::Working, 4),
        ("p1", "Mira", Status::Blocked, 11),
    ]);
    let (view, cx) =
        cx.add_window_view(|window, cx| window_with(AgentEntry::Briefing, listing, window, cx));
    cx.simulate_resize(size(px(900.), px(600.)));
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    open_surface(&view, "p0", cx);
    draw(cx);
    draw(cx);
    (view, cx)
}

#[gpui::test]
fn the_chosen_rows_detail_shows_its_change_and_no_frame_marks_it(cx: &mut TestAppContext) {
    let (view, cx) = open_two_mira_surface(cx);

    assert!(
        cx.debug_bounds("briefing-detail").is_some(),
        "the chosen row's prepared detail is drawn beside the rows"
    );
    assert!(
        cx.debug_bounds("briefing-mark-reviewed").is_some(),
        "a displayed detail offers the explicit review"
    );
    let tree = drawn_tree(cx);
    assert_eq!(
        named(
            &tree,
            &fl!(
                "briefing-detail-label",
                name = "Mira",
                status = fl!("briefing-attention-working")
            )
        )["aria"]["role"],
        "Group",
        "the detail names the chosen session and what it asks now"
    );
    named(&tree, &fl!("briefing-detail-changes-label"));
    named(
        &tree,
        &fl!(
            "briefing-detail-change",
            status = fl!("sidebar-status-working"),
            reported = fl!("briefing-row-age", age = ago::text(DRAWN_AFTER_MS / 1_000))
        ),
    );
    assert!(cx.debug_bounds("briefing-detail-quiet").is_none());
    assert!(cx.debug_bounds("briefing-detail-no-record").is_none());
    assert_eq!(
        (unread(&view, cx, "p0"), unread(&view, cx, "p1")),
        (1, 1),
        "drawing the detail acknowledges display and marks nothing"
    );
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.pending_navigation, None,
            "choosing a row opens no terminal"
        );
    });
}

#[gpui::test]
fn review_moves_one_rows_marker_and_terminal_opens_its_exact_pane(cx: &mut TestAppContext) {
    let (view, cx) = open_two_mira_surface(cx);

    click(cx, "briefing-mark-reviewed", "the Mark reviewed control");
    draw(cx);
    draw(cx);
    assert_eq!(
        (unread(&view, cx, "p0"), unread(&view, cx, "p1")),
        (0, 1),
        "only the chosen row's marker moved"
    );
    assert!(
        cx.debug_bounds("briefing-detail-quiet").is_some(),
        "the detail states the interval it just marked reviewed"
    );
    let tree = drawn_tree(cx);
    named(&tree, &fl!("briefing-review-done", name = "Mira"));
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.pending_navigation, None,
            "marking reviewed opens no terminal"
        );
    });

    // Marking the same interval twice is harmless and says so.
    click(cx, "briefing-mark-reviewed", "the Mark reviewed control");
    draw(cx);
    let tree = drawn_tree(cx);
    named(&tree, &fl!("briefing-review-unchanged", name = "Mira"));
    assert_eq!(
        (unread(&view, cx, "p0"), unread(&view, cx, "p1")),
        (0, 1),
        "a second mark moves nothing"
    );

    // Choosing its same-named neighbour keeps both markers and draws that
    // row's own detail.
    click(cx, "briefing-roster-row-1", "the second row");
    draw(cx);
    draw(cx);
    assert_eq!(
        (unread(&view, cx, "p0"), unread(&view, cx, "p1")),
        (0, 1),
        "choosing another row moves no marker"
    );
    let tree = drawn_tree(cx);
    named(
        &tree,
        &fl!(
            "briefing-detail-label",
            name = "Mira",
            status = fl!("briefing-attention-waiting")
        ),
    );
    named(
        &tree,
        &fl!(
            "briefing-detail-change",
            status = fl!("sidebar-status-blocked"),
            reported = fl!("briefing-row-age", age = ago::text(DRAWN_AFTER_MS / 1_000))
        ),
    );
    assert!(
        cx.debug_bounds("briefing-surface-notice").is_none(),
        "a fresh choice clears the last notice"
    );

    // Terminal remains the one separate target: it opens the exact pane of the
    // chosen row through the existing navigation, not a preview.
    click(cx, "briefing-terminal", "the Terminal control");
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.pending_navigation,
            Some(NavigationTarget::Pane("p1".into())),
            "Terminal opens the selected row's exact pane"
        );
        assert!(
            view.briefing_surface.is_none(),
            "opening Terminal returns the body to the terminal"
        );
    });
    assert_eq!(
        (unread(&view, cx, "p0"), unread(&view, cx, "p1")),
        (0, 1),
        "opening Terminal moves no marker"
    );
}

#[gpui::test]
fn returning_to_the_terminal_and_reopening_keeps_each_rows_marker(cx: &mut TestAppContext) {
    let listing = surface_snapshot(&[
        ("p0", "Mira", Status::Working, 4),
        ("p1", "Sol", Status::Blocked, 11),
    ]);
    let (view, cx) =
        cx.add_window_view(|window, cx| window_with(AgentEntry::Briefing, listing, window, cx));
    cx.simulate_resize(size(px(900.), px(600.)));
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    open_surface(&view, "p0", cx);
    draw(cx);
    draw(cx);
    click(cx, "briefing-mark-reviewed", "the Mark reviewed control");
    draw(cx);
    assert_eq!(
        (unread(&view, cx, "p0"), unread(&view, cx, "p1")),
        (0, 1),
        "Mira's marker moved and Sol's did not"
    );

    // Returning to the terminal leaves both markers where they were.
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    draw(cx);
    assert!(cx.debug_bounds("briefing-surface").is_none());
    view.read_with(cx, |view, _| {
        assert_eq!(view.pending_navigation, None);
    });
    assert_eq!((unread(&view, cx, "p0"), unread(&view, cx, "p1")), (0, 1));

    // Reopening for Sol shows Sol's change and still moves nothing.
    open_surface(&view, "p1", cx);
    draw(cx);
    draw(cx);
    assert_eq!(
        (unread(&view, cx, "p0"), unread(&view, cx, "p1")),
        (0, 1),
        "returning and opening another row moves no marker"
    );
    let tree = drawn_tree(cx);
    named(
        &tree,
        &fl!(
            "briefing-detail-label",
            name = "Sol",
            status = fl!("briefing-attention-waiting")
        ),
    );
    named(
        &tree,
        &fl!(
            "briefing-detail-change",
            status = fl!("sidebar-status-blocked"),
            reported = fl!("briefing-row-age", age = ago::text(DRAWN_AFTER_MS / 1_000))
        ),
    );

    // Reopening Mira states the quiet interval its own marker left.
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    draw(cx);
    open_surface(&view, "p0", cx);
    draw(cx);
    draw(cx);
    assert_eq!((unread(&view, cx, "p0"), unread(&view, cx, "p1")), (0, 1));
    assert!(
        cx.debug_bounds("briefing-detail-quiet").is_some(),
        "Mira's detail stays reviewed across the return"
    );
    let tree = drawn_tree(cx);
    named(
        &tree,
        &fl!(
            "briefing-detail-label",
            name = "Mira",
            status = fl!("briefing-attention-working")
        ),
    );
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.pending_navigation, None,
            "returning and reopening queues no navigation"
        );
    });
}

#[gpui::test]
fn a_chosen_session_without_a_kept_record_states_its_gap(cx: &mut TestAppContext) {
    let panes: Vec<String> = (0..=MAX_SESSIONS)
        .map(|index| format!("w1:p{index}"))
        .collect();
    let entries: Vec<(&str, &str, Status, u64)> = panes
        .iter()
        .enumerate()
        .map(|(index, pane)| (pane.as_str(), "Mira", Status::Working, index as u64 + 1))
        .collect();
    let listing = surface_snapshot(&entries);
    let (view, cx) =
        cx.add_window_view(|window, cx| window_with(AgentEntry::Briefing, listing, window, cx));
    cx.simulate_resize(size(px(900.), px(600.)));
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    // The ceiling kept the newest sessions' records, so opening the first row
    // starts a record with no facts to show; the detail states that gap rather
    // than claiming nothing changed.
    open_surface(&view, "w1:p0", cx);
    draw(cx);
    draw(cx);

    assert!(cx.debug_bounds("briefing-detail").is_some());
    assert!(
        cx.debug_bounds("briefing-detail-no-record").is_some(),
        "a session with no kept history states the gap"
    );
    assert!(
        cx.debug_bounds("briefing-detail-changes").is_none(),
        "no change is invented for a record that kept nothing"
    );
    let tree = drawn_tree(cx);
    named(&tree, &fl!("briefing-detail-no-record"));
    assert_eq!(unread(&view, cx, "w1:p0"), 0);
    view.read_with(cx, |view, _| {
        assert_eq!(view.pending_navigation, None);
    });
}

#[gpui::test]
fn a_connection_start_hides_the_old_detail_and_a_fresh_choice_prepares_the_new_one(
    cx: &mut TestAppContext,
) {
    let listing = surface_snapshot(&[
        ("p0", "Mira", Status::Working, 4),
        ("p1", "Mira", Status::Blocked, 11),
    ]);
    let fresh = listing.clone();
    let (view, cx) =
        cx.add_window_view(|window, cx| window_with(AgentEntry::Briefing, listing, window, cx));
    cx.simulate_resize(size(px(900.), px(600.)));
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    open_surface(&view, "p0", cx);
    draw(cx);
    draw(cx);
    assert!(cx.debug_bounds("briefing-detail").is_some());

    // The endpoint counts another connection start and reads the same daemon
    // rows. The detail prepared in the connection left is no longer this
    // reading's answer.
    view.update(cx, |view, cx| {
        let endpoint = &mut view.endpoints[0];
        endpoint.live_mut().snapshot = Some(Arc::new(fresh));
        endpoint.generation += 1;
        endpoint.sync_live();
        cx.notify();
    });
    draw(cx);
    draw(cx);

    assert!(
        cx.debug_bounds("briefing-detail").is_none(),
        "the detail of the connection left is not drawn"
    );
    assert!(
        cx.debug_bounds("briefing-mark-reviewed").is_none(),
        "no mark control is offered for a detail that is not on display"
    );
    let tree = drawn_tree(cx);
    named(&tree, &fl!("briefing-detail-detached"));

    // A fresh row choice on the connection in hand prepares its own detail and
    // the explicit review marks only that.
    click(cx, "briefing-roster-row-0", "the first row");
    draw(cx);
    draw(cx);
    assert!(cx.debug_bounds("briefing-detail").is_some());
    assert!(cx.debug_bounds("briefing-mark-reviewed").is_some());
    assert!(cx.debug_bounds("briefing-surface-notice").is_none());
    click(cx, "briefing-mark-reviewed", "the Mark reviewed control");
    draw(cx);
    assert_eq!(unread(&view, cx, "p0"), 0);
}

#[gpui::test]
fn a_change_that_arrived_after_the_frame_stays_unread_after_marking(cx: &mut TestAppContext) {
    let listing = surface_snapshot(&[
        ("p0", "Mira", Status::Working, 4),
        ("p1", "Sol", Status::Blocked, 11),
    ]);
    let (view, cx) =
        cx.add_window_view(|window, cx| window_with(AgentEntry::Briefing, listing, window, cx));
    cx.simulate_resize(size(px(900.), px(600.)));
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    open_surface(&view, "p0", cx);
    draw(cx);
    draw(cx);
    assert!(
        cx.debug_bounds("briefing-mark-reviewed").is_some(),
        "the displayed detail offers the explicit review"
    );
    assert_eq!(unread(&view, cx, "p0"), 1);

    // The same connection publishes a newer reading that changes Mira after the
    // frame the person is reading was drawn, and before they act on it.
    let mut newer = surface_snapshot(&[
        ("p0", "Mira", Status::Blocked, 5),
        ("p1", "Sol", Status::Blocked, 11),
    ]);
    newer.revision = 8;
    view.update(cx, |view, _| {
        view.endpoints[0].live_mut().snapshot = Some(Arc::new(newer));
        view.endpoints[0].sync_live();
    });

    // The explicit mark reaches only the fact the displayed frame showed.
    view.update(cx, |view, cx| view.review_briefing_row(cx));
    draw(cx);
    draw(cx);
    assert_eq!(
        unread(&view, cx, "p0"),
        1,
        "the change that arrived after the frame stays unread"
    );
    assert_eq!(
        unread(&view, cx, "p1"),
        1,
        "and no other row's marker moved"
    );
    let tree = drawn_tree(cx);
    named(&tree, &fl!("briefing-review-done", name = "Mira"));
    named(
        &tree,
        &fl!(
            "briefing-detail-label",
            name = "Mira",
            status = fl!("briefing-attention-waiting")
        ),
    );
    assert!(
        cx.debug_bounds("briefing-detail-changes").is_some(),
        "the detail states the change the mark did not read"
    );
}

#[gpui::test]
fn a_marker_the_record_cannot_account_for_says_nothing_was_marked(cx: &mut TestAppContext) {
    let (view, cx) = open_two_mira_surface(cx);
    assert_eq!(unread(&view, cx, "p0"), 1);

    let mut dropped = surface_snapshot(&[("p1", "Mira", Status::Blocked, 11)]);
    dropped.revision = 8;
    let mut relisted = surface_snapshot(&[
        ("p0", "Mira", Status::Working, 4),
        ("p1", "Mira", Status::Blocked, 11),
    ]);
    relisted.revision = 9;
    view.update(cx, |view, _| {
        view.endpoints[0].live_mut().snapshot = Some(Arc::new(dropped));
        view.endpoints[0].sync_live();
        view.endpoints[0].live_mut().snapshot = Some(Arc::new(relisted));
        view.endpoints[0].sync_live();
    });

    // The record that issued the displayed marker was dropped and replaced, so
    // the marker is no place in the record now in hand: nothing is marked.
    view.update(cx, |view, cx| view.review_briefing_row(cx));
    draw(cx);
    draw(cx);

    let tree = drawn_tree(cx);
    named(&tree, &fl!("briefing-review-refused", name = "Mira"));
    assert_eq!(
        unread(&view, cx, "p0"),
        1,
        "the refused mark leaves the new record's fact unread"
    );
    assert_eq!(unread(&view, cx, "p1"), 1, "no other row's marker moved");
    assert!(
        cx.debug_bounds("briefing-detail-changes").is_some(),
        "the fresh record still shows its unread change"
    );
}
