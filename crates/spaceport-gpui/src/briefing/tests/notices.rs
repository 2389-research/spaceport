// ABOUTME: Drives the Briefing surface's review outcome and row-refusal notices.
// ABOUTME: Pins a mark after a kept gap, an undisplayed review and stale or replaced rows.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use super::surface::{draw, open_surface, surface_snapshot, unread, window_with};
use super::*;
use crate::{SpaceportWindow, endpoint::Endpoint};
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, px, size};
use spaceport_client::{
    ConnectTarget, briefing_history::MAX_EVENTS, protocol::AgentStatus as Status,
};
use spaceport_settings::AgentEntry;
use std::sync::Arc;

/// Feeds `snapshot` as the window endpoint's newest reading, the way its own
/// poll leaves the roster and records, with no daemon and no dial.
fn feed(
    view: &Entity<SpaceportWindow>,
    snapshot: &ClientShellSnapshot,
    cx: &mut VisualTestContext,
) {
    view.update(cx, |view, _| {
        view.endpoints[0].live_mut().snapshot = Some(Arc::new(snapshot.clone()));
        view.endpoints[0].sync_live();
    });
}

/// The window fixture's local device recreated under the same catalog id with
/// the same reading, as removing and adding the device again leaves it.
fn recreated_endpoint(snapshot: &ClientShellSnapshot) -> Endpoint {
    let mut endpoint = Endpoint::new(
        crate::endpoint::LOCAL.into(),
        "Local".into(),
        ConnectTarget::Socket("/unused-layout-test.sock".into()),
        true,
    );
    endpoint.never_connect();
    endpoint.live_mut().snapshot = Some(Arc::new(snapshot.clone()));
    endpoint.sync_live();
    endpoint
}

/// The drawn surface's notice line, which must be on screen beside the rows.
fn notice(cx: &mut VisualTestContext, what: &str) -> Value {
    assert!(
        cx.debug_bounds("briefing-surface-notice").is_some(),
        "the surface draws {what} beside its rows"
    );
    drawn_tree(cx)
}

#[gpui::test]
fn a_mark_over_an_interval_the_record_dropped_states_part_was_not_kept(cx: &mut TestAppContext) {
    let listing = surface_snapshot(&[("p0", "Mira", Status::Working, 4)]);
    let (view, cx) =
        cx.add_window_view(|window, cx| window_with(AgentEntry::Briefing, listing, window, cx));
    cx.simulate_resize(size(px(900.), px(600.)));
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();

    // One fact past the record's ceiling, so it drops the oldest and marks the
    // interval before the newest fact lost.
    for step in 1..=MAX_EVENTS as u64 {
        let mut newer = surface_snapshot(&[("p0", "Mira", Status::Working, 4 + step)]);
        newer.revision = 7 + step;
        feed(&view, &newer, cx);
    }

    open_surface(&view, "p0", cx);
    draw(cx);
    draw(cx);
    let reviewed = cx
        .debug_bounds("briefing-mark-reviewed")
        .expect("a displayed detail offers the explicit review");
    cx.simulate_click(reviewed.center(), Modifiers::default());
    cx.run_until_parked();
    draw(cx);
    draw(cx);

    let tree = notice(cx, "the gap the mark covered");
    named(&tree, &fl!("briefing-review-after-gap", name = "Mira"));
    assert_eq!(
        unread(&view, cx, "p0"),
        0,
        "the gap did not stop the mark from reading what was shown"
    );
}

