// ABOUTME: Exercise the revision 31 control handoff using Rex status events.
// ABOUTME: Keep connection ordering independent of individual session revisions.
use super::*;
use crate::control::{Error as Fault, Inbox, Outcome};
use serde_json::{Value, json};

fn report(seq: u64) -> String {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../../../docs/spaceport/evidence/rex-revision-31.json"
    ))
    .unwrap();
    json!({"type":"event","seq":seq,"payload":fixture["events"][1]}).to_string()
}

#[test]
fn status_before_reply_only_applies_above_its_watermark() {
    let mut inbox = Inbox::default();
    for seq in 1..=2 {
        let text = if seq == 1 {
            report(seq).replace("build/test", "older")
        } else {
            report(seq)
        };
        assert!(inbox.receive(&text, "1").unwrap().is_none());
    }
    let reply = inbox
        .receive(r#"{"type":"response","seq":1,"id":"1","payload":{}}"#, "1")
        .unwrap()
        .unwrap();
    assert_eq!(reply.seq, 1);
    let mut state = roster::sample();
    state["sessions"][0]["blocks"][0]["block_id"] = json!("block:fixture");
    state["sessions"][0]["blocks"][0]["status"]["records"] = json!([]);
    let mut view = Roster::decode(state.to_string().as_bytes()).unwrap();
    let marks = std::collections::HashMap::from([("block:fixture".to_owned(), 1)]);
    assert_eq!(
        inbox.reconcile(&mut view, 0, &marks).unwrap(),
        Outcome::Changed
    );
    assert_eq!(view.sessions[0].blocks[0].attention(), Some(State::Blocked));
    let records = &view.sessions[0].blocks[0].status.as_ref().unwrap().records;
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].id, "build/test");
    inbox.receive(&report(3), "").unwrap();
    assert_eq!(
        inbox.reconcile(&mut view, 0, &marks).unwrap(),
        Outcome::Unchanged
    );
    inbox
        .receive(&report(4).replace("session:fixture", "session:other"), "")
        .unwrap();
    assert_eq!(
        inbox.reconcile(&mut view, 0, &marks).unwrap(),
        Outcome::Refresh
    );
}

