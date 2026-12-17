// ABOUTME: Check the bounded handoff coalesces rosters and ends when the connection does.
// ABOUTME: Drop a delivery stamped with a generation the device has left.
use super::*;
use crate::device::DeviceKey;

/// The diagnosis type a connection reports here; what it means is the caller's.
type Failure = &'static str;

fn epoch(target: &str) -> Epoch {
    Epoch::begin(DeviceKey::new(target))
}

fn handoff_of(target: &str) -> (Publisher<u32, Failure>, Feed<u32, Failure>, Epoch) {
    let epoch = epoch(target);
    let (publish, feed) = handoff(epoch.clone());
    (publish, feed, epoch)
}

#[test]
fn a_superseded_roster_is_counted_until_the_next_take() {
    let (publish, feed, _) = handoff_of("local://");
    for roster in 0..3 {
        assert!(publish.publish(Delivered::Roster(roster)).is_ok());
    }
    assert_eq!(feed.superseded(), 2, "two complete rosters were replaced");
    assert!(matches!(feed.latest(), Some(Delivered::Roster(2))));
    assert_eq!(feed.superseded(), 0, "a take clears the count");
}

#[test]
fn an_end_replaces_a_roster_without_counting_as_depth() {
    let (publish, feed, _) = handoff_of("local://");
    assert!(publish.publish(Delivered::Roster(1)).is_ok());
    assert!(
        publish
            .publish(Delivered::Ended("changed identity"))
            .is_ok()
    );
    assert!(matches!(
        feed.latest(),
        Some(Delivered::Ended("changed identity"))
    ));
    assert_eq!(
        feed.superseded(),
        0,
        "a roster with nothing taking it is loss, not depth"
    );
}

#[test]
fn a_handoff_belongs_to_the_generation_it_was_opened_on() {
    let (_, feed, opened) = handoff_of("local://");
    assert!(
        !feed.stale(Some(&opened)),
        "the device holds this connection"
    );
    // The device was opened again on the same address: what the first one
    // delivers is dropped.
    assert!(feed.stale(Some(&epoch("local://"))));
    // A device holding no connection has left every generation it began.
    assert!(feed.stale(None));
    // Another device's epoch never carries this handoff.
    assert!(feed.stale(Some(&epoch("office"))));
}

#[test]
fn a_closed_handoff_reports_the_connection_over() {
    let (publish, feed, _) = handoff_of("local://");
    assert!(!feed.closed());
    assert!(publish.publish(Delivered::Ended("unreachable")).is_ok());
    drop(publish);
    assert!(matches!(
        feed.latest(),
        Some(Delivered::Ended("unreachable"))
    ));
    assert!(feed.closed());
}

#[test]
fn a_window_that_stopped_taking_closes_the_connection() {
    let (publish, feed, _) = handoff_of("local://");
    drop(feed);
    assert!(matches!(
        publish.publish(Delivered::Roster(1)),
        Err(Error::Closed)
    ));
}

#[test]
fn the_first_delivery_arrives_without_a_round_trip_through_the_slot() {
    let (publish, feed, _) = handoff_of("local://");
    assert!(publish.publish(Delivered::Roster(7)).is_ok());
    assert!(matches!(feed.first(), Some(Delivered::Roster(7))));
    // An attempt that delivered nothing is one that verified nothing.
    let (publish, feed, _) = handoff_of("local://");
    drop(publish);
    assert!(feed.first().is_none());
}
