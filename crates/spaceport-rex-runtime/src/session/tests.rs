// ABOUTME: Check one device's connection record ends in one place and drops what it held.
// ABOUTME: Keep a stale delivery, a removed device and a lost guard from changing state.
#![allow(
    clippy::unwrap_used,
    reason = "2026-12-19: fixture setup and assertions must fail on unexpected errors"
)]
use super::*;
#[cfg(any(target_os = "macos", target_os = "linux"))]
use crate::recovery::MAX_RETRY_DELAY;
#[cfg(any(target_os = "macos", target_os = "linux"))]
use crate::registry::{HasSession, Registry};
use crate::{
    recovery::Disposition,
    subscription::{Delivered, open},
};
use spaceport_control_protocol::protocol::rex::Failure;
// The pending operation and the pin a request carries are macOS and Linux
// only, like the client dependency they name.
#[cfg(any(target_os = "macos", target_os = "linux"))]
use crate::operation::Intent;
#[cfg(any(target_os = "macos", target_os = "linux"))]
use spaceport_rex_client::control::Pin;

/// The identity the fixture device answers as, enough for `Intent::record` to
/// hold as the connection's pin. Shape copied from the ledger's own tests.
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn operation_fixture_pin() -> Arc<Pin> {
    let value = serde_json::json!({
        "account": "guest",
        "api_revision": 31,
        "endpoint": "unix:///demo",
        "host_id": "host",
        "instance_id": "i",
        "principal": {"gid": 1, "kind": "peer", "transport": "unix", "uid": 22},
        "rex_version": "1.0.1",
    });
    let Ok(pin) = Pin::decode(value.to_string().as_bytes()) else {
        panic!("invalid fixture identity")
    };
    Arc::new(pin)
}
use std::time::{Duration, Instant};

/// One connection's diagnosis type; what it means is the caller's.
type Diagnosis = &'static str;

fn lab() -> DeviceKey {
    DeviceKey::new("local://")
}

/// A reading of the record a test drives it with: no clock, no sleep, no timer.
/// Only the macOS and Linux cycle tests read the curve with it.
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn at(second: u64) -> Instant {
    Instant::now() + Duration::from_secs(second)
}

/// One device's record as a fleet holds it: the connection record and the
/// address that names it. Only the macOS and Linux quiet-peer test holds a
/// registry of them.
#[cfg(any(target_os = "macos", target_os = "linux"))]
struct Held {
    device: DeviceKey,
    session: Session,
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
impl Held {
    fn new(target: &str) -> Self {
        let device = DeviceKey::new(target);
        Self {
            session: Session::new(device.clone()),
            device,
        }
    }
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
impl HasSession for Held {
    fn session(&self) -> &Session {
        &self.session
    }

    fn session_mut(&mut self) -> &mut Session {
        &mut self.session
    }

