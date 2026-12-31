// ABOUTME: Check a proposed device's answer prints its outcome and keeps the report as JSON.
// ABOUTME: Every reported outcome exits 0, and a missing app is the transport exit 3.
use super::*;
use crate::cli::control::RexDevicesCommand;
use crate::control::protocol::{RexOp, rex::ProposeOutcome};
use serde_json::{Value, json};
use std::cell::RefCell;
use std::path::PathBuf;

thread_local! {
    static REPLY: RefCell<Option<Value>> = const { RefCell::new(None) };
}

/// Stands in for the app: answers the proposal with the recorded report.
fn answer(request: &Request) -> crate::Result<Response> {
    let Request::Rex(call) = request else {
        panic!("not a rex request: {request:?}")
    };
    assert!(
        matches!(call.op, RexOp::ProposeDevice { .. }),
        "{:?}",
        call.op
    );
    let reply = REPLY
        .with_borrow_mut(|slot| slot.take())
        .unwrap_or_else(|| json!({"outcome": "pending_confirmation"}));
    Ok(Response::Rex { reply })
}

fn command() -> RexDevicesCommand {
    RexDevicesCommand::Propose {
        alias: "alex@lab".into(),
        expected_account: "alex".into(),
        expected_host_id: "machine".into(),
        label: "Lab".into(),
    }
}

fn propose(reply: Value) -> crate::Result<Output> {
    REPLY.with_borrow_mut(|slot| *slot = Some(reply));
    let context = Context {
        transport: answer,
        ..Context::new(false, None)
    };
    rex::run_devices(command(), &context)
}

#[test]
fn an_enrolled_or_pending_proposal_names_the_verified_destination() {
    let reply = json!({
        "outcome": "enrolled",
        "label": "Lab",
        "target": "alex@lab",
        "host_id": "machine",
        "account": "alex",
    });
    let output = propose(reply.clone()).unwrap();
    assert_eq!(
        output.text,
        "Rex device proposal  enrolled\n  label  Lab\n  target  alex@lab\n  account  alex\n  host id  machine"
    );
    assert_eq!(output.status, 0);
    assert_eq!(output.json, reply);
}

#[test]
fn every_outcome_prints_its_own_word_and_exits_0() {
    let words: Vec<String> = [
        ProposeOutcome::PendingConfirmation,
        ProposeOutcome::AlreadyVerified,
        ProposeOutcome::Unavailable,
        ProposeOutcome::Conflict,
        ProposeOutcome::Cancelled,
        ProposeOutcome::Enrolled,
    ]
    .into_iter()
    .map(|outcome| {
        let output = propose(json!({"outcome": outcome})).unwrap();
        assert_eq!(output.status, 0, "{outcome:?}");
        output
            .text
            .lines()
            .next()
            .unwrap_or_default()
            .trim_start_matches("Rex device proposal  ")
            .to_owned()
    })
    .collect();
    let unique: std::collections::BTreeSet<&String> = words.iter().collect();
    assert_eq!(unique.len(), words.len(), "{words:?}");
}

#[test]
fn a_conflict_or_unavailable_proposal_prints_its_reason_without_an_identity() {
    let reply = json!({
        "outcome": "unavailable",
        "label": "Lab",
        "target": "alex@lab",
        "message": "Could not verify the Rex identity",
    });
    let output = propose(reply.clone()).unwrap();
    assert_eq!(
        output.text,
        "Rex device proposal  unavailable\n  label  Lab\n  target  alex@lab\n  Could not verify the Rex identity"
    );
    assert!(!output.text.contains("account") && !output.text.contains("host id"));
    assert_eq!(output.status, 0);
    assert_eq!(output.json, reply);
}

#[test]
fn an_unknown_outcome_is_an_answer_this_client_cannot_read() {
    let Err(error) = propose(json!({"outcome": "connected"})) else {
        panic!("an unknown outcome decoded")
    };
    assert_eq!(status(&error), exit::UNSUPPORTED);
}

#[test]
fn a_proposal_without_a_running_app_exits_3() {
    fn not_running(_: &Request) -> crate::Result<Response> {
        Err(crate::control::Error::Unavailable {
            path: PathBuf::from("/nonexistent/control.sock"),
            source: std::io::Error::from(std::io::ErrorKind::NotFound),
        }
        .into())
    }
    let context = Context {
        transport: not_running,
        ..Context::new(false, None)
    };
    let Err(error) = rex::run_devices(command(), &context) else {
        panic!("a missing app answered a proposal")
    };
    assert_eq!(status(&error), exit::NOT_RUNNING);
}
