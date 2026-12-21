// ABOUTME: Drives the Briefing return path in a real Spaceport window.
// ABOUTME: Pins same-named round trips, the reading position and withheld generations.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use super::surface::{
    DRAWN_AFTER_MS, draw as draw_surface, open_surface, open_two_mira_surface, selected,
    surface_snapshot, unread, window_with,
};
use super::*;
use crate::{NavigationTarget, SpaceportWindow, briefing::selection::Key};
use gpui::{
    Entity, Modifiers, Pixels, ScrollHandle, TestAppContext, VisualTestContext, point, px, size,
};
use spaceport_client::protocol::AgentStatus as Status;
use spaceport_settings::AgentEntry;
use std::sync::Arc;

/// A roster of two sessions both named Mira, then `extra` further agents, so
/// the list is taller than the window and its reading position can scroll.
fn long_listing(extra: usize) -> ClientShellSnapshot {
    let panes: Vec<String> = (0..2 + extra).map(|index| format!("p{index}")).collect();
    let entries: Vec<(&str, Status, u64)> = panes
        .iter()
        .enumerate()
        .map(|(index, pane)| {
            let status = match index {
                0 => Status::Working,
                1 => Status::Blocked,
                _ => Status::Idle,
            };
            (pane.as_str(), status, index as u64 + 1)
        })
        .collect();
    let names: Vec<String> = (0..2 + extra)
        .map(|index| match index {
            0 | 1 => "Mira".to_owned(),
            other => format!("Agent {other}"),
        })
        .collect();
    let listing: Vec<(&str, &str, Status, u64)> = entries
        .iter()
        .zip(names.iter())
        .map(|(&(pane, status, sequence), name)| (pane, name.as_str(), status, sequence))
        .collect();
    surface_snapshot(&listing)
}

/// The same roster one place up: its first session left the list while the
/// person was in the terminal.
fn moved_listing(extra: usize) -> ClientShellSnapshot {
    let panes: Vec<String> = (1..2 + extra).map(|index| format!("p{index}")).collect();
    let names: Vec<String> = panes
        .iter()
        .map(|pane| {
            if pane == "p1" {
                "Mira".to_owned()
            } else {
                format!("Agent {}", &pane[1..])
            }
        })
        .collect();
    let entries: Vec<(&str, &str, Status, u64)> = panes
        .iter()
        .zip(names.iter())
        .enumerate()
        .map(|(index, (pane, name))| {
            let status = if pane == "p1" {
                Status::Blocked
            } else {
                Status::Idle
            };
            (pane.as_str(), name.as_str(), status, index as u64 + 1)
        })
        .collect();
    let mut snapshot = surface_snapshot(&entries);
    snapshot.revision = 8;
    snapshot
}

/// Click the drawn control at `selector` and let the window process the click.
fn click(cx: &mut VisualTestContext, selector: &'static str, what: &str) {
    let bounds = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("{what} is drawn"));
    cx.simulate_click(bounds.center(), Modifiers::default());
    cx.run_until_parked();
}

