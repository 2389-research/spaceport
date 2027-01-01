// ABOUTME: Exercises the reconnect timeline that Copy connection diagnostics prints.
// ABOUTME: A step clock gives every stage duration without waiting on time.
use super::*;
use crate::reconnect::{
    Clock, EndpointKey, LinkId, ReconnectCause, ReconnectFailure, ReconnectStage, ReconnectTimeline,
};
use crate::ssh::{SshError, SshHost};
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
    let attempt = timeline.begin(None);
    clock.advance(50);
    timeline.mark(Some(attempt), ReconnectStage::TcpConnect);
    assert_eq!(timeline.report(), "");
}

#[test]
fn a_full_attempt_reports_every_stage_and_the_total() {
    let (mut timeline, clock) = timeline(4);
    let attempt = timeline.begin(None);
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
    let attempt = timeline.begin(None);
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
    let attempt = timeline.begin(None);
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
    let attempt = timeline.begin(None);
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
    let attempt = timeline.begin(None);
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
    let superseded = timeline.begin(None);
    timeline.failed(Some(superseded), ReconnectFailure::Bridge);
    let active = timeline.begin(None);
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
        let attempt = timeline.begin(None);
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
    let superseded = timeline.begin(None);
    clock.advance(75);
    timeline.mark(Some(superseded), ReconnectStage::TcpConnect);
    timeline.discard(Some(superseded));
    let active = timeline.begin(None);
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
    let attempt = timeline.begin(None);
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

#[test]
fn a_deliberately_dropped_attempt_is_replaced_rather_than_failed() {
    let (mut timeline, clock) = timeline(4);
    let attempt = timeline.begin(None);
    clock.advance(75);
    timeline.mark(Some(attempt), ReconnectStage::TcpConnect);
    timeline.discard(Some(attempt));
    // The bridge loss a dropped session would otherwise report cannot reopen it.
    timeline.failed(Some(attempt), ReconnectFailure::Bridge);
    assert_eq!(
        timeline.report(),
        concat!(
            "Reconnect timeline (1 recent attempt, oldest first):\n",
            "1. initial connect: replaced before it reported\n",
            "   tcp 75 ms"
        )
    );
}

#[test]
fn a_discard_from_another_attempt_cannot_end_the_active_one() {
    let (mut timeline, clock) = timeline(4);
    let superseded = timeline.begin(None);
    timeline.discard(Some(superseded));
    let active = timeline.begin(None);
    clock.advance(80);
    timeline.discard(Some(superseded));
    clock.advance(20);
    timeline.succeeded(Some(active));
    assert_eq!(
        timeline.report(),
        concat!(
            "Reconnect timeline (2 recent attempts, oldest first):\n",
            "1. initial connect: replaced before it reported\n",
            "   no stage completed\n",
            "2. transport error: connected in 100 ms\n",
            "   first snapshot 100 ms"
        )
    );
}

#[test]
fn a_named_cause_opens_the_next_attempt_and_says_why() {
    let (mut timeline, clock) = timeline(4);
    let first = timeline.begin(None);
    clock.advance(100);
    timeline.succeeded(Some(first));
    timeline.note_cause(ReconnectCause::NetworkChange);
    let second = timeline.begin(Some(LinkId::DEFAULT));
    clock.advance(240);
    timeline.succeeded(Some(second));
    assert_eq!(
        timeline.report(),
        concat!(
            "Reconnect timeline (2 recent attempts, oldest first):\n",
            "1. initial connect: connected in 100 ms\n",
            "   first snapshot 100 ms\n",
            "2. network changed: connected in 240 ms\n",
            "   first snapshot 240 ms"
        )
    );
}

#[test]
fn the_first_cause_stands_while_the_link_is_still_unproven() {
    let (mut timeline, clock) = timeline(4);
    timeline.note_cause(ReconnectCause::AppResume);
    // The probe that then finds the link dead names its own cause too, and the
    // attempt that follows still reads as the resume that made the link suspect.
    timeline.note_cause(ReconnectCause::KeepaliveExpired);
    let attempt = timeline.begin(Some(LinkId::DEFAULT));
    clock.advance(70);
    timeline.failed(Some(attempt), ReconnectFailure::Transport);
    assert_eq!(
        timeline.report(),
        concat!(
            "Reconnect timeline (1 recent attempt, oldest first):\n",
            "1. app resumed: failed at tcp after 70 ms (transport error)\n",
            "   no stage completed"
        )
    );
}

#[test]
fn a_probe_that_answers_withdraws_the_cause_it_was_proving() {
    let (mut timeline, clock) = timeline(4);
    let first = timeline.begin(None);
    clock.advance(90);
    timeline.succeeded(Some(first));
    let note = timeline.note_cause(ReconnectCause::NetworkChange);
    timeline.withdraw_cause(note);
    let second = timeline.begin(Some(LinkId::DEFAULT));
    clock.advance(60);
    timeline.succeeded(Some(second));
    assert_eq!(
        timeline.report(),
        concat!(
            "Reconnect timeline (2 recent attempts, oldest first):\n",
            "1. initial connect: connected in 90 ms\n",
            "   first snapshot 90 ms\n",
            "2. transport error: connected in 60 ms\n",
            "   first snapshot 60 ms"
        )
    );
}

#[test]
fn a_withdrawn_note_cannot_clear_the_cause_that_replaced_it() {
    let (mut timeline, clock) = timeline(4);
    let stale = timeline.note_cause(ReconnectCause::NetworkChange);
    timeline.withdraw_cause(stale);
    timeline.note_cause(ReconnectCause::KeepaliveExpired);
    timeline.withdraw_cause(stale);
    let attempt = timeline.begin(Some(LinkId::DEFAULT));
    clock.advance(40);
    timeline.succeeded(Some(attempt));
    assert!(
        timeline
            .report()
            .contains("1. keepalive expired: connected in 40 ms")
    );
}

#[test]
fn a_link_names_the_next_attempt_and_a_probe_retires_its_own_cause() {
    // The process keeps one timeline: the tests that name a cause on it take
    // turns, so the report holds these attempts and nothing else.
    let _turn = timeline_turn();
    let link = crate::liveness::Link::default();
    link.suspect(ReconnectCause::NetworkChange);
    link.settled();
    let answered = crate::reconnect::begin_attempt(Some(link.id()));
    crate::reconnect::attempt_succeeded(Some(answered));
    link.suspect(ReconnectCause::KeepaliveExpired);
    let silent = crate::reconnect::begin_attempt(Some(link.id()));
    crate::reconnect::attempt_succeeded(Some(silent));
    let report = crate::reconnect::diagnostic_reconnect_timeline();
    assert!(report.contains("initial connect: connected in"), "{report}");
    assert!(
        report.contains("keepalive expired: connected in"),
        "{report}"
    );
    assert!(!report.contains("network changed"), "{report}");
}

#[test]
fn concurrent_links_and_attempts_do_not_erase_or_abandon_each_other() {
    let (mut timeline, clock) = timeline(4);
    let link_a = crate::liveness::Link::default();
    let link_b = crate::liveness::Link::default();

    // Both retained links observe the same network change; link B's probe answers
    // while link A still needs to reconnect.
    link_a.suspect_on(&mut timeline, ReconnectCause::NetworkChange);
    link_b.suspect_on(&mut timeline, ReconnectCause::AppResume);
    link_b.settled_on(&mut timeline);

    // Concurrent attempts from two sessions run without abandoning each other.
    let attempt_a = timeline.begin(Some(link_a.id()));
    clock.advance(50);
    let attempt_b = timeline.begin(Some(link_b.id()));
    assert_eq!(timeline.report(), "");

    clock.advance(40);
    timeline.mark(Some(attempt_a), ReconnectStage::TcpConnect);
    clock.advance(30);
    timeline.mark(Some(attempt_b), ReconnectStage::TcpConnect);
    clock.advance(20);
    timeline.succeeded(Some(attempt_b));
    clock.advance(10);
    timeline.succeeded(Some(attempt_a));

    assert_eq!(
        timeline.report(),
        concat!(
            "Reconnect timeline (2 recent attempts, oldest first):\n",
            "1. initial connect: connected in 90 ms\n",
            "   tcp 70 ms, first snapshot 20 ms\n",
            "2. network changed: connected in 150 ms\n",
            "   tcp 90 ms, first snapshot 60 ms"
        )
    );
}

fn endpoint(host: &str) -> EndpointKey {
    EndpointKey::new(
        &SshHost {
            hostname: host.into(),
            port: 22,
            username: "dev".into(),
            fingerprint: Some(format!("SHA256:{host}")),
        },
        "default",
    )
}

#[test]
fn another_link_does_not_inherit_a_closed_or_dropped_links_cause() {
    let (mut timeline, clock) = timeline(4);
    let link_b = crate::liveness::Link::default();
    let link_c = crate::liveness::Link::default();

    // Link B notes a cause and closes without reconnecting; link C must not inherit it.
    link_b.suspect_on(&mut timeline, ReconnectCause::NetworkChange);
    let attempt_c = timeline.begin(Some(link_c.id()));
    clock.advance(30);
    timeline.succeeded(Some(attempt_c));

    timeline.withdraw_link(link_b.id());
    let after_close = timeline.begin(Some(link_b.id()));
    clock.advance(20);
    timeline.succeeded(Some(after_close));

    assert_eq!(
        timeline.report(),
        concat!(
            "Reconnect timeline (2 recent attempts, oldest first):\n",
            "1. initial connect: connected in 30 ms\n",
            "   first snapshot 30 ms\n",
            "2. transport error: connected in 20 ms\n",
            "   first snapshot 20 ms"
        )
    );
}

#[test]
fn dropping_a_link_cleans_up_its_cause_and_endpoints_keep_causes_isolated() {
    let (mut timeline, clock) = timeline(4);
    let host_a = endpoint("host-a.example");
    let host_b = endpoint("host-b.example");
    let host_c = endpoint("host-c.example");

    let link_a = crate::liveness::Link::default();
    let a1 = timeline.begin_for_endpoint(host_a.clone(), link_a.id());
    clock.advance(10);
    timeline.succeeded(Some(a1));

    let link_b = crate::liveness::Link::default();
    let b1 = timeline.begin_for_endpoint(host_b.clone(), link_b.id());
    clock.advance(10);
    timeline.succeeded(Some(b1));

    // Link A becomes suspect after transport loss; link B becomes suspect and closes.
    link_a.suspect_on(&mut timeline, ReconnectCause::AppResume);
    link_b.suspect_on(&mut timeline, ReconnectCause::NetworkChange);
    timeline.withdraw_link(link_b.id());

    // Opening host C must inherit neither A's nor B's cause.
    let link_c = crate::liveness::Link::default();
    let c1 = timeline.begin_for_endpoint(host_c, link_c.id());
    clock.advance(15);
    timeline.succeeded(Some(c1));

    // Reconnecting host A still takes A's own standing cause.
    let link_a2 = crate::liveness::Link::default();
    let a2 = timeline.begin_for_endpoint(host_a, link_a2.id());
    clock.advance(25);
    timeline.succeeded(Some(a2));

    assert_eq!(
        timeline.report(),
        concat!(
            "Reconnect timeline (4 recent attempts, oldest first):\n",
            "1. initial connect: connected in 10 ms\n",
            "   first snapshot 10 ms\n",
            "2. transport error: connected in 10 ms\n",
            "   first snapshot 10 ms\n",
            "3. transport error: connected in 15 ms\n",
            "   first snapshot 15 ms\n",
            "4. app resumed: connected in 25 ms\n",
            "   first snapshot 25 ms"
        )
    );

    // On the process-wide timeline, dropping an un-lost link withdraws its own cause.
    let _turn = timeline_turn();
    let dropped_b = crate::liveness::Link::default();
    let dropped_b_id = dropped_b.id();
    dropped_b.suspect(ReconnectCause::Slept);
    drop(dropped_b);

    let after_drop = crate::reconnect::begin_attempt(Some(dropped_b_id));
    crate::reconnect::attempt_succeeded(Some(after_drop));
    let report = crate::reconnect::diagnostic_reconnect_timeline();
    assert!(!report.contains("slept"), "{report}");
}
