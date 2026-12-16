// ABOUTME: Exercises the two-clock reading that tells a sleep from an awake gap.
// ABOUTME: Injected readings keep every case deterministic without a wall-clock wait.
use super::*;
use std::time::{Duration, Instant, SystemTime};

fn start() -> (Instant, SystemTime) {
    (
        Instant::now(),
        SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000),
    )
}

#[test]
fn a_wall_clock_running_ahead_of_the_monotonic_one_is_a_sleep() {
    let (instant, wall) = start();
    let mut clock = SleepClock::new(instant, wall);
    // Ten minutes asleep: the monotonic clock moved a moment, the wall clock did not stop.
    assert!(clock.woke(
        instant + Duration::from_millis(16),
        wall + Duration::from_secs(600)
    ));
    // The next reading is measured from the wake, not the sleep before it.
    assert!(!clock.woke(
        instant + Duration::from_millis(32),
        wall + Duration::from_secs(600) + Duration::from_millis(16)
    ));
}

#[test]
fn both_clocks_advancing_together_is_no_sleep() {
    let (instant, wall) = start();
    let mut clock = SleepClock::new(instant, wall);
    // Awake for a long time, and the two clocks still agree.
    assert!(!clock.woke(
        instant + Duration::from_secs(60),
        wall + Duration::from_secs(60)
    ));
}

#[test]
fn jitter_between_the_clocks_inside_the_gap_is_no_sleep() {
    let (instant, wall) = start();
    let mut clock = SleepClock::new(instant, wall);
    assert!(!clock.woke(
        instant + Duration::from_millis(900),
        wall + Duration::from_millis(4_900)
    ));
}

#[test]
fn a_wall_clock_set_backwards_is_no_sleep() {
    let (instant, wall) = start();
    let mut clock = SleepClock::new(instant, wall);
    assert!(!clock.woke(
        instant + Duration::from_secs(1),
        wall - Duration::from_secs(3_600)
    ));
}
