// ABOUTME: Check a connect or detach answer prints what was requested and observed, and keeps the report as JSON.
// ABOUTME: Every reported outcome exits 0, and a missing app is the transport exit 3.
use super::*;
use crate::cli::control::RexDevicesCommand;
use crate::control::protocol::rex::{DeviceOutcome, DeviceRequest};
use crate::control::protocol::{RexOp, RexOp as Op};
use serde_json::{Value, json};
use std::cell::RefCell;
use std::path::PathBuf;

thread_local! {
    static REPLY: RefCell<Option<Value>> = const { RefCell::new(None) };
}

/// Stands in for the app: answers the request with the recorded report.
fn answer(request: &Request) -> crate::Result<Response> {
    let Request::Rex(call) = request else {
        panic!("not a rex request: {request:?}")
    };
    assert!(
        matches!(call.op, Op::ConnectDevice { .. } | Op::DetachDevice { .. }),
        "{:?}",
        call.op
    );
    let reply = REPLY
        .with_borrow_mut(|slot| slot.take())
        .unwrap_or_else(|| json!({"requested": "connect", "outcome": "already_connected"}));
    Ok(Response::Rex { reply })
}

fn command(requested: DeviceRequest) -> RexDevicesCommand {
    let device = "Lab".to_owned();
    let expected_account = "alex".to_owned();
    let expected_host_id = "machine".to_owned();
    match requested {
        DeviceRequest::Connect => RexDevicesCommand::Connect {
            device,
            expected_account,
            expected_host_id,
        },
        DeviceRequest::Detach => RexDevicesCommand::Detach {
            device,
            expected_account,
            expected_host_id,
        },
    }
}

fn link(requested: DeviceRequest, reply: Value) -> crate::Result<Output> {
    REPLY.with_borrow_mut(|slot| *slot = Some(reply));
    let context = Context {
        transport: answer,
        ..Context::new(false, None)
    };
    rex::run_devices(command(requested), &context)
}

#[test]
fn a_report_names_what_was_requested_and_what_the_app_observed() {
    let reply = json!({
        "requested": "connect",
        "outcome": "connected",
        "label": "Lab",
        "target": "alex@lab",
        "host_id": "machine",
        "account": "alex",
        "state": "live",
    });
    let output = link(DeviceRequest::Connect, reply.clone()).unwrap();
    assert_eq!(
        output.text,
        "Rex device connect  connected\n  requested  connect\n  label  Lab\n  target  alex@lab\n  account  alex\n  host id  machine\n  observed  live"
    );
    assert_eq!(output.status, 0);
    assert_eq!(output.json, reply);
}

#[test]
fn a_refused_detach_prints_its_diagnosis_and_observed_state() {
    let reply = json!({
        "requested": "detach",
        "outcome": "changed_identity",
        "target": "alex@lab",
        "state": "denied",
        "failure": "changed_identity",
        "message": "The saved device answers as a different server or account than expected",
    });
    let output = link(DeviceRequest::Detach, reply.clone()).unwrap();
    assert_eq!(
        output.text,
        "Rex device detach  changed_identity\n  requested  detach\n  target  alex@lab\n  observed  denied\n  diagnosis  changed_identity\n  The saved device answers as a different server or account than expected"
    );
    assert_eq!(output.status, 0);
    assert_eq!(output.json, reply);
}

