// ABOUTME: Check one device's connection record ends in one place and drops what it held.
// ABOUTME: Keep a stale delivery, a removed device and a lost guard from changing state.
#![allow(
    clippy::unwrap_used,
    reason = "2026-12-19: fixture setup and assertions must fail on unexpected errors"
)]
use super::*;
use crate::{
    recovery::Disposition,
    subscription::{Delivered, open},
};
use spaceport_control_protocol::protocol::rex::Failure;
use std::time::{Duration, Instant};

/// One connection's diagnosis type; what it means is the caller's.
type Diagnosis = &'static str;

fn lab() -> DeviceKey {
    DeviceKey::new("local://")
}

#[test]
fn a_verified_roster_makes_the_device_live() {
    let mut session = Session::new(lab());
    let (epoch, publish, feed) = open::<u32, Diagnosis>(lab());
    session.connect(epoch);
    assert_eq!(session.health(), Health::Connecting);
    publish.publish(Delivered::Roster(7)).unwrap();
    let Some(Delivered::Roster(roster)) = feed.first() else {
        panic!("the first roster reaches the window")
    };
    assert_eq!(roster, 7);
    assert!(
        session.accept(&feed),
        "the delivery belongs to this connection"
    );
    session.verified();
    assert_eq!(session.health(), Health::Live);
    assert_eq!(session.failure(), None);
    assert!(!session.overloaded());
    assert!(session.epoch().is_some());
}

#[test]
fn a_delivery_from_a_replaced_connection_changes_nothing() {
    let mut session = Session::new(lab());
    let (first, first_publish, first_feed) = open::<u32, Diagnosis>(lab());
    session.connect(first);
    first_publish.publish(Delivered::Roster(1)).unwrap();
    assert!(session.accept(&first_feed));
    session.verified();
    // The same address is opened again, which is another connection.
    let (second, _second_publish, second_feed) = open::<u32, Diagnosis>(lab());
    session.connect(second);
    session.verified();
    // A delivery the old connection published late is refused before it can
    // change health, failure or the epoch the device holds now.
    first_publish.publish(Delivered::Roster(2)).unwrap();
    assert!(!session.accept(&first_feed), "the generation was replaced");
    assert_eq!(session.health(), Health::Live);
    assert_eq!(session.failure(), None);
    assert!(
        session
            .epoch()
            .is_some_and(|epoch| epoch.device() == &lab())
    );
    assert!(
        session.accept(&second_feed),
        "the replacement connection keeps its place"
    );
}

#[test]
fn a_dropped_publisher_ends_the_feed_and_the_loss_waits_on_the_curve() {
    let mut session = Session::new(lab());
    let (epoch, publish, feed) = open::<u32, Diagnosis>(lab());
    session.connect(epoch);
    publish.publish(Delivered::Roster(1)).unwrap();
    assert!(matches!(feed.first(), Some(Delivered::Roster(1))));
    assert!(session.accept(&feed));
    session.verified();
    drop(publish);
    assert!(feed.closed(), "the connection that filled it is over");
    let lost = Instant::now();
    assert_eq!(session.ended(Failure::StaleRoster), Disposition::Retry);
    assert!(session.epoch().is_none(), "no delivery lands after the end");
    assert_eq!(session.health(), Health::Stale);
    assert_eq!(session.failure(), Some(Failure::StaleRoster));
    let schedule = session.schedule();
    assert!(schedule.waiting());
    assert!(!schedule.due(lost), "the wait is in the future");
    assert!(schedule.due(lost + Duration::from_secs(30)));
    assert_eq!(schedule.review(), None);
}

#[test]
fn a_loss_after_a_standing_roster_is_stale_and_retried_alone() {
    let mut session = Session::new(lab());
    let (epoch, _publish, _feed) = open::<u32, Diagnosis>(lab());
    session.connect(epoch);
    session.verified();
    // The channel lost without naming a reason is a stale roster, not an
    // unreachable device, because a roster stood on this connection.
    assert_eq!(session.ended(Failure::Unreachable), Disposition::Retry);
    assert_eq!(session.health(), Health::Stale);
    assert_eq!(session.failure(), Some(Failure::StaleRoster));
}

