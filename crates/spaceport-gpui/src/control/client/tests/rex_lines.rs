// ABOUTME: Check Rex status, detached blocks and the distinction between stale and absent data.
// ABOUTME: Keep terminal text safe and JSON round-trippable even for hostile labels.
use super::*;
use crate::control::protocol::rex as wire;
use serde_json::{Value, json};

#[test]
fn rex_text_shows_placement_and_attention_without_interpreting_labels() {
    let report = json!({
        "state":"stale", "observed_at":42,
        "roster":{
            "account":"user", "api_revision":31, "endpoint":"unix:///fixture",
            "host_id":"host", "instance_id":"instance", "rex_version":"1.0.1",
            "principal":{"uid":42,"gid":20,"kind":"peer","transport":"unix"},
            "sessions":[{"session_id":"s1","label":"bu\nild","member_count":0,"revision":2,
                "blocks":[
                    {"block_id":"b1","label":"test\u{1b}\u{9b}\u{202e}",
                     "creator_name":"com.superlogical.terminal",
                     "status":{"records":[{"state":"blocked","updated_at":"now"}]}},
                    {"block_id":"b2","label":"docs","creator_name":"plugin",
                     "window_id":"w2","layer_id":"l2"}
                ]
            }]
        }
    });
    let output = rex::output(report.clone()).unwrap();
    assert_eq!(
        output.text,
        "Rex stale  observed 42\ns1  build\n  b1  detached  blocked  test\n  b2  w2/l2  unsupported  docs"
    );
    let line = json_line(&output.json);
    assert!(!line.contains(crate::notifications::unsafe_char));
    assert_eq!(serde_json::from_str::<Value>(&line).unwrap(), report);
}

#[test]
fn rex_reports_connection_state_without_a_roster() {
    let report = json!({"state":"connecting","observed_at":null,"roster":null});
    let output = rex::output(report.clone()).unwrap();
    assert_eq!(output.text, "Rex connecting");
    assert_eq!(output.json, report);
    assert!(rex::output(json!({"state":"live","roster":"invalid"})).is_err());
}

#[test]
fn rex_text_names_an_intake_that_is_behind() {
    let report = json!({"state":"live","observed_at":42,"overloaded":true,"roster":null});
    let output = rex::output(report.clone()).unwrap();
    assert_eq!(output.text, "Rex live  observed 42  overloaded");
    assert_eq!(output.json, report);
}

#[test]
fn rex_list_names_the_transport_a_device_is_reached_over() {
    let report = json!({
        "state":"disconnected", "observed_at":null, "roster":null,
        "devices":[
            {"target":"https://studio.example.ts.net", "transport":"tailscale", "state":"live", "sessions":1},
            {"target":"lab", "transport":"ssh", "state":"stale", "sessions":null}
        ]
    });
    let output = rex::output(report.clone()).unwrap();
    assert_eq!(
        output.text,
        "Rex disconnected\nhttps://studio.example.ts.net  live  tailscale  1 session\nlab  stale  ssh"
    );
    assert_eq!(output.json, report);
}

#[test]
fn rex_device_list_identifies_the_roster_and_other_connections() {
    let report = json!({
        "target": "lab",
        "state":"live", "observed_at":42, "roster":null,
        "devices":[
            {"target":"lab", "state":"live", "sessions":2},
            {"target":"office\u{1b}", "state":"stale", "sessions":1},
            {"target":"studio", "state":"disconnected", "sessions":null}
        ]
    });
    let output = rex::output(report.clone()).unwrap();
    assert_eq!(
        output.text,
        "Rex live  lab  observed 42\nlab  live  2 sessions\noffice  stale  1 session\nstudio  disconnected"
    );
    assert_eq!(output.json, report);
}

fn doctor_device(id: &str, state: wire::State) -> wire::Device {
    wire::Device {
        id: id.into(),
        label: Some("Lab".into()),
        transport: Some(wire::Transport::Ssh),
        state,
        failure: None,
        api_revision: Some(wire::EXPECTED_API_REVISION),
        rex_version: Some(wire::TESTED_SERVER_VERSIONS[0].into()),
        capability_gaps: Vec::new(),
        abilities: Vec::new(),
        last_verified: Some(wire::LastVerified {
            at: 1_700_000_000,
            age_seconds: 90,
        }),
        latency_ms: None,
        probe: wire::Probe {
            ran: false,
            result: None,
        },
        channels: wire::Channels {
            roster: state,
            screens: None,
            input: None,
        },
        recovery: Vec::new(),
        sessions: Some(1),
        blocks: Some(2),
        resume: None,
        speaks: None,
    }
}