/// The open surface's scroll position.
fn scroll(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> ScrollHandle {
    view.read_with(cx, |view, _| {
        view.briefing_surface
            .as_ref()
            .expect("the Briefing surface is open")
            .scroll_for_test()
    })
}

/// The row the viewport top was in and the whole pixels past its start, as the
/// surface's last laid-out frame reports them; `None` while the top is above
/// the first row or inside the detail.
fn reading_row(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> Option<(Key, u32)> {
    view.read_with(cx, |view, _| {
        let surface = view.briefing_surface.as_ref()?;
        let top = surface.scroll_for_test().bounds().top();
        let (rows, detail) = surface.drawn_for_test();
        if detail.is_some_and(|detail| top >= detail.top()) {
            return None;
        }
        let (key, bounds) = rows.iter().rev().find(|(_, bounds)| bounds.top() <= top)?;
        Some((
            key.clone(),
            f32::from(top - bounds.top()).max(0.).round() as u32,
        ))
    })
}

/// The whole pixels the viewport top was past the detail's start, when the last
/// frame drew a detail and the top is inside it.
fn detail_reading(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> Option<u32> {
    view.read_with(cx, |view, _| {
        let surface = view.briefing_surface.as_ref()?;
        let top = surface.scroll_for_test().bounds().top();
        let (_, detail) = surface.drawn_for_test();
        let detail = detail?;
        (top >= detail.top()).then(|| f32::from(top - detail.top()).max(0.).round() as u32)
    })
}

/// Whether two scroll offsets are the same place, within a sub-pixel rounding.
fn near(actual: Pixels, expected: Pixels) -> bool {
    (actual - expected).abs() < px(0.75)
}

#[gpui::test]
fn each_same_named_session_round_trips_to_its_own_row_detail_and_pane(cx: &mut TestAppContext) {
    let (view, cx) = open_two_mira_surface(cx);
    let working = spoken("Mira", &fl!("briefing-attention-working"), DRAWN_AFTER_MS);
    let waiting = spoken("Mira", &fl!("briefing-attention-waiting"), DRAWN_AFTER_MS);
    let (generation, snapshot, endpoints) = view.read_with(cx, |view, _| {
        (
            view.endpoints[0].briefing_attachment().generation(),
            view.live.snapshot.clone(),
            view.endpoints.len(),
        )
    });
    let tree = drawn_tree(cx);
    assert!(selected(&tree, &working), "the first Mira is chosen");

    // Leaving for the first Mira's terminal and returning to Briefing puts the
    // same visit back: the first Mira row, its detail and its own pane.
    click(cx, "briefing-terminal", "the Terminal control");
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.pending_navigation,
            Some(NavigationTarget::Pane("p0".into())),
            "Terminal opens the chosen row's exact pane"
        );
        assert!(
            view.briefing_surface.is_none(),
            "the surface is dropped for the terminal"
        );
        assert_eq!(view.pending_input.len(), 0, "no input is written or queued");
    });
    open_surface(&view, "p0", cx);
    draw_surface(cx);
    draw_surface(cx);
    let tree = drawn_tree(cx);
    assert!(selected(&tree, &working), "the first Mira comes back");
    assert!(
        !selected(&tree, &waiting),
        "its same-named neighbour is not chosen"
    );
    named(
        &tree,
        &fl!(
            "briefing-detail-label",
            name = "Mira",
            status = fl!("briefing-attention-working")
        ),
    );

    // The second Mira round-trips to its own row, detail and pane.
    click(cx, "briefing-roster-row-1", "the second row");
    draw_surface(cx);
    draw_surface(cx);
    click(cx, "briefing-terminal", "the Terminal control");
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.pending_navigation,
            Some(NavigationTarget::Pane("p1".into()))
        );
    });
    open_surface(&view, "p1", cx);
    draw_surface(cx);
    draw_surface(cx);
    let tree = drawn_tree(cx);
    assert!(selected(&tree, &waiting), "the second Mira comes back");
    assert!(!selected(&tree, &working));
    named(
        &tree,
        &fl!(
            "briefing-detail-label",
            name = "Mira",
            status = fl!("briefing-attention-waiting")
        ),
    );
    click(cx, "briefing-terminal", "the Terminal control");
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.pending_navigation,
            Some(NavigationTarget::Pane("p1".into())),
            "the returned visit's own pane is what Terminal opens"
        );
        assert_eq!(
            view.endpoints.len(),
            endpoints,
            "no second connection is made"
        );
        assert_eq!(
            view.endpoints[0].briefing_attachment().generation(),
            generation
        );
        assert!(Arc::ptr_eq(
            &view.live.snapshot.clone().expect("the reading"),
            &snapshot.clone().expect("the reading")
        ));
        assert_eq!(
            view.pending_input.len(),
            0,
            "no input is written or replayed"
        );
    });
    assert_eq!(
        (unread(&view, cx, "p0"), unread(&view, cx, "p1")),
        (1, 1),
        "the return moves no review marker"
    );
}

