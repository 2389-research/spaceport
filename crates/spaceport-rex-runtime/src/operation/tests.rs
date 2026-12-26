// ABOUTME: Check one device's operation ledger holds one request and reports what became of it.
// ABOUTME: Settle a lost reply from the fleet it recorded, never from a replaced generation or a released ticket.
#![allow(
    clippy::unwrap_used,
    reason = "2026-12-19: fixture setup and assertions must fail on unexpected errors"
)]
use super::*;
use crate::{device::DeviceKey, epoch::Epoch, subscription::open};
use spaceport_control_protocol::protocol::rex::{Effect, Failure, Outcome, RECEIPT_SCHEMA};
#[cfg(any(target_os = "macos", target_os = "linux"))]
use std::time::Duration;

/// A workspace and its one terminal, as a creation's receipt names them.
fn created() -> Key {
    ("s9".into(), "b9".into())
}

/// The identity the fixture device answers as.
fn pin() -> Arc<Pin> {
    pin_as("guest")
}

/// The identity another account answers as, for a target that differs.
fn pin_as(account: &str) -> Arc<Pin> {
    let mut value = fixture(&[]);
    value["account"] = serde_json::json!(account);
    let Ok(pin) = Pin::decode(value.to_string().as_bytes()) else {
        panic!("invalid fixture identity")
    };
    Arc::new(pin)
}

/// An intent recorded against `sessions`, the fleet the fixture device holds.
fn recorded(sessions: &[&str]) -> Intent {
    Intent::record(
        "-fixture".into(),
        pin(),
        sessions.iter().map(|id| Arc::from(*id)),
    )
}

/// An end intent for `subject` recorded against `sessions`.
fn recorded_end(sessions: &[&str], subject: &str) -> Intent {
    Intent::record_end(
        "-fixture".into(),
        pin(),
        subject.into(),
        sessions.iter().map(|id| Arc::from(*id)),
    )
}

/// A move intent taking `window` out of `subject` into `to`, recorded against
/// `sessions`.
fn recorded_transfer(sessions: &[&str], subject: &str, window: &str, to: &str) -> Intent {
    Intent::record_transfer(
        "-fixture".into(),
        pin(),
        subject.into(),
        window.into(),
        to.into(),
        sessions.iter().map(|id| Arc::from(*id)),
    )
}

/// One roster JSON answer: `sessions` each hold their number of terminals.
fn fixture(sessions: &[(&str, usize)]) -> serde_json::Value {
    let sessions: Vec<serde_json::Value> = sessions
        .iter()
        .map(|(id, blocks)| {
            let blocks: Vec<serde_json::Value> = (0..*blocks)
                .map(|index| {
                    serde_json::json!({
                        "block_id": format!("b{index}"),
                        "creator_name": "com.superlogical.terminal",
                        "label": format!("terminal {index}"),
                        "layer_id": format!("l{index}"),
                        "status": {"records": []},
                        "window_id": format!("w{index}"),
                    })
                })
                .collect();
            serde_json::json!({
                "blocks": blocks,
                "label": id,
                "member_count": 1,
                "revision": 1,
                "session_id": id,
            })
        })
        .collect();
    serde_json::json!({
        "account": "guest",
        "api_revision": 31,
        "endpoint": "unix:///demo",
        "host_id": "host",
        "instance_id": "i",
        "principal": {"gid": 1, "kind": "peer", "transport": "unix", "uid": 22},
        "rex_version": "1.0.1",
        "sessions": sessions,
    })
}

/// The roster built from `fixture(sessions)`.
fn roster_with(sessions: &[(&str, usize)]) -> Roster {
    let Ok(roster) = Roster::decode(fixture(sessions).to_string().as_bytes()) else {
        panic!("the fixture roster decodes");
    };
    roster
}

/// The roster `fixture((id, 1))` builds for each entry, with every session's
/// one terminal in the window `windows` names beside it. A move is read from
/// these window IDs alone.
fn windowed(windows: &[(&str, &str)]) -> Roster {
    let mut value = fixture(&windows.iter().map(|(id, _)| (*id, 1)).collect::<Vec<_>>());
    for (session, (_, window)) in value["sessions"]
        .as_array_mut()
        .unwrap_or_else(|| panic!("the fixture lists sessions"))
        .iter_mut()
        .zip(windows)
    {
        session["blocks"][0]["window_id"] = serde_json::json!(window);
    }
    let Ok(roster) = Roster::decode(value.to_string().as_bytes()) else {
        panic!("the fixture roster decodes");
    };
    roster
}