fn doctor_report(verdict: wire::Verdict, devices: Vec<wire::Device>) -> wire::DoctorReport {
    wire::DoctorReport {
        schema: wire::DOCTOR_SCHEMA,
        scope: wire::Scope::Fleet,
        verdict,
        devices,
        next_steps: Vec::new(),
    }
}

#[test]
fn rex_doctor_text_names_each_device_and_what_stops_it() {
    let mut failed = doctor_device("d2", wire::State::Stale);
    failed.failure = Some(wire::Failure::StaleRoster);
    failed.capability_gaps = vec![wire::Gap::Roster];
    failed.recovery = vec![
        wire::Recovery {
            at: 1_700_000_000,
            outcome: wire::RecoveryOutcome::Connected,
            failure: None,
        },
        wire::Recovery {
            at: 1_700_000_100,
            outcome: wire::RecoveryOutcome::Failed,
            failure: Some(wire::Failure::StaleRoster),
        },
    ];
    let report = doctor_report(
        wire::Verdict::Failed,
        vec![doctor_device("d1", wire::State::Live), failed],
    );
    let output = rex::doctor(&report).unwrap();
    let lines: Vec<&str> = output.text.lines().collect();
    assert_eq!(lines[0], "Rex doctor  fleet  failed  2 devices");
    assert_eq!(lines[1], "d1  Lab  ssh  live");
    assert_eq!(lines[2], "  version 1.0.1  api 31");
    assert_eq!(lines[3], "  updated 90s ago");
    assert_eq!(lines[4], "  roster 1 session  2 panes");
    assert_eq!(lines[5], "  channels  roster live");
    assert_eq!(lines[6], "d2  Lab  ssh  stale");
    assert!(lines.contains(&"  failure  stale_roster"), "{lines:?}");
    assert!(lines.contains(&"  gaps  roster"), "{lines:?}");
    assert!(lines.iter().any(|line| line.starts_with("  recovery  ")));
    // A failed device exits 1, and its JSON is the report itself.
    assert_eq!(output.status, exit::REFUSED);
    assert_eq!(output.json, serde_json::to_value(&report).unwrap());
}

#[test]
fn rex_doctor_exit_status_follows_the_verdict() {
    let report = doctor_report(
        wire::Verdict::Healthy,
        vec![doctor_device("d1", wire::State::Live)],
    );
    assert_eq!(rex::doctor(&report).unwrap().status, 0);
    let report = doctor_report(
        wire::Verdict::Degraded,
        vec![doctor_device("d1", wire::State::Disconnected)],
    );
    assert_eq!(rex::doctor(&report).unwrap().status, 0);
    let report = doctor_report(wire::Verdict::Unknown, Vec::new());
    let output = rex::doctor(&report).unwrap();
    assert_eq!(output.status, exit::NOTHING);
    assert_eq!(output.text, "Rex doctor  fleet  unknown  0 devices");
}

#[test]
fn rex_doctor_names_each_action_and_the_proof_it_lacks() {
    let mut device = doctor_device("d1", wire::State::Live);
    device.abilities = vec![
        wire::Ability {
            action: wire::Action::Observe,
            refusal: None,
        },
        wire::Ability {
            action: wire::Action::Screens,
            refusal: None,
        },
        wire::Ability {
            action: wire::Action::Input,
            refusal: Some(wire::Refusal::NoAttachment),
        },
        wire::Ability {
            action: wire::Action::Resize,
            refusal: Some(wire::Refusal::NoAttachment),
        },
        wire::Ability {
            action: wire::Action::History,
            refusal: Some(wire::Refusal::NoAttachment),
        },
        wire::Ability {
            action: wire::Action::Create,
            refusal: None,
        },
    ];
    let report = doctor_report(wire::Verdict::Healthy, vec![device]);
    let output = rex::doctor(&report).unwrap();
    let lines: Vec<&str> = output.text.lines().collect();
    assert!(
        lines.contains(&"  can  observe screens create"),
        "{lines:?}"
    );
    assert!(
        lines.contains(
            &"  refused  input: no_attachment  resize: no_attachment  history: no_attachment"
        ),
        "{lines:?}"
    );
}

