// ABOUTME: Exercises the reconnect timeline that Copy connection diagnostics prints.
// ABOUTME: A step clock gives every stage duration without waiting on time.
use super::*;
use crate::reconnect::{Clock, ReconnectFailure, ReconnectStage, ReconnectTimeline};
use crate::ssh::SshError;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

/// Moves only when a test advances it, so each stage has an exact duration.
struct StepClock(AtomicU64);

impl StepClock {
    fn new() -> Arc<Self> {
        Arc::new(Self(AtomicU64::new(0)))
    }

    fn advance(&self, millis: u64) {
        self.0.fetch_add(millis, Ordering::AcqRel);
    }
}

impl Clock for StepClock {
    fn now(&self) -> Duration {
        Duration::from_millis(self.0.load(Ordering::Acquire))
    }
}

fn timeline(capacity: usize) -> (ReconnectTimeline, Arc<StepClock>) {
    let clock = StepClock::new();
    (ReconnectTimeline::new(capacity, clock.clone()), clock)
}

#[test]
fn report_stays_empty_until_an_attempt_reaches_a_verdict() {
    let (mut timeline, clock) = timeline(4);
    assert_eq!(timeline.report(), "");
    let attempt = timeline.begin();
    clock.advance(50);
    timeline.mark(Some(attempt), ReconnectStage::TcpConnect);
    assert_eq!(timeline.report(), "");
}

#[test]
fn a_full_attempt_reports_every_stage_and_the_total() {
    let (mut timeline, clock) = timeline(4);
    let attempt = timeline.begin();
    clock.advance(120);
    timeline.mark(Some(attempt), ReconnectStage::TcpConnect);
    clock.advance(480);
    timeline.mark(Some(attempt), ReconnectStage::Handshake);
    clock.advance(320);
    timeline.mark(Some(attempt), ReconnectStage::Authentication);
    clock.advance(210);
    timeline.mark(Some(attempt), ReconnectStage::Exec);
    clock.advance(110);
    timeline.succeeded(Some(attempt));
    assert_eq!(
        timeline.report(),
        concat!(
            "Reconnect timeline (1 recent attempt, oldest first):\n",
            "1. initial connect: connected in 1240 ms\n",
            "   tcp 120 ms, handshake 480 ms, auth 320 ms, exec 210 ms, ",
            "first snapshot 110 ms"
        )
    );
}

#[test]
fn a_failed_attempt_names_the_stage_it_stopped_in() {
    let (mut timeline, clock) = timeline(4);
    let attempt = timeline.begin();
    clock.advance(90);
    timeline.mark(Some(attempt), ReconnectStage::TcpConnect);
    clock.advance(520);
    timeline.mark(Some(attempt), ReconnectStage::Handshake);
    clock.advance(30);
    timeline.failed(Some(attempt), ReconnectFailure::Authentication);
    assert_eq!(
        timeline.report(),
        concat!(
            "Reconnect timeline (1 recent attempt, oldest first):\n",
            "1. initial connect: failed at auth after 640 ms (authentication failed)\n",
            "   tcp 90 ms, handshake 520 ms"
        )
    );
}

#[test]
fn an_attempt_that_never_reaches_a_snapshot_fails_at_the_snapshot_stage() {
    let (mut timeline, clock) = timeline(4);
    let attempt = timeline.begin();
    clock.advance(120);
    timeline.mark(Some(attempt), ReconnectStage::TcpConnect);
    clock.advance(480);
    timeline.mark(Some(attempt), ReconnectStage::Handshake);
    clock.advance(300);
    timeline.mark(Some(attempt), ReconnectStage::Authentication);
    clock.advance(200);
    timeline.mark(Some(attempt), ReconnectStage::Exec);
    clock.advance(40);
    timeline.failed(Some(attempt), ReconnectFailure::Bridge);
    assert_eq!(
        timeline.report(),
        concat!(
            "Reconnect timeline (1 recent attempt, oldest first):\n",
            "1. initial connect: failed at first snapshot after 1140 ms (no first snapshot)\n",
            "   tcp 120 ms, handshake 480 ms, auth 300 ms, exec 200 ms"
        )
    );
}

#[test]
fn a_failure_before_tcp_connect_names_the_tcp_stage() {
    let (mut timeline, _) = timeline(4);
    let attempt = timeline.begin();
    timeline.failed(Some(attempt), ReconnectFailure::Transport);
    assert_eq!(
        timeline.report(),
        concat!(
            "Reconnect timeline (1 recent attempt, oldest first):\n",
            "1. initial connect: failed at tcp after 0 ms (transport error)\n",
            "   no stage completed"
        )
    );
}