/// The ticket a live device begins for `sessions`, failing the test when the
/// device refuses the request.
fn begin(session: &mut Session, sessions: &[&str]) -> Ticket {
    let Some(ticket) = session.begin(recorded(sessions)) else {
        panic!("a live device holds one request");
    };
    ticket
}

/// One live connection record and the generation it was opened on.
fn live() -> (Session, Epoch) {
    let device = DeviceKey::new("local://");
    let (epoch, _publish, _feed) = open::<u32, &'static str>(device.clone());
    let mut session = Session::new(device);
    session.connect(epoch.clone());
    session.verified();
    (session, epoch)
}

#[test]
fn one_pending_operation_per_device() {
    let device = DeviceKey::new("local://");
    let mut session = Session::new(device.clone());
    // Nothing begins on a connection that is not Live.
    assert!(session.begin(recorded(&["s"])).is_none());
    let (epoch, _publish, _feed) = open::<u32, &'static str>(device);
    session.connect(epoch);
    assert!(
        session.begin(recorded(&["s"])).is_none(),
        "connecting is not live"
    );
    session.verified();
    let first = begin(&mut session, &["s"]);
    assert!(
        session.begin(recorded(&["s"])).is_none(),
        "one pending operation per device"
    );
    assert!(session.operation().ticket() == Some(&first));
    session.release();
    assert!(
        session.begin(recorded(&["s"])).is_some(),
        "the slot is free once released"
    );
    // A device that is no longer live begins nothing.
    session.ended(Failure::Unreachable);
    assert!(session.begin(recorded(&["s"])).is_none());
}

#[test]
fn a_lost_creation_is_read_back_to_needs_review_without_a_replay() {
    // The request records the fleet it is judged against before it leaves.
    let (mut session, _first) = live();
    let ticket = begin(&mut session, &["s", "t"]);
    // The reply was lost as `CreationUnknown`. Reconcile reads the same
    // device's own roster and finds the fleet unchanged: absence settles
    // nothing, so the answer is review and nothing is sent a second time.
    let unchanged = roster_with(&[("s", 1), ("t", 1)]);
    let answer = ticket.intent().settle(&unchanged).answer();
    assert_eq!(answer, Err(Receipt::NeedsReview));
    assert!(session.settle(&ticket, &answer));
    // The reservation stands while the answer is followed; once it is
    // released, the device reports what became of the request.
    assert_eq!(session.report().outcome, Outcome::InFlight);
    session.release();
    let record = session.report();
    assert_eq!(record.outcome, Outcome::NeedsReview);
    assert_eq!(record.session_id, None);
    assert_eq!(record.block_id, None);
    assert!(record.next.contains("rex list"), "{}", record.next);
}

#[test]
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn a_failed_repeat_cannot_claim_another_clients_only_shell() {
    let intent = recorded(&["existing"]);
    let after = roster_with(&[("existing", 1), ("theirs", 1)]);
    let mut replies = [Err(Receipt::NeedsReview), Err(Receipt::Rejected)].into_iter();
    let result = create_within(
        intent.key.as_deref(),
        || || false,
        |_, expired| {
            assert!(!expired());
            replies.next().unwrap()
        },
        || match intent.settle(&after).answer()? {
            Applied::Created(key) => Ok(key),
            Applied::Ended(_) | Applied::Moved(_) => unreachable!(),
        },
    );
    assert_eq!(result, Err(Receipt::Unconfirmed("theirs".into())));
    assert!(replies.next().is_none());
}

#[test]
fn a_fleet_without_a_new_workspace_settles_nothing() {
    // The request may still be running, so absence never becomes a refusal.
    let intent = recorded(&["s", "t"]);
    assert!(matches!(
        intent.settle(&roster_with(&[("s", 1), ("t", 1)])),
        Settled::Unsettled
    ));
    // A workspace the fleet already listed is never this creation, however
    // much it looks like one.
    assert!(matches!(
        recorded(&["u"]).settle(&roster_with(&[("u", 1)])),
        Settled::Unsettled
    ));
}

