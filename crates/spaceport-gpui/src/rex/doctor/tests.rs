// ABOUTME: Snapshot a healthy device, a disconnected one and a mixed fleet.
// ABOUTME: Prove a report names no address, path, account, label or terminal text.
#![allow(
    clippy::unwrap_used,
    reason = "2026-12-13: fixture setup and assertions must fail on unexpected errors"
)]
use super::*;
use crate::menu::devices::RexDevices;
use crate::rex::{Monitor, tests::sample};
use serde_json::json;
use spaceport_control_protocol::protocol::rex::{
    Ability, Action, RecoveryOutcome, Refusal, Scope, State, Transport, Verdict,
};

#[test]
fn a_saved_address_names_the_transport_it_reaches_rex_over() {
    assert_eq!(transport_of("local://"), Some(Transport::Local));
    assert_eq!(transport_of("unix:///tmp/rex.sock"), Some(Transport::Local));
    assert_eq!(transport_of("lab"), Some(Transport::Ssh));
    assert_eq!(
        transport_of("https://studio.example.ts.net"),
        Some(Transport::Tailscale)
    );
    assert_eq!(transport_of(""), None);
}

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
    let mut observation = sample();
    observation.facts.rex_version = target.into();
    monitor.publish(observation);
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
    assert_eq!(report.devices[0].rex_version.as_deref(), Some("redacted"));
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

#[gpui::test]
fn a_snapshot_alone_offers_reading_and_refuses_every_typing_action(cx: &mut gpui::TestAppContext) {
    let target = "unix:///run/user/501/rex.sock";
    let mut monitor = Monitor {
        device: Some(target.into()),
        ..Monitor::default()
    };
    // A verified roster with no screen sample and no attachment: reading is
    // proved, and nothing about a shell follows from the snapshot.
    monitor.publish(sample());
    let doctor = doctor_at(cx, vec![saved(target, "Lab")], vec![monitor], 100);
    let ability = |action| {
        doctor.report.devices[0]
            .abilities
            .iter()
            .find(|ability| ability.action == action)
            .and_then(|ability| ability.refusal)
    };
    assert_eq!(ability(Action::Observe), None);
    assert_eq!(ability(Action::Create), None);
    assert_eq!(ability(Action::Screens), Some(Refusal::NoSample));
    assert_eq!(ability(Action::Input), Some(Refusal::NoAttachment));
    assert_eq!(ability(Action::Resize), Some(Refusal::NoAttachment));
    assert_eq!(ability(Action::History), Some(Refusal::NoAttachment));
    // Every action is named once, in the order the report lists them.
    assert_eq!(
        doctor.report.devices[0]
            .abilities
            .iter()
            .map(|ability| ability.action)
            .collect::<Vec<_>>(),
        vec![
            Action::Observe,
            Action::Screens,
            Action::Input,
            Action::Resize,
            Action::History,
            Action::Create,
        ]
    );
}

#[test]
fn every_action_names_the_proof_it_needs() {
    let channels = |standing, roster, screens, input| Proof {
        standing,
        roster,
        screens,
        input,
    };
    let refused = |abilities: Vec<Ability>| {
        abilities
            .into_iter()
            .map(|ability| (ability.action, ability.refusal))
            .collect::<Vec<_>>()
    };
    // An attachment carries typing, fitting and history; nothing else does.
    assert_eq!(
        refused(abilities(channels(
            true,
            State::Live,
            Some(State::Live),
            Some(State::Live)
        ))),
        vec![
            (Action::Observe, None),
            (Action::Screens, None),
            (Action::Input, None),
            (Action::Resize, None),
            (Action::History, None),
            (Action::Create, None),
        ]
    );
    // With no roster, every action names that first: there is nothing to
    // attach to, whatever an attachment would carry.
    assert_eq!(
        refused(abilities(channels(
            false,
            State::Connecting,
            None,
            Some(State::Live)
        ))),
        vec![
            (Action::Observe, Some(Refusal::NoRoster)),
            (Action::Screens, Some(Refusal::NoRoster)),
            (Action::Input, Some(Refusal::NoRoster)),
            (Action::Resize, Some(Refusal::NoRoster)),
            (Action::History, Some(Refusal::NoRoster)),
            (Action::Create, Some(Refusal::NoRoster)),
        ]
    );
    // An earlier roster stands, so reading it stays offered and creation does not.
    assert_eq!(
        refused(abilities(channels(
            true,
            State::Stale,
            Some(State::Stale),
            Some(State::Stale)
        ))),
        vec![
            (Action::Observe, None),
            (Action::Screens, Some(Refusal::NoSample)),
            (Action::Input, Some(Refusal::NoAttachment)),
            (Action::Resize, Some(Refusal::NoAttachment)),
            (Action::History, Some(Refusal::NoAttachment)),
            (Action::Create, Some(Refusal::StaleRoster)),
        ]
    );
}