#[gpui::test]
fn a_review_after_the_display_was_forgotten_states_nothing_is_on_display(cx: &mut TestAppContext) {
    let listing = surface_snapshot(&[("p0", "Mira", Status::Working, 4)]);
    let (view, cx) =
        cx.add_window_view(|window, cx| window_with(AgentEntry::Briefing, listing, window, cx));
    cx.simulate_resize(size(px(900.), px(600.)));
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    open_surface(&view, "p0", cx);
    draw(cx);
    draw(cx);

    // A reading that no longer names the chosen session ends its display: the
    // detail of the reading before is forgotten rather than shown beside rows
    // that no longer hold its row.
    let mut dropped = surface_snapshot(&[("p1", "Sol", Status::Blocked, 11)]);
    dropped.revision = 8;
    feed(&view, &dropped, cx);
    draw(cx);
    draw(cx);
    assert!(
        cx.debug_bounds("briefing-detail").is_none()
            && cx.debug_bounds("briefing-mark-reviewed").is_none(),
        "the reading that dropped the session draws no detail or mark control"
    );

    // The session returns in a newer reading, so a review may be asked again
    // before any frame has displayed the new detail.
    let mut listed = surface_snapshot(&[("p0", "Mira", Status::Blocked, 5)]);
    listed.revision = 9;
    feed(&view, &listed, cx);
    // No frame has displayed the returned session's detail yet, so the review
    // is asked straight through the handler the Mark reviewed control calls.
    view.update(cx, |view, cx| view.review_briefing_row(cx));
    draw(cx);
    draw(cx);

    let tree = notice(cx, "the review with no displayed detail");
    named(&tree, &fl!("briefing-review-undisplayed"));
    assert_eq!(
        unread(&view, cx, "p0"),
        1,
        "a review with no displayed detail marks nothing"
    );
}

#[gpui::test]
fn a_review_after_a_connection_start_states_the_detail_is_not_shown(cx: &mut TestAppContext) {
    let listing = surface_snapshot(&[("p0", "Mira", Status::Working, 4)]);
    let (view, cx) = cx.add_window_view(|window, cx| {
        window_with(AgentEntry::Briefing, listing.clone(), window, cx)
    });
    cx.simulate_resize(size(px(900.), px(600.)));
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    open_surface(&view, "p0", cx);
    draw(cx);
    draw(cx);
    assert_eq!(unread(&view, cx, "p0"), 1);

    // The endpoint counts another connection start and reads the same daemon
    // rows. A review asked before the next frame redraws its detail refuses,
    // and the surface states the detail's own removal rather than a separate
    // review wording.
    view.update(cx, |view, _| {
        view.endpoints[0].live_mut().snapshot = Some(Arc::new(listing));
        view.endpoints[0].generation += 1;
        view.endpoints[0].sync_live();
    });
    view.update(cx, |view, cx| view.review_briefing_row(cx));
    draw(cx);
    draw(cx);

    let tree = notice(cx, "the review refused on a changed connection");
    named(&tree, &fl!("briefing-detail-detached"));
    assert_eq!(
        unread(&view, cx, "p0"),
        1,
        "a review on a changed connection marks nothing"
    );
}

#[gpui::test]
fn a_review_after_a_recreated_device_states_the_detail_is_not_shown(cx: &mut TestAppContext) {
    let listing = surface_snapshot(&[("p0", "Mira", Status::Working, 4)]);
    let (view, cx) = cx.add_window_view(|window, cx| {
        window_with(AgentEntry::Briefing, listing.clone(), window, cx)
    });
    cx.simulate_resize(size(px(900.), px(600.)));
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    open_surface(&view, "p0", cx);
    draw(cx);
    draw(cx);
    assert_eq!(unread(&view, cx, "p0"), 1);

    // The device is removed and added again under the same catalog id, reading
    // the attachment and rows this frame drew. A review asked before the next
    // frame redraws its detail refuses, and the surface states the detail's own
    // removal rather than a separate review wording.
    let recreated = recreated_endpoint(&listing);
    view.update(cx, |view, cx| {
        view.endpoints[0] = recreated;
        cx.notify();
    });
    view.update(cx, |view, cx| view.review_briefing_row(cx));
    draw(cx);
    draw(cx);

    let tree = notice(cx, "the review refused on a replaced device");
    named(&tree, &fl!("briefing-detail-elsewhere"));
    assert_eq!(
        unread(&view, cx, "p0"),
        1,
        "a review on a replaced device marks nothing"
    );
}