#[test]
fn two_new_workspaces_settle_nothing() {
    let intent = recorded(&["s", "t"]);
    // Another client's creation cannot be told from this window's.
    let roster = roster_with(&[("s", 1), ("t", 1), ("u", 1), ("v", 1)]);
    assert!(matches!(intent.settle(&roster), Settled::Unsettled));
}

#[test]
fn a_new_workspace_without_one_terminal_to_open_is_named_instead_of_confirmed() {
    let intent = recorded(&["s", "t"]);
    // The workspace is real, so it is named for review: nothing in it proves
    // it is this request's, and a second request would make another.
    for blocks in [0, 2] {
        assert!(
            matches!(
                intent.settle(&roster_with(&[("s", 1), ("t", 1), ("u", blocks)])),
                Settled::Unconfirmed(session) if session.as_ref() == "u"
            ),
            "{blocks} terminals were taken as one creation"
        );
    }
}

#[test]
fn a_settle_from_a_replaced_generation_changes_nothing() {
    let (mut session, _first) = live();
    let stale = begin(&mut session, &["s"]);
    // The device is opened again on another generation, so the request that
    // was out dies with the one it left.
    let (second, _publish, _feed) = open::<u32, &'static str>(DeviceKey::new("local://"));
    session.connect(second);
    session.verified();
    assert!(stale.cancelled());
    assert!(session.operation().ticket().is_none());
    // A new request owns the pending slot, and an answer for the old one
    // changes neither it nor the report.
    let current = begin(&mut session, &["s"]);
    assert!(!session.settle(&stale, &Ok(Applied::Created(created()))));
    assert!(session.operation().ticket() == Some(&current));
    assert_eq!(
        session.report().operation,
        Some(current.intent().operation())
    );
    session.release();
    assert_eq!(
        session.report().outcome,
        Outcome::None,
        "the stale answer was recorded"
    );
}

#[test]
fn pending_dies_with_the_epoch_while_the_report_stays() {
    let (mut session, _first) = live();
    let first = begin(&mut session, &["s"]);
    assert!(session.settle(&first, &Ok(Applied::Created(created()))));
    session.release();
    assert_eq!(session.report().outcome, Outcome::Created);
    // A second request is out when the connection ends.
    let second = begin(&mut session, &["s"]);
    assert_eq!(session.report().outcome, Outcome::InFlight);
    session.ended(Failure::Unreachable);
    assert!(
        second.cancelled(),
        "the pending request died with the epoch"
    );
    assert!(session.operation().ticket().is_none());
    // The last reported receipt survives: it says what a person read.
    let record = session.report();
    assert_eq!(record.outcome, Outcome::Created);
    assert_eq!(record.session_id.as_deref(), Some("s9"));
}

#[test]
fn a_cancelled_ticket_writes_nothing() {
    let (mut session, _first) = live();
    let ticket = begin(&mut session, &["s"]);
    session.release();
    assert!(ticket.cancelled());
    assert!(!session.settle(&ticket, &Ok(Applied::Created(created()))));
    assert!(session.operation().ticket().is_none());
    assert_eq!(session.report().outcome, Outcome::None);
}

#[test]
fn a_request_still_out_is_reported_as_out_and_not_as_its_answer() {
    let (mut session, _first) = live();
    assert_eq!(session.report().outcome, Outcome::None);
    let first = begin(&mut session, &["s"]);
    assert_eq!(session.report().outcome, Outcome::InFlight);
    assert!(session.settle(&first, &Ok(Applied::Created(created()))));
    session.release();
    // The outcome a request leaves stands until another request replaces it.
    assert_eq!(session.report().outcome, Outcome::Created);
    let second = begin(&mut session, &["s"]);
    assert_eq!(session.report().outcome, Outcome::InFlight);
    assert!(session.operation().ticket() == Some(&second));
}

#[test]
fn a_refusal_records_why_the_device_did_not_ask() {
    let (mut session, _first) = live();
    session.refuse(Error::Unverified);
    let record = session.report();
    assert_eq!(record.outcome, Outcome::Refused);
    assert_eq!(record.session_id, None);
    assert!(record.next.contains("Devices"), "{}", record.next);
    // A refusal while a request is out releases it: its ticket dies.
    let ticket = begin(&mut session, &["s"]);
    session.refuse(Error::Busy);
    assert!(ticket.cancelled());
    assert!(session.operation().ticket().is_none());
    assert_eq!(session.report().outcome, Outcome::Refused);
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
    let record = receipt::of(&recorded(&["s"]), &Ok(Applied::Created(created())));
    assert_eq!(record.schema, RECEIPT_SCHEMA);
    assert_eq!(record.outcome, Outcome::Created);
    assert_eq!(record.session_id.as_deref(), Some("s9"));
    assert_eq!(record.block_id.as_deref(), Some("b9"));
    assert!(record.next.contains("rex focus"), "{}", record.next);
}

