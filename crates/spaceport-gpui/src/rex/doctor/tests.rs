// ABOUTME: Snapshot a healthy device, a disconnected one and a mixed fleet.
// ABOUTME: Prove a report names no address, path, account, label or terminal text.
#![allow(
    clippy::unwrap_used,
    reason = "2026-12-13: fixture setup and assertions must fail on unexpected errors"
)]
use super::*;
use crate::rex::{Monitor, tests::sample};
use serde_json::json;
use spaceport_control_protocol::protocol::rex::{
    RecoveryOutcome, Scope, State, Transport, Verdict,
};

/// A pin for `Host::new`: this computer's socket, one peer identity.
fn pin() -> Vec<u8> {
    serde_json::to_vec(&json!({
        "account": "private-account", "api_revision": 31, "host_id": "private-host",
        "endpoint": "unix:///Users/clint/private/rex.sock",
        "instance_id": "instance", "rex_version": "1.0.1",
        "principal": {"kind": "peer", "transport": "unix", "uid": 501, "gid": 20}
    }))
    .unwrap()
}

fn saved(target: &str, label: &str) -> Host {
    Host::new(target, label, &pin()).unwrap()
}

/// The report the app would answer with at `now`, from these saved devices
/// and monitors.
fn doctor_at(
    cx: &mut gpui::TestAppContext,
    hosts: Vec<Host>,
    monitors: Vec<Monitor>,
    now: u64,
) -> Doctor {
    let mut answer = None;
    cx.update(|cx| {
        cx.set_global(RexDevices::with_hosts(hosts));
        for monitor in monitors {
            monitor.register(cx);
        }
        answer = Some(diagnose_at(None, now, cx));
    });
    match answer.unwrap() {
        Answer::Report(doctor) => *doctor,
        Answer::Unknown => panic!("no device matched"),
    }
}

#[gpui::test]
fn a_healthy_device_reports_its_version_and_channels(cx: &mut gpui::TestAppContext) {
    let target = "unix:///Users/clint/private/rex.sock";
    let mut monitor = Monitor {
        device: Some(target.into()),
        ..Monitor::default()
    };
    monitor.publish(sample());
    let observed = monitor.observation.as_ref().unwrap().observed_at;
    let doctor = doctor_at(cx, vec![saved(target, "Lab")], vec![monitor], observed + 90);
    let device = &doctor.report.devices[0];
    assert_eq!(device.id, "d1");
    assert_eq!(device.label.as_deref(), Some("Lab"));
    assert_eq!(device.transport, Some(Transport::Local));
    assert_eq!(device.state, State::Live);
    assert_eq!(device.failure, None);
    assert_eq!(device.api_revision, Some(31));
    assert_eq!(device.rex_version.as_deref(), Some("1.0.1"));
    assert!(device.capability_gaps.is_empty());
    assert_eq!(device.sessions, Some(1));
    assert_eq!(device.blocks, Some(3));
    assert_eq!(device.last_verified.unwrap().age_seconds, 90);
    assert_eq!(device.channels.roster, State::Live);
    let report = doctor.finish();
    assert_eq!(report.verdict, Verdict::Healthy);
    assert_eq!(report.scope, Scope::Fleet);
    assert!(report.next_steps.is_empty());
}

#[gpui::test]
fn a_saved_device_that_never_connected_is_disconnected(cx: &mut gpui::TestAppContext) {
    let doctor = doctor_at(
        cx,
        vec![saved("unix:///run/user/501/rex.sock", "Office")],
        Vec::new(),
        100,
    );
    let report = doctor.finish();
    assert_eq!(report.verdict, Verdict::Degraded);
    let device = &report.devices[0];
    assert_eq!(device.id, "d1");
    assert_eq!(device.state, State::Disconnected);
    assert_eq!(device.channels.roster, State::Disconnected);
    assert_eq!(device.failure, None);
    assert!(device.recovery.is_empty());
    assert_eq!(device.last_verified, None);
    assert_eq!(device.api_revision, None);
    assert_eq!(report.next_steps.len(), 1);
    assert!(report.next_steps[0].starts_with("d1: "));
}

