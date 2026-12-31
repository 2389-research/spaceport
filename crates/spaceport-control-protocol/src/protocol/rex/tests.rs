//! The doctor's wire form: one operation, one reply, and a shape a script can
//! rely on.
#![allow(clippy::unwrap_used)]
use super::*;
use crate::protocol::{Call, Caller, ErrorCode, Request, Response};

fn call(op: RexOp) -> Call<RexOp> {
    Call {
        caller: Caller::default(),
        op,
    }
}

fn device(id: &str) -> Device {
    Device {
        id: id.into(),
        label: Some("Lab".into()),
        transport: Some(Transport::Ssh),
        state: State::Stale,
        failure: Some(Failure::StaleRoster),
        api_revision: Some(EXPECTED_API_REVISION),
        rex_version: Some(TESTED_SERVER_VERSIONS[0].into()),
        capability_gaps: Vec::new(),
        abilities: Vec::new(),
        last_verified: Some(LastVerified {
            at: 1_700_000_000,
            age_seconds: 90,
        }),
        latency_ms: None,
        probe: Probe {
            ran: false,
            result: None,
        },
        channels: Channels {
            roster: State::Stale,
            screens: None,
            input: None,
        },
        recovery: vec![Recovery {
            at: 1_700_000_000,
            outcome: RecoveryOutcome::Connected,
            failure: None,
        }],
        sessions: Some(2),
        blocks: Some(3),
        resume: None,
        speaks: None,
    }
}

#[test]
fn a_doctor_request_names_one_device_or_none() {
    assert_eq!(
        serde_json::to_string(&Request::Rex(call(RexOp::Doctor {
            device: None,
            probe: false,
        })))
        .unwrap(),
        r#"{"method":"rex","caller":{"pane_id":null,"workspace_id":null,"daemon_socket":null},"op":{"op":"doctor","device":null,"probe":false}}"#
    );
    let named: Request = serde_json::from_str(
        r#"{"method":"rex","caller":{},"op":{"op":"doctor","device":"d2","probe":true}}"#,
    )
    .unwrap();
    assert_eq!(
        named,
        Request::Rex(call(RexOp::Doctor {
            device: Some("d2".into()),
            probe: true,
        }))
    );
    // Every field is a word the app parses; an unknown one is refused.
    assert!(
        serde_json::from_str::<Request>(
            r#"{"method":"rex","caller":{},"op":{"op":"doctor","endpoint":"unix:///x"}}"#
        )
        .is_err()
    );
}