#[test]
fn an_answer_that_names_no_workspace_never_reads_as_a_creation() {
    let intent = recorded(&["s"]);
    for result in [
        Err(Receipt::Undispatched),
        Err(Receipt::Rejected),
        Err(Receipt::NeedsReview),
    ] {
        let record = receipt::of(&intent, &result);
        assert_eq!(record.session_id, None, "{record:?}");
        assert_eq!(record.block_id, None, "{record:?}");
        assert_ne!(record.outcome, Outcome::Created, "{record:?}");
        // Every one of them says what to do instead of only what happened.
        assert!(!record.next.is_empty(), "{record:?}");
    }
    assert_eq!(
        receipt::of(&intent, &Err(Receipt::Undispatched)).outcome,
        Outcome::Undispatched
    );
    assert_eq!(
        receipt::of(&intent, &Err(Receipt::Rejected)).outcome,
        Outcome::Rejected
    );
    assert_eq!(
        receipt::of(&intent, &Err(Receipt::NeedsReview)).outcome,
        Outcome::NeedsReview
    );
}

#[test]
fn a_workspace_that_appeared_without_proof_is_named_for_review() {
    let record = receipt::of(&recorded(&["s"]), &Err(Receipt::Unconfirmed("u".into())));
    assert_eq!(record.outcome, Outcome::Partial);
    assert_eq!(record.session_id.as_deref(), Some("u"));
    // Nothing in it proves it holds the terminal this request asked for.
    assert_eq!(record.block_id, None);
    assert!(record.next.contains("rex list"), "{}", record.next);
}

#[test]
fn every_local_refusal_says_what_to_do_instead() {
    let mut steps = Vec::new();
    for error in [Error::Busy, Error::Gone, Error::Pending, Error::Unverified] {
        let record = receipt::refused(error);
        assert_eq!(record.outcome, Outcome::Refused);
        assert_eq!(record.session_id, None);
        assert_eq!(record.block_id, None);
        steps.push(record.next);
    }
    // Each refusal is one need, so two of them never read the same.
    let unique: BTreeSet<&String> = steps.iter().collect();
    assert_eq!(unique.len(), steps.len(), "{steps:?}");
}

#[test]
fn a_receipt_carries_no_device_address_or_label() {
    let record = receipt::of(&recorded(&["s"]), &Ok(Applied::Created(created())));
    let text = wire(&record).to_string();
    for private in ["-fixture", "unix://", "/home/", "@"] {
        assert!(!text.contains(private), "{private} in {text}");
    }
}

#[test]
fn the_operation_is_recorded_before_dispatch_and_reported_to_resolution() {
    let (mut session, _first) = live();
    let intent = recorded(&["s"]);
    let id = intent.operation_id();
    assert_eq!(intent.effect(), Effect::CreateWorkspace);
    // The exact verified target sits in the intent; a receipt carries only an
    // opaque fingerprint of it.
    assert_eq!(intent.target(), "-fixture");
    let fingerprint = intent.target_fingerprint();
    assert_eq!(fingerprint.len(), 16, "{fingerprint}");
    assert!(
        fingerprint
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)),
        "{fingerprint}"
    );
    let Some(ticket) = session.begin(intent.clone()) else {
        panic!("a live device holds one request")
    };
    let record = session.report();
    assert_eq!(record.outcome, Outcome::InFlight);
    let Some(operation) = record.operation.clone() else {
        panic!("an in-flight receipt names its operation")
    };
    assert_eq!(operation.id, id.to_string());
    assert_eq!(operation.target, fingerprint);
    assert_eq!(operation.effect, Effect::CreateWorkspace);
    assert!(session.settle(&ticket, &Ok(Applied::Created(created()))));
    session.release();
    let settled = session.report();
    assert_eq!(settled.outcome, Outcome::Created);
    assert_eq!(settled.operation, Some(operation));
    // A second request takes a new identity, never the one before it.
    let _second = begin(&mut session, &["s"]);
    let next = session.report();
    assert!(
        next.operation
            .as_ref()
            .is_some_and(|operation| operation.id != id.to_string()),
        "{next:?}"
    );
    // A local refusal sends nothing and names no operation.
    session.refuse(Error::Busy);
    let refused = session.report();
    assert_eq!(refused.outcome, Outcome::Refused);
    assert_eq!(refused.operation, None);
}

