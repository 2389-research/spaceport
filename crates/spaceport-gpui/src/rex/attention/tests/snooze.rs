// ABOUTME: Check that a snooze is a deadline a clock can move past, not a countdown.
// ABOUTME: Keep a restart holding the event, and a clock moved back showing it again.
use super::*;

#[test]
fn a_snoozed_event_leaves_the_inbox_and_comes_back_at_its_deadline() {
    let mut inbox = Inbox::default();
    inbox.observe(&blocked("lab", NOW), NOW);
    let id = inbox.items()[0].id.clone();
    assert!(inbox.snooze(&id, 600, NOW));
    assert!(inbox.select(&Filter::default(), NOW + 60).items.is_empty());
    assert_eq!(inbox.unread(NOW + 60), 0);
    // The moment its deadline passes, it is back and still unread.
    let due = inbox.select(&Filter::default(), NOW + 600);
    assert_eq!(due.items.len(), 1);
    assert_eq!(due.unread, 1);
}

#[test]
fn a_snooze_survives_a_restart_because_it_names_a_deadline() {
    let mut inbox = Inbox::default();
    inbox.observe(&blocked("lab", NOW), NOW);
    let id = inbox.items()[0].id.clone();
    inbox.snooze(&id, 600, NOW);
    // The next launch reads the same events back from the file.
    let mut restarted = Inbox::of(inbox.items().to_vec());
    restarted.prune(NOW + 60);
    assert!(
        restarted
            .select(&Filter::default(), NOW + 60)
            .items
            .is_empty()
    );
    assert_eq!(
        restarted.select(&Filter::default(), NOW + 900).items.len(),
        1
    );
}

#[test]
fn a_clock_moved_before_the_snooze_shows_the_event() {
    let mut inbox = Inbox::default();
    inbox.observe(&blocked("lab", NOW), NOW);
    let id = inbox.items()[0].id.clone();
    inbox.snooze(&id, 600, NOW);
    // A reading earlier than the one the snooze was asked at cannot judge its
    // deadline, so the event shows rather than hiding for an untrusted clock.
    assert!(!inbox.item(&id).expect("the held event").snoozed(NOW - 1));
    assert_eq!(inbox.select(&Filter::default(), NOW - 1).items.len(), 1);
}

#[test]
fn a_snooze_is_bounded_and_zero_asks_for_the_event_back() {
    let mut inbox = Inbox::default();
    inbox.observe(&blocked("lab", NOW), NOW);
    let id = inbox.items()[0].id.clone();
    inbox.snooze(&id, u64::MAX, NOW);
    let held = inbox.item(&id).expect("the held event");
    assert_eq!(held.snoozed_until, Some(NOW + MAX_SNOOZE_SECONDS));
    assert!(inbox.snooze(&id, 0, NOW + 1));
    let back = inbox.item(&id).expect("the returned event");
    assert_eq!((back.snoozed_at, back.snoozed_until), (None, None));
    assert_eq!(inbox.unread(NOW + 1), 1);
}

#[test]
fn a_snooze_of_an_unknown_id_settles_nothing() {
    let mut inbox = Inbox::default();
    assert!(!inbox.snooze("0000000000000000", 60, NOW));
}
