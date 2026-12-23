// ABOUTME: Check that settling one event never settles the next.
// ABOUTME: Keep acknowledgement a local reading, never authority over an agent.
use super::*;
use crate::rex::attention::store;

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

#[test]
fn a_report_arriving_during_the_acknowledgement_write_stays_unread_and_the_ack_stays_settled() {
    let mut inbox = Inbox::default();
    inbox.observe(&blocked("lab", NOW), NOW);
    let first = inbox.items()[0].id.clone();
    assert_eq!(inbox.unread(NOW), 1);

    // The reader acknowledges it; the write of that state is in flight.
    assert!(inbox.acknowledge(&first, NOW + 10));
    let in_flight = store::Saved::of(&inbox);
    assert_eq!(inbox.unread(NOW + 10), 0);

    // A newer report for the same agent lands before that write finishes.
    assert_eq!(inbox.observe(&blocked("lab", NOW + 20), NOW + 20), 1);
    let newer = inbox
        .items()
        .iter()
        .find(|item| item.id != first)
        .expect("the newer event is kept")
        .id
        .clone();
    let after = store::Saved::of(&inbox);
    assert_eq!(
        inbox.unread(NOW + 20),
        1,
        "only the event that arrived after the acknowledgement is unread"
    );

    // A restart between the two saves reads the acknowledged event settled and
    // nothing newer yet: that snapshot is the state the write in flight held.
    let dir = tempfile::tempdir().expect("a temporary directory");
    let path = dir.path().join(store::FILE);
    spaceport_state_file::write(&path, &in_flight).expect("the acknowledgement is written");
    let between = store::read(&path)
        .expect("the acknowledgement is read")
        .into_inbox();
    assert_eq!(between.unread(NOW + 10), 0);
    assert_eq!(
        between
            .item(&first)
            .expect("the settled event")
            .acknowledged_at,
        Some(NOW + 10)
    );
    assert!(between.items().iter().all(|item| item.id == first));

    // The save the newer report caused lands last and loses neither event.
    spaceport_state_file::write(&path, &after).expect("the newer event is written");
    let read = store::read(&path).expect("the inbox is read").into_inbox();
    assert_eq!(read.items(), inbox.items());
    assert_eq!(
        read.item(&first)
            .expect("the settled event")
            .acknowledged_at,
        Some(NOW + 10)
    );
    assert!(
        !read.item(&newer).expect("the newer event").acknowledged(),
        "the newer event was never settled by the earlier acknowledgement"
    );
    assert_eq!(read.unread(NOW + 20), 1);
}