#[test]
fn a_target_fingerprint_names_the_verified_target_without_quoting_it() {
    let first = recorded(&["s"]);
    let other_target = Intent::record(
        "unix:///home/someone/rex/server.sock".into(),
        pin(),
        std::iter::empty(),
    );
    assert_ne!(
        first.target_fingerprint(),
        other_target.target_fingerprint()
    );
    let other_account = Intent::record("-fixture".into(), pin_as("other"), std::iter::empty());
    assert_ne!(
        first.target_fingerprint(),
        other_account.target_fingerprint()
    );
    // The same target and identity always fingerprint the same, whatever the
    // fleet it was recorded against.
    assert_eq!(
        first.target_fingerprint(),
        recorded(&["t"]).target_fingerprint()
    );
    let record = receipt::of(&first, &Ok(Applied::Created(created())));
    let text = wire(&record).to_string();
    for private in ["-fixture", "unix://", "/home/", "someone", "guest"] {
        assert!(!text.contains(private), "{private} in {text}");
    }
}

#[test]
fn an_end_settles_only_when_its_session_leaves_the_roster() {
    let intent = recorded_end(&["s", "t"], "s");
    // Still listed: the request may still be running or was not applied.
    assert!(matches!(
        intent.settle(&roster_with(&[("s", 1), ("t", 1)])),
        Settled::Unsettled
    ));
    // Gone from a fresh roster: the end is confirmed by the target leaving.
    let gone = intent.settle(&roster_with(&[("t", 1)]));
    assert!(matches!(&gone, Settled::Ended(subject) if subject.as_ref() == "s"));
    assert_eq!(gone.answer(), Ok(Applied::Ended("s".into())));
    // Another workspace leaving settles nothing.
    assert!(matches!(
        intent.settle(&roster_with(&[("s", 1)])),
        Settled::Unsettled
    ));
}

#[test]
fn an_end_that_leaves_the_session_is_needs_review() {
    let (mut session, _first) = live();
    let Some(ticket) = session.begin(recorded_end(&["s", "t"], "s")) else {
        panic!("a live device holds one request")
    };
    // The target is still present in the fresh roster, so the answer is review
    // and the same operation identity labels it.
    let answer = ticket
        .intent()
        .settle(&roster_with(&[("s", 1), ("t", 1)]))
        .answer();
    assert_eq!(answer, Err(Receipt::NeedsReview));
    assert!(session.settle(&ticket, &answer));
    session.release();
    let record = session.report();
    assert_eq!(record.outcome, Outcome::NeedsReview);
    assert_eq!(record.session_id, None);
    assert_eq!(record.subject.as_deref(), Some("s"));
    assert_eq!(
        record.operation.as_ref().map(|operation| operation.effect),
        Some(Effect::EndWorkspace)
    );
}

#[test]
fn every_effect_keeps_one_operation_identity() {
    let cases: [(Intent, Result<Applied, Receipt>, Outcome); 5] = [
        (
            recorded(&["s"]),
            Ok(Applied::Created(created())),
            Outcome::Created,
        ),
        (
            recorded_end(&["s"], "s"),
            Ok(Applied::Ended("s".into())),
            Outcome::Applied,
        ),
        (
            recorded_end(&["s"], "s"),
            Err(Receipt::NeedsReview),
            Outcome::NeedsReview,
        ),
        (
            recorded_transfer(&["s", "t"], "s", "w1", "t"),
            Ok(Applied::Moved("t".into())),
            Outcome::Applied,
        ),
        (
            recorded_transfer(&["s", "t"], "s", "w1", "t"),
            Err(Receipt::DestinationGone),
            Outcome::NeedsReview,
        ),
    ];
    for (intent, result, expected) in cases {
        let (mut session, _first) = live();
        let Some(ticket) = session.begin(intent.clone()) else {
            panic!("a live device holds one request")
        };
        let operation = session.report().operation;
        assert_eq!(
            operation.as_ref().map(|operation| operation.effect),
            Some(intent.effect())
        );
        assert!(session.settle(&ticket, &result));
        session.release();
        let record = session.report();
        assert_eq!(record.outcome, expected);
        assert_eq!(record.operation, operation);
    }
}