#[gpui::test]
fn a_return_through_the_same_named_neighbour_restores_the_visit_left_and_spends_it(
    cx: &mut TestAppContext,
) {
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
    draw_surface(cx);
    draw_surface(cx);
    let working = spoken("Mira", &fl!("briefing-attention-working"), DRAWN_AFTER_MS);
    let waiting = spoken("Mira", &fl!("briefing-attention-waiting"), DRAWN_AFTER_MS);

    // Choose the second Mira and leave for its terminal.
    click(cx, "briefing-roster-row-1", "the second row");
    draw_surface(cx);
    draw_surface(cx);
    click(cx, "briefing-terminal", "the Terminal control");
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.pending_navigation,
            Some(NavigationTarget::Pane("p1".into()))
        );
    });
    // The headless fixture leaves the navigation pending; the return must not
    // queue another one.
    view.update(cx, |view, _| view.pending_navigation = None);

    // Returning through the first Mira's sidebar row — a same-named neighbour —
    // puts the visit that was left back by its stable key: the second Mira.
    open_surface(&view, "p0", cx);
    draw_surface(cx);
    draw_surface(cx);
    let tree = drawn_tree(cx);
    assert!(
        selected(&tree, &waiting),
        "the visit's own session comes back, not the clicked neighbour"
    );
    assert!(!selected(&tree, &working), "the clicked row is not chosen");
    named(
        &tree,
        &fl!(
            "briefing-detail-label",
            name = "Mira",
            status = fl!("briefing-attention-waiting")
        ),
    );
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.pending_navigation, None,
            "a return queues no navigation"
        );
        assert_eq!(view.pending_input.len(), 0, "a return writes no input");
    });

    // The record is spent: the next open is the clicked row's fresh visit.
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    draw_surface(cx);
    open_surface(&view, "p0", cx);
    draw_surface(cx);
    draw_surface(cx);
    let tree = drawn_tree(cx);
    assert!(
        selected(&tree, &working),
        "a second return seeds the clicked row"
    );
    assert!(!selected(&tree, &waiting));
    named(
        &tree,
        &fl!(
            "briefing-detail-label",
            name = "Mira",
            status = fl!("briefing-attention-working")
        ),
    );
}

#[gpui::test]
fn a_terminal_trip_keeps_the_list_reading_position(cx: &mut TestAppContext) {
    let listing = long_listing(22);
    let (view, cx) =
        cx.add_window_view(|window, cx| window_with(AgentEntry::Briefing, listing, window, cx));
    cx.simulate_resize(size(px(900.), px(600.)));
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    open_surface(&view, "p0", cx);
    draw_surface(cx);
    draw_surface(cx);

    // Choose the second Mira, then scroll the roster well down the list.
    click(cx, "briefing-roster-row-1", "the second row");
    draw_surface(cx);
    draw_surface(cx);
    let handle = scroll(&view, cx);
    handle.set_offset(point(px(0.), px(-150.)));
    draw_surface(cx);
    draw_surface(cx);
    let before = handle.offset();
    assert!(
        before.y <= px(-30.),
        "the roster scrolled, not clamped to the top: {}",
        before.y
    );
    let anchor = reading_row(&view, cx);
    assert!(anchor.is_some(), "the viewport top is in a roster row");

    click(cx, "briefing-terminal", "the Terminal control");
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.pending_navigation,
            Some(NavigationTarget::Pane("p1".into()))
        );
    });
    // The headless fixture leaves the navigation pending; the return must not
    // queue another one.
    view.update(cx, |view, _| view.pending_navigation = None);

    // The return puts the same row back at the same place in the scroll.
    open_surface(&view, "p1", cx);
    draw_surface(cx);
    draw_surface(cx);
    let after = scroll(&view, cx).offset();
    assert!(
        near(after.y, before.y),
        "the reading position came back: {} vs {}",
        after.y,
        before.y
    );
    assert_eq!(
        reading_row(&view, cx),
        anchor,
        "the same row is at the viewport top"
    );
    let tree = drawn_tree(cx);
    assert!(selected(
        &tree,
        &spoken("Mira", &fl!("briefing-attention-waiting"), DRAWN_AFTER_MS)
    ));
    named(
        &tree,
        &fl!(
            "briefing-detail-label",
            name = "Mira",
            status = fl!("briefing-attention-waiting")
        ),
    );
    view.read_with(cx, |view, _| {
        assert_eq!(view.pending_navigation, None);
        assert_eq!(view.pending_input.len(), 0);
    });
    assert_eq!(
        (unread(&view, cx, "p0"), unread(&view, cx, "p1")),
        (1, 1),
        "the return moves no review marker"
    );
}