#[gpui::test]
fn a_mixed_fleet_names_the_failed_device_and_keeps_the_healthy_one(cx: &mut gpui::TestAppContext) {
    let live = "unix:///run/user/501/live.sock";
    let lost = "unix:///run/user/501/lost.sock";
    let mut healthy = Monitor {
        device: Some(live.into()),
        ..Monitor::default()
    };
    healthy.publish(sample());
    let mut stale = Monitor {
        device: Some(lost.into()),
        ..Monitor::default()
    };
    stale.publish(sample());
    stale.fail(Failure::Unreachable);
    let doctor = doctor_at(
        cx,
        vec![saved(live, "Live"), saved(lost, "Lost")],
        vec![healthy, stale],
        100,
    );
    let report = doctor.finish();
    // One device failed, so the answer is a failure that names both.
    assert_eq!(report.verdict, Verdict::Failed);
    assert_eq!(report.devices.len(), 2);
    assert_eq!(report.devices[0].state, State::Live);
    assert_eq!(report.devices[0].failure, None);
    assert_eq!(report.devices[1].state, State::Stale);
    assert_eq!(report.devices[1].failure, Some(Failure::StaleRoster));
    assert_eq!(report.next_steps.len(), 1);
    assert!(report.next_steps[0].starts_with("d2: "), "{report:?}");
    assert!(report.next_steps[0].contains("reconnect"), "{report:?}");
}

#[gpui::test]
fn a_report_names_no_address_path_account_or_terminal_text(cx: &mut gpui::TestAppContext) {
    let target = "unix:///Users/clint/private/rex.sock";
    let mut monitor = Monitor {
        device: Some(target.into()),
        ..Monitor::default()
    };
    monitor.publish(sample());
    let doctor = doctor_at(
        cx,
        vec![saved(target, "/Users/clint/private")],
        vec![monitor],
        100,
    );
    let report = doctor.finish();
    let text = serde_json::to_string(&report).unwrap();
    for private in [
        "unix://",
        "/Users/clint",
        ".sock",
        "private-account",
        "private-host",
        "instance",
        "guest",
        "web",
        "site",
        "build",
        "docs",
        "\u{1b}",
    ] {
        assert!(!text.contains(private), "{private} in {text}");
    }
    // The saved label was a path, so the device is named by its run-local ID.
    assert_eq!(report.devices[0].label, None);
    assert_eq!(report.devices[0].id, "d1");
}

#[gpui::test]
fn a_device_is_named_by_id_label_or_saved_address(cx: &mut gpui::TestAppContext) {
    let target = "unix:///run/user/501/rex.sock";
    cx.update(|cx| {
        cx.set_global(RexDevices::with_hosts(vec![saved(target, "Lab")]));
        for name in ["d1", "lab", target] {
            let Answer::Report(doctor) = diagnose(Some(name), cx) else {
                panic!("`{name}` matched no device");
            };
            assert_eq!(doctor.report.scope, Scope::Device);
            assert_eq!(doctor.report.devices.len(), 1);
            assert_eq!(doctor.report.devices[0].label.as_deref(), Some("Lab"));
        }
        assert!(matches!(diagnose(Some("d2"), cx), Answer::Unknown));
    });
}