#[test]
fn an_attention_request_reads_the_inbox_and_settles_one_event() {
    assert_eq!(
        serde_json::to_string(&Request::Rex(call(RexOp::Attention {
            query: None,
            target: None,
            unread: true,
            history: false,
            snoozed: false,
        })))
        .unwrap(),
        r#"{"method":"rex","caller":{"pane_id":null,"workspace_id":null,"daemon_socket":null},"op":{"op":"attention","query":null,"target":null,"unread":true,"history":false,"snoozed":false}}"#
    );
    let acknowledged: Request =
        serde_json::from_str(r#"{"method":"rex","caller":{},"op":{"op":"acknowledge","id":"ab"}}"#)
            .unwrap();
    assert_eq!(
        acknowledged,
        Request::Rex(call(RexOp::Acknowledge { id: "ab".into() }))
    );
    let snoozed: Request = serde_json::from_str(
        r#"{"method":"rex","caller":{},"op":{"op":"snooze","id":"ab","seconds":600}}"#,
    )
    .unwrap();
    assert_eq!(
        snoozed,
        Request::Rex(call(RexOp::Snooze {
            id: "ab".into(),
            seconds: 600,
        }))
    );
    // Settling names one event and asks for nothing else: no action reaches
    // the agent, so no other field is accepted.
    assert!(
        serde_json::from_str::<Request>(
            r#"{"method":"rex","caller":{},"op":{"op":"acknowledge","id":"ab","resume":true}}"#
        )
        .is_err()
    );
}

#[test]
fn only_a_probe_waits() {
    assert_eq!(
        Request::Rex(call(RexOp::Doctor {
            device: None,
            probe: true,
        }))
        .wait_seconds(),
        DOCTOR_PROBE_WAIT_SECONDS
    );
    for op in [
        RexOp::List {},
        RexOp::Agents {},
        RexOp::Doctor {
            device: Some("d1".into()),
            probe: false,
        },
        RexOp::Focus {
            session_id: "s".into(),
            block_id: "b".into(),
            target: None,
        },
        RexOp::End {
            session_id: "s".into(),
            target: None,
        },
        RexOp::MoveTab {
            session_id: "s".into(),
            window_id: "w".into(),
            to_session_id: "t".into(),
            target: None,
        },
        RexOp::Attention {
            query: None,
            target: None,
            unread: false,
            history: false,
            snoozed: false,
        },
        RexOp::Acknowledge { id: "a".into() },
        RexOp::Snooze {
            id: "a".into(),
            seconds: 60,
        },
        RexOp::Receipt {},
        RexOp::LaunchPreset {
            device: "alex@lab".into(),
            name: "spaceport".into(),
        },
    ] {
        assert_eq!(Request::Rex(call(op)).wait_seconds(), 0);
    }
}

#[test]
fn a_proposed_device_waits_for_the_person_to_answer_it() {
    let op = || RexOp::ProposeDevice {
        alias: "alex@lab".into(),
        label: "Lab".into(),
        expected_host_id: "machine".into(),
        expected_account: "alex".into(),
    };
    assert_eq!(
        Request::Rex(call(op())).wait_seconds(),
        PROPOSE_WAIT_SECONDS
    );
    assert_eq!(
        serde_json::to_string(&Request::Rex(call(op()))).unwrap(),
        r#"{"method":"rex","caller":{"pane_id":null,"workspace_id":null,"daemon_socket":null},"op":{"op":"propose_device","alias":"alex@lab","label":"Lab","expected_host_id":"machine","expected_account":"alex"}}"#
    );
    let parsed: Request = serde_json::from_str(
        r#"{"method":"rex","caller":{},"op":{"op":"propose_device","alias":"alex@lab","label":"Lab","expected_host_id":"machine","expected_account":"alex"}}"#,
    )
    .unwrap();
    assert_eq!(parsed, Request::Rex(call(op())));
    // A caller names the destination and its expectation, and no connection
    // command, credential or extra field is accepted.
    for invalid in [
        r#"{"op":"propose_device","alias":"alex@lab","label":"Lab","expected_host_id":"machine"}"#,
        r#"{"op":"propose_device","alias":"alex@lab","label":"Lab","expected_host_id":"machine","expected_account":"alex","command":"ssh -o StrictHostKeyChecking=no lab"}"#,
        r#"{"op":"propose_device","alias":7,"label":"Lab","expected_host_id":"machine","expected_account":"alex"}"#,
        r#"{"op":"propose_device"}"#,
    ] {
        let request = format!(r#"{{"method":"rex","caller":{{}},"op":{invalid}}}"#);
        assert!(
            serde_json::from_str::<Request>(&request).is_err(),
            "{request}"
        );
    }
}

#[test]
fn every_propose_outcome_has_its_own_word_and_a_report_skips_missing_fields() {
    let outcomes: std::collections::BTreeSet<String> = [
        ProposeOutcome::PendingConfirmation,
        ProposeOutcome::AlreadyVerified,
        ProposeOutcome::Unavailable,
        ProposeOutcome::Conflict,
        ProposeOutcome::Cancelled,
        ProposeOutcome::Enrolled,
    ]
    .into_iter()
    .map(|outcome| serde_json::to_string(&outcome).unwrap())
    .collect();
    assert_eq!(outcomes.len(), 6);
    assert!(outcomes.contains(r#""pending_confirmation""#));
    assert!(outcomes.contains(r#""already_verified""#));
    assert!(outcomes.contains(r#""enrolled""#));
    let pending = ProposeReport {
        outcome: ProposeOutcome::PendingConfirmation,
        label: Some("Lab".into()),
        target: Some("alex@lab".into()),
        host_id: Some("machine".into()),
        account: Some("alex".into()),
        message: None,
    };
    let text = serde_json::to_string(&Response::Rex {
        reply: serde_json::to_value(&pending).unwrap(),
    })
    .unwrap();
    assert!(!text.contains("message"), "{text}");
    assert_eq!(
        serde_json::from_str::<ProposeReport>(r#"{"outcome":"cancelled"}"#).unwrap(),
        ProposeReport {
            outcome: ProposeOutcome::Cancelled,
            label: None,
            target: None,
            host_id: None,
            account: None,
            message: None,
        }
    );
    assert!(serde_json::from_str::<ProposeReport>(r#"{"outcome":"connected"}"#).is_err());
}

#[test]
fn a_report_round_trips_and_names_no_address() {
    let report = DoctorReport {
        schema: DOCTOR_SCHEMA,
        scope: Scope::Fleet,
        verdict: Verdict::Failed,
        devices: vec![device("d1")],
        next_steps: vec!["Reconnect the device from Devices".into()],
    };
    let text = serde_json::to_string(&Response::RexDoctor {
        reply: report.clone(),
    })
    .unwrap();
    assert!(text.starts_with(r#"{"status":"rex_doctor","reply":"#));
    assert_eq!(
        serde_json::from_str::<Response>(&text).unwrap(),
        Response::RexDoctor { reply: report }
    );
    for private in ["unix:///", "ssh://", "ts.net", "/home/", "@"] {
        assert!(!text.contains(private), "{private} in {text}");
    }
}

#[test]
fn a_refused_handshake_span_travels_with_the_device() {
    let mut refused = device("d1");
    refused.failure = Some(Failure::IncompatibleApi);
    refused.speaks = Some(Span { low: 0, high: 30 });
    let text = serde_json::to_string(&refused).unwrap();
    assert!(text.contains(r#""speaks":{"low":0,"high":30}"#), "{text}");
    assert_eq!(serde_json::from_str::<Device>(&text).unwrap(), refused);
    // A device with no span writes none, and a report an older build wrote
    // still decodes.
    assert!(
        !serde_json::to_string(&device("d1"))
            .unwrap()
            .contains("speaks")
    );
    let older = serde_json::json!({
        "id": "d1",
        "state": "error",
        "failure": "incompatible_api",
        "capability_gaps": [],
        "abilities": [],
        "probe": {"ran": true, "result": "failed"},
        "channels": {"roster": "error"},
        "recovery": [],
    });
    let decoded: Device = serde_json::from_value(older).unwrap();
    assert_eq!(decoded.speaks, None);
    assert_eq!(decoded.failure, Some(Failure::IncompatibleApi));
}

#[test]
fn a_refusal_keeps_its_own_message() {
    let refused = Response::error(ErrorCode::NotFound, "No Rex device is named d9");
    assert_eq!(
        serde_json::to_string(&refused).unwrap(),
        r#"{"status":"error","code":"not_found","message":"No Rex device is named d9"}"#
    );
}

#[test]
fn every_reported_state_has_its_own_name() {
    let names = [
        serde_json::to_string(&State::Live).unwrap(),
        serde_json::to_string(&State::Connecting).unwrap(),
        serde_json::to_string(&State::Stale).unwrap(),
        serde_json::to_string(&State::Denied).unwrap(),
        serde_json::to_string(&State::Error).unwrap(),
        serde_json::to_string(&State::Disconnected).unwrap(),
        serde_json::to_string(&Verdict::Healthy).unwrap(),
        serde_json::to_string(&Verdict::Degraded).unwrap(),
        serde_json::to_string(&Verdict::Failed).unwrap(),
        serde_json::to_string(&Verdict::Unknown).unwrap(),
    ];
    let unique: std::collections::BTreeSet<&String> = names.iter().collect();
    assert_eq!(unique.len(), names.len(), "{names:?}");
    // The six failures stay six diagnoses a reader can tell apart.
    let failures: std::collections::BTreeSet<String> = [
        Failure::Unreachable,
        Failure::AuthorizationDenied,
        Failure::ChangedIdentity,
        Failure::IncompatibleApi,
        Failure::StaleRoster,
        Failure::TerminalOnly,
    ]
    .into_iter()
    .map(|failure| serde_json::to_string(&failure).unwrap())
    .collect();
    assert_eq!(failures.len(), 6);
}

#[test]
fn every_action_and_refusal_has_its_own_name() {
    let actions: std::collections::BTreeSet<String> = [
        Action::Observe,
        Action::Screens,
        Action::Input,
        Action::Resize,
        Action::History,
        Action::Create,
    ]
    .into_iter()
    .map(|action| serde_json::to_string(&action).unwrap())
    .collect();
    assert_eq!(actions.len(), 6);
    let refusals: std::collections::BTreeSet<String> = [
        Refusal::NoRoster,
        Refusal::StaleRoster,
        Refusal::NoSample,
        Refusal::NoAttachment,
    ]
    .into_iter()
    .map(|refusal| serde_json::to_string(&refusal).unwrap())
    .collect();
    assert_eq!(refusals.len(), 4);
}

#[test]
fn an_ability_without_a_refusal_carries_no_reason() {
    let report = DoctorReport {
        schema: DOCTOR_SCHEMA,
        scope: Scope::Device,
        verdict: Verdict::Healthy,
        devices: vec![Device {
            abilities: vec![
                Ability {
                    action: Action::Observe,
                    refusal: None,
                },
                Ability {
                    action: Action::Input,
                    refusal: Some(Refusal::NoAttachment),
                },
            ],
            ..device("d1")
        }],
        next_steps: Vec::new(),
    };
    let text = serde_json::to_string(&report).unwrap();
    assert!(
        text.contains(
            r#""abilities":[{"action":"observe"},{"action":"input","refusal":"no_attachment"}]"#
        ),
        "{text}"
    );
}

#[test]
fn an_ability_tolerates_a_field_from_another_build() {
    // An action and its refusal name the same thing across builds; a field a
    // newer app adds beside them does not stop an older reader.
    let parsed: Ability = serde_json::from_str(
        r#"{"action":"resize","refusal":"no_attachment","future":{"tag":"x"}}"#,
    )
    .unwrap();
    assert_eq!(
        parsed,
        Ability {
            action: Action::Resize,
            refusal: Some(Refusal::NoAttachment),
        }
    );
    assert_eq!(
        serde_json::to_string(&parsed).unwrap(),
        r#"{"action":"resize","refusal":"no_attachment"}"#
    );
}

#[test]
fn a_receipt_request_names_nothing_and_every_outcome_has_its_own_word() {
    assert_eq!(
        serde_json::to_string(&Request::Rex(call(RexOp::Receipt {}))).unwrap(),
        r#"{"method":"rex","caller":{"pane_id":null,"workspace_id":null,"daemon_socket":null},"op":{"op":"receipt"}}"#
    );
    assert_eq!(
        serde_json::to_string(&Request::Rex(call(RexOp::End {
            session_id: "s1".into(),
            target: Some("lab".into()),
        })))
        .unwrap(),
        r#"{"method":"rex","caller":{"pane_id":null,"workspace_id":null,"daemon_socket":null},"op":{"op":"end","session_id":"s1","target":"lab"}}"#
    );
    let outcomes: std::collections::BTreeSet<String> = [
        Outcome::None,
        Outcome::Refused,
        Outcome::Undispatched,
        Outcome::Rejected,
        Outcome::Created,
        Outcome::Applied,
        Outcome::Partial,
        Outcome::NeedsReview,
        Outcome::InFlight,
    ]
    .into_iter()
    .map(|outcome| serde_json::to_string(&outcome).unwrap())
    .collect();
    assert_eq!(outcomes.len(), 9);
}

#[test]
fn a_receipt_names_what_it_created_and_nothing_else_does() {
    let created = Receipt {
        schema: RECEIPT_SCHEMA,
        outcome: Outcome::Created,
        session_id: Some("s1".into()),
        block_id: Some("b1".into()),
        subject: None,
        next: "Open it from the list.".into(),
        operation: None,
    };
    assert_eq!(
        serde_json::to_string(&created).unwrap(),
        r#"{"schema":3,"outcome":"created","session_id":"s1","block_id":"b1","next":"Open it from the list."}"#
    );
    // An answer without a workspace carries no ID fields at all, so a reader
    // cannot mistake an older receipt for a creation.
    let unknown = Receipt {
        schema: RECEIPT_SCHEMA,
        outcome: Outcome::NeedsReview,
        session_id: None,
        block_id: None,
        subject: None,
        next: "Read `spaceport rex list` before asking again.".into(),
        operation: None,
    };
    assert_eq!(
        serde_json::to_string(&unknown).unwrap(),
        r#"{"schema":3,"outcome":"needs_review","next":"Read `spaceport rex list` before asking again."}"#
    );
    assert_eq!(
        serde_json::from_str::<Receipt>(&serde_json::to_string(&created).unwrap()).unwrap(),
        created
    );
    // An end names its subject and carries no workspace or terminal fields.
    let ended = Receipt {
        schema: RECEIPT_SCHEMA,
        outcome: Outcome::Applied,
        session_id: None,
        block_id: None,
        subject: Some("s1".into()),
        next: "The workspace ended on Rex.".into(),
        operation: None,
    };
    assert_eq!(
        serde_json::to_string(&ended).unwrap(),
        r#"{"schema":3,"outcome":"applied","subject":"s1","next":"The workspace ended on Rex."}"#
    );
}

#[test]
fn a_receipt_carries_the_operation_it_answers_and_reads_an_older_record() {
    let operation = Operation {
        id: "op1".into(),
        target: "0123456789abcdef".into(),
        effect: Effect::CreateWorkspace,
    };
    let record = Receipt {
        schema: RECEIPT_SCHEMA,
        outcome: Outcome::InFlight,
        session_id: None,
        block_id: None,
        subject: None,
        next: "Wait for Rex to answer.".into(),
        operation: Some(operation.clone()),
    };
    let text = serde_json::to_string(&record).unwrap();
    assert_eq!(
        text,
        r#"{"schema":3,"outcome":"in_flight","next":"Wait for Rex to answer.","operation":{"id":"op1","target":"0123456789abcdef","effect":"create_workspace"}}"#
    );
    assert_eq!(serde_json::from_str::<Receipt>(&text).unwrap(), record);
    // A record an older build wrote has no operation or subject and still
    // decodes; schema 2 also predates `applied` and `end_workspace`.
    for schema in [1, 2] {
        let older = serde_json::json!({
            "schema": schema,
            "outcome": "created",
            "session_id": "s1",
            "block_id": "b1",
            "next": "Open it.",
        });
        let decoded: Receipt = serde_json::from_value(older).unwrap();
        assert_eq!(decoded.operation, None);
        assert_eq!(decoded.subject, None);
        assert_eq!(decoded.outcome, Outcome::Created);
    }
    let end_operation = Operation {
        id: "op2".into(),
        target: "0123456789abcdef".into(),
        effect: Effect::EndWorkspace,
    };
    assert_eq!(
        serde_json::to_string(&end_operation).unwrap(),
        r#"{"id":"op2","target":"0123456789abcdef","effect":"end_workspace"}"#
    );
    let move_operation = Operation {
        id: "op3".into(),
        target: "0123456789abcdef".into(),
        effect: Effect::TransferWindow,
    };
    assert_eq!(
        serde_json::to_string(&move_operation).unwrap(),
        r#"{"id":"op3","target":"0123456789abcdef","effect":"transfer_window"}"#
    );
}

#[test]
fn a_move_tab_request_names_both_workspaces_and_the_tab() {
    assert_eq!(
        serde_json::to_string(&Request::Rex(call(RexOp::MoveTab {
            session_id: "s1".into(),
            window_id: "w1".into(),
            to_session_id: "s2".into(),
            target: Some("lab".into()),
        })))
        .unwrap(),
        r#"{"method":"rex","caller":{"pane_id":null,"workspace_id":null,"daemon_socket":null},"op":{"op":"move_tab","session_id":"s1","window_id":"w1","to_session_id":"s2","target":"lab"}}"#
    );
    // A caller that names no device leaves the field out, so one device must
    // own both workspaces.
    assert_eq!(
        serde_json::to_string(&Request::Rex(call(RexOp::MoveTab {
            session_id: "s1".into(),
            window_id: "w1".into(),
            to_session_id: "s2".into(),
            target: None,
        })))
        .unwrap(),
        r#"{"method":"rex","caller":{"pane_id":null,"workspace_id":null,"daemon_socket":null},"op":{"op":"move_tab","session_id":"s1","window_id":"w1","to_session_id":"s2"}}"#
    );
}

#[test]
fn a_connected_device_waits_and_a_detach_answers_at_once() {
    let connect = || RexOp::ConnectDevice {
        device: "Lab".into(),
        expected_host_id: "machine".into(),
        expected_account: "alex".into(),
    };
    let detach = || RexOp::DetachDevice {
        device: "Lab".into(),
        expected_host_id: "machine".into(),
        expected_account: "alex".into(),
    };
    assert_eq!(
        Request::Rex(call(connect())).wait_seconds(),
        CONNECT_WAIT_SECONDS
    );
    assert_eq!(Request::Rex(call(detach())).wait_seconds(), 0);
    assert_eq!(
        serde_json::to_string(&Request::Rex(call(connect()))).unwrap(),
        r#"{"method":"rex","caller":{"pane_id":null,"workspace_id":null,"daemon_socket":null},"op":{"op":"connect_device","device":"Lab","expected_host_id":"machine","expected_account":"alex"}}"#
    );
    assert_eq!(
        serde_json::to_string(&Request::Rex(call(detach()))).unwrap(),
        r#"{"method":"rex","caller":{"pane_id":null,"workspace_id":null,"daemon_socket":null},"op":{"op":"detach_device","device":"Lab","expected_host_id":"machine","expected_account":"alex"}}"#
    );
    for (wire, op) in [
        (
            r#"{"method":"rex","caller":{},"op":{"op":"connect_device","device":"Lab","expected_host_id":"machine","expected_account":"alex"}}"#,
            connect(),
        ),
        (
            r#"{"method":"rex","caller":{},"op":{"op":"detach_device","device":"Lab","expected_host_id":"machine","expected_account":"alex"}}"#,
            detach(),
        ),
    ] {
        assert_eq!(
            serde_json::from_str::<Request>(wire).unwrap(),
            Request::Rex(call(op))
        );
    }
    // A caller names a saved device and the identity it expects, and no
    // connection command, control socket or extra field is accepted.
    for invalid in [
        r#"{"op":"connect_device","device":"Lab","expected_host_id":"machine"}"#,
        r#"{"op":"connect_device","device":"Lab","expected_host_id":"machine","expected_account":"alex","command":"ssh lab"}"#,
        r#"{"op":"connect_device","device":"Lab","expected_host_id":"machine","expected_account":"alex","enabled":true}"#,
        r#"{"op":"connect_device","device":7,"expected_host_id":"machine","expected_account":"alex"}"#,
        r#"{"op":"connect_device"}"#,
        r#"{"op":"detach_device","device":"Lab","expected_host_id":"machine"}"#,
        r#"{"op":"detach_device","device":"Lab","expected_host_id":"machine","expected_account":"alex","socket":"/tmp/rex.sock"}"#,
        r#"{"op":"detach_device"}"#,
    ] {
        let request = format!(r#"{{"method":"rex","caller":{{}},"op":{invalid}}}"#);
        assert!(
            serde_json::from_str::<Request>(&request).is_err(),
            "{request}"
        );
    }
}

#[test]
fn every_device_outcome_has_its_own_word_and_a_report_skips_missing_fields() {
    let outcomes: std::collections::BTreeSet<String> = [
        DeviceOutcome::Connected,
        DeviceOutcome::AlreadyConnected,
        DeviceOutcome::Connecting,
        DeviceOutcome::Detached,
        DeviceOutcome::AlreadyDetached,
        DeviceOutcome::PendingConfirmation,
        DeviceOutcome::Disabled,
        DeviceOutcome::NeedsOptIn,
        DeviceOutcome::ManualDisconnect,
        DeviceOutcome::ChangedIdentity,
        DeviceOutcome::Unknown,
        DeviceOutcome::Ambiguous,
        DeviceOutcome::Unavailable,
    ]
    .into_iter()
    .map(|outcome| serde_json::to_string(&outcome).unwrap())
    .collect();
    assert_eq!(outcomes.len(), 13);
    for word in [
        r#""connected""#,
        r#""already_connected""#,
        r#""connecting""#,
        r#""detached""#,
        r#""already_detached""#,
        r#""pending_confirmation""#,
        r#""disabled""#,
        r#""needs_opt_in""#,
        r#""manual_disconnect""#,
        r#""changed_identity""#,
        r#""unknown""#,
        r#""ambiguous""#,
        r#""unavailable""#,
    ] {
        assert!(outcomes.contains(word), "{word}");
    }
    let connected = DeviceReport {
        requested: DeviceRequest::Connect,
        outcome: DeviceOutcome::Connected,
        label: Some("Lab".into()),
        target: Some("alex@lab".into()),
        host_id: Some("machine".into()),
        account: Some("alex".into()),
        state: Some(State::Live),
        failure: None,
        message: None,
    };
    let text = serde_json::to_string(&Response::Rex {
        reply: serde_json::to_value(&connected).unwrap(),
    })
    .unwrap();
    assert!(!text.contains("message"), "{text}");
    assert!(!text.contains("failure"), "{text}");
    assert!(text.contains(r#""requested":"connect""#), "{text}");
    assert!(text.contains(r#""state":"live""#), "{text}");
    // A report with no fields answers from what it has: the request that was
    // made, what became of it, and nothing it could not observe.
    assert_eq!(
        serde_json::from_str::<DeviceReport>(r#"{"requested":"detach","outcome":"detached"}"#)
            .unwrap(),
        DeviceReport {
            requested: DeviceRequest::Detach,
            outcome: DeviceOutcome::Detached,
            label: None,
            target: None,
            host_id: None,
            account: None,
            state: None,
            failure: None,
            message: None,
        }
    );
    assert!(serde_json::from_str::<DeviceReport>(r#"{"outcome":"detached"}"#).is_err());
    assert!(
        serde_json::from_str::<DeviceReport>(
            r#"{"requested":"detach","outcome":"detached","state":"open"}"#
        )
        .is_err()
    );
}
