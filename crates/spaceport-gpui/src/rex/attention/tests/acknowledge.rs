// ABOUTME: Check that settling one event never settles the next.
// ABOUTME: Keep acknowledgement a local reading, never authority over an agent.
use super::*;

#[test]
fn acknowledging_settles_one_event_and_leaves_a_newer_one_unread() {
    let mut inbox = Inbox::default();
    inbox.observe(&blocked("lab", NOW), NOW);
    let id = inbox.items()[0].id.clone();
    assert_eq!(inbox.unread(NOW), 1);
    assert!(inbox.acknowledge(&id, NOW + 10));
    assert_eq!(inbox.unread(NOW + 10), 0);
    // The same agent fails again while the reader is acknowledging it.
    assert_eq!(inbox.observe(&blocked("lab", NOW + 20), NOW + 20), 1);
    assert_eq!(inbox.unread(NOW + 20), 1);
    let settled = inbox.item(&id).expect("the settled event");
    assert_eq!(settled.acknowledged_at, Some(NOW + 10));
}

#[test]
fn an_unknown_id_settles_nothing() {
    let mut inbox = Inbox::default();
    inbox.observe(&blocked("lab", NOW), NOW);
    assert!(!inbox.acknowledge("0000000000000000", NOW));
    assert_eq!(inbox.unread(NOW), 1);
}

#[test]
fn a_settled_event_is_still_settled_when_the_same_record_is_read_again() {
    let mut inbox = Inbox::default();
    inbox.observe(&blocked("lab", NOW), NOW);
    let id = inbox.items()[0].id.clone();
    inbox.acknowledge(&id, NOW + 10);
    assert_eq!(inbox.observe(&blocked("lab", NOW), NOW + 60), 0);
    assert_eq!(inbox.unread(NOW + 60), 0);
    assert!(inbox.item(&id).expect("the settled event").acknowledged());
}

#[test]
fn acknowledging_takes_an_event_out_of_its_snooze() {
    let mut inbox = Inbox::default();
    inbox.observe(&blocked("lab", NOW), NOW);
    let id = inbox.items()[0].id.clone();
    assert!(inbox.snooze(&id, 600, NOW));
    assert!(inbox.item(&id).expect("the held event").snoozed(NOW + 60));
    assert!(inbox.acknowledge(&id, NOW + 120));
    // It is history now: no snooze is holding it back.
    assert!(
        !inbox
            .item(&id)
            .expect("the settled event")
            .snoozed(NOW + 60)
    );
    let listing = inbox.select(&Filter::default(), NOW + 60);
    assert_eq!(listing.items.len(), 1);
    assert!(listing.items[0].acknowledged());
}
