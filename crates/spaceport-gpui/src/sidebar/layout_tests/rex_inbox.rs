#![allow(clippy::expect_used)]
// ABOUTME: Check the Rex attention inbox as the Agents view shows it.
// ABOUTME: Count unread events, settle one from its row, and leave a quiet inbox quiet.
use super::*;
use crate::{
    i18n::fl,
    rex::{
        Health,
        attention::{Attention, Filter, Inbox},
        fleet,
    },
};
use spaceport_rex_client::State;

/// The reading these fixtures happen at, so nothing here waits on a clock.
const NOW: u64 = 1_700_000_000;

/// One device whose blocks each report one child.
fn device(events: &[(&str, State, &str)]) -> fleet::Device {
    device_at("lab", events)
}

/// One device under `target` whose blocks each report one child.
fn device_at(target: &str, events: &[(&str, State, &str)]) -> fleet::Device {
    fleet::Device {
        target: (!target.is_empty()).then(|| target.to_owned()),
        state: Health::Live,
        failure: None,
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
                    app: None,
                    owner: None,
                    progress: None,
                    unknown: Default::default(),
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
    window_with(inbox, None)
}

/// A window over one Rex device at `target`, whose Agents view reads `inbox`.
fn window_with(
    inbox: Inbox,
    target: Option<&'static str>,
) -> impl FnOnce(&mut Window, &mut Context<SpaceportWindow>) -> SpaceportWindow {
    move |window, cx| {
        let bytes = serde_json::to_vec(&serde_json::json!({
            "account":"guest","api_revision":31,"endpoint":"unix:///demo",
            "host_id":"host","instance_id":"i","rex_version":"1.0.1",
            "principal":{"uid":22,"gid":1,"kind":"peer","transport":"unix"},
            "sessions":[{"session_id":"web","label":"studio","member_count":0,"revision":3,
                "blocks":[
                    {"block_id":"a","label":"build","creator_name":"com.superlogical.terminal",
                     "window_id":"w","layer_id":"l","status":{"records":[]}},
                    {"block_id":"b","label":"test","creator_name":"com.superlogical.terminal",
                     "window_id":"x","layer_id":"m","status":{"records":[]}}
                ]}]
        }))
        .unwrap();
        let mut monitor = crate::rex::Monitor::alongside_herdr();
        monitor.device = target.map(Into::into);
        monitor.publish(
            crate::rex::Observation::prepare(
                &spaceport_rex_client::Roster::decode(&bytes).unwrap(),
            )
            .unwrap(),
        );
        monitor.register(cx);
        cx.set_global(Attention::seeded(inbox));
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
    let (view, cx) = cx.add_window_view(window_with(two(), Some("lab")));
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
    // Acknowledge sits inside the clickable row: settling it must not open
    // the terminal it names.
    view.read_with(cx, |host, cx| assert!(host.rex_pane_key(cx).is_none()));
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
    view.read_with(cx, |host, cx| assert!(host.rex_pane_key(cx).is_none()));
}

#[gpui::test]
fn a_snoozed_row_leaves_the_inbox_until_its_deadline(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(window_with(two(), Some("lab")));
    cx.simulate_resize(size(px(1280.), px(780.)));
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    let before = listed(cx);
    let point = cx.debug_bounds("inbox-snooze-0").unwrap().center();
    cx.simulate_click(point, Modifiers::default());
    cx.run_until_parked();
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    assert_eq!(listed(cx), before[1..].to_vec());
    // Snooze sits inside the clickable row: it settles the event alone.
    view.read_with(cx, |host, cx| assert!(host.rex_pane_key(cx).is_none()));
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

/// What the first unread event names, so a test follows the row it clicks.
fn first_event(cx: &mut gpui::VisualTestContext) -> (String, String) {
    cx.update(|_, cx| {
        let item = &Attention::listing(
            cx,
            &Filter {
                unread: true,
                ..Filter::default()
            },
        )
        .items[0];
        (item.session_id.clone(), item.block_id.clone())
    })
}

/// The point in `selector`'s row clear of its two action buttons: the detail
/// line under them.
fn detail_point(cx: &mut gpui::VisualTestContext, selector: &'static str) -> gpui::Point<Pixels> {
    let bounds = cx.debug_bounds(selector).unwrap();
    point(bounds.left() + px(8.), bounds.bottom() - px(6.))
}

#[gpui::test]
fn clicking_an_inbox_row_opens_its_exact_pane_without_settling_it(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(window_with(two(), Some("lab")));
    cx.simulate_resize(size(px(1280.), px(780.)));
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    let before = listed(cx);
    let (session, block) = first_event(cx);
    let point = detail_point(cx, "inbox-0");
    cx.simulate_click(point, Modifiers::default());
    cx.run_until_parked();
    view.read_with(cx, |host, cx| {
        let Some(key) = host.rex_pane_key(cx) else {
            panic!("the row opens its pane");
        };
        assert_eq!(key.0.as_ref(), session);
        assert_eq!(key.1.as_ref(), block);
    });
    // Opening is not settling: the event stays unread and keeps its ID.
    assert_eq!(listed(cx), before);
    assert!(cx.debug_bounds("agents-unread").is_some());
}

#[gpui::test]
fn an_inbox_row_for_a_missing_target_states_why_and_stays_unsettled(cx: &mut gpui::TestAppContext) {
    let mut inbox = Inbox::default();
    inbox.observe(
        &device_at("gone", &[("a", State::Blocked, "approve migration")]),
        NOW,
    );
    let (view, cx) = cx.add_window_view(window_with(inbox, Some("lab")));
    cx.simulate_resize(size(px(1280.), px(780.)));
    view.update(cx, |view, cx| {
        view.live.status = crate::state::ConnectionStatus::Connected;
        cx.notify();
    });
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    let before = listed(cx);
    let point = detail_point(cx, "inbox-0");
    cx.simulate_click(point, Modifiers::default());
    cx.run_until_parked();
    view.read_with(cx, |host, cx| {
        assert!(host.rex_pane_key(cx).is_none(), "no pane opens");
        assert_eq!(
            host.notices.text(),
            Some(fl!("sidebar-inbox-open-device").as_str())
        );
    });
    assert_eq!(listed(cx), before, "the event stays unsettled");
    assert!(cx.debug_bounds("agents-unread").is_some());
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    cx.simulate_accessibility_activation();
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .unwrap_or_else(|| panic!("accessibility was activated"));
    assert!(
        tree.contains(fl!("sidebar-inbox-open-device").as_str()),
        "the status bar states the refusal"
    );
}

#[gpui::test]
fn a_stale_pane_refusal_shows_in_the_status_bar_over_a_rex_surface(cx: &mut gpui::TestAppContext) {
    let mut inbox = Inbox::default();
    inbox.observe(
        &device_at("lab", &[("a", State::Blocked, "approve migration")]),
        NOW,
    );
    inbox.observe(
        &device_at("lab", &[("gone", State::Error, "cargo test")]),
        NOW + 1,
    );
    let (view, cx) = cx.add_window_view(window_with(inbox, Some("lab")));
    cx.simulate_resize(size(px(1280.), px(780.)));
    view.update(cx, |view, cx| {
        view.live.status = crate::state::ConnectionStatus::Connected;
        cx.notify();
    });
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    // The newest event names a pane the fixture's device no longer lists; the
    // older one opens its own pane and gives this window its Rex surface.
    let valid = detail_point(cx, "inbox-1");
    cx.simulate_click(valid, Modifiers::default());
    cx.run_until_parked();
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    view.read_with(cx, |host, cx| {
        assert!(host.rex_pane_key(cx).is_some(), "the valid row opened");
    });
    let before = listed(cx);
    let stale = detail_point(cx, "inbox-0");
    cx.simulate_click(stale, Modifiers::default());
    cx.run_until_parked();
    view.read_with(cx, |host, _| {
        assert_eq!(
            host.notices.text(),
            Some(fl!("sidebar-inbox-open-pane", device = "lab").as_str())
        );
    });
    assert_eq!(listed(cx), before, "the event stays unsettled");
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    cx.simulate_accessibility_activation();
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .unwrap_or_else(|| panic!("accessibility was activated"));
    assert!(
        tree.contains(fl!("sidebar-inbox-open-pane", device = "lab").as_str()),
        "the status bar states the refusal over the Rex surface"
    );
}

/// One gap's line as the Agents view words it, in the current local day.
fn gap_words(target: &str, from: u64, to: u64) -> String {
    let now = chrono::Local::now();
    let end = |at| {
        let end = crate::rex::attention::when::at(at, &now);
        match end.day {
            Some(day) => fl!(
                "sidebar-inbox-gap-day",
                day = crate::rex::attention::when::key(day),
                time = end.clock
            ),
            None => end.clock,
        }
    };
    fl!(
        "sidebar-inbox-gap-device",
        from = end(from),
        to = end(to),
        device = target
    )
    .replace(['\u{2068}', '\u{2069}'], "")
}

#[gpui::test]
fn a_gap_line_sits_above_the_inbox_rows_with_no_action_and_no_unread_count(
    cx: &mut gpui::TestAppContext,
) {
    let mut inbox = Inbox::default();
    inbox.observe_instance(
        &device_at("laptop", &[("a", State::Blocked, "approve migration")]),
        "instance-1",
        NOW,
    );
    inbox.observe_instance(
        &device_at("laptop", &[("b", State::Error, "cargo test")]),
        "instance-2",
        NOW + 60,
    );
    assert_eq!(inbox.gaps().len(), 1, "the fresh instance marked a gap");
    let expected = gap_words("laptop", NOW, NOW + 60);
    let (view, cx) = cx.add_window_view(window_with(inbox, Some("laptop")));
    cx.simulate_resize(size(px(1280.), px(780.)));
    cx.update(|window, cx| {
        cx.default_global::<TextProbes>().0.clear();
        full_draw(window, cx).clear(cx);
    });
    let gap = cx
        .debug_bounds("inbox-gap-0")
        .expect("the gap line is drawn");
    assert!(cx.debug_bounds("inbox-gap-1").is_none(), "one line per gap");
    let heading = cx.debug_bounds("header-inbox").expect("the inbox heading");
    assert!(
        gap.top() < heading.top(),
        "the gap line sits above the inbox rows"
    );
    assert!(cx.debug_bounds("inbox-0").is_some());
    let words = cx.update(|_, cx| {
        cx.global::<TextProbes>()
            .0
            .keys()
            .map(|word| word.replace(['\u{2068}', '\u{2069}'], ""))
            .collect::<Vec<_>>()
    });
    assert!(words.contains(&expected), "{words:?}");
    // A gap is never a row anybody can act on: clicking it opens nothing and
    // says nothing, and the unread count still names only the two events.
    cx.simulate_click(gap.center(), Modifiers::default());
    cx.run_until_parked();
    view.read_with(cx, |host, cx| {
        assert!(host.rex_pane_key(cx).is_none());
        assert!(host.notices.text().is_none());
    });
    assert!(cx.debug_bounds("agents-unread").is_some());
    assert_eq!(listed(cx).len(), 2);
}

#[gpui::test]
fn a_gap_line_shows_above_the_agent_sections_when_nothing_is_unread(cx: &mut gpui::TestAppContext) {
    let mut inbox = Inbox::default();
    let working = device_at("laptop", &[("a", State::Working, "running")]);
    inbox.observe_instance(&working, "instance-1", NOW);
    let to = NOW + 8 * 24 * 3_600;
    inbox.observe_instance(&working, "instance-1", to);
    assert_eq!(inbox.gaps().len(), 1, "the reading jump marked a gap");
    assert!(inbox.items().is_empty(), "nothing is unread");
    let expected = gap_words("laptop", NOW, to);
    let (_, cx) = cx.add_window_view(window_with(inbox, Some("laptop")));
    cx.simulate_resize(size(px(1280.), px(780.)));
    cx.update(|window, cx| {
        cx.default_global::<TextProbes>().0.clear();
        full_draw(window, cx).clear(cx);
    });
    assert!(cx.debug_bounds("inbox-gap-0").is_some());
    assert!(cx.debug_bounds("header-inbox").is_none());
    assert!(cx.debug_bounds("agents-unread").is_none());
    let words = cx.update(|_, cx| {
        cx.global::<TextProbes>()
            .0
            .keys()
            .map(|word| word.replace(['\u{2068}', '\u{2069}'], ""))
            .collect::<Vec<_>>()
    });
    assert!(words.contains(&expected), "{words:?}");
}

#[gpui::test]
fn an_inbox_row_with_no_target_opens_the_windows_own_device(cx: &mut gpui::TestAppContext) {
    let mut inbox = Inbox::default();
    inbox.observe(
        &device_at("", &[("a", State::Blocked, "approve migration")]),
        NOW,
    );
    let (view, cx) = cx.add_window_view(window_with(inbox, None));
    cx.simulate_resize(size(px(1280.), px(780.)));
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    let (session, block) = first_event(cx);
    let point = detail_point(cx, "inbox-0");
    cx.simulate_click(point, Modifiers::default());
    cx.run_until_parked();
    view.read_with(cx, |host, cx| {
        let Some(key) = host.rex_pane_key(cx) else {
            panic!("the row opens its pane");
        };
        assert_eq!(key.0.as_ref(), session);
        assert_eq!(key.1.as_ref(), block);
    });
}

#[gpui::test]
fn a_device_that_left_the_fleet_keeps_its_history_and_is_not_unread(cx: &mut gpui::TestAppContext) {
    let mut inbox = Inbox::default();
    inbox.observe(
        &device_at("gone", &[("a", State::Blocked, "approve migration")]),
        NOW,
    );
    inbox.observe(&device_at("lab", &[("b", State::Error, "cargo test")]), NOW);
    let forgotten = inbox
        .items()
        .iter()
        .find(|item| item.target == "gone")
        .unwrap()
        .id
        .clone();
    let kept = inbox
        .items()
        .iter()
        .find(|item| item.target == "lab")
        .unwrap()
        .id
        .clone();
    // A settled event is history, never a row: the inbox lists only unread
    // events, so the forgotten device's row no longer renders and nothing in
    // it can be attached; a missing-target unread row's refusal is pinned by
    // `an_inbox_row_for_a_missing_target_states_why_and_stays_unsettled`.
    assert!(inbox.acknowledge(&forgotten, NOW + 10));
    let (view, cx) = cx.add_window_view(window_with(inbox, Some("lab")));
    cx.simulate_resize(size(px(1280.), px(780.)));
    view.update(cx, |view, cx| {
        view.live.status = crate::state::ConnectionStatus::Connected;
        cx.notify();
    });
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    // Only the device the window still holds is listed as unread.
    assert_eq!(listed(cx), [kept]);
    assert!(
        cx.debug_bounds("agents-unread").is_some(),
        "the unread badge counts the event the fleet still holds"
    );
    // The forgotten device's settled event stays readable in the history.
    let history = cx.update(|_, cx| {
        Attention::listing(
            cx,
            &Filter {
                history: true,
                ..Filter::default()
            },
        )
        .items
    });
    assert!(
        history
            .iter()
            .any(|item| item.id == forgotten && item.acknowledged()),
        "the history keeps the forgotten device's event, settled"
    );
}
