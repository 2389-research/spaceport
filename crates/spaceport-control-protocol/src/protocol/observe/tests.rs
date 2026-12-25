// ABOUTME: Checks the wire form of the observe requests and their replies.
// ABOUTME: Pins the page bounds and that a target no app issues is refused.
#![allow(clippy::unwrap_used)]
use super::*;
use crate::protocol::{Call, Caller, Request, Response};

#[test]
fn observe_requests_have_a_stable_wire_form() {
    let request = Request::Observe(Call {
        caller: Caller::default(),
        op: ObserveOp::Sessions {
            offset: 8,
            limit: 4,
            status: Some(AgentStatus::Blocked),
        },
    });
    let text = serde_json::to_string(&request).unwrap();
    assert_eq!(
        text,
        r#"{"method":"observe","caller":{"pane_id":null,"workspace_id":null,"daemon_socket":null},"op":{"op":"sessions","offset":8,"limit":4,"status":"blocked"}}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&text).unwrap(), request);

    let show = Request::Observe(Call {
        caller: Caller::default(),
        op: ObserveOp::Show {
            target: Target::checked("00ff1a2b").unwrap(),
        },
    });
    let text = serde_json::to_string(&show).unwrap();
    assert_eq!(
        text,
        r#"{"method":"observe","caller":{"pane_id":null,"workspace_id":null,"daemon_socket":null},"op":{"op":"show","target":"00ff1a2b"}}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&text).unwrap(), show);
}

#[test]
fn a_page_may_leave_out_every_choice_it_defaults() {
    let request: Request =
        serde_json::from_str(r#"{"method":"observe","caller":{},"op":{"op":"sessions"}}"#).unwrap();
    let Request::Observe(call) = request else {
        panic!("{request:?}");
    };
    assert_eq!(call.op.offset(), 0);
    assert_eq!(call.op.status(), None);
    assert!(
        call.op.limit() > 0 && call.op.limit() <= MAX_PAGE,
        "a page a caller did not bound is small enough to read"
    );
    assert!(call.op.validated().is_ok());
}

#[test]
fn malformed_observe_requests_are_rejected() {
    for invalid in [
        // No target at all, and a target this family does not take.
        r#"{"method":"observe","caller":{},"op":{"op":"show"}}"#,
        r#"{"method":"observe","caller":{},"op":{"op":"show","target":"00ff","pane":"w1:p1"}}"#,
        // A verb this family does not have, and a page it does not take.
        r#"{"method":"observe","caller":{},"op":{"op":"read","target":"00ff"}}"#,
        r#"{"method":"observe","caller":{},"op":{"op":"sessions","pane":"w1:p1"}}"#,
        // A status this protocol does not name.
        r#"{"method":"observe","caller":{},"op":{"op":"sessions","status":"thinking"}}"#,
    ] {
        assert!(
            serde_json::from_str::<Request>(invalid).is_err(),
            "{invalid}"
        );
    }
}

#[test]
fn a_page_is_clamped_to_the_bound_it_may_not_pass() {
    let op = ObserveOp::Sessions {
        offset: MAX_OFFSET,
        limit: MAX_PAGE * 4,
        status: None,
    };
    assert_eq!(op.limit(), MAX_PAGE);
    assert!(op.validated().is_ok(), "the last page a walk may ask from");
}

#[test]
fn a_page_past_the_bound_or_of_no_rows_is_refused() {
    let past = ObserveOp::Sessions {
        offset: MAX_OFFSET + 1,
        limit: 1,
        status: None,
    };
    assert_eq!(past.validated(), Err(Error::Offset));
    let empty = ObserveOp::Sessions {
        offset: 0,
        limit: 0,
        status: None,
    };
    assert_eq!(empty.validated(), Err(Error::Limit));
}

#[test]
fn a_target_is_only_the_hexadecimal_text_this_app_prints() {
    for refused in ["", "00ff ", "00FF", "../etc", "00ff\n", &"0".repeat(65)] {
        assert_eq!(
            Target::checked(refused),
            Err(Error::Target),
            "{refused:?} is not a target"
        );
    }
    assert_eq!(
        Target::checked("0a9b").unwrap().as_str(),
        "0a9b",
        "a target is handed back exactly as it was issued"
    );
}

#[test]
fn a_page_carries_its_rows_their_next_offset_and_their_coverage() {
    let reply = Reply::Sessions {
        sessions: vec![session()],
        total: 2,
        next: Some(1),
        coverage: vec![Coverage {
            window: 7,
            host: Some(Host {
                id: "local".into(),
                label: "Local".into(),
            }),
            sessions: 2,
            unread: None,
        }],
    };
    round_trip(&reply);

    let show = Reply::Session {
        session: Box::new(session()),
    };
    round_trip(&show);

    let unread = Reply::Sessions {
        sessions: Vec::new(),
        total: 0,
        next: None,
        coverage: vec![Coverage {
            window: 7,
            host: None,
            sessions: 0,
            unread: Some(Unread::NoHost),
        }],
    };
    round_trip(&unread);
}

/// One row, as an answer carries it.
fn session() -> Session {
    Session {
        target: Target::checked("00ff").unwrap(),
        window: 7,
        host: "local".into(),
        host_label: "Local".into(),
        boot: "boot-v1".into(),
        revision: 12,
        pane: "w1:p1".into(),
        workspace: Some("spaceport".into()),
        tab: Some("build".into()),
        agent: Some("Claude Code".into()),
        status: Some(AgentStatus::Blocked),
        observed_ms: Some(1_700_000_000_000),
    }
}

/// `reply`, as one response and back: an answer a caller reads is the one the
/// app wrote.
fn round_trip(reply: &Reply) {
    let response = Response::Observe {
        reply: reply.clone(),
    };
    let text = serde_json::to_string(&response).unwrap();
    assert_eq!(serde_json::from_str::<Response>(&text).unwrap(), response);
}

#[test]
fn agent_diagnostics_use_the_same_page_bounds_as_sessions() {
    let parse = |limit| {
        serde_json::from_value::<ObserveOp>(
            serde_json::json!({"op":"agents","limit":limit,"offset":2,"status":"done"}),
        )
        .unwrap()
    };
    let op = parse(MAX_PAGE + 1);
    assert_eq!(op.limit(), MAX_PAGE);
    assert_eq!(op.offset(), 2);
    assert_eq!(op.status(), Some(AgentStatus::Done));
    assert!(parse(0).validated().is_err());
}