#[gpui::test]
fn a_reconnect_recomputes_the_actions_it_offers(cx: &mut gpui::TestAppContext) {
    let target = "unix:///run/user/501/rex.sock";
    let mut monitor = Monitor {
        device: Some(target.into()),
        ..Monitor::default()
    };
    monitor.publish(sample());
    monitor.fail(Failure::Unreachable);
    let stale = doctor_at(cx, vec![saved(target, "Lab")], vec![monitor], 100);
    let creation = |doctor: &Doctor| {
        doctor.report.devices[0]
            .abilities
            .iter()
            .find(|ability| ability.action == Action::Create)
            .and_then(|ability| ability.refusal)
    };
    assert_eq!(creation(&stale), Some(Refusal::StaleRoster));
    // The next epoch is a fresh monitor, as an instance change or a reconnect
    // installs one, and it answers from what that epoch verified.
    let mut reconnected = Monitor {
        device: Some(target.into()),
        ..Monitor::default()
    };
    reconnected.publish(sample());
    let live = doctor_at(cx, vec![saved(target, "Lab")], vec![reconnected], 100);
    assert_eq!(creation(&live), None);
}

#[gpui::test]
fn two_builds_side_by_side_each_answer_for_themselves(cx: &mut gpui::TestAppContext) {
    let live = "unix:///run/user/501/live.sock";
    let older = "unix:///run/user/501/older.sock";
    let mut healthy = Monitor {
        device: Some(live.into()),
        ..Monitor::default()
    };
    healthy.publish(sample());
    let mut doctor = doctor_at(
        cx,
        vec![saved(live, "Live"), saved(older, "Older")],
        vec![healthy],
        100,
    );
    // The older build answers with another api revision, so only its own
    // device is refused: the live one keeps every action it proved.
    let index = doctor
        .jobs()
        .iter()
        .find(|job| job.target == older)
        .map(|job| job.index)
        .unwrap();
    doctor.record(
        index,
        ProbeOutcome::Failed {
            failure: Failure::IncompatibleApi,
            speaks: None,
        },
    );
    let report = doctor.finish();
    assert_eq!(report.verdict, Verdict::Failed);
    let device = |label: &str| {
        report
            .devices
            .iter()
            .find(|device| device.label.as_deref() == Some(label))
            .unwrap()
    };
    let live = device("Live");
    assert_eq!(live.api_revision, Some(31));
    assert_eq!(live.failure, None);
    assert!(
        live.abilities
            .iter()
            .any(|ability| ability.refusal.is_none()),
        "{report:?}"
    );
    let older = device("Older");
    assert_eq!(older.failure, Some(Failure::IncompatibleApi));
    assert_eq!(older.api_revision, None);
    assert!(
        older
            .abilities
            .iter()
            .all(|ability| ability.refusal.is_some()),
        "{report:?}"
    );
}

#[gpui::test]
fn a_refused_handshake_names_which_build_is_older(cx: &mut gpui::TestAppContext) {
    let older = "unix:///run/user/501/older.sock";
    let newer = "unix:///run/user/501/newer.sock";
    let silent = "unix:///run/user/501/silent.sock";
    let mut doctor = doctor_at(
        cx,
        vec![
            saved(older, "Older"),
            saved(newer, "Newer"),
            saved(silent, "Silent"),
        ],
        Vec::new(),
        100,
    );
    let index = |doctor: &Doctor, target: &str| {
        doctor
            .jobs()
            .iter()
            .find(|job| job.target == target)
            .map(|job| job.index)
            .unwrap()
    };
    // Three servers that share no revision with this one: two that name the
    // range they speak, and one that refuses without naming any.
    for (target, speaks) in [
        (older, Some(Span { low: 0, high: 30 })),
        (newer, Some(Span { low: 40, high: 69 })),
        (silent, None),
    ] {
        let index = index(&doctor, target);
        doctor.record(
            index,
            ProbeOutcome::Failed {
                failure: Failure::IncompatibleApi,
                speaks,
            },
        );
    }
    let report = doctor.finish();
    assert_eq!(report.devices[0].speaks, Some(Span { low: 0, high: 30 }));
    assert_eq!(report.devices[1].speaks, Some(Span { low: 40, high: 69 }));
    assert_eq!(report.devices[2].speaks, None);
    // The step says which side is behind only when the server named its range.
    assert_eq!(
        report.next_steps,
        vec![
            "d1: that Rex server speaks api 0 to 30 and Spaceport needs 31; update Rex there."
                .to_owned(),
            "d2: that Rex server speaks api 40 to 69 and Spaceport needs 31; update Spaceport."
                .to_owned(),
            "d3: update Rex there or this Spaceport; they share no API revision, or that Rex lacks a method this app needs."
                .to_owned(),
        ]
    );
}