#[test]
fn an_applied_end_names_its_subject_and_not_a_workspace() {
    let intent = recorded_end(&["s", "t"], "s");
    let record = receipt::of(&intent, &Ok(Applied::Ended("s".into())));
    assert_eq!(record.outcome, Outcome::Applied);
    assert_eq!(record.subject.as_deref(), Some("s"));
    assert_eq!(record.session_id, None);
    assert_eq!(record.block_id, None);
    assert_eq!(
        record.operation.as_ref().map(|operation| operation.effect),
        Some(Effect::EndWorkspace)
    );
    assert!(record.next.contains("rex list"), "{}", record.next);
    assert!(!record.next.contains("focus"), "{}", record.next);
}

#[test]
fn a_move_settles_only_when_the_destination_holds_the_tab() {
    let intent = recorded_transfer(&["s", "t"], "s", "w1", "t");
    // The tab is still in its own workspace: one read cannot settle it.
    assert!(matches!(
        intent.settle(&windowed(&[("s", "w1"), ("t", "w0")])),
        Settled::Unsettled
    ));
    // The destination holds the tab's window ID, so the move is confirmed.
    let moved = intent.settle(&windowed(&[("s", "w0"), ("t", "w1")]));
    assert!(matches!(&moved, Settled::Moved(to) if to.as_ref() == "t"));
    assert_eq!(moved.answer(), Ok(Applied::Moved("t".into())));
    // A destination the roster no longer lists cannot be read at all.
    let gone = intent.settle(&windowed(&[("s", "w1")]));
    assert!(matches!(gone, Settled::DestinationGone));
    assert_eq!(gone.answer(), Err(Receipt::DestinationGone));
}

#[test]
fn an_applied_move_names_the_workspace_it_left_and_the_effect_it_asked_for() {
    let intent = recorded_transfer(&["s", "t"], "s", "w1", "t");
    let record = receipt::of(&intent, &Ok(Applied::Moved("t".into())));
    assert_eq!(record.outcome, Outcome::Applied);
    assert_eq!(record.subject.as_deref(), Some("s"));
    assert_eq!(record.session_id, None);
    assert_eq!(record.block_id, None);
    assert_eq!(
        record.operation.as_ref().map(|operation| operation.effect),
        Some(Effect::TransferWindow)
    );
    // The step names the destination, and nothing is resent.
    assert!(record.next.contains("t on Rex"), "{}", record.next);
    assert!(record.next.contains("rex list"), "{}", record.next);
}

#[test]
fn a_destination_that_left_the_roster_is_reviewed_not_reported_as_a_move() {
    let intent = recorded_transfer(&["s", "t"], "s", "w1", "t");
    let record = receipt::of(&intent, &Err(Receipt::DestinationGone));
    assert_eq!(record.outcome, Outcome::NeedsReview);
    assert_eq!(record.subject.as_deref(), Some("s"));
    assert!(
        record.next.contains("destination workspace left the list"),
        "{}",
        record.next
    );
    // In flight, the move names the source and the operation it recorded.
    let (mut session, _first) = live();
    let Some(ticket) = session.begin(intent) else {
        panic!("a live device holds one request")
    };
    let record = session.report();
    assert_eq!(record.outcome, Outcome::InFlight);
    assert_eq!(record.subject.as_deref(), Some("s"));
    assert_eq!(
        record.operation.as_ref().map(|operation| operation.effect),
        Some(Effect::TransferWindow)
    );
    assert_eq!(
        ticket.intent().transfer(),
        Some(&Transfer {
            window: "w1".into(),
            to: "t".into(),
        })
    );
}

