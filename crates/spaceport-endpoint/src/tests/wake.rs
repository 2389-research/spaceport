use super::*;
use std::time::{Duration, Instant, SystemTime};

fn restored(restored: u64) -> NetworkChanges {
    NetworkChanges {
        restored,
        changed: 0,
    }
}

#[test]
fn a_wall_clock_running_ahead_of_the_monotonic_one_is_a_sleep() {
    let start = Instant::now();
    let wall = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
    let mut clock = WakeClock::new(start, wall, NetworkChanges::default());
    // Both clocks advance together while awake, however long the gap.
    let awake = start + Duration::from_secs(60);
    assert!(!clock.woke(awake, wall + Duration::from_secs(60)));
    // Jitter between them is not a sleep.
    let jitter = awake + Duration::from_secs(1);
    assert!(!clock.woke(jitter, wall + Duration::from_secs(64)));
    // Ten minutes asleep: the monotonic clock moved a moment, the wall clock did not stop.
    let woke = jitter + Duration::from_millis(16);
    assert!(clock.woke(woke, wall + Duration::from_secs(64 + 600)));
    // The next reading is measured from the wake, not the sleep.
    assert!(!clock.woke(
        woke + Duration::from_millis(16),
        wall + Duration::from_secs(664) + Duration::from_millis(16)
    ));
}

#[test]
fn a_wall_clock_set_backwards_is_not_a_sleep() {
    let start = Instant::now();
    let wall = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
    let mut clock = WakeClock::new(start, wall, NetworkChanges::default());
    assert!(!clock.woke(
        start + Duration::from_secs(1),
        wall - Duration::from_secs(3600)
    ));
}

#[test]
fn a_network_change_recovers_at_once_and_a_burst_recovers_once_more_when_settled() {
    let start = Instant::now();
    let wall = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
    let mut clock = WakeClock::new(start, wall, NetworkChanges::default());
    let at = |ms: u64| {
        (
            start + Duration::from_millis(ms),
            wall + Duration::from_millis(ms),
        )
    };
    let (instant, wall_now) = at(16);
    assert_eq!(clock.due(instant, wall_now, restored(0)), None);
    let (instant, wall_now) = at(100);
    assert_eq!(
        clock.due(instant, wall_now, restored(1)),
        Some(Trigger::NetworkRestored)
    );
    // Two more changes while the path settles are held back, not dropped.
    let (instant, wall_now) = at(400);
    assert_eq!(clock.due(instant, wall_now, restored(2)), None);
    let (instant, wall_now) = at(700);
    assert_eq!(clock.due(instant, wall_now, restored(3)), None);
    let (instant, wall_now) = at(1_099);
    assert_eq!(clock.due(instant, wall_now, restored(3)), None);
    let (instant, wall_now) = at(1_100);
    assert_eq!(
        clock.due(instant, wall_now, restored(3)),
        Some(Trigger::NetworkRestored)
    );
    // Settled: nothing more until the next change.
    let (instant, wall_now) = at(5_000);
    assert_eq!(clock.due(instant, wall_now, restored(3)), None);
}

#[test]
fn a_sleep_recovers_even_right_after_a_network_change() {
    let start = Instant::now();
    let wall = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
    let mut clock = WakeClock::new(start, wall, NetworkChanges::default());
    let changed = start + Duration::from_millis(100);
    assert_eq!(
        clock.due(changed, wall + Duration::from_millis(100), restored(1)),
        Some(Trigger::NetworkRestored)
    );
    // The monotonic clock stops in sleep, so the wake reads only moments later.
    let woke = changed + Duration::from_millis(16);
    assert_eq!(
        clock.due(woke, wall + Duration::from_secs(600), restored(1)),
        Some(Trigger::Sleep)
    );
    // A change reported just after the wake waits out the settling gap, then
    // recovers again: Wi-Fi often joins only after the machine is up.
    let next = woke + Duration::from_millis(16);
    assert_eq!(
        clock.due(
            next,
            wall + Duration::from_secs(600) + Duration::from_millis(16),
            restored(2)
        ),
        None
    );
    let settled = woke + Duration::from_secs(1);
    assert_eq!(
        clock.due(settled, wall + Duration::from_secs(601), restored(2)),
        Some(Trigger::NetworkRestored)
    );
}

#[test]
fn a_path_change_is_weaker_than_the_network_coming_back() {
    let start = Instant::now();
    let wall = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
    let mut clock = WakeClock::new(start, wall, NetworkChanges::default());
    let changed = NetworkChanges {
        restored: 0,
        changed: 1,
    };
    let at = start + Duration::from_millis(100);
    assert_eq!(
        clock.due(at, wall + Duration::from_millis(100), changed),
        Some(Trigger::PathChanged)
    );
    // A path change and then the network coming back while settling recover
    // as the stronger of the two.
    let both = NetworkChanges {
        restored: 1,
        changed: 2,
    };
    let held = at + Duration::from_millis(100);
    assert_eq!(
        clock.due(held, wall + Duration::from_millis(200), both),
        None
    );
    let settled = at + Duration::from_secs(1);
    assert_eq!(
        clock.due(settled, wall + Duration::from_millis(1_100), both),
        Some(Trigger::NetworkRestored)
    );
}

#[test]
fn only_a_sleep_asks_a_live_link_to_answer_within_seconds() {
    use spaceport_client::Suspicion;
    assert_eq!(Trigger::Sleep.suspicion(), Suspicion::Slept);
    assert_eq!(
        Trigger::NetworkRestored.suspicion(),
        Suspicion::NetworkChanged
    );
    assert_eq!(Trigger::PathChanged.suspicion(), Suspicion::NetworkChanged);
}
