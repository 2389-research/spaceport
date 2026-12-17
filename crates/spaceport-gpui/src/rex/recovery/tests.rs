// ABOUTME: Check that a lost device waits longer each time, but never past the cap.
// ABOUTME: Keep trust questions out of the curve, and keep each device on its own.
use super::*;

/// The readings a test drives the policy with: no clock, no sleep, no timer.
fn at(second: u64) -> Instant {
    Instant::now() + Duration::from_secs(second)
}

/// A workspace's device, with the backoff of a few failed attempts behind it.
fn failing(attempts: u32) -> Schedule {
    let mut schedule = Schedule::default();
    for _ in 0..attempts {
        schedule.began();
    }
    schedule
}

#[test]
fn each_attempt_waits_longer_until_the_cap() {
    let delays: Vec<Duration> = (0..10).map(base_retry_delay).collect();
    assert_eq!(delays[0], BASE_RETRY_DELAY);
    assert_eq!(delays[1], Duration::from_secs(1));
    assert!(delays.windows(2).all(|pair| pair[0] <= pair[1]));
    assert_eq!(delays[9], MAX_RETRY_DELAY);
}

#[test]
fn one_device_keeps_its_own_share_of_the_curve() {
    let base = Duration::from_secs(8);
    assert_eq!(scattered("studio", base), scattered("studio", base));
    // Two devices do not wait the same time, and neither leaves the quarter.
    assert_ne!(scattered("studio", base), scattered("lab", base));
    for device in ["studio", "lab", "unix:///private/tmp/lab.sock"] {
        let wait = scattered(device, base);
        assert!(wait >= base.mul_f32(0.75) && wait <= base.mul_f32(1.25));
    }
}

#[test]
fn a_share_that_would_pass_the_cap_waits_the_cap() {
    let devices: Vec<String> = (0..64).map(|index| format!("lab-{index}")).collect();
    assert!(
        devices
            .iter()
            .all(|device| scattered(device, MAX_RETRY_DELAY) <= MAX_RETRY_DELAY)
    );
}

#[test]
fn a_lost_roster_waits_and_then_is_due() {
    let mut schedule = failing(1);
    let lost = at(10);
    assert_eq!(
        schedule.failed(Failure::Unreachable, "studio", lost),
        Disposition::Retry
    );
    assert!(schedule.waiting());
    assert!(!schedule.due(lost));
    assert!(schedule.due(lost + MAX_RETRY_DELAY));
    assert_eq!(schedule.review(), None);
}

#[test]
fn a_second_loss_waits_longer_than_the_first() {
    let mut schedule = Schedule::default();
    let lost = at(1);
    schedule.failed(Failure::Unreachable, "studio", lost);
    let first = schedule.retry_at.map(|retry_at| retry_at - lost);
    schedule.began();
    assert!(!schedule.waiting(), "an attempt took the wait it started");
    schedule.failed(Failure::StaleRoster, "studio", lost);
    let second = schedule.retry_at.map(|retry_at| retry_at - lost);
    assert!(
        matches!((first, second), (Some(first), Some(second)) if second > first),
        "the second loss must wait longer"
    );
}

#[test]
fn a_sleep_or_network_change_tries_now_without_forgetting_the_curve() {
    let mut schedule = failing(3);
    let lost = at(1);
    schedule.failed(Failure::Unreachable, "studio", lost);
    let wait = schedule.retry_at;
    assert!(wait.is_some_and(|retry_at| retry_at > lost));
    let woke = lost + Duration::from_millis(200);
    schedule.recheck(woke);
    assert!(schedule.due(woke), "a wake spends the wait once, now");
    // The curve keeps its place: the device that is still gone backs off again.
    assert_eq!(schedule.attempts, 3);
    schedule.began();
    schedule.failed(Failure::Unreachable, "studio", woke);
    assert!(schedule.retry_at.is_some_and(|retry_at| retry_at > woke));
}

#[test]
fn a_wake_changes_nothing_without_a_wait_to_spend() {
    let mut schedule = Schedule::default();
    schedule.recheck(at(5));
    assert!(!schedule.waiting());
    assert!(!schedule.due(at(5)));
}