#[test]
fn every_lost_reply_outcome_keeps_the_same_operation_identity() {
    let cases: [(&[(&str, usize)], Outcome); 3] = [
        (&[("s", 1), ("t", 1), ("u", 1)], Outcome::Partial),
        (&[("s", 1), ("t", 1), ("u", 2)], Outcome::Partial),
        (&[("s", 1), ("t", 1)], Outcome::NeedsReview),
    ];
    for (roster, expected) in cases {
        let (mut session, _first) = live();
        let ticket = begin(&mut session, &["s", "t"]);
        let operation = session.report().operation;
        assert!(operation.is_some());
        let answer = ticket.intent().settle(&roster_with(roster)).answer();
        assert!(session.settle(&ticket, &answer));
        session.release();
        let record = session.report();
        assert_eq!(record.outcome, expected);
        assert_eq!(record.operation, operation, "{expected:?}");
    }
}

#[test]
fn a_request_that_never_left_is_undispatched_and_keeps_its_operation() {
    let (mut session, _first) = live();
    let ticket = begin(&mut session, &["s"]);
    let operation = session.report().operation;
    assert!(session.settle(&ticket, &Err(Receipt::Undispatched)));
    session.release();
    let record = session.report();
    assert_eq!(record.outcome, Outcome::Undispatched);
    assert_eq!(record.operation, operation);
}

#[test]
fn a_matching_label_is_not_proof_of_the_creation() {
    let intent = recorded(&["s"]);
    // A workspace the fleet already held is never this creation, however much
    // its label looks like one Rex would give a new workspace.
    let mut old = roster_with(&[("s", 1)]);
    old.sessions[0].label = "New Workspace".into();
    assert!(matches!(intent.settle(&old), Settled::Unsettled));
    // A matching label cannot prove who created the only new workspace.
    for label in ["New Workspace", "anything else"] {
        let mut roster = roster_with(&[("s", 1), ("u", 1)]);
        roster.sessions[0].label = "New Workspace".into();
        roster.sessions[1].label = label.into();
        assert!(matches!(
            intent.settle(&roster),
            Settled::Unconfirmed(id) if id.as_ref() == "u"
        ));
    }
}

#[test]
fn a_restart_holds_no_pending_operation_and_no_key_to_reuse() {
    // A request is out when the client ends. Nothing about it is persisted, so
    // the next run starts with no pending operation and no key: it must ask
    // again rather than resend the write an earlier run left unknown.
    let (mut session, _first) = live();
    let ticket = begin(&mut session, &["s"]);
    drop(session);
    assert!(ticket.cancelled());
    let device = DeviceKey::new("local://");
    let (epoch, _publish, _feed) = open::<u32, &'static str>(device.clone());
    let mut restarted = Session::new(device);
    restarted.connect(epoch);
    restarted.verified();
    assert!(restarted.operation().ticket().is_none());
    assert!(!restarted.settle(&ticket, &Ok(Applied::Created(created()))));
    let record = restarted.report();
    assert_eq!(record.outcome, Outcome::None);
    assert_eq!(record.operation, None);
}

