// ABOUTME: Check what the inbox forgets: an event past its age, then the settled ones.
// ABOUTME: Keep a reading earlier than one already taken from pruning anything.
use super::*;

#[test]
fn an_event_not_seen_for_a_week_is_dropped() {
    let mut inbox = Inbox::default();
    inbox.observe(&blocked("lab", NOW), NOW);
    inbox.prune(NOW + RETENTION_SECONDS);
    assert_eq!(inbox.items().len(), 1);
    inbox.prune(NOW + RETENTION_SECONDS + 1);
    assert!(inbox.items().is_empty());
}

#[test]
fn a_reading_earlier_than_one_already_taken_prunes_nothing() {
    let mut inbox = Inbox::default();
    inbox.observe(&blocked("lab", NOW), NOW);
    // A clock moved back cannot make an event older than it is.
    inbox.prune(NOW - RETENTION_SECONDS * 2);
    assert_eq!(inbox.items().len(), 1);
}

#[test]
fn the_oldest_acknowledged_event_goes_first_at_the_cap() {
    let mut inbox = Inbox::default();
    for index in 0..MAX_ITEMS + 1 {
        // One event per report, each seen a second later than the last.
        let at = NOW + index as u64;
        let device = device(
            "lab",
            vec![agent(
                "a",
                vec![report(
                    &format!("build/{index}"),
                    State::Blocked,
                    at,
                    "waiting",
                )],
            )],
        );
        inbox.observe(&device, at);
    }
    assert_eq!(inbox.items().len(), MAX_ITEMS);
    // Nothing was settled, so the oldest event is the one dropped.
    assert!(!inbox.items().iter().any(|item| item.report_id == "build/0"));
    assert!(inbox.items().iter().any(|item| item.report_id == "build/1"));

    // Once the oldest are settled, settling decides what goes: the oldest
    // acknowledged event leaves before an unread one.
    for item in inbox.items().to_vec() {
        inbox.acknowledge(&item.id, NOW + 1_000);
    }
    let at = NOW + 2_000;
    let newest = device(
        "lab",
        vec![agent(
            "a",
            vec![report("build/late", State::Error, at, "failed")],
        )],
    );
    inbox.observe(&newest, at);
    assert_eq!(inbox.items().len(), MAX_ITEMS);
    // The unread event arriving now is kept: a settled one made room for it.
    assert!(
        inbox
            .items()
            .iter()
            .any(|item| item.report_id == "build/late")
    );
}
