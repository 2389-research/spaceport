// ABOUTME: Check the bounded handoff coalesces rosters and ends when the connection does.
// ABOUTME: Drop a delivery stamped with a generation the device has left.
use super::*;
use crate::device::DeviceKey;

/// The diagnosis type a connection reports here; what it means is the caller's.
type Failure = &'static str;

fn epoch(target: &str) -> Epoch {
    Epoch::begin(DeviceKey::new(target))
}

fn opened(target: &str) -> (Publisher<u32, Failure>, Feed<u32, Failure>, Epoch) {
    let (epoch, publish, feed) = open(DeviceKey::new(target));
    (publish, feed, epoch)
}

#[test]
fn a_superseded_roster_is_counted_until_the_next_take() {
    let (publish, feed, _) = opened("local://");
    for roster in 0..3 {
        assert!(publish.publish(Delivered::Roster(roster)).is_ok());
    }
    assert_eq!(feed.superseded(), 2, "two complete rosters were replaced");
    assert!(matches!(feed.latest(), Some(Delivered::Roster(2))));
    assert_eq!(feed.superseded(), 0, "a take clears the count");
}

#[test]
fn an_end_replaces_a_roster_without_counting_as_depth() {
    let (publish, feed, _) = opened("local://");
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
    let (_, feed, opened) = opened("local://");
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
fn an_open_connection_stamps_its_feed_with_the_epoch_it_returns() {
    // Production wiring holds exactly what `open` hands back, so the one epoch
    // it returns is the one its feed carries: a device that took the roster
    // under that epoch keeps it, and the window never mints one of its own.
    for target in ["local://", "lab", "office"] {
        let (_, feed, opened) = opened(target);
        assert!(!feed.stale(Some(&opened)), "the seam hands one epoch");
        assert_eq!(opened.device(), &DeviceKey::new(target));
        assert!(feed.stale(None), "a device holding no connection drops it");
    }
}

#[test]
fn a_contended_slot_reads_as_none_though_a_roster_waits() {
    // A take that finds the slot contended returns `None`, which is also what
    // an empty slot returns. The window cannot tell the two apart, so it asks
    // the slot again once the connection is over rather than ending on a
    // roster it never took.
    let (publish, feed, _) = opened("local://");
    assert!(publish.publish(Delivered::Roster(1)).is_ok());
    let held = feed.latest.clone();
    let (holding, wait_for_hold) = mpsc::channel();
    let (release, wait_for_release) = mpsc::channel();
    let holder = std::thread::spawn(move || {
        let guard = held.lock().ok();
        let _ = holding.send(());
        let _ = wait_for_release.recv();
        drop(guard);
    });
    assert!(wait_for_hold.recv().is_ok(), "the holder holds the slot");
    assert!(
        feed.latest().is_none(),
        "a contended slot reports none, not the roster it holds"
    );
    let _ = release.send(());
    assert!(holder.join().is_ok(), "the holder released the slot");
    assert!(
        matches!(feed.latest(), Some(Delivered::Roster(1))),
        "the roster still waits for the next take"
    );
}

#[test]
fn a_closed_handoff_reports_the_connection_over() {
    let (publish, feed, _) = opened("local://");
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
    let (publish, feed, _) = opened("local://");
    drop(feed);
    assert!(matches!(
        publish.publish(Delivered::Roster(1)),
        Err(Error::Closed)
    ));
}

#[test]
fn the_first_delivery_arrives_without_a_round_trip_through_the_slot() {
    let (publish, feed, _) = opened("local://");
    assert!(publish.publish(Delivered::Roster(7)).is_ok());
    assert!(matches!(feed.first(), Some(Delivered::Roster(7))));
    // An attempt that delivered nothing is one that verified nothing.
    let (publish, feed, _) = opened("local://");
    drop(publish);
    assert!(feed.first().is_none());
}

#[test]
fn first_waits_for_a_contended_slot_instead_of_returning_none() {
    let (publish, feed, _) = opened("local://");
    assert!(publish.publish(Delivered::Roster(7)).is_ok());
    let held = feed.latest.clone();
    let guard = held.lock().ok();
    assert!(guard.is_some(), "slot lock must be held");
    let (done_tx, done_rx) = mpsc::channel();
    let reader = std::thread::spawn(move || {
        let _ = done_tx.send(feed.first());
    });
    // Wait until `first()` consumes the queued wake signal, proving it has
    // reached the slot lock while this thread still holds `guard`.
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while publish.signal.try_send(()).is_err() {
        assert!(
            std::time::Instant::now() < deadline,
            "first() never consumed the wake signal"
        );
        std::thread::yield_now();
    }
    assert!(
        matches!(done_rx.try_recv(), Err(TryRecvError::Empty)),
        "first() must block on the slot rather than returning None under contention"
    );
    drop(guard);
    let delivered = done_rx.recv_timeout(Duration::from_secs(5));
    assert!(matches!(delivered, Ok(Some(Delivered::Roster(7)))));
    assert!(reader.join().is_ok());
}

#[test]
fn a_connection_starts_shown_and_the_window_tells_it_when_it_is_hidden() {
    let (publish, feed, _) = opened("local://");
    assert!(publish.shown(), "a fresh connection is foreground");
    feed.show(false);
    assert!(
        !publish.shown(),
        "a hidden device keeps its observer working"
    );
    feed.show(true);
    assert!(
        publish.shown(),
        "a surface the window shows is foreground again"
    );
}
