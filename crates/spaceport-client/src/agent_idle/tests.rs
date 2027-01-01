// ABOUTME: Checks idle timing boundaries, missing history and identity across snapshots.
// ABOUTME: Uses actual Herdr wire snapshots with a caller-controlled observation clock.
use super::*;
use spaceport_protocol::AgentStatus;

fn fixture() -> ClientShellSnapshot {
    serde_json::from_str(include_str!(
        "../../../spaceport-protocol/tests/fixtures/endpoint-snapshot-v1.json"
    ))
    .unwrap()
}

fn report(
    tracker: &mut IdleTracker,
    snapshot: &mut ClientShellSnapshot,
    status: AgentStatus,
    seq: u64,
    time: u64,
) {
    snapshot.revision += 1;
    snapshot.agents[0].agent_status = status;
    snapshot.agents[0].state_change_seq = seq;
    tracker.observe(snapshot, time);
}

#[test]
fn witnessed_transition_and_unchanged_done_to_idle_keep_the_start() {
    let mut tracker = IdleTracker::default();
    let mut snapshot = fixture();
    report(&mut tracker, &mut snapshot, AgentStatus::Working, 4, 1);
    report(&mut tracker, &mut snapshot, AgentStatus::Done, 5, 1200);
    report(&mut tracker, &mut snapshot, AgentStatus::Idle, 5, 9000);
    assert_eq!(
        tracker.get("w1:p1"),
        Some(IdleObservation {
            first_observed_ms: 1200,
            onset_observed: true
        })
    );
}

#[test]
fn discovery_and_changed_sequence_after_gap_only_bound_the_start() {
    let mut tracker = IdleTracker::default();
    let mut snapshot = fixture();
    report(&mut tracker, &mut snapshot, AgentStatus::Idle, 8, 15);
    tracker.interrupt();
    report(&mut tracker, &mut snapshot, AgentStatus::Done, 8, 200);
    assert_eq!(
        tracker.get("w1:p1"),
        Some(IdleObservation {
            first_observed_ms: 15,
            onset_observed: false
        })
    );
    report(&mut tracker, &mut snapshot, AgentStatus::Working, 9, 250);
    tracker.interrupt();
    report(&mut tracker, &mut snapshot, AgentStatus::Idle, 10, 300);
    assert_eq!(
        tracker.get("w1:p1"),
        Some(IdleObservation {
            first_observed_ms: 300,
            onset_observed: false
        })
    );
}

#[test]
fn reappearance_replacement_and_restart_never_inherit_idle_evidence() {
    let mut tracker = IdleTracker::default();
    let mut snapshot = fixture();
    report(&mut tracker, &mut snapshot, AgentStatus::Working, 4, 1);
    snapshot.boot_id = "next".into();
    report(&mut tracker, &mut snapshot, AgentStatus::Idle, 4, 2);
    assert_eq!(
        tracker.get("w1:p1"),
        Some(IdleObservation {
            first_observed_ms: 2,
            onset_observed: false
        })
    );
    snapshot.agents[0].agent = Some("replacement".into());
    report(&mut tracker, &mut snapshot, AgentStatus::Idle, 4, 3);
    assert_eq!(tracker.get("w1:p1").map(|o| o.first_observed_ms), Some(3));
    snapshot.agents.clear();
    snapshot.revision += 1;
    tracker.observe(&snapshot, 4);
    assert_eq!(tracker.get("w1:p1"), None);
}

#[test]
fn idle_groups_use_the_last_confirmation_and_exclude_unplaced_recent_agents() {
    let start = 2500;
    let hour = 3_600_000;
    for (onset_observed, young) in [
        (false, IdleAgeGroup::Unplaced),
        (true, IdleAgeGroup::Recent),
    ] {
        let observed = IdleObservation {
            first_observed_ms: start,
            onset_observed,
        };
        assert_eq!(observed.group(start - 1), IdleAgeGroup::Unplaced);
        for (time, group) in [
            (start - 1, IdleAgeGroup::Unplaced),
            (start, IdleAgeGroup::Recent),
            (start + hour - 1, IdleAgeGroup::Recent),
            (start + hour, IdleAgeGroup::OneToFiveHours),
            (start + 5 * hour, IdleAgeGroup::FiveHoursOrMore),
        ] {
            assert_eq!(observed.minimum_group(time), group);
        }
        assert_eq!(observed.group(start + hour - 1), young);
        assert_eq!(observed.group(start + hour), IdleAgeGroup::OneToFiveHours);
        assert_eq!(
            observed.group(start + 5 * hour - 1),
            IdleAgeGroup::OneToFiveHours
        );
        assert_eq!(
            observed.group(start + 5 * hour),
            IdleAgeGroup::FiveHoursOrMore
        );
    }
}

#[test]
fn a_bad_clock_cannot_date_an_idle_spell() {
    let undated = IdleObservation {
        first_observed_ms: 0,
        onset_observed: false,
    };
    assert_eq!(undated.minimum_group(90_000_000), IdleAgeGroup::Unplaced);
    let mut tracker = IdleTracker::default();
    let mut s = fixture();
    report(&mut tracker, &mut s, AgentStatus::Working, 3, 70);
    report(&mut tracker, &mut s, AgentStatus::Idle, 4, 0);
    assert_eq!(tracker.get("w1:p1"), None);
    report(&mut tracker, &mut s, AgentStatus::Idle, 4, 90_000_000);
    let age = tracker.get("w1:p1").unwrap();
    assert_eq!(age.first_observed_ms, 90_000_000);
    assert!(!age.onset_observed);
}