#[test]
fn rex_doctor_prints_only_the_action_lines_a_device_has() {
    let mut device = doctor_device("d1", wire::State::Disconnected);
    device.abilities = vec![
        wire::Ability {
            action: wire::Action::Observe,
            refusal: Some(wire::Refusal::NoRoster),
        },
        wire::Ability {
            action: wire::Action::Create,
            refusal: Some(wire::Refusal::NoRoster),
        },
    ];
    let report = doctor_report(wire::Verdict::Degraded, vec![device]);
    let lines: Vec<String> = rex::doctor(&report)
        .unwrap()
        .text
        .lines()
        .map(str::to_owned)
        .collect();
    assert!(lines.contains(&"  refused  observe: no_roster  create: no_roster".to_owned()));
    assert!(!lines.iter().any(|line| line.starts_with("  can")));
}

#[test]
fn rex_doctor_text_prints_the_range_a_refused_server_speaks() {
    let mut device = doctor_device("d1", wire::State::Error);
    device.api_revision = None;
    device.rex_version = None;
    device.failure = Some(wire::Failure::IncompatibleApi);
    device.speaks = Some(wire::Span { low: 0, high: 30 });
    let report = doctor_report(wire::Verdict::Failed, vec![device]);
    let output = rex::doctor(&report).unwrap();
    let lines: Vec<&str> = output.text.lines().collect();
    assert!(lines.contains(&"  failure  incompatible_api"), "{lines:?}");
    assert!(lines.contains(&"  speaks  api 0 to 30"), "{lines:?}");
    // A server that named no range has no line rather than an empty one.
    let mut silent = doctor_device("d1", wire::State::Error);
    silent.failure = Some(wire::Failure::IncompatibleApi);
    let report = doctor_report(wire::Verdict::Failed, vec![silent]);
    let output = rex::doctor(&report).unwrap();
    assert!(!output.text.contains("speaks"), "{:?}", output.text);
}

#[test]
fn rex_doctor_text_keeps_server_text_out_of_a_terminal() {
    let mut device = doctor_device("d1", wire::State::Live);
    device.label = Some("Lab\u{1b}[31m".into());
    device.rex_version = Some("1.0.1\n".into());
    let report = doctor_report(wire::Verdict::Healthy, vec![device]);
    let output = rex::doctor(&report).unwrap();
    assert!(!output.text.contains('\u{1b}'), "{:?}", output.text);
    assert!(!output.text.contains("1.0.1\n"), "{:?}", output.text);
}

#[test]
fn rex_device_list_shows_each_devices_abilities_and_refusals() {
    let report = json!({
        "state": "live", "observed_at": 42, "roster": null,
        "devices": [{
            "label": "Lab", "target": "lab", "state": "live", "sessions": 1,
            "abilities": [
                {"action": "observe"},
                {"action": "screens", "refusal": "no_sample"},
                {"action": "input", "refusal": "no_attachment"},
                {"action": "resize", "refusal": "no_attachment"},
                {"action": "history", "refusal": "no_attachment"},
                {"action": "create"}
            ]
        }]
    });
    let output = rex::output(report.clone()).unwrap();
    assert_eq!(
        output.text,
        "Rex live  observed 42\nlab  live  1 session\n  \
         can  observe create\n  \
         refused  screens: no_sample  input: no_attachment  resize: no_attachment  \
         history: no_attachment"
    );
    assert_eq!(output.json, report);
}

#[test]
fn rex_device_list_uses_the_wire_name_for_every_action_and_refusal() {
    use wire::{Action, Refusal};
    let pairs = [
        (Action::Observe, Some(Refusal::NoRoster)),
        (Action::Screens, Some(Refusal::NoSample)),
        (Action::Input, Some(Refusal::NoAttachment)),
        (Action::Resize, Some(Refusal::StaleRoster)),
        (Action::History, None),
        (Action::Create, None),
    ];
    let name = |value: Value| value.as_str().unwrap_or_default().to_owned();
    let abilities: Vec<Value> = pairs
        .iter()
        .map(|(action, refusal)| match refusal {
            Some(refusal) => json!({"action": action, "refusal": refusal}),
            None => json!({"action": action}),
        })
        .collect();
    let report = json!({
        "state": "live", "observed_at": 1, "roster": null,
        "devices": [{"target": "lab", "state": "live", "sessions": 1, "abilities": abilities}]
    });
    let output = rex::output(report).unwrap();
    let lines: Vec<&str> = output.text.lines().collect();
    assert_eq!(
        lines[2],
        format!(
            "  can  {} {}",
            name(json!(Action::History)),
            name(json!(Action::Create))
        )
    );
    assert!(lines[3].starts_with("  refused  "), "{lines:?}");
    for (action, refusal) in pairs {
        if let Some(refusal) = refusal {
            let pair = format!("{}: {}", name(json!(action)), name(json!(refusal)));
            assert!(lines[3].contains(&pair), "{pair} missing from {}", lines[3]);
        }
    }
}

