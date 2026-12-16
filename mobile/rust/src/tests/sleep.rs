// ABOUTME: Exercises the two-clock reading that tells a phone sleep from an awake return.
// ABOUTME: Supplied clocks keep every case deterministic without a wall-clock wait.
use crate::liveness::Link;
use crate::reconnect::ReconnectCause;
use std::time::{Duration, Instant, SystemTime};

fn wall() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000)
}

#[test]
fn a_return_after_a_sleep_names_the_sleep_instead_of_the_resume() {
    let link = Link::default();
    let start = Instant::now();
    assert_eq!(link.presence_at(false, start, wall()), None);
    // Ten minutes asleep: the monotonic clock barely moved, the wall clock did not stop.
    assert_eq!(
        link.presence_at(
            true,
            start + Duration::from_millis(16),
            wall() + Duration::from_secs(600)
        ),
        Some(ReconnectCause::Slept)
    );
}

#[test]
fn a_sleep_is_named_whichever_presence_change_noticed_it() {
    let link = Link::default();
    let start = Instant::now();
    assert_eq!(
        link.presence_at(true, start, wall()),
        None,
        "the app is already showing the screen"
    );
    // The phone slept while the app still believed it was in the foreground, so
    // going to the background is the change that sees the sleep.
    assert_eq!(
        link.presence_at(
            false,
            start + Duration::from_millis(16),
            wall() + Duration::from_secs(600)
        ),
        Some(ReconnectCause::Slept)
    );
}

#[test]
fn a_sleep_is_named_once_and_the_next_return_is_measured_from_it() {
    let link = Link::default();
    let start = Instant::now();
    let woke = start + Duration::from_millis(16);
    let woke_wall = wall() + Duration::from_secs(600);
    assert_eq!(link.presence_at(false, start, wall()), None);
    assert_eq!(
        link.presence_at(true, woke, woke_wall),
        Some(ReconnectCause::Slept)
    );
    assert_eq!(
        link.presence_at(
            false,
            woke + Duration::from_millis(16),
            woke_wall + Duration::from_millis(16)
        ),
        None
    );
    assert_eq!(
        link.presence_at(
            true,
            woke + Duration::from_millis(32),
            woke_wall + Duration::from_millis(32)
        ),
        Some(ReconnectCause::AppResume),
        "both clocks agree since the wake, so this is only a return"
    );
}

#[test]
fn an_awake_background_change_names_nothing() {
    let link = Link::default();
    let start = Instant::now();
    assert_eq!(link.presence_at(false, start, wall()), None);
    assert_eq!(
        link.presence_at(
            false,
            start + Duration::from_secs(60),
            wall() + Duration::from_secs(60)
        ),
        None
    );
}
