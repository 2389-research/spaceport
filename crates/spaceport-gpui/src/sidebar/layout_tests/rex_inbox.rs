// ABOUTME: Check the Rex attention inbox as the Agents view shows it.
// ABOUTME: Count unread events, settle one from its row, and leave a quiet inbox quiet.
use super::*;
use crate::rex::{
    Health,
    attention::{Attention, Filter, Inbox},
    fleet,
};
use spaceport_rex_client::State;

/// The reading these fixtures happen at, so nothing here waits on a clock.
const NOW: u64 = 1_700_000_000;

/// One device whose blocks each report one child.
fn device(events: &[(&str, State, &str)]) -> fleet::Device {
    fleet::Device {
        target: Some("lab".into()),
        state: Health::Live,
        observed_at: Some(NOW),
        sessions: 1,
        agents: events
            .iter()
            .enumerate()
            .map(|(index, (block, state, title))| fleet::Agent {
                session_id: "web".into(),
                block_id: (*block).into(),
                name: None,
                label: "build".into(),
                session: "web".into(),
                state: *state,
                reported: true,
                detached: false,
                updated_at: Some(NOW + index as u64),
                reports: vec![fleet::Report {
                    id: format!("{block}/report"),
                    kind: None,
                    state: *state,
                    title: Some((*title).into()),
                    reason: None,
                    updated_at: Some(NOW + index as u64),
                }],
            })
            .collect(),
    }
}

/// An inbox holding the events `events` names.
fn inbox(events: &[(&str, State, &str)]) -> Inbox {
    let mut inbox = Inbox::default();
    inbox.observe(&device(events), NOW);
    inbox
}

/// Two events nobody settled: one waiting for a decision, one that failed.
fn two() -> Inbox {
    inbox(&[
        ("a", State::Blocked, "approve migration"),
        ("b", State::Error, "cargo test"),
    ])
}

/// A window whose Agents view reads `inbox`.
fn window(
    inbox: Inbox,
) -> impl FnOnce(&mut Window, &mut Context<SpaceportWindow>) -> SpaceportWindow {
    move |window, cx| {
        cx.set_global(crate::rex::Monitor::default());
        cx.set_global(Attention::seeded(inbox.items().to_vec()));
        fixture_window(window, cx)
    }
}

/// The events the inbox lists as unread, in the order its rows paint them.
fn listed(cx: &mut gpui::VisualTestContext) -> Vec<String> {
    cx.update(|_, cx| {
        Attention::listing(
            cx,
            &Filter {
                unread: true,
                ..Filter::default()
            },
        )
        .items
        .into_iter()
        .map(|item| item.id)
        .collect()
    })
}

#[gpui::test]
fn unread_events_sit_under_their_own_heading_with_a_count_beside_agents(
    cx: &mut gpui::TestAppContext,
) {
    let (_, cx) = cx.add_window_view(window(two()));
    cx.simulate_resize(size(px(1280.), px(780.)));
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    assert!(
        cx.debug_bounds("agents-unread").is_some(),
        "the agents heading counts what nobody settled"
    );
    assert!(
        cx.debug_bounds("header-inbox").is_some(),
        "the inbox is a section of its own above the agent rows"
    );
    for selector in [
        "inbox-0",
        "inbox-1",
        "inbox-ack-0",
        "inbox-snooze-0",
        "inbox-ack-1",
        "inbox-snooze-1",
    ] {
        assert!(cx.debug_bounds(selector).is_some(), "{selector}");
    }
    assert!(cx.debug_bounds("inbox-2").is_none());
}

#[gpui::test]
fn acknowledging_a_row_settles_that_event_and_leaves_the_rest(cx: &mut gpui::TestAppContext) {
    let (_, cx) = cx.add_window_view(window(two()));
    cx.simulate_resize(size(px(1280.), px(780.)));
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    let before = listed(cx);
    assert_eq!(before.len(), 2);
    let point = cx.debug_bounds("inbox-ack-0").unwrap().center();
    cx.simulate_click(point, Modifiers::default());
    cx.run_until_parked();
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    assert_eq!(
        listed(cx),
        before[1..].to_vec(),
        "the row's own event is the one settled"
    );
    assert!(
        cx.debug_bounds("inbox-1").is_none(),
        "a settled event leaves the section"
    );
    assert!(
        cx.debug_bounds("agents-unread").is_some(),
        "one event is still unread"
    );
    // Settling the last one leaves no count and no empty section behind.
    let point = cx.debug_bounds("inbox-ack-0").unwrap().center();
    cx.simulate_click(point, Modifiers::default());
    cx.run_until_parked();
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    assert!(listed(cx).is_empty());
    assert!(cx.debug_bounds("agents-unread").is_none());
    assert!(cx.debug_bounds("header-inbox").is_none());
}

#[gpui::test]
fn a_snoozed_row_leaves_the_inbox_until_its_deadline(cx: &mut gpui::TestAppContext) {
    let (_, cx) = cx.add_window_view(window(two()));
    cx.simulate_resize(size(px(1280.), px(780.)));
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    let before = listed(cx);
    let point = cx.debug_bounds("inbox-snooze-0").unwrap().center();
    cx.simulate_click(point, Modifiers::default());
    cx.run_until_parked();
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    assert_eq!(listed(cx), before[1..].to_vec());
    assert!(
        cx.debug_bounds("inbox-1").is_none(),
        "a snoozed event is held out of the section"
    );
    // It is held back, not settled: the file still keeps it as history.
    let settled = before[0].clone();
    cx.update(|_, cx| {
        let history = Attention::listing(
            cx,
            &Filter {
                history: true,
                ..Filter::default()
            },
        );
        assert!(history.items.iter().any(|item| item.id == settled));
    });
}

#[gpui::test]
fn an_inbox_nobody_wrote_leaves_the_heading_as_it_was(cx: &mut gpui::TestAppContext) {
    let (_, cx) = cx.add_window_view(window(Inbox::default()));
    cx.simulate_resize(size(px(1280.), px(780.)));
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    assert!(cx.debug_bounds("agents-scroll").is_some());
    assert!(cx.debug_bounds("agents-unread").is_none());
    assert!(cx.debug_bounds("header-inbox").is_none());
    assert!(cx.debug_bounds("inbox-0").is_none());
}

#[gpui::test]
fn an_acknowledged_event_is_history_and_not_listed(cx: &mut gpui::TestAppContext) {
    let mut inbox = two();
    let settled = inbox.items()[0].id.clone();
    assert!(inbox.acknowledge(&settled, NOW));
    let (_, cx) = cx.add_window_view(window(inbox));
    cx.simulate_resize(size(px(1280.), px(780.)));
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    let shown = listed(cx);
    assert_eq!(shown.len(), 1, "only what nobody settled is listed");
    assert_ne!(shown[0], settled);
    assert!(cx.debug_bounds("inbox-1").is_none());
}
