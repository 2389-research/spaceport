//! Agents whose Overview row the user settled or snoozed leave the badge
//! while that hold lasts, as they leave the rows to look at.

use super::*;
use crate::overview::Key;
use std::time::Duration;

/// The key the Overview gives `state`'s agent `index` on `endpoint`.
fn key_of(endpoint: &Endpoint, state: &ClientShellSnapshot, index: usize) -> Key {
    crate::overview::agent_key(&endpoint.id, state, &state.agents[index])
}

/// Agent p0 done and p1 blocked: two rows needing the user.
fn needing() -> ClientShellSnapshot {
    let mut state = snapshot(2);
    state.agents[0].agent_status = AgentStatus::Done;
    state.agents[1].agent_status = AgentStatus::Blocked;
    state
}

#[gpui::test]
fn a_settled_or_snoozed_row_leaves_the_badge_until_its_hold_ends(cx: &mut gpui::TestAppContext) {
    let id = cx.add_window(fixture_window).window_id();
    let state = Arc::new(needing());
    let wakes = NOW + Duration::from_secs(60);
    let mut marks = Marks::default();
    let mut badge = Badge::default();
    let update = |badge: &mut Badge, marks: &Marks, at: SystemTime| {
        let changed = badge.windows.entry(id).or_default().update(
            std::iter::once((None, &state, local())),
            None,
            Some(marks),
            at,
        );
        badge.publish();
        changed
    };
    assert!(update(&mut badge, &marks, NOW));
    assert_eq!(badge.published, Some(2), "nothing held yet");

    let done = key_of(local(), &state, 0);
    assert!(marks.settle(&done, State::Done));
    assert!(update(&mut badge, &marks, NOW), "a new mark is a change");
    assert_eq!(badge.published, Some(1), "the settled row is aside");

    let blocked = key_of(local(), &state, 1);
    assert!(marks.snooze(&blocked, State::Blocked, wakes));
    assert!(update(&mut badge, &marks, NOW));
    assert_eq!(badge.published, Some(0), "the snoozed row is aside");

    // The Overview's tick ends a snooze whose time came, and the badge
    // follows the marks' revision rather than a clock of its own.
    assert!(marks.wake([(&blocked, State::Blocked)], wakes));
    assert!(
        update(&mut badge, &marks, wakes),
        "the woken row counts again though no snapshot changed"
    );
    assert_eq!(badge.published, Some(1));
    assert!(!update(&mut badge, &marks, wakes));
    assert_eq!(badge.published, Some(1), "the settled row stays aside");

    assert!(marks.release(&done));
    assert!(update(&mut badge, &marks, wakes));
    assert_eq!(badge.published, Some(2), "a released row counts again");

    assert!(marks.toggle_pin(&done));
    update(&mut badge, &marks, wakes);
    assert_eq!(badge.published, Some(2), "a pin holds nothing back");
}

#[gpui::test]
fn settling_and_releasing_a_row_republishes_the_count(cx: &mut gpui::TestAppContext) {
    let handle = cx.add_window(fixture_window);
    handle
        .update(cx, |view, window, cx| {
            install(cx);
            let id = window.window_handle().window_id();
            let state = Arc::new(needing());
            view.endpoints[0].live_mut().snapshot = Some(state.clone());
            view.endpoints[0].live_mut().status = ConnectionStatus::Connected;
            sync(id, &view.endpoints, cx);
            assert_eq!(cx.global::<Badge>().published, Some(2));

            // The same snapshot: only the marks changed.
            let done = key_of(&view.endpoints[0], &state, 0);
            assert!(Marks::update(cx, |marks| marks.settle(&done, State::Done)));
            sync(id, &view.endpoints, cx);
            assert_eq!(cx.global::<Badge>().published, Some(1));
            let blocked = key_of(&view.endpoints[0], &state, 1);
            let later = SystemTime::now() + Duration::from_secs(3_600);
            assert!(Marks::update(cx, |marks| {
                marks.snooze(&blocked, State::Blocked, later)
            }));
            sync(id, &view.endpoints, cx);
            assert_eq!(cx.global::<Badge>().published, Some(0));

            assert!(Marks::update(cx, |marks| marks.release(&done)));
            sync(id, &view.endpoints, cx);
            assert_eq!(cx.global::<Badge>().published, Some(1));
            assert!(Marks::update(cx, |marks| marks.release(&blocked)));
            sync(id, &view.endpoints, cx);
            assert_eq!(cx.global::<Badge>().published, Some(2));
        })
        .unwrap();
}

#[gpui::test]
fn a_settled_row_counts_again_once_its_state_moves(cx: &mut gpui::TestAppContext) {
    let id = cx.add_window(fixture_window).window_id();
    let state = Arc::new(needing());
    let mut marks = Marks::default();
    let mut badge = Badge::default();
    let key = key_of(local(), &state, 0);
    assert!(marks.settle(&key, State::Done));
    let update = |badge: &mut Badge, shown: &Arc<ClientShellSnapshot>| {
        badge.windows.entry(id).or_default().update(
            std::iter::once((None, shown, local())),
            None,
            Some(&marks),
            NOW,
        );
        badge.publish();
    };
    update(&mut badge, &state);
    assert_eq!(badge.published, Some(1), "only the blocked row is left");

    // Waiting on the user ends the hold at once, as the Overview sorts it.
    let mut waiting = needing();
    waiting.revision += 1;
    waiting.agents[0].agent_status = AgentStatus::Blocked;
    waiting.agents[0].state_change_seq += 1;
    let waiting = Arc::new(waiting);
    update(&mut badge, &waiting);
    assert_eq!(
        badge.published,
        Some(2),
        "the same agent needs the user again"
    );
}

#[gpui::test]
fn a_hold_on_one_host_leaves_the_same_ids_on_another_counted(cx: &mut gpui::TestAppContext) {
    let handle = cx.add_window(fixture_window);
    handle
        .update(cx, |view, window, cx| {
            install(cx);
            let id = window.window_handle().window_id();
            let mut state = snapshot(2);
            state.agents[0].agent_status = AgentStatus::Done;
            let state = Arc::new(state);
            view.endpoints[0].live_mut().snapshot = Some(state.clone());
            view.endpoints[0].live_mut().status = ConnectionStatus::Connected;
            let mut remote = Endpoint::new(
                "remote".into(),
                "Remote".into(),
                ConnectTarget::Ssh {
                    target: "box".into(),
                    session: "default".into(),
                },
                true,
            );
            remote.live_mut().snapshot = Some(state.clone());
            remote.live_mut().status = ConnectionStatus::Connected;
            view.endpoints.push(remote);
            sync(id, &view.endpoints, cx);
            assert_eq!(cx.global::<Badge>().published, Some(2), "one per host");

            let key = key_of(&view.endpoints[1], &state, 0);
            assert!(Marks::update(cx, |marks| marks.settle(&key, State::Done)));
            sync(id, &view.endpoints, cx);
            assert_eq!(cx.global::<Badge>().published, Some(1));
        })
        .unwrap();
}