#[test]
fn reject_an_older_response_or_ambiguous_result() {
    let mut inbox = Inbox::default();
    inbox
        .receive(r#"{"type":"response","id":"1","seq":4,"payload":{}}"#, "1")
        .unwrap();
    assert!(matches!(
        inbox.receive(r#"{"type":"response","id":"2","seq":2,"payload":{}}"#, "2"),
        Err(Fault::Sequence)
    ));
    assert!(matches!(inbox.receive(r#"{"type":"response","id":"2","seq":4,"payload":{},"error":{"code":"refused","status":403}}"#,"2"),Err(Fault::Invalid)));
}

#[test]
fn a_catalog_change_after_its_snapshot_requires_a_new_read() {
    let mut inbox = Inbox::default();
    let mut view = Roster::decode(roster::sample().to_string().as_bytes()).unwrap();
    for (seq, outcome) in [(1, Outcome::Unchanged), (2, Outcome::Refresh)] {
        let event = json!({"type":"event","seq":seq,"payload":{"type":"session_created","payload":{"session":{"session_id":"session:other","label":"same"}}}});
        inbox.receive(&event.to_string(), "").unwrap();
        assert_eq!(
            inbox.reconcile(&mut view, 1, &Default::default()).unwrap(),
            outcome
        );
    }
}

#[test]
fn a_gap_duplicate_or_dropped_event_invalidates_the_epoch() {
    let mut inbox = Inbox::default();
    assert!(matches!(
        inbox.receive(&report(2), "1"),
        Err(Fault::Sequence)
    ));
    inbox.receive(&report(1), "1").unwrap();
    assert!(matches!(
        inbox.receive(&report(1), "1"),
        Err(Fault::Sequence)
    ));
    assert!(matches!(
        inbox.receive(
            r#"{"type":"event","seq":2,"payload":{"type":"event_dropped","payload":{}}}"#,
            "1"
        ),
        Err(Fault::Sequence)
    ));
}

#[test]
fn correlate_errors_and_ignore_future_envelopes() {
    let mut inbox = Inbox::default();
    assert!(
        inbox
            .receive(r#"{"type":"future"}"#, "1")
            .unwrap()
            .is_none()
    );
    assert!(matches!(
        inbox.receive(r#"{"type":"response","seq":0,"id":"2","payload":{}}"#, "1"),
        Err(Fault::Correlation)
    ));
    assert!(matches!(inbox.receive(r#"{"type":"response","seq":0,"id":"1","error":{"status":403,"code":"refused","message":"private"}}"#,"1"),Err(Fault::Denied)));
}

#[test]
fn disappearing_targets_allow_a_rescan_but_missing_methods_do_not() {
    for (code, moving) in [
        ("session_not_found", true),
        ("not_found", true),
        ("method_not_found", false),
    ] {
        let response =
            json!({"type":"response","id":"1","seq":1,"error":{"status":404,"code":code}});
        let result = Inbox::default().receive(&response.to_string(), "1");
        assert_eq!(matches!(result, Err(Fault::Moving)), moving);
    }
    // A method the server does not serve is its own class: the server
    // answered, so this build differs and the device is not unreachable.
    let response = json!({"type":"response","id":"1","seq":1,
        "error":{"status":404,"code":"method_not_found"}});
    assert!(matches!(
        Inbox::default().receive(&response.to_string(), "1"),
        Err(Fault::Unsupported)
    ));
}

#[test]
fn compare_view_changes_with_the_target_revision_not_the_connection_sequence() {
    let mut view = Roster::decode(roster::sample().to_string().as_bytes()).unwrap();
    view.sessions[0].revision = 7;
    let mut inbox = Inbox::default();
    for (seq, revision, expected) in [
        (1, 6, Outcome::Unchanged),
        (2, 7, Outcome::Unchanged),
        (3, 8, Outcome::Rescan("session:fixture".to_owned())),
    ] {
        let event = json!({"type":"event","seq":seq,"payload":{"type":"session_event",
            "payload":{"session_id":"session:fixture","event":{"type":"session_view_changed","payload":{"revision":revision}}}}});
        inbox.receive(&event.to_string(), "").unwrap();
        assert_eq!(
            inbox.reconcile(&mut view, 0, &Default::default()).unwrap(),
            expected
        );
    }
}

#[test]
fn a_view_change_keeps_the_events_queued_behind_it() {
    let mut state = roster::sample();
    state["sessions"][0]["blocks"][0]["block_id"] = json!("block:fixture");
    state["sessions"][0]["blocks"][0]["status"]["records"] = json!([]);
    state["sessions"][0]["revision"] = json!(7);
    let mut view = Roster::decode(state.to_string().as_bytes()).unwrap();
    let mut inbox = Inbox::default();
    let view_change = json!({"type":"event","seq":1,"payload":{"type":"session_event",
        "payload":{"session_id":"session:fixture","event":{"type":"session_view_changed","payload":{"revision":8}}}}});
    inbox.receive(&view_change.to_string(), "").unwrap();
    inbox
        .receive(&report(2).replace("build/test", "newer"), "")
        .unwrap();
    let marks = std::collections::HashMap::from([("block:fixture".to_owned(), 1)]);
    assert_eq!(
        inbox.reconcile(&mut view, 0, &marks).unwrap(),
        Outcome::Rescan("session:fixture".to_owned())
    );
    // The status event was never dropped: it applies once the session is re-read
    // and its own reply boundary marks it as newer than the read.
    assert_eq!(
        inbox.reconcile(&mut view, 0, &marks).unwrap(),
        Outcome::Changed
    );
    assert_eq!(view.sessions[0].blocks[0].attention(), Some(State::Blocked));
}

#[test]
fn a_view_change_for_an_unread_session_needs_the_catalog() {
    let mut view = Roster::decode(roster::sample().to_string().as_bytes()).unwrap();
    let mut inbox = Inbox::default();
    let event = json!({"type":"event","seq":1,"payload":{"type":"session_event",
        "payload":{"session_id":"session:other","event":{"type":"session_view_changed","payload":{"revision":1}}}}});
    inbox.receive(&event.to_string(), "").unwrap();
    assert_eq!(
        inbox.reconcile(&mut view, 0, &Default::default()).unwrap(),
        Outcome::Refresh
    );
}

#[test]
fn bounded_handoff_rejects_an_unanswered_event_flood() {
    let mut inbox = Inbox::default();
    for seq in 1..=256 {
        inbox.receive(&report(seq), "1").unwrap();
    }
    assert!(matches!(
        inbox.receive(&report(257), "1"),
        Err(Fault::Backlog)
    ));
}

#[test]
fn retry_only_broken_transports() {
    use std::io::ErrorKind;
    for kind in [
        ErrorKind::ConnectionReset,
        ErrorKind::TimedOut,
        ErrorKind::BrokenPipe,
    ] {
        let error = Fault::from(tungstenite::Error::Io(kind.into()));
        assert!(Error::Control(error).retryable_transport());
    }
    for error in [
        Error::Identity,
        Error::Untrusted,
        Error::Control(Fault::Denied),
        Error::Control(Fault::Refused(403)),
        Error::Control(Fault::Sequence),
        Error::Control(Fault::Handshake),
        Error::Stream(ErrorKind::PermissionDenied.into()),
        // SSH may close before the identity prefix on a rejected login.
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        Error::Ssh(ssh::Error::Stream(ErrorKind::UnexpectedEof.into())),
    ] {
        assert!(!error.retryable_transport());
    }
}