#[test]
fn reconnects_need_a_sequence_and_new_work_always_ends_the_streak() {
    let mut tracker = IdleTracker::default();
    let mut s = fixture();
    for seq in [0, 42] {
        report(&mut tracker, &mut s, AgentStatus::Idle, seq, 100);
        tracker.interrupt();
        tracker.observe(&s, 20_000_100);
        let expected = if seq == 0 {
            IdleAgeGroup::Unplaced
        } else {
            IdleAgeGroup::FiveHoursOrMore
        };
        assert_eq!(tracker.get("w1:p1").unwrap().group(20_000_100), expected);
        for status in [
            AgentStatus::Working,
            AgentStatus::Blocked,
            AgentStatus::Unknown,
        ] {
            report(&mut tracker, &mut s, status, seq, 20_000_200);
            assert!(tracker.get("w1:p1").is_none());
            report(&mut tracker, &mut s, AgentStatus::Idle, seq, 20_000_300);
            let age = tracker.get("w1:p1").unwrap();
            assert_eq!(age.first_observed_ms, 20_000_300);
            assert_eq!(age.onset_observed, status != AgentStatus::Unknown);
        }
        tracker = IdleTracker::default();
    }
}

#[test]
fn a_reused_revision_only_keeps_agents_still_present() {
    let mut tracker = IdleTracker::default();
    let mut s = fixture();
    report(&mut tracker, &mut s, AgentStatus::Idle, 8, 100);
    let idle = tracker.get("w1:p1").unwrap();
    let mut gone = s.agents[0].clone();
    gone.pane_id = "gone".into();
    s.agents.push(gone);
    s.revision += 1;
    tracker.observe(&s, 200);
    tracker.interrupt();
    s.agents.pop();
    tracker.observe(&s, 300);
    assert_eq!(tracker.get("w1:p1"), Some(idle));
    assert_eq!(tracker.get("gone"), None);
}

#[test]
fn reconnect_starts_a_new_revision_stream_on_the_same_boot() {
    let mut tracker = IdleTracker::default();
    let mut s = fixture();
    let pane = "w1:p1";
    s.revision = 50;
    report(&mut tracker, &mut s, AgentStatus::Working, 7, 100);
    tracker.interrupt();
    s.revision = 0;
    report(&mut tracker, &mut s, AgentStatus::Idle, 8, 200);
    let idle = IdleObservation {
        first_observed_ms: 200,
        onset_observed: false,
    };
    assert_eq!(tracker.get(pane), Some(idle));
    assert!(tracker.change(pane).unwrap().previous.unwrap().across_gap);

    report(&mut tracker, &mut s, AgentStatus::Idle, 8, 300);
    s.revision = 0;
    report(&mut tracker, &mut s, AgentStatus::Working, 9, 400);
    assert_eq!(tracker.get(pane), Some(idle));
    tracker.interrupt();
    tracker.observe(&s, 500);
    assert_eq!(tracker.get(pane), None);
}

#[test]
fn history_only_extends_a_live_unwitnessed_spell() {
    let mut tracker = IdleTracker::default();
    let mut snapshot = fixture();
    let saved = IdleObservation {
        first_observed_ms: 12,
        onset_observed: true,
    };
    let pane = "w1:p1";
    tracker.restore(pane, saved, 18);
    assert_eq!(tracker.get(pane), None);
    report(&mut tracker, &mut snapshot, AgentStatus::Idle, 0, 30);
    tracker.restore(pane, saved, 18);
    assert_eq!(tracker.get(pane).unwrap().first_observed_ms, 30);
    report(&mut tracker, &mut snapshot, AgentStatus::Idle, 2, 40);
    tracker.restore(pane, saved, 11);
    assert_eq!(tracker.get(pane).unwrap().first_observed_ms, 40);
    tracker.restore(pane, saved, 18);
    assert_eq!(tracker.get(pane), Some(saved));
    assert!(tracker.change(pane).unwrap().idle_restored);
    report(&mut tracker, &mut snapshot, AgentStatus::Working, 3, 50);
    report(&mut tracker, &mut snapshot, AgentStatus::Idle, 4, 60);
    tracker.restore(pane, saved, 18);
    assert_eq!(tracker.get(pane).unwrap().first_observed_ms, 60);
    assert!(!tracker.change(pane).unwrap().idle_restored);
}

#[test]
fn diagnostics_keep_the_previous_report_only_for_the_same_agent() {
    let mut tracker = IdleTracker::default();
    let mut s = fixture();
    let pane = "w1:p1";
    report(&mut tracker, &mut s, AgentStatus::Idle, 7, 100);
    assert!(tracker.change(pane).unwrap().previous.is_none());
    report(&mut tracker, &mut s, AgentStatus::Done, 7, 120);
    report(&mut tracker, &mut s, AgentStatus::Done, 7, 130);
    let change = tracker.change(pane).unwrap();
    assert_eq!(change.observed_ms, 120);
    let previous = change.previous.unwrap();
    assert_eq!(previous.status, AgentStatus::Idle);
    assert_eq!(previous.sequence, 7);
    assert!(!previous.across_gap);

    tracker.interrupt();
    report(&mut tracker, &mut s, AgentStatus::Done, 9, 150);
    let previous = tracker.change(pane).unwrap().previous.unwrap();
    assert!(previous.across_gap);
    assert_eq!(previous.status, AgentStatus::Done);
    assert_eq!(previous.sequence, 7);
    s.agents[0].agent = Some("replacement".into());
    report(&mut tracker, &mut s, AgentStatus::Done, 9, 160);
    assert!(tracker.change(pane).unwrap().previous.is_none());
}