#[test]
fn changed_identity_denied_and_other_versions_wait_for_a_person() {
    for failure in [
        Failure::ChangedIdentity,
        Failure::AuthorizationDenied,
        Failure::IncompatibleApi,
    ] {
        let mut schedule = failing(2);
        assert_eq!(
            schedule.failed(failure, "studio", at(1)),
            Disposition::Review,
            "{failure:?} must not be retried"
        );
        assert!(!schedule.waiting());
        assert!(!schedule.due(at(60)));
        assert_eq!(schedule.review(), Some(failure));
        // A wake does not settle a question about identity.
        schedule.recheck(at(2));
        assert!(!schedule.waiting());
    }
}

#[test]
fn a_verified_roster_starts_the_curve_over() {
    let mut schedule = failing(4);
    schedule.failed(Failure::Unreachable, "studio", at(1));
    schedule.verified();
    assert!(!schedule.waiting());
    assert_eq!(schedule.attempts, 0);
    schedule.failed(Failure::Unreachable, "studio", at(9));
    assert!(schedule.due(at(9) + MAX_RETRY_DELAY));
}

#[test]
fn a_person_opening_the_device_ends_the_diagnosis_and_the_wait() {
    let mut schedule = failing(1);
    schedule.failed(Failure::AuthorizationDenied, "studio", at(1));
    assert_eq!(schedule.review(), Some(Failure::AuthorizationDenied));
    // Opening it by hand is the review: the diagnosis and any wait are gone.
    schedule.began();
    assert_eq!(schedule.review(), None);
    assert!(!schedule.waiting());
}

#[test]
fn one_device_waiting_does_not_delay_another() {
    let mut stalled = Schedule::default();
    let mut ready = Schedule::default();
    stalled.began();
    stalled.failed(Failure::Unreachable, "stalled", at(1));
    ready.began();
    ready.failed(Failure::Unreachable, "ready", at(1));
    // Each device has its own place: one coming back leaves the other waiting.
    ready.verified();
    assert!(stalled.waiting());
    assert!(!ready.waiting());
    assert!(stalled.due(at(60)));
    assert!(!ready.due(at(60)));
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn a_quick_failure_can_arm_the_next_attempt() {
    let mut monitor = Monitor::default();
    monitor.publish(crate::rex::tests::sample());
    monitor.fail(Failure::Unreachable);
    assert!(monitor.retry.take_arm());
    monitor.attempting();
    // The opening failed before the supervisor's next tick.
    monitor.fail(Failure::Unreachable);
    assert!(monitor.retry.waiting());
    assert!(monitor.retry.take_arm());
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[gpui::test]
fn a_second_window_defers_the_retry_instead_of_cancelling_it(cx: &mut gpui::TestAppContext) {
    use crate::{rex::restore::tests::host, sidebar::layout_tests::fixture_window};
    cx.add_window(fixture_window);
    cx.add_window(fixture_window);
    cx.update(|cx| {
        crate::rex_feature::install(true, cx);
        cx.set_global(RexDevices::with_hosts(vec![host("lab", true)]));
        let mut monitor = Monitor {
            device: Some("lab".into()),
            ..Monitor::default()
        };
        monitor.publish(crate::rex::tests::sample());
        monitor.fail(Failure::Unreachable);
        monitor.retry.recheck(Instant::now());
        cx.set_global(monitor);
        let mut clock = SleepClock::now();
        let mut network = spaceport_endpoint::network_changes();
        assert!(step(Some("lab"), &mut clock, &mut network, cx));
        assert!(cx.global::<Monitor>().retry.waiting());
    });
}

#[test]
fn only_one_supervisor_task_is_armed_per_device() {
    let mut schedule = Schedule::default();
    schedule.failed(Failure::Unreachable, "studio", at(1));
    assert!(schedule.take_arm());
    assert!(!schedule.take_arm(), "a second task would retry twice");
    schedule.disarm();
    assert!(schedule.take_arm());
}
