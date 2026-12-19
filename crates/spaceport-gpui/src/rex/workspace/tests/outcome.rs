// ABOUTME: Check the outcome a New Workspace keeps says what became of it, and what follows.
// ABOUTME: Keep a lost reply from reading as a creation, and name work that appeared without proof.
use super::*;
use crate::controls::Command;
use spaceport_control_protocol::protocol::rex::{Outcome, RECEIPT_SCHEMA};

/// A workspace and its one terminal, as a creation's receipt names them.
fn created() -> Key {
    ("s9".into(), "b9".into())
}

/// The record's own JSON, so a reader checks what a script actually receives.
fn wire(record: &Record) -> serde_json::Value {
    let Ok(value) = serde_json::to_value(record) else {
        panic!("a receipt serializes")
    };
    value
}

#[test]
fn a_confirmed_creation_names_its_workspace_and_terminal() {
    let record = receipt::of(&Ok(created()));
    assert_eq!(record.schema, RECEIPT_SCHEMA);
    assert_eq!(record.outcome, Outcome::Created);
    assert_eq!(record.session_id.as_deref(), Some("s9"));
    assert_eq!(record.block_id.as_deref(), Some("b9"));
    assert!(record.next.contains("rex focus"), "{}", record.next);
}

#[test]
fn an_answer_that_names_no_workspace_never_reads_as_a_creation() {
    for result in [
        Err(Receipt::Undispatched),
        Err(Receipt::Rejected),
        Err(Receipt::NeedsReview),
    ] {
        let record = receipt::of(&result);
        assert_eq!(record.session_id, None, "{record:?}");
        assert_eq!(record.block_id, None, "{record:?}");
        assert_ne!(record.outcome, Outcome::Created, "{record:?}");
        // Every one of them says what to do instead of only what happened.
        assert!(!record.next.is_empty(), "{record:?}");
    }
    assert_eq!(
        receipt::of(&Err(Receipt::Undispatched)).outcome,
        Outcome::Undispatched
    );
    assert_eq!(
        receipt::of(&Err(Receipt::Rejected)).outcome,
        Outcome::Rejected
    );
    assert_eq!(
        receipt::of(&Err(Receipt::NeedsReview)).outcome,
        Outcome::NeedsReview
    );
}

#[test]
fn a_workspace_that_appeared_without_proof_is_named_for_review() {
    let record = receipt::of(&Err(Receipt::Unconfirmed("u".into())));
    assert_eq!(record.outcome, Outcome::Partial);
    assert_eq!(record.session_id.as_deref(), Some("u"));
    // Nothing in it proves it holds the terminal this request asked for.
    assert_eq!(record.block_id, None);
    assert!(record.next.contains("rex list"), "{}", record.next);
}

#[test]
fn every_local_refusal_says_what_to_do_instead() {
    let mut steps = Vec::new();
    for error in [Error::Busy, Error::Pending, Error::Unverified] {
        let record = receipt::refused(error.clone());
        assert_eq!(record.outcome, Outcome::Refused);
        assert_eq!(record.session_id, None);
        assert_eq!(record.block_id, None);
        steps.push(record.next);
    }
    // Each refusal is one need, so two of them never read the same.
    let unique: std::collections::BTreeSet<&String> = steps.iter().collect();
    assert_eq!(unique.len(), steps.len(), "{steps:?}");
}

#[test]
fn a_request_still_out_is_reported_as_out_and_not_as_its_answer() {
    let mut monitor = rex_device();
    assert_eq!(monitor.workspace_receipt().outcome, Outcome::None);
    let Some(request) = monitor.reserve_workspace(None) else {
        panic!("no request")
    };
    assert_eq!(monitor.workspace_receipt().outcome, Outcome::InFlight);
    // The outcome a request leaves stands until another request replaces it.
    monitor.receipt = Some(receipt::of(&Ok(created())));
    assert_eq!(monitor.workspace_receipt().outcome, Outcome::InFlight);
    monitor.pending_workspace = None;
    assert_eq!(monitor.workspace_receipt().outcome, Outcome::Created);
    // The reservation is the request's identity, and it is what the answer
    // stops following when it is dropped.
    drop(request);
}

#[test]
fn a_receipt_carries_no_device_address_or_label() {
    let mut monitor = rex_device();
    monitor.receipt = Some(receipt::of(&Ok(created())));
    let record = monitor.workspace_receipt();
    let text = wire(&record).to_string();
    for private in ["-fixture", "unix://", "/home/", "@"] {
        assert!(!text.contains(private), "{private} in {text}");
    }
}

#[gpui::test]
fn a_refused_new_workspace_keeps_the_reason_it_did_not_ask(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut monitor = rex_device();
        monitor.session.set_health(Health::Stale);
        monitor.register(cx);
        cx.set_global(RexDevices::default());
        crate::sidebar::layout_tests::fixture_window(window, cx)
    });
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            assert_eq!(
                view.run_command(Command::Workspace, window, cx),
                Err(crate::window::Refusal::RexWorkspace(Error::Unverified))
            );
            let record = Monitor::current(cx).workspace_receipt();
            assert_eq!(record.outcome, Outcome::Refused);
            assert!(record.next.contains("Devices"), "{}", record.next);
        })
    });
}

#[gpui::test]
fn a_lost_reply_leaves_the_answer_the_window_showed(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        rex_device().register(cx);
        crate::sidebar::layout_tests::fixture_window(window, cx)
    });
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            let Some(request) = Monitor::current_mut(cx).reserve_workspace(None) else {
                panic!("no request")
            };
            let lost: Result<Key, Receipt> = Err(Receipt::Unconfirmed("u".into()));
            assert!(view.finish_rex_workspace(
                &request.ticket,
                &request.origin,
                &lost,
                false,
                window,
                cx
            ));
            let record = Monitor::current(cx).workspace_receipt();
            assert_eq!(record.outcome, Outcome::Partial);
            assert_eq!(record.session_id.as_deref(), Some("u"));
        })
    });
}