#[test]
fn a_device_entry_tolerates_fields_from_another_app_build() {
    // An app of another version sends a field this reader does not know: the
    // entry still shows its abilities and refusal rather than dropping it.
    let report = json!({
        "state": "live", "observed_at": 1, "roster": null, "future": "x",
        "devices": [{
            "target": "lab", "state": "disconnected", "sessions": null,
            "future": {"label": "x"},
            "abilities": [{"action": "input", "refusal": "no_roster", "future": true}]
        }]
    });
    let output = rex::output(report.clone()).unwrap();
    assert_eq!(
        output.text,
        "Rex live  observed 1\nlab  disconnected\n  refused  input: no_roster"
    );
    assert_eq!(output.json, report);
}

#[test]
fn rex_doctor_marks_a_server_version_nobody_checked() {
    let mut device = doctor_device("d1", wire::State::Live);
    device.api_revision = Some(80);
    device.rex_version = Some("1.2.0".into());
    let report = doctor_report(wire::Verdict::Healthy, vec![device]);
    let output = rex::doctor(&report).unwrap();
    assert!(
        output
            .text
            .contains("\n  version 1.2.0  api 80  untested\n"),
        "{}",
        output.text
    );
    for version in wire::TESTED_SERVER_VERSIONS {
        let mut device = doctor_device("d1", wire::State::Live);
        device.rex_version = Some((*version).into());
        let report = doctor_report(wire::Verdict::Healthy, vec![device]);
        assert!(!rex::doctor(&report).unwrap().text.contains("untested"));
    }
}

#[test]
fn rex_doctor_words_the_resume_states_the_details_page_shows() {
    use spaceport_backend::resume::{Gap, Reason, Report, Resume, Terminal};
    let mut device = doctor_device("d1", wire::State::Live);
    device.resume = Some(Report {
        session_id: "session:web".into(),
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
                label: None,
                resume: Resume::Unknown { gap: Gap::NoRecord },
            },
        ],
    });
    let mut report = doctor_report(wire::Verdict::Healthy, vec![device]);
    report.next_steps = vec!["resume is a hint — check the panes after a restart".into()];
    let output = rex::doctor(&report).unwrap();
    let lines: Vec<&str> = output.text.lines().collect();
    let resume = lines
        .iter()
        .position(|line| line.starts_with("  resume  "))
        .unwrap_or_else(|| panic!("no resume line: {lines:?}"));
    assert_eq!(
        lines[resume],
        "  resume  web · 1 expected to resume  1 will return as a shell  1 unknown"
    );
    assert_eq!(
        lines[resume + 1],
        "    claude  b-4f2a  expected to resume  — chosen and trusted"
    );
    assert_eq!(
        lines[resume + 2],
        "    vim  b-9c31  will return as a shell  — the rule that saved it no longer trusts it"
    );
    // A terminal the roster labelled nothing is named by its block id.
    assert_eq!(
        lines[resume + 3],
        "    b-1c07  b-1c07  unknown  — no saved record for this terminal"
    );
    assert_eq!(
        lines.last(),
        Some(&"next  resume is a hint — check the panes after a restart")
    );
}

/// The resumed report names the terminal, its program and its state, and
/// holds no field a saved command, a reported command or a path could reach a
/// caller through.
#[test]
fn the_doctors_resume_section_has_no_place_for_a_command_or_path() {
    use spaceport_backend::resume::{Report, Resume, Terminal};
    let mut device = doctor_device("d1", wire::State::Live);
    device.resume = Some(Report {
        session_id: "session:web".into(),
        label: "web".into(),
        terminals: vec![Terminal {
            block_id: "b-4f2a".into(),
            label: Some("claude".into()),
            resume: Resume::Expected {
                program: "claude".into(),
            },
        }],
    });
    let report = doctor_report(wire::Verdict::Healthy, vec![device]);
    let output = rex::doctor(&report).unwrap();
    let terminal = &output.json["devices"][0]["resume"]["terminals"][0];
    let mut keys: Vec<&String> = terminal
        .as_object()
        .unwrap_or_else(|| panic!("a terminal is an object"))
        .keys()
        .collect();
    keys.sort();
    assert_eq!(keys, ["block_id", "label", "resume"]);
    let mut keys: Vec<&String> = terminal["resume"]
        .as_object()
        .unwrap_or_else(|| panic!("a state is an object"))
        .keys()
        .collect();
    keys.sort();
    assert_eq!(keys, ["program", "state"]);
}