#[gpui::test]
fn a_recreated_device_states_the_old_detail_is_not_shown(cx: &mut TestAppContext) {
    let listing = surface_snapshot(&[("p0", "Mira", Status::Working, 4)]);
    let (view, cx) = cx.add_window_view(|window, cx| {
        window_with(AgentEntry::Briefing, listing.clone(), window, cx)
    });
    cx.simulate_resize(size(px(900.), px(600.)));
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    open_surface(&view, "p0", cx);
    draw(cx);
    draw(cx);
    assert!(
        cx.debug_bounds("briefing-detail").is_some(),
        "the fixture device draws the chosen row's detail"
    );

    // The device is removed and added again under the same catalog id: another
    // instance reading the very attachment and rows this frame drew.
    let recreated = recreated_endpoint(&listing);
    let drawn = view.read_with(cx, |view, _| {
        view.endpoints[0].briefing_attachment().clone()
    });
    assert_eq!(
        recreated.briefing_attachment(),
        &drawn,
        "the recreated device reads the attachment the frame drew"
    );
    view.update(cx, |view, cx| {
        view.endpoints[0] = recreated;
        cx.notify();
    });
    draw(cx);
    draw(cx);

    assert!(
        cx.debug_bounds("briefing-detail").is_none(),
        "the replaced device draws no detail of the visit another instance opened"
    );
    let tree = notice(cx, "the replaced device's hidden detail");
    named(&tree, &fl!("briefing-detail-elsewhere"));
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.pending_navigation, None,
            "the hidden detail queues no navigation"
        );
    });
}

/// Puts the keyboard on the surface's first row without choosing it.
fn focus_first_row(cx: &mut VisualTestContext) {
    // The header offers only the close control while no row is chosen, so two
    // tabs move from the surface body to the close control and then the row.
    for _ in 0..2 {
        cx.simulate_keystrokes("tab");
        cx.run_until_parked();
    }
    draw(cx);
    assert!(
        cx.debug_bounds("briefing-roster-row-0").is_some(),
        "the reading draws its row for the keyboard"
    );
}

#[gpui::test]
fn a_row_used_after_another_connection_start_states_the_choice_is_stale(cx: &mut TestAppContext) {
    let listing = surface_snapshot(&[("p0", "Mira", Status::Working, 4)]);
    let (view, cx) = cx.add_window_view(|window, cx| {
        window_with(AgentEntry::Briefing, listing.clone(), window, cx)
    });
    cx.simulate_resize(size(px(900.), px(600.)));
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    // Open the surface with no row chosen, so the keyboard is on a row drawn
    // before the endpoint counts another connection start.
    open_surface(&view, "p-missing", cx);
    draw(cx);
    focus_first_row(cx);

    view.update(cx, |view, _| {
        view.endpoints[0].live_mut().snapshot = Some(Arc::new(listing.clone()));
        view.endpoints[0].generation += 1;
        view.endpoints[0].sync_live();
    });
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    draw(cx);
    draw(cx);

    let tree = notice(cx, "the stale row's refusal");
    named(&tree, &fl!("briefing-choice-stale"));
    assert!(
        cx.debug_bounds("briefing-detail").is_none(),
        "a stale row opens no detail"
    );
    view.read_with(cx, |view, _| {
        assert_eq!(view.pending_navigation, None);
    });
}

#[gpui::test]
fn a_row_used_on_a_recreated_device_states_the_device_was_replaced(cx: &mut TestAppContext) {
    let listing = surface_snapshot(&[("p0", "Mira", Status::Working, 4)]);
    let (view, cx) = cx.add_window_view(|window, cx| {
        window_with(AgentEntry::Briefing, listing.clone(), window, cx)
    });
    cx.simulate_resize(size(px(900.), px(600.)));
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    open_surface(&view, "p-missing", cx);
    draw(cx);
    focus_first_row(cx);

    // The device is removed and added again under the same id before the key
    // reaches the row the old instance drew.
    let recreated = recreated_endpoint(&listing);
    view.update(cx, |view, _| {
        view.endpoints[0] = recreated;
    });
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    draw(cx);
    draw(cx);

    let tree = notice(cx, "the replaced device's row refusal");
    named(&tree, &fl!("briefing-choice-elsewhere"));
    assert!(
        cx.debug_bounds("briefing-detail").is_none(),
        "a row of the replaced device opens no detail"
    );
    view.read_with(cx, |view, _| {
        assert_eq!(view.pending_navigation, None);
    });
}