#[test]
fn a_first_attempt_that_verified_nothing_is_left_to_the_person() {
    let mut session = Session::new(lab());
    let (epoch, _publish, _feed) = open::<u32, Diagnosis>(lab());
    session.connect(epoch);
    assert_eq!(
        session.ended(Failure::AuthorizationDenied),
        Disposition::Review
    );
    assert_eq!(session.health(), Health::Denied);
    assert_eq!(session.failure(), Some(Failure::AuthorizationDenied));
    assert!(
        !session.schedule().waiting(),
        "nothing stood, so nothing is retried"
    );
    let mut unreachable = Session::new(lab());
    assert_eq!(unreachable.ended(Failure::Unreachable), Disposition::Retry);
    assert_eq!(unreachable.health(), Health::Error);
    assert!(!unreachable.schedule().waiting());
}

#[test]
fn a_flood_of_rosters_marks_the_device_overloaded_without_a_window() {
    let mut session = Session::new(lab());
    let (epoch, publish, feed) = open::<u32, Diagnosis>(lab());
    session.connect(epoch);
    // The first roster fills the one slot, and each roster after it replaces
    // one the window has not taken: the budget itself is coalescing, not
    // overload, so a whole budget of replacements still reads as coalescing.
    for roster in 0..=(SUPERSEDED_ROSTERS as u32) {
        publish.publish(Delivered::Roster(roster)).unwrap();
    }
    assert!(session.accept(&feed));
    assert!(
        !session.overloaded(),
        "a budget of replaced rosters is coalescing, not overload"
    );
    assert!(
        matches!(
            feed.latest(),
            Some(Delivered::Roster(roster)) if roster == SUPERSEDED_ROSTERS as u32
        ),
        "the newest complete roster stands"
    );
    // One replacement past the budget is an intake that is behind, while the
    // newest complete roster still stands rather than a cell that is stale.
    for roster in 0..=(SUPERSEDED_ROSTERS as u32 + 1) {
        publish.publish(Delivered::Roster(roster)).unwrap();
    }
    assert!(session.accept(&feed));
    assert!(session.overloaded(), "the intake fell past its bound");
    assert!(
        matches!(
            feed.latest(),
            Some(Delivered::Roster(roster)) if roster == SUPERSEDED_ROSTERS as u32 + 1
        ),
        "the newest complete roster stands"
    );
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn dropping_the_session_drops_the_guard() {
    use std::sync::{Arc, mpsc};

    struct Streams(mpsc::Sender<()>);
    impl Drop for Streams {
        fn drop(&mut self) {
            let _ = self.0.send(());
        }
    }

    let (dropped, wait_for_drop) = mpsc::channel();
    let owner = Arc::new(());
    let guard = spaceport_rex_client::ssh::Guard::own(
        Streams(dropped),
        Arc::downgrade(&owner),
        Instant::now() + Duration::from_secs(16),
    )
    .unwrap();
    let mut session = Session::new(lab());
    session.hold_guard(guard);
    let (epoch, _publish, _feed) = open::<u32, Diagnosis>(lab());
    session.connect(epoch);
    assert!(
        wait_for_drop.try_recv().is_err(),
        "the guard still holds its streams"
    );
    drop(session);
    assert!(
        wait_for_drop.recv_timeout(Duration::from_secs(5)).is_ok(),
        "the guard dropped its streams with the session"
    );
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn ending_a_connection_drops_the_guard_before_the_diagnosis() {
    use std::sync::{Arc, mpsc};

    struct Streams(mpsc::Sender<()>);
    impl Drop for Streams {
        fn drop(&mut self) {
            let _ = self.0.send(());
        }
    }

    let (dropped, wait_for_drop) = mpsc::channel();
    let owner = Arc::new(());
    let guard = spaceport_rex_client::ssh::Guard::own(
        Streams(dropped),
        Arc::downgrade(&owner),
        Instant::now() + Duration::from_secs(16),
    )
    .unwrap();
    let mut session = Session::new(lab());
    session.hold_guard(guard);
    let (epoch, _publish, _feed) = open::<u32, Diagnosis>(lab());
    session.connect(epoch);
    session.verified();
    session.ended(Failure::StaleRoster);
    assert!(
        wait_for_drop.recv_timeout(Duration::from_secs(5)).is_ok(),
        "the ended connection revoked its streams"
    );
}

#[test]
fn health_spells_the_words_its_readers_parse() {
    for (health, word) in [
        (Health::Connecting, "\"connecting\""),
        (Health::Live, "\"live\""),
        (Health::Stale, "\"stale\""),
        (Health::Denied, "\"denied\""),
        (Health::Error, "\"error\""),
    ] {
        assert_eq!(serde_json::to_string(&health).unwrap(), word);
        assert_eq!(serde_json::from_str::<Health>(word).unwrap(), health);
    }
}
