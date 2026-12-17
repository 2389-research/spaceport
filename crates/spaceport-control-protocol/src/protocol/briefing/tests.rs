#![allow(clippy::unwrap_used)]
use super::*;
use crate::protocol::{Call, Caller, Request, Response};

#[test]
fn briefing_requests_have_a_stable_wire_form() {
    let request = Request::Briefing(Call {
        caller: Caller::default(),
        op: BriefingOp::Status {
            pane_id: "w1:p1".into(),
        },
    });
    let text = serde_json::to_string(&request).unwrap();
    assert_eq!(
        text,
        r#"{"method":"briefing","caller":{"pane_id":null,"workspace_id":null,"daemon_socket":null},"op":{"op":"status","pane_id":"w1:p1"}}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&text).unwrap(), request);
}

#[test]
fn malformed_briefing_requests_are_rejected() {
    for invalid in [
        // No target at all.
        r#"{"method":"briefing","caller":{},"op":{"op":"status"}}"#,
        // A target this family does not take.
        r#"{"method":"briefing","caller":{},"op":{"op":"status","pane_id":"w1:p1","focus":true}}"#,
        // The marking operation belongs to its own issue, so an app that
        // cannot mark must not receive one.
        r#"{"method":"briefing","caller":{},"op":{"op":"mark","pane_id":"w1:p1"}}"#,
        r#"{"method":"briefing","caller":{},"op":{"op":"list"}}"#,
    ] {
        assert!(
            serde_json::from_str::<Request>(invalid).is_err(),
            "{invalid}"
        );
    }
}

#[test]
fn a_status_reply_round_trips_and_names_its_target() {
    let response = Response::Briefing {
        reply: Reply::Status {
            pane_id: "w1:p1".into(),
            status: BriefingStatus {
                label: "waiting".into(),
                unread: 2,
                age_ms: None,
                gaps: vec!["no_record".into(), "lost".into()],
            },
        },
    };
    let text = serde_json::to_string(&response).unwrap();
    assert_eq!(
        text,
        r#"{"status":"briefing","reply":{"kind":"status","pane_id":"w1:p1","status":{"label":"waiting","unread":2,"age_ms":null,"gaps":["no_record","lost"]}}}"#
    );
    assert_eq!(serde_json::from_str::<Response>(&text).unwrap(), response);
}

#[test]
fn reading_a_status_does_not_wait() {
    let request = Request::Briefing(Call {
        caller: Caller::default(),
        op: BriefingOp::Status {
            pane_id: "w1:p1".into(),
        },
    });
    assert_eq!(request.wait_seconds(), 0);
}