#[test]
fn every_device_outcome_prints_its_own_word_and_exits_0() {
    let outcomes = [
        DeviceOutcome::AlreadyConnected,
        DeviceOutcome::AlreadyDetached,
        DeviceOutcome::Ambiguous,
        DeviceOutcome::ChangedIdentity,
        DeviceOutcome::Connected,
        DeviceOutcome::Connecting,
        DeviceOutcome::Detached,
        DeviceOutcome::Disabled,
        DeviceOutcome::ManualDisconnect,
        DeviceOutcome::NeedsOptIn,
        DeviceOutcome::PendingConfirmation,
        DeviceOutcome::Unavailable,
        DeviceOutcome::Unknown,
    ];
    let words: Vec<String> = outcomes
        .into_iter()
        .map(|outcome| {
            let output = link(
                DeviceRequest::Connect,
                json!({"requested": "connect", "outcome": outcome}),
            )
            .unwrap();
            assert_eq!(output.status, 0, "{outcome:?}");
            output
                .text
                .lines()
                .next()
                .unwrap_or_default()
                .trim_start_matches("Rex device connect  ")
                .to_owned()
        })
        .collect();
    let unique: std::collections::BTreeSet<&String> = words.iter().collect();
    assert_eq!(unique.len(), words.len(), "{words:?}");
}

#[test]
fn a_report_without_a_device_prints_no_identity() {
    let reply = json!({
        "requested": "connect",
        "outcome": "unknown",
        "message": "No saved Rex device answers to that name",
    });
    let output = link(DeviceRequest::Connect, reply.clone()).unwrap();
    assert_eq!(
        output.text,
        "Rex device connect  unknown\n  requested  connect\n  No saved Rex device answers to that name"
    );
    assert!(!output.text.contains("state") && !output.text.contains("label"));
    assert_eq!(output.status, 0);
    assert_eq!(output.json, reply);
}

#[test]
fn a_report_without_a_requested_side_is_an_answer_this_client_cannot_read() {
    let Err(error) = link(DeviceRequest::Connect, json!({"outcome": "connected"})) else {
        panic!("a report without its request decoded")
    };
    assert_eq!(status(&error), exit::UNSUPPORTED);
    let Err(error) = link(
        DeviceRequest::Connect,
        json!({"requested": "connect", "outcome": "open"}),
    ) else {
        panic!("an unknown outcome decoded")
    };
    assert_eq!(status(&error), exit::UNSUPPORTED);
}

#[test]
fn a_connect_or_detach_without_a_running_app_exits_3() {
    fn not_running(_: &Request) -> crate::Result<Response> {
        Err(crate::control::Error::Unavailable {
            path: PathBuf::from("/nonexistent/control.sock"),
            source: std::io::Error::from(std::io::ErrorKind::NotFound),
        }
        .into())
    }
    for requested in [DeviceRequest::Connect, DeviceRequest::Detach] {
        let context = Context {
            transport: not_running,
            ..Context::new(false, None)
        };
        let Err(error) = rex::run_devices(command(requested), &context) else {
            panic!("a missing app answered {requested:?}")
        };
        assert_eq!(status(&error), exit::NOT_RUNNING);
    }
}

/// The request each command sends names the saved device and the identity it
/// expects, and nothing else.
#[test]
fn a_connect_or_detach_sends_the_device_and_expected_identity() {
    fn capture(request: &Request) -> crate::Result<Response> {
        let Request::Rex(call) = request else {
            panic!("not a rex request: {request:?}")
        };
        match &call.op {
            RexOp::ConnectDevice {
                device,
                expected_host_id,
                expected_account,
            } => assert_eq!(
                (
                    device.as_str(),
                    expected_host_id.as_str(),
                    expected_account.as_str()
                ),
                ("Lab", "machine", "alex")
            ),
            RexOp::DetachDevice {
                device,
                expected_host_id,
                expected_account,
            } => assert_eq!(
                (
                    device.as_str(),
                    expected_host_id.as_str(),
                    expected_account.as_str()
                ),
                ("Lab", "machine", "alex")
            ),
            other => panic!("unexpected operation {other:?}"),
        }
        Ok(Response::Rex {
            reply: json!({"requested": "connect", "outcome": "connected"}),
        })
    }
    for requested in [DeviceRequest::Connect, DeviceRequest::Detach] {
        let context = Context {
            transport: capture,
            ..Context::new(false, None)
        };
        let output = rex::run_devices(command(requested), &context).unwrap();
        assert_eq!(output.status, 0);
    }
}
