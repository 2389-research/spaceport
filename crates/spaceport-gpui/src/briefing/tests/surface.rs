// ABOUTME: Drives the Briefing roster surface in a real Spaceport window.
// ABOUTME: Pins stable-key selection, ages, each stated case and the Terminal target.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use super::*;
use crate::{
    NavigationTarget, SpaceportWindow,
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
const DRAWN_AFTER_MS: u64 = 90_000;

/// One snapshot listing `agents` in the daemon's order: a pane, the caller's
/// name for the session, the status it reported and its own sequence. Each
/// pane is held in the fixture's workspace and tab, so the verified open checks
/// the place the way a live snapshot does.
fn surface_snapshot(agents: &[(&str, &str, Status, u64)]) -> ClientShellSnapshot {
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
fn window_with(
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
fn open_surface(view: &Entity<SpaceportWindow>, pane: &str, cx: &mut VisualTestContext) {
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
fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
}

/// The bounds of a drawn element, or a panic naming what was expected.
fn drawn(cx: &mut VisualTestContext, selector: &'static str, what: &str) -> Bounds<Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("{what} is drawn"))
}

/// Whether the accessibility tree marks the node `label` as selected.
fn selected(tree: &Value, label: &str) -> bool {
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
    named(&tree, &fl!("briefing-retained"));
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