#[gpui::test]
fn a_probe_reports_version_latency_and_its_own_failure(cx: &mut gpui::TestAppContext) {
    let target = "unix:///run/user/501/rex.sock";
    let mut doctor = doctor_at(cx, vec![saved(target, "Lab")], Vec::new(), 100);
    // A device that is not connected is the one a probe may read again.
    assert_eq!(doctor.jobs().len(), 1);
    doctor.record(
        0,
        ProbeOutcome::Ok {
            api_revision: 30,
            rex_version: "1.0.0".into(),
            sessions: 2,
            blocks: 4,
            milliseconds: 12,
        },
    );
    let device = &doctor.report.devices[0];
    assert_eq!(device.api_revision, Some(30));
    assert_eq!(device.rex_version.as_deref(), Some("1.0.0"));
    assert_eq!(device.sessions, Some(2));
    assert_eq!(device.latency_ms, Some(12));
    assert_eq!(device.probe.result, Some(ProbeResult::Ok));

    // A bound that runs out before a device is read says so, and leaves the
    // device's own state alone.
    let mut unreached = doctor_at(
        cx,
        vec![saved("unix:///run/user/501/second.sock", "Second")],
        Vec::new(),
        100,
    );
    unreached.timeout();
    let device = &unreached.report.devices[0];
    assert_eq!(device.probe.result, Some(ProbeResult::Timeout));
    assert_eq!(device.state, State::Disconnected);
    assert_eq!(device.failure, None);
}

#[gpui::test]
fn a_live_device_is_not_probed_again(cx: &mut gpui::TestAppContext) {
    let target = "unix:///run/user/501/live.sock";
    let mut monitor = Monitor {
        device: Some(target.into()),
        ..Monitor::default()
    };
    monitor.publish(sample());
    let doctor = doctor_at(cx, vec![saved(target, "Live")], vec![monitor], 100);
    assert!(doctor.jobs().is_empty());
    let report = doctor.finish();
    assert_eq!(
        report.devices[0].probe,
        Probe {
            ran: false,
            result: None
        }
    );
    assert_eq!(report.verdict, Verdict::Healthy);
}

#[gpui::test]
fn recovery_history_keeps_its_newest_entries(cx: &mut gpui::TestAppContext) {
    let mut monitor = Monitor::default();
    for _ in 0..20 {
        monitor.attempting();
    }
    monitor.publish(sample());
    let doctor = doctor_at(cx, Vec::new(), vec![monitor], 100);
    let records = &doctor.report.devices[0].recovery;
    assert_eq!(records.len(), MAX_RECOVERY);
    assert_eq!(records.last().unwrap().outcome, RecoveryOutcome::Connected);
    assert!(records.iter().all(|record| record.failure.is_none()));
}

#[test]
fn every_failure_has_one_class() {
    use spaceport_rex_client::control;
    for (error, expected) in [
        (Error::Untrusted, Failure::ChangedIdentity),
        (Error::Identity, Failure::ChangedIdentity),
        (Error::Incompatible(30), Failure::IncompatibleApi),
        (Error::Version, Failure::IncompatibleApi),
        (
            Error::MissingMethod("session.list"),
            Failure::IncompatibleApi,
        ),
        (
            Error::Control(control::Error::Denied),
            Failure::AuthorizationDenied,
        ),
        (
            Error::Control(control::Error::Refused(403)),
            Failure::AuthorizationDenied,
        ),
        (Error::Disconnected, Failure::Unreachable),
    ] {
        assert_eq!(failure(&error), expected, "{error}");
    }
}

#[test]
fn a_lost_channel_under_a_standing_roster_is_a_stale_roster() {
    let mut monitor = Monitor::default();
    monitor.publish(sample());
    monitor.fail(failure(&Error::Disconnected));
    assert_eq!(monitor.failure, Some(Failure::StaleRoster));
    assert!(monitor.health == Health::Stale);
    assert_eq!(
        monitor.recovery.back().map(|record| record.failure),
        Some(Some(Failure::StaleRoster))
    );

    // With no roster standing, the same error is an unreachable device.
    let mut unopened = Monitor::default();
    unopened.fail(failure(&Error::Disconnected));
    assert!(unopened.health == Health::Error);
    assert_eq!(unopened.failure, Some(Failure::Unreachable));
}
