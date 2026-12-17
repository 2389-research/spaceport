// ABOUTME: Check what a listing shows: one host, one word, unread, or all of history.
// ABOUTME: Keep a snoozed event out of the inbox until its deadline.
use super::*;

/// One device under `target`, with a blocked report and a finished one.
fn two_events(target: &str) -> Device {
    device(
        target,
        vec![
            agent(
                "a",
                vec![report(
                    "build/approve",
                    State::Blocked,
                    NOW,
                    "approve rm -rf",
                )],
            ),
            agent("b", vec![report("tests", State::Done, NOW + 1, "green")]),
        ],
    )
}

#[test]
fn a_query_matches_the_device_the_report_and_its_state() {
    let mut inbox = Inbox::default();
    inbox.observe(&two_events("lab"), NOW);
    let matching = |query: &str| {
        inbox
            .select(
                &Filter {
                    query: Some(query.into()),
                    ..Filter::default()
                },
                NOW,
            )
            .items
            .len()
    };
    assert_eq!(matching("lab"), 2);
    assert_eq!(matching("approve"), 1);
    assert_eq!(matching("build/approve"), 1);
    assert_eq!(matching("blocked"), 1);
    assert_eq!(matching("done"), 1);
    assert_eq!(matching("nothing here"), 0);
    // An empty query is every event, not none.
    assert_eq!(matching(""), 2);
}

#[test]
fn a_target_names_one_device() {
    let mut inbox = Inbox::default();
    inbox.observe(&two_events("a@lab"), NOW);
    inbox.observe(&two_events("b@lab"), NOW);
    let listing = inbox.select(
        &Filter {
            target: Some("b@lab".into()),
            ..Filter::default()
        },
        NOW,
    );
    assert_eq!(listing.items.len(), 2);
    assert!(listing.items.iter().all(|item| item.target == "b@lab"));
}

#[test]
fn unread_hides_what_was_settled_and_history_keeps_it() {
    let mut inbox = Inbox::default();
    inbox.observe(&two_events("lab"), NOW);
    let settled = inbox.items()[0].id.clone();
    inbox.acknowledge(&settled, NOW);
    let all = inbox.select(&Filter::default(), NOW);
    assert_eq!(all.items.len(), 2);
    assert_eq!(all.unread, 1);
    let unread = inbox.select(
        &Filter {
            unread: true,
            ..Filter::default()
        },
        NOW,
    );
    assert_eq!(unread.items.len(), 1);
    assert!(!unread.items[0].acknowledged());
    let history = inbox.select(
        &Filter {
            history: true,
            ..Filter::default()
        },
        NOW,
    );
    assert_eq!(history.items.len(), 2);
}

#[test]
fn history_keeps_a_snoozed_event_the_inbox_hides() {
    let mut inbox = Inbox::default();
    inbox.observe(&two_events("lab"), NOW);
    let held = inbox.items()[0].id.clone();
    inbox.snooze(&held, 600, NOW);
    assert_eq!(inbox.select(&Filter::default(), NOW + 60).items.len(), 1);
    let with_snoozed = inbox.select(
        &Filter {
            snoozed: true,
            ..Filter::default()
        },
        NOW + 60,
    );
    assert_eq!(with_snoozed.items.len(), 2);
    let history = inbox.select(
        &Filter {
            history: true,
            ..Filter::default()
        },
        NOW + 60,
    );
    assert_eq!(history.items.len(), 2);
    // The history is what happened here, judged at the reading it names.
    assert_eq!(history.now, NOW + 60);
}

#[test]
fn the_listing_is_newest_seen_first() {
    let mut inbox = Inbox::default();
    let failed = device(
        "lab",
        vec![agent(
            "a",
            vec![report("build", State::Error, NOW, "failed")],
        )],
    );
    let finished = device(
        "lab",
        vec![agent(
            "b",
            vec![report("tests", State::Done, NOW + 5, "green")],
        )],
    );
    inbox.observe(&failed, NOW);
    inbox.observe(&finished, NOW + 5);
    let listing = inbox.select(&Filter::default(), NOW + 5);
    assert_eq!(listing.items[0].report_id, "tests");
    // A reconnect reading the first record again makes it the newest seen
    // without adding a row.
    assert_eq!(inbox.observe(&failed, NOW + 30), 0);
    let listing = inbox.select(&Filter::default(), NOW + 30);
    assert_eq!(listing.items[0].report_id, "build");
    assert_eq!(listing.items.len(), 2);
}