    fn device(&self) -> Option<&DeviceKey> {
        Some(&self.device)
    }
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

/// A connection that ends and is opened again, over and over, leaves nothing of
/// the attempt before it: the generation, the handoff, the pending operation and
/// the retry wait belong to one attempt rather than to the run. The pending
/// operation and the pin a request carries are macOS and Linux only.
#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn repeated_reconnects_return_every_bounded_resource() {
    let mut session = Session::new(lab());
    for cycle in 0..64u32 {
        let (epoch, publish, feed) = open::<u32, Diagnosis>(lab());
        session.connect(epoch);
        assert!(
            session.epoch().is_some(),
            "cycle {cycle} opened no connection"
        );
        // A connection opens clear of the depth the last one may have read:
        // the first cycle below floods its handoff past the budget, so this
        // fails if `connect` stops resetting the depth.
        assert!(
            !session.overloaded(),
            "cycle {cycle} opened overloaded from the connection before it"
        );
        assert!(
            session.ledger.ticket().is_none(),
            "cycle {cycle} began with the request of the connection before it"
        );
        publish.publish(Delivered::Roster(cycle)).unwrap();
        // The first cycle replaces a full budget past this roster before the
        // take, so the connection really ends that cycle overloaded.
        if cycle == 0 {
            for roster in 0..=(SUPERSEDED_ROSTERS as u32) {
                publish.publish(Delivered::Roster(roster)).unwrap();
            }
        }
        assert!(
            session.accept(&feed),
            "cycle {cycle} refused its own roster"
        );
        if cycle == 0 {
            assert!(
                session.overloaded(),
                "cycle {cycle} took too little to be overloaded"
            );
        }
        session.verified();
        // One request on the live epoch, so the pending-operation bound below
        // is observed rather than vacuous: begin needs a verified connection,
        // and the end must carry the ticket with it.
        let intent = Intent::record(
            lab().as_str().to_owned(),
            operation_fixture_pin(),
            std::iter::empty(),
        );
        session
            .begin(intent)
            .unwrap_or_else(|| panic!("cycle {cycle} could not begin on a verified connection"));
        assert!(
            session.ticket().is_some(),
            "cycle {cycle} recorded no pending request"
        );
        // The connection ends the way a lost channel does: the publisher stops
        // filling the handoff and the record gives up its generation, its
        // pending request and the task that waited on it.
        drop(publish);
        assert!(feed.closed(), "cycle {cycle} left the handoff open");
        assert_eq!(session.ended(Failure::StaleRoster), Disposition::Retry);
        assert!(
            session.epoch().is_none(),
            "cycle {cycle} kept its generation"
        );
        assert!(
            session.ledger.ticket().is_none(),
            "cycle {cycle} kept its begun request past its epoch"
        );
        let schedule = session.schedule();
        assert!(schedule.waiting(), "cycle {cycle} armed no retry");
        assert!(!schedule.due(at(0)), "cycle {cycle} waited no time at all");
        assert!(
            schedule.due(at(MAX_RETRY_DELAY.as_secs())),
            "cycle {cycle} waited past the retry cap"
        );
        assert_eq!(schedule.review(), None, "cycle {cycle} asked for a person");
    }
}

/// One record per device, so the noisy one's reconnect cycles cost the quiet one
/// nothing: its connection keeps its generation, its delivery lands in every
/// round and no depth is left behind on its handoff. The pending operation and
/// the pin a request carries are macOS and Linux only.
#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn a_noisy_device_reconnecting_leaves_a_quiet_one_usable() {
    let mut registry = Registry::<Held>::default();
    registry.insert(Held::new("noisy"));
    registry.insert(Held::new("quiet"));
    let (epoch, quiet_publish, quiet_feed) = open::<u32, Diagnosis>(DeviceKey::new("quiet"));
    let quiet = registry.find_mut(Some("quiet")).unwrap();
    quiet.session.connect(epoch);
    quiet_publish.publish(Delivered::Roster(0)).unwrap();
    assert!(matches!(quiet_feed.latest(), Some(Delivered::Roster(0))));
    assert!(quiet.session.accept(&quiet_feed));
    quiet.session.verified();
    for cycle in 0..64u32 {
        let (epoch, publish, feed) = open::<u32, Diagnosis>(DeviceKey::new("noisy"));
        let noisy = registry.find_mut(Some("noisy")).unwrap();
        noisy.session.connect(epoch);
        publish.publish(Delivered::Roster(cycle)).unwrap();
        assert!(
            noisy.session.accept(&feed),
            "cycle {cycle} refused the noisy device's own roster"
        );
        noisy.session.verified();
        drop(publish);
        // The loss is the noisy device's alone: the record keeps its place in
        // the fleet and the quiet device's connection is not opened, ended or
        // replaced by it.
        noisy.session.ended(Failure::StaleRoster);
        assert!(
            !quiet_feed.closed(),
            "cycle {cycle} took the quiet device's handoff"
        );
        quiet_publish.publish(Delivered::Roster(cycle + 1)).unwrap();
        assert!(
            matches!(quiet_feed.latest(), Some(Delivered::Roster(roster)) if roster == cycle + 1),
            "cycle {cycle} lost the quiet device's newest roster"
        );
        let quiet = registry.find_mut(Some("quiet")).unwrap();
        assert!(
            quiet.session.accept(&quiet_feed),
            "cycle {cycle} refused the quiet device's own delivery"
        );
        assert_eq!(
            quiet.session.coalesced, 0,
            "cycle {cycle} left depth on the quiet device's handoff"
        );
        assert_eq!(quiet.session.health(), Health::Live);
        assert_eq!(
            registry.all().len(),
            2,
            "cycle {cycle} left a record for the same device behind"
        );
    }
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