#[test]
fn a_late_failure_cannot_overwrite_the_verdict() {
    let (mut timeline, clock) = timeline(4);
    let attempt = timeline.begin();
    clock.advance(200);
    timeline.mark(Some(attempt), ReconnectStage::TcpConnect);
    timeline.succeeded(Some(attempt));
    timeline.failed(Some(attempt), ReconnectFailure::Bridge);
    assert_eq!(
        timeline.report(),
        concat!(
            "Reconnect timeline (1 recent attempt, oldest first):\n",
            "1. initial connect: connected in 200 ms\n",
            "   tcp 200 ms, first snapshot 0 ms"
        )
    );
}

#[test]
fn marks_from_another_attempt_cannot_reach_the_active_one() {
    let (mut timeline, clock) = timeline(4);
    let superseded = timeline.begin();
    timeline.failed(Some(superseded), ReconnectFailure::Bridge);
    let active = timeline.begin();
    clock.advance(100);
    // A roster refresh or host check carries no attempt, and a caller that was
    // told to stop carries the one the session has already replaced.
    timeline.mark(None, ReconnectStage::Handshake);
    timeline.mark(Some(superseded), ReconnectStage::Exec);
    timeline.failed(Some(superseded), ReconnectFailure::Timeout);
    clock.advance(50);
    timeline.mark(Some(active), ReconnectStage::TcpConnect);
    timeline.succeeded(Some(active));
    assert_eq!(
        timeline.report(),
        concat!(
            "Reconnect timeline (2 recent attempts, oldest first):\n",
            "1. initial connect: failed at tcp after 0 ms (no first snapshot)\n",
            "   no stage completed\n",
            "2. transport error: connected in 150 ms\n",
            "   tcp 150 ms, first snapshot 0 ms"
        )
    );
}

#[test]
fn work_outside_an_attempt_records_nothing() {
    let (mut timeline, clock) = timeline(4);
    timeline.mark(None, ReconnectStage::TcpConnect);
    clock.advance(30);
    timeline.succeeded(None);
    timeline.failed(None, ReconnectFailure::Bridge);
    assert_eq!(timeline.report(), "");
}

#[test]
fn the_window_evicts_the_oldest_attempt() {
    let (mut timeline, clock) = timeline(2);
    for duration in [10, 20, 30] {
        let attempt = timeline.begin();
        clock.advance(duration);
        timeline.succeeded(Some(attempt));
    }
    let report = timeline.report();
    assert_eq!(
        report,
        concat!(
            "Reconnect timeline (2 recent attempts, oldest first):\n",
            "1. transport error: connected in 20 ms\n",
            "   first snapshot 20 ms\n",
            "2. transport error: connected in 30 ms\n",
            "   first snapshot 30 ms"
        )
    );
    assert!(!report.contains("initial connect"));
}

#[test]
fn a_superseded_attempt_keeps_its_record_without_a_verdict() {
    let (mut timeline, clock) = timeline(4);
    let superseded = timeline.begin();
    clock.advance(75);
    timeline.mark(Some(superseded), ReconnectStage::TcpConnect);
    let active = timeline.begin();
    assert_eq!(
        timeline.report(),
        concat!(
            "Reconnect timeline (1 recent attempt, oldest first):\n",
            "1. initial connect: replaced before it reported\n",
            "   tcp 75 ms"
        )
    );
    clock.advance(100);
    timeline.mark(Some(active), ReconnectStage::TcpConnect);
    timeline.succeeded(Some(active));
    assert_eq!(
        timeline.report(),
        concat!(
            "Reconnect timeline (2 recent attempts, oldest first):\n",
            "1. initial connect: replaced before it reported\n",
            "   tcp 75 ms\n",
            "2. transport error: connected in 100 ms\n",
            "   tcp 100 ms, first snapshot 0 ms"
        )
    );
}

#[test]
fn a_failed_attempt_reports_the_category_and_no_fingerprint() {
    let (mut timeline, clock) = timeline(4);
    let attempt = timeline.begin();
    clock.advance(400);
    timeline.mark(Some(attempt), ReconnectStage::TcpConnect);
    clock.advance(200);
    let error = SshError::ChangedHost {
        fingerprint: "SHA256:changedkeychangedkeychangedkey".into(),
    };
    timeline.failed(Some(attempt), ReconnectFailure::from(&error));
    let report = timeline.report();
    assert!(report.contains("failed at handshake after 600 ms (host key refused)"));
    assert!(!report.contains("SHA256"));
}
