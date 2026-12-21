// ABOUTME: Check the receipt text names the outcome, the workspace it holds and the next step.
// ABOUTME: Keep a lost reply from printing as a creation, and pass the record through as JSON.
use super::*;
use crate::control::protocol::rex::{Outcome, RECEIPT_SCHEMA};
use serde_json::{Value, json};

fn record(outcome: Outcome, session: Option<&str>, block: Option<&str>, next: &str) -> Value {
    let mut record = json!({"schema": RECEIPT_SCHEMA, "outcome": outcome, "next": next});
    if let Some(session) = session {
        record["session_id"] = json!(session);
    }
    if let Some(block) = block {
        record["block_id"] = json!(block);
    }
    record
}

#[test]
fn a_creation_names_its_workspace_and_terminal() {
    let reply = record(
        Outcome::Created,
        Some("s1"),
        Some("b1"),
        "Open it in the sidebar, or select it with `spaceport rex focus`.",
    );
    let output = rex::receipt_output(reply.clone()).unwrap();
    assert_eq!(
        output.text,
        "Rex receipt  created\n  workspace  s1\n  terminal  b1\n  next  Open it in the sidebar, or select it with `spaceport rex focus`."
    );
    assert_eq!(output.status, 0);
    assert_eq!(output.json, reply);
}

#[test]
fn a_lost_reply_prints_no_workspace_and_the_step_that_follows() {
    let reply = json!({
        "schema": RECEIPT_SCHEMA,
        "outcome": "needs_review",
        "next": "Read `spaceport rex list` before asking again; the request may still be running."
    });
    let output = rex::receipt_output(reply.clone()).unwrap();
    assert_eq!(
        output.text,
        "Rex receipt  needs_review\n  next  Read `spaceport rex list` before asking again; the request may still be running."
    );
    // The read succeeded even though the request did not settle.
    assert_eq!(output.status, 0);
    assert_eq!(output.json, reply);
}

#[test]
fn partial_work_is_reported_as_partial_with_the_workspace_that_appeared() {
    let reply = record(
        Outcome::Partial,
        Some("u"),
        None,
        "Open that workspace in `spaceport rex list` before asking again.",
    );
    let output = rex::receipt_output(reply.clone()).unwrap();
    assert!(
        output
            .text
            .starts_with("Rex receipt  partial\n  workspace  u\n")
    );
    assert!(!output.text.contains("terminal"), "{}", output.text);
    assert_eq!(output.json, reply);
}

#[test]
fn an_applied_end_names_its_subject_and_effect() {
    let reply = json!({
        "schema": RECEIPT_SCHEMA,
        "outcome": "applied",
        "subject": "s1",
        "next": "The workspace ended on Rex; `spaceport rex list` no longer lists it.",
        "operation": {
            "id": "op8",
            "target": "0123456789abcdef",
            "effect": "end_workspace"
        }
    });
    let output = rex::receipt_output(reply.clone()).unwrap();
    assert_eq!(
        output.text,
        "Rex receipt  applied\n  operation  op8  end_workspace  target 0123456789abcdef\n  subject  s1\n  next  The workspace ended on Rex; `spaceport rex list` no longer lists it."
    );
    assert_eq!(output.status, 0);
    assert_eq!(output.json, reply);
}

#[test]
fn every_outcome_prints_its_own_word() {
    let words: Vec<String> = [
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
    .map(|outcome| {
        let reply = record(outcome, None, None, "Wait for the app to settle it.");
        let output = rex::receipt_output(reply).unwrap();
        output
            .text
            .lines()
            .next()
            .unwrap_or_default()
            .trim_start_matches("Rex receipt  ")
            .to_owned()
    })
    .collect();
    let unique: std::collections::BTreeSet<&String> = words.iter().collect();
    assert_eq!(unique.len(), words.len(), "{words:?}");
}

#[test]
fn a_receipt_keeps_hostile_text_out_of_the_terminal() {
    let reply = record(
        Outcome::Refused,
        None,
        None,
        "Connect\u{1b}[31m a Rex device\nin Devices.",
    );
    let output = rex::receipt_output(reply).unwrap();
    assert!(!output.text.contains('\u{1b}'), "{:?}", output.text);
    assert!(!output.text.contains("devices\n"), "{:?}", output.text);
}

#[test]
fn an_answer_that_is_not_a_receipt_is_refused() {
    assert!(rex::receipt_output(json!({"outcome": "created"})).is_err());
    assert!(rex::receipt_output(json!({"schema": 1, "outcome": "nope", "next": "x"})).is_err());
}

#[test]
fn a_receipt_names_the_operation_it_answers_before_the_workspace() {
    let mut reply = record(
        Outcome::Created,
        Some("s1"),
        Some("b1"),
        "Open it in the sidebar, or select it with `spaceport rex focus`.",
    );
    reply["operation"] = json!({
        "id": "op7",
        "target": "0123456789abcdef",
        "effect": "create_workspace",
    });
    let output = rex::receipt_output(reply.clone()).unwrap();
    assert_eq!(
        output.text,
        "Rex receipt  created\n  operation  op7  create_workspace  target 0123456789abcdef\n  workspace  s1\n  terminal  b1\n  next  Open it in the sidebar, or select it with `spaceport rex focus`."
    );
    assert_eq!(output.json, reply);
    // The operation's own fields are kept safe for a terminal too.
    reply["operation"]["target"] = json!("a\u{1b}[31mb\nc");
    let output = rex::receipt_output(reply).unwrap();
    assert!(!output.text.contains('\u{1b}'), "{:?}", output.text);
    assert!(!output.text.contains("b\nc"), "{:?}", output.text);
}

#[test]
fn an_unknown_effect_is_refused_as_another_app_version() {
    let mut reply = record(Outcome::InFlight, None, None, "Wait for Rex to answer.");
    reply["operation"] = json!({"id": "op1", "target": "00", "effect": "close_workspace"});
    assert!(rex::receipt_output(reply).is_err());
}