#[gpui::test]
fn a_return_anchors_the_reading_position_to_the_same_row_when_the_list_moves(
    cx: &mut TestAppContext,
) {
    let listing = long_listing(22);
    let (view, cx) =
        cx.add_window_view(|window, cx| window_with(AgentEntry::Briefing, listing, window, cx));
    cx.simulate_resize(size(px(900.), px(600.)));
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    open_surface(&view, "p0", cx);
    draw_surface(cx);
    draw_surface(cx);
    click(cx, "briefing-roster-row-1", "the second row");
    draw_surface(cx);
    draw_surface(cx);
    let handle = scroll(&view, cx);
    handle.set_offset(point(px(0.), px(-150.)));
    draw_surface(cx);
    draw_surface(cx);
    let before = handle.offset();
    let anchor = reading_row(&view, cx).expect("the viewport top is in a row");

    click(cx, "briefing-terminal", "the Terminal control");
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.pending_navigation,
            Some(NavigationTarget::Pane("p1".into()))
        );
    });

    // While the person is in the terminal, the daemon lists a shorter roster:
    // the first session left the list, so the same row is now one place up.
    let moved = moved_listing(22);
    view.update(cx, |view, _| {
        view.endpoints[0]
            .read_snapshot_for_test(moved.clone())
            .expect("the moved reading");
        view.live.snapshot = Some(Arc::new(moved));
    });
    open_surface(&view, "p1", cx);
    draw_surface(cx);
    draw_surface(cx);
    let after = scroll(&view, cx).offset();
    assert!(
        after.y > before.y,
        "the reading position followed its row up the list: {} vs {}",
        after.y,
        before.y
    );
    assert_eq!(
        reading_row(&view, cx),
        Some(anchor),
        "the same row is still at the same place under the viewport top"
    );
    let tree = drawn_tree(cx);
    assert!(selected(
        &tree,
        &spoken("Mira", &fl!("briefing-attention-waiting"), DRAWN_AFTER_MS)
    ));
    named(
        &tree,
        &fl!(
            "briefing-detail-label",
            name = "Mira",
            status = fl!("briefing-attention-waiting")
        ),
    );
}

#[gpui::test]
fn a_changed_connection_generation_restores_no_part_of_the_visit(cx: &mut TestAppContext) {
    let listing = long_listing(22);
    let (view, cx) =
        cx.add_window_view(|window, cx| window_with(AgentEntry::Briefing, listing, window, cx));
    cx.simulate_resize(size(px(900.), px(600.)));
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    open_surface(&view, "p0", cx);
    draw_surface(cx);
    draw_surface(cx);
    click(cx, "briefing-roster-row-1", "the second row");
    draw_surface(cx);
    draw_surface(cx);
    let handle = scroll(&view, cx);
    handle.set_offset(point(px(0.), px(-150.)));
    draw_surface(cx);
    draw_surface(cx);
    assert!(handle.offset().y <= px(-30.));
    click(cx, "briefing-terminal", "the Terminal control");
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.pending_navigation,
            Some(NavigationTarget::Pane("p1".into()))
        );
    });
    // The headless fixture leaves the navigation pending; the return must not
    // queue another one.
    view.update(cx, |view, _| view.pending_navigation = None);

    // The endpoint counts another connection start with the same daemon rows.
    let fresh = long_listing(22);
    view.update(cx, |view, cx| {
        let endpoint = &mut view.endpoints[0];
        endpoint.live_mut().snapshot = Some(Arc::new(fresh));
        endpoint.generation += 1;
        endpoint.sync_live();
        cx.notify();
    });

    // Returning through the first Mira's row: nothing of the visit left in the
    // old generation comes back, so the clicked row seeds a fresh visit at the
    // top of the list.
    open_surface(&view, "p0", cx);
    draw_surface(cx);
    draw_surface(cx);
    let tree = drawn_tree(cx);
    let working = spoken("Mira", &fl!("briefing-attention-working"), DRAWN_AFTER_MS);
    let waiting = spoken("Mira", &fl!("briefing-attention-waiting"), DRAWN_AFTER_MS);
    assert!(
        selected(&tree, &working),
        "the clicked row seeds a fresh visit"
    );
    assert!(
        !selected(&tree, &waiting),
        "no selection of the old generation comes back"
    );
    named(
        &tree,
        &fl!(
            "briefing-detail-label",
            name = "Mira",
            status = fl!("briefing-attention-working")
        ),
    );
    assert_eq!(
        scroll(&view, cx).offset().y,
        px(0.),
        "no reading position of the old generation comes back"
    );
    view.read_with(cx, |view, _| {
        assert_eq!(view.pending_navigation, None);
        assert_eq!(
            view.pending_input.len(),
            0,
            "no input is written or replayed"
        );
    });
    assert_eq!(
        (unread(&view, cx, "p0"), unread(&view, cx, "p1")),
        (1, 1),
        "the return moves no review marker"
    );
}