/// An SSH probe wraps the handshake's refusal, and the range the server named
/// still reaches the report through that wrapper.
#[test]
fn the_span_a_refused_handshake_names_survives_the_ssh_wrapper() {
    let span = Span { low: 40, high: 69 };
    let ssh = Error::Ssh(spaceport_rex_client::ssh::Error::InvalidPin(Box::new(
        Error::NoSharedRevision(Some(span)),
    )));
    assert_eq!(speaks(&ssh), Some(span));
    // A refusal that named no range stays unnamed through the same wrapper.
    let silent = Error::Ssh(spaceport_rex_client::ssh::Error::InvalidPin(Box::new(
        Error::NoSharedRevision(None),
    )));
    assert_eq!(speaks(&silent), None);
    assert_eq!(speaks(&Error::NoSharedRevision(Some(span))), Some(span));
    assert_eq!(speaks(&Error::Identity), None);
}

#[test]
fn every_failure_has_one_class() {
    use spaceport_rex_client::control;
    for (error, expected) in [
        (Error::Untrusted, Failure::ChangedIdentity),
        (Error::Identity, Failure::ChangedIdentity),
        (
            Error::Ssh(spaceport_rex_client::ssh::Error::Identity),
            Failure::ChangedIdentity,
        ),
        (Error::Incompatible(30), Failure::IncompatibleApi),
        (
            Error::Ssh(spaceport_rex_client::ssh::Error::InvalidPin(Box::new(
                Error::NoSharedRevision(None),
            ))),
            Failure::IncompatibleApi,
        ),
        (
            Error::Ssh(spaceport_rex_client::ssh::Error::InvalidPin(Box::new(
                Error::Incompatible(30),
            ))),
            Failure::IncompatibleApi,
        ),
        (Error::NoSharedRevision(None), Failure::IncompatibleApi),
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
        // A server that answers but lacks a method is a version difference,
        // never an unreachable device.
        (
            Error::Control(control::Error::Unsupported),
            Failure::IncompatibleApi,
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
    assert_eq!(monitor.session.failure(), Some(Failure::StaleRoster));
    assert!(monitor.session.health() == Health::Stale);
    assert_eq!(
        monitor.recovery.back().map(|record| record.failure),
        Some(Some(Failure::StaleRoster))
    );

    // With no roster standing, the same error is an unreachable device.
    let mut unopened = Monitor::default();
    unopened.fail(failure(&Error::Disconnected));
    assert!(unopened.session.health() == Health::Error);
    assert_eq!(unopened.session.failure(), Some(Failure::Unreachable));
}

#[gpui::test]
fn a_build_mismatch_names_itself_and_withdraws_what_it_never_proved(cx: &mut gpui::TestAppContext) {
    let fresh = "unix:///run/user/501/fresh.sock";
    let standing = "unix:///run/user/501/standing.sock";
    let mut fresh_monitor = Monitor {
        device: Some(fresh.into()),
        ..Monitor::default()
    };
    // A revision or method mismatch verifies no roster, so every action says
    // which proof it lacks rather than reading anything from the other build.
    fresh_monitor.fail(Failure::IncompatibleApi);
    let mut standing_monitor = Monitor {
        device: Some(standing.into()),
        ..Monitor::default()
    };
    standing_monitor.publish(sample());
    // The earlier verified roster stands while the reconnect refused the
    // revision: reading it stays offered and asking Rex for more does not.
    standing_monitor.fail(Failure::IncompatibleApi);
    let doctor = doctor_at(
        cx,
        vec![saved(fresh, "Fresh"), saved(standing, "Standing")],
        vec![fresh_monitor, standing_monitor],
        100,
    );
    let device = |label: &str| {
        doctor
            .report
            .devices
            .iter()
            .find(|device| device.label.as_deref() == Some(label))
            .unwrap()
    };
    let refusal = |device: &Device, action: Action| {
        device
            .abilities
            .iter()
            .find(|ability| ability.action == action)
            .and_then(|ability| ability.refusal)
    };
    let fresh = device("Fresh");
    assert_eq!(fresh.failure, Some(Failure::IncompatibleApi));
    assert_eq!(fresh.api_revision, None);
    assert_eq!(fresh.state, State::Error);
    assert!(
        fresh
            .abilities
            .iter()
            .all(|ability| ability.refusal.is_some()),
        "{fresh:?}"
    );
    let standing = device("Standing");
    assert_eq!(standing.failure, Some(Failure::IncompatibleApi));
    assert_eq!(standing.api_revision, Some(31));
    assert_eq!(standing.state, State::Stale);
    assert_eq!(refusal(standing, Action::Observe), None);
    assert_eq!(
        refusal(standing, Action::Create),
        Some(Refusal::StaleRoster)
    );
    assert_eq!(
        refusal(standing, Action::Input),
        Some(Refusal::NoAttachment)
    );
}

#[gpui::test]
fn a_probe_reports_only_release_and_preview_numbers(cx: &mut gpui::TestAppContext) {
    let target = "unix:///run/user/501/rex.sock";
    for (version, shown) in [
        ("1.2.0", "1.2.0"),
        ("1.1.0-preview.4", "1.1.0-preview.4"),
        ("private-account", "redacted"),
        ("1.2.0-preview.private", "redacted"),
        ("192.0.2.1", "redacted"),
        ("1.2.0+private-host", "redacted"),
    ] {
        let mut doctor = doctor_at(cx, vec![saved(target, "Lab")], Vec::new(), 100);
        doctor.record(
            0,
            ProbeOutcome::Ok {
                api_revision: 31,
                rex_version: version.into(),
                sessions: 1,
                blocks: 1,
                milliseconds: 1,
            },
        );
        let report = doctor.finish();
        assert_eq!(report.devices[0].rex_version.as_deref(), Some(shown));
        assert_eq!(report.devices[0].api_revision, Some(31));
    }
}

/// The doctor reports the same resume read the pane details page words, and
/// says what the answer is worth once, however many devices hold one.
#[gpui::test]
fn a_device_holds_the_resume_report_the_details_page_words(cx: &mut gpui::TestAppContext) {
    use spaceport_backend::resume::{Gap, Reason, Report, Resume, Terminal};
    let target = "unix:///Users/clint/private/rex.sock";
    let mut monitor = Monitor {
        device: Some(target.into()),
        ..Monitor::default()
    };
    monitor.publish(sample());
    let report = Report {
        session_id: "s".into(),
        label: "web".into(),
        terminals: vec![
            Terminal {
                block_id: "b-4f2a".into(),
                label: Some("claude".into()),
                resume: Resume::Expected {
                    program: "claude".into(),
                },
            },
            Terminal {
                block_id: "b-9c31".into(),
                label: Some("vim".into()),
                resume: Resume::Shell {
                    program: "vim".into(),
                    reason: Reason::Untrusted,
                },
            },
            Terminal {
                block_id: "b-1c07".into(),
                label: Some("shell".into()),
                resume: Resume::Unknown { gap: Gap::NoRecord },
            },
        ],
    };
    monitor.resume = Some(report.clone());
    let observed = monitor.observation.as_ref().unwrap().observed_at;
    let doctor = doctor_at(cx, vec![saved(target, "Lab")], vec![monitor], observed + 90);
    let device = &doctor.report.devices[0];
    assert_eq!(device.resume.as_ref(), Some(&report));
    let counts = device.resume.as_ref().unwrap().counts();
    assert_eq!((counts.expected, counts.shell, counts.unknown), (1, 1, 1));
    let report = doctor.finish();
    assert_eq!(
        report.next_steps,
        vec!["resume is a hint — check the panes after a restart".to_owned()]
    );
    // A report with no resume read behind it adds no step.
    let mut monitor = Monitor {
        device: Some(target.into()),
        ..Monitor::default()
    };
    monitor.publish(sample());
    let observed = monitor.observation.as_ref().unwrap().observed_at;
    let doctor = doctor_at(cx, vec![saved(target, "Lab")], vec![monitor], observed + 90);
    let report = doctor.finish();
    assert!(report.devices[0].resume.is_none());
    assert!(report.next_steps.is_empty());
}