/// Run one creation whose asks answer `replies` in turn, and count the asks and
/// the roster reads. `late` says the repeat is out of time.
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn run_creation(
    replies: Vec<Result<Key, Receipt>>,
    late: bool,
) -> (Result<Key, Receipt>, usize, usize) {
    let mut replies = replies.into_iter();
    let (mut asks, mut reads) = (0, 0);
    let intent = recorded(&[]);
    let result = create_within(
        intent.key.as_deref(),
        || || late,
        |key, expired| {
            assert!(key.is_some() && key == intent.key.as_deref());
            if expired() {
                return Err(Receipt::Undispatched);
            }
            asks += 1;
            replies.next().unwrap()
        },
        || {
            reads += 1;
            Err(Receipt::NeedsReview)
        },
    );
    (result, asks, reads)
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn a_lost_creation_is_asked_again_once_with_the_same_key() {
    let lost = || Err(Receipt::NeedsReview);
    assert_eq!(
        run_creation(vec![lost(), Ok(created())], false),
        (Ok(created()), 2, 0),
        "the repeat names the workspace the first request made"
    );
    assert_eq!(
        run_creation(vec![lost(), lost()], false),
        (lost(), 2, 1),
        "a second loss is read back, never asked a third time"
    );
    // The first request may still have run, so only the roster can answer.
    for refused in [Receipt::Rejected, Receipt::Undispatched] {
        assert_eq!(
            run_creation(vec![lost(), Err(refused)], false),
            (lost(), 2, 1)
        );
    }
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn a_late_or_answered_creation_is_not_asked_again() {
    assert_eq!(
        run_creation(vec![Err(Receipt::NeedsReview)], true),
        (Err(Receipt::NeedsReview), 1, 1),
        "Rex may have forgotten the key, so a late repeat could create a second workspace"
    );
    assert_eq!(
        run_creation(vec![Ok(created())], false),
        (Ok(created()), 1, 0)
    );
    for answer in [Receipt::Rejected, Receipt::Undispatched] {
        assert_eq!(
            run_creation(vec![Err(answer.clone())], false),
            (Err(answer), 1, 0)
        );
    }
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn every_request_has_its_own_key_and_no_receipt_shows_it() {
    let (first, second) = (recorded(&[]), recorded(&[]));
    assert_ne!(first.key, second.key);
    let key = first.key.clone().unwrap();
    let (mut session, _) = live();
    let ticket = session.begin(first).unwrap();
    assert!(!wire(&session.report()).to_string().contains(&key));
    assert!(session.settle(&ticket, &Ok(Applied::Created(created()))));
    assert!(!wire(&session.report()).to_string().contains(&key));
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn only_builds_that_passed_the_fixtures_get_a_key() {
    for (version, keyed) in [
        ("1.0.1", true),
        ("1.1.0-preview.4", true),
        ("1.1.0-preview.5", false),
        ("1.0.10", false),
        ("", false),
    ] {
        let mut build = pin();
        Arc::get_mut(&mut build).unwrap().rex_version = version.into();
        let intent = Intent::record("-fixture".into(), build, std::iter::empty());
        assert_eq!(intent.key.is_some(), keyed, "{version}");
    }
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn unqualified_builds_get_one_unkeyed_attempt() {
    let mut other = pin();
    Arc::get_mut(&mut other).unwrap().rex_version = "unverified".into();
    let intent = Intent::record("-fixture".into(), other, std::iter::empty());
    let mut attempts = Vec::new();
    let result = create_within(
        intent.key.as_deref(),
        || || false,
        |key, expired| {
            assert!(!expired());
            attempts.push(key.map(str::to_owned));
            Err(Receipt::NeedsReview)
        },
        || Err(Receipt::Unconfirmed("candidate".into())),
    );
    assert_eq!(attempts, [None]);
    assert_eq!(result, Err(Receipt::Unconfirmed("candidate".into())));
    assert!(recorded_end(&["s"], "s").key.is_none());
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn a_window_closes_by_either_clock() {
    let lasts = Duration::from_secs(15);
    let window = Window::open(lasts);
    let (began, wall) = (window.began, window.wall);
    let second = Duration::from_secs(1);
    let short = lasts - second;
    assert_eq!(window.left_at(began + short, wall + short), second);
    assert!(window.left_at(began + lasts, wall + lasts).is_zero());
    // The machine slept: only the wall clock went on.
    let slept = wall + Duration::from_secs(600);
    assert!(window.left_at(began + second, slept).is_zero());
    // The wall clock was set back, so it cannot tell.
    assert!(window.left_at(began + second, wall - second).is_zero());
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn a_repeat_that_expires_while_it_connects_is_not_sent() {
    let checks = std::cell::Cell::new(0);
    let expired = || checks.replace(checks.get() + 1) > 0;
    let mut sent = 0;
    let result = create_within(
        Some("key"),
        || expired,
        |_, expired| {
            if expired() {
                return Err(Receipt::Undispatched);
            }
            sent += 1;
            Err(Receipt::NeedsReview)
        },
        || Err(Receipt::NeedsReview),
    );
    assert_eq!((result, sent), (Err(Receipt::NeedsReview), 1));
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn initial_setup_does_not_spend_the_retry_window() {
    let elapsed = std::cell::Cell::new(Duration::ZERO);
    let mut first = true;
    let result = create_within(
        Some("key"),
        || {
            let sent = elapsed.get();
            let clock = &elapsed;
            move || clock.get() - sent >= REPEAT_WITHIN
        },
        |_, expired| {
            if first {
                first = false;
                elapsed.set(REPEAT_WITHIN);
                assert!(!expired());
                Err(Receipt::NeedsReview)
            } else {
                assert!(!expired());
                Ok(created())
            }
        },
        || Err(Receipt::NeedsReview),
    );
    assert_eq!(result, Ok(created()));
}