#[gpui::test]
fn a_restarted_daemon_lists_new_sessions_so_the_old_visit_is_withheld(cx: &mut TestAppContext) {
    let listing = long_listing(22);
    let (view, cx) =
        cx.add_window_view(|window, cx| window_with(AgentEntry::Briefing, listing, window, cx));
    cx.simulate_resize(size(px(900.), px(600.)));
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    open_surface(&view, "p0", cx);
    draw_surface(cx);
    draw_surface(cx);
    click(cx, "briefing-roster-row-1", "the second row");
    draw_surface(cx);
    draw_surface(cx);
    let handle = scroll(&view, cx);
    handle.set_offset(point(px(0.), px(-150.)));
    draw_surface(cx);
    draw_surface(cx);
    assert!(handle.offset().y <= px(-30.));
    click(cx, "briefing-terminal", "the Terminal control");
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.pending_navigation,
            Some(NavigationTarget::Pane("p1".into()))
        );
    });
    // The headless fixture leaves the navigation pending; the return must not
    // queue another one.
    view.update(cx, |view, _| view.pending_navigation = None);

    // Another daemon boot lists the same pane ids as fresh sessions, this time
    // reporting the second Mira idle rather than waiting.
    let mut after = long_listing(22);
    after.boot_id = "boot-v2".into();
    after.revision = 1;
    after.agents[1].agent_status = Status::Idle;
    view.update(cx, |view, cx| {
        let observed = view.endpoints[0]
            .read_snapshot_for_test(after.clone())
            .expect("the restarted daemon's reading");
        view.set_briefing_clock_for_test(observed + DRAWN_AFTER_MS);
        view.live.snapshot = Some(Arc::new(after));
        cx.notify();
    });
    // Returning through the second Mira's row: the old session key belongs to
    // another boot, so the clicked row is the fresh visit, with the new
    // reading's own detail and no position or draft of the old boot.
    open_surface(&view, "p1", cx);
    draw_surface(cx);
    draw_surface(cx);
    let tree = drawn_tree(cx);
    assert!(
        selected(
            &tree,
            &spoken("Mira", &fl!("briefing-attention-idle"), DRAWN_AFTER_MS)
        ),
        "the restarted daemon's session is what the reading names"
    );
    named(
        &tree,
        &fl!(
            "briefing-detail-label",
            name = "Mira",
            status = fl!("briefing-attention-idle")
        ),
    );
    assert!(
        cx.debug_bounds("briefing-detail-changes").is_some(),
        "the fresh record's own change is shown, not the old boot's detail"
    );
    assert_eq!(
        scroll(&view, cx).offset().y,
        px(0.),
        "no reading position of the old boot comes back"
    );
    view.read_with(cx, |view, _| {
        assert_eq!(view.pending_navigation, None);
        assert_eq!(
            view.pending_input.len(),
            0,
            "no input is written or replayed"
        );
    });
}

#[gpui::test]
fn a_terminal_trip_keeps_the_detail_reading_position(cx: &mut TestAppContext) {
    // A long history makes the chosen row's detail taller than the window, so
    // the reading position can sit inside the detail rather than the rows.
    let (view, cx) = cx.add_window_view(|window, cx| {
        let listing = surface_snapshot(&[("p0", "Mira", Status::Working, 1)]);
        let mut view = window_with(AgentEntry::Briefing, listing, window, cx);
        for step in 0..16u64 {
            let status = if step % 2 == 0 {
                Status::Blocked
            } else {
                Status::Working
            };
            let mut reading = surface_snapshot(&[("p0", "Mira", status, step + 2)]);
            reading.revision = 8 + step;
            let _ = view.endpoints[0].read_snapshot_for_test(reading);
        }
        view
    });
    cx.simulate_resize(size(px(900.), px(300.)));
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    open_surface(&view, "p0", cx);
    draw_surface(cx);
    draw_surface(cx);

    // Scroll to the end of the column, which is inside the detail.
    let handle = scroll(&view, cx);
    handle.set_offset(point(px(0.), px(-100_000.)));
    draw_surface(cx);
    draw_surface(cx);
    let before = handle.offset();
    let in_detail = detail_reading(&view, cx).expect("the viewport top is inside the detail");
    assert!(
        in_detail > 0,
        "the reading position is inside the detail, not at its start: {in_detail}"
    );

    click(cx, "briefing-terminal", "the Terminal control");
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.pending_navigation,
            Some(NavigationTarget::Pane("p0".into()))
        );
    });
    view.update(cx, |view, _| view.pending_navigation = None);

    open_surface(&view, "p0", cx);
    draw_surface(cx);
    draw_surface(cx);
    let after = scroll(&view, cx).offset();
    assert!(
        near(after.y, before.y),
        "the detail reading position came back: {} vs {}",
        after.y,
        before.y
    );
    assert_eq!(
        detail_reading(&view, cx),
        Some(in_detail),
        "the viewport top sits the same distance into the detail"
    );
    view.read_with(cx, |view, _| {
        assert_eq!(view.pending_navigation, None);
        assert_eq!(view.pending_input.len(), 0);
    });
}
