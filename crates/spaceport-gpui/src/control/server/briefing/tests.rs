// ABOUTME: Checks briefing status answers from the window's own reading.
// ABOUTME: Pins each refusal, and that no answer carries anything private.
#![allow(clippy::expect_used, clippy::unwrap_used)]
use super::*;
use crate::control::protocol::{Caller, Request};
use crate::{
    briefing::tests::listing,
    config::AgentEntry,
    control::server,
    endpoint::{Endpoint, tests::briefing::endpoint_with_reading},
    sidebar::layout_tests::fixture_window,
};
use gpui::{App, TestAppContext};
use spaceport_client::protocol::AgentStatus;

fn call(pane: &str) -> Call<BriefingOp> {
    Call {
        caller: Caller::default(),
        op: BriefingOp::Status {
            pane_id: pane.into(),
        },
    }
}

/// Sends `call` through a real control socket and answers it at once; a
/// request the server parks instead fails the test.
fn serve(call: Call<BriefingOp>, cx: &mut App) -> Response {
    let address = socket::test_address();
    let server = socket::Server::bind(&address.path).unwrap();
    let path = address.path.clone();
    let result = std::thread::spawn(move || socket::call(&path, &Request::Briefing(call)));
    let incoming = server.next().unwrap();
    let mut state = server::State::default();
    server::serve(incoming, &mut state, cx);
    assert!(state.watches.0.is_empty(), "a status is answered at once");
    result.join().unwrap().unwrap()
}

/// A window whose one endpoint has read `agents` of `boot`, with `agent_entry`
/// set as the person's setting says.
fn reading(agents: &[(&str, AgentStatus, u64)]) -> Endpoint {
    endpoint_with_reading(listing("boot-v1", 7, agents))
}

/// Asks `pane`'s status in a window whose host read `agents`.
fn asked(
    cx: &mut TestAppContext,
    agents: &[(&str, AgentStatus, u64)],
    enabled: AgentEntry,
    pane: &str,
) -> Response {
    let (view, cx) = cx.add_window_view(fixture_window);
    cx.update(|_, cx| {
        view.update(cx, |view, _| {
            view.endpoints = vec![reading(agents)];
            view.selected_endpoint = 0;
            view.config.agent_entry = enabled;
        });
    });
    cx.cx.update(|cx| serve(call(pane), cx))
}

fn status(response: Response) -> (String, BriefingStatus) {
    match response {
        Response::Briefing {
            reply: Reply::Status { pane_id, status },
        } => (pane_id, status),
        response => panic!("{response:?}"),
    }
}

fn refusal(response: &Response) -> Option<ErrorCode> {
    match response {
        Response::Error { code, .. } => Some(*code),
        _ => None,
    }
}

fn message(response: &Response) -> &str {
    match response {
        Response::Error { message, .. } => message,
        response => panic!("{response:?}"),
    }
}

#[gpui::test]
fn a_status_reports_the_windows_reading_of_the_pane(cx: &mut TestAppContext) {
    let (pane, status) = status(asked(
        cx,
        &[("w1:p1", AgentStatus::Blocked, 4)],
        AgentEntry::Briefing,
        "w1:p1",
    ));
    assert_eq!(
        pane, "w1:p1",
        "the answer names the pane that was asked about"
    );
    // The daemon's `blocked` is the person's turn, not a question.
    assert_eq!(status.label, "waiting");
    assert_eq!(
        status.unread, 1,
        "the reading's one fact arrived before any review marker"
    );
    assert!(
        status.age_ms.is_some(),
        "a reading this window already took states its age"
    );
    assert!(
        status.gaps.is_empty(),
        "a reading this connection kept a record of has no gap"
    );
}

#[gpui::test]
fn an_answer_carries_the_four_facts_and_nothing_else(cx: &mut TestAppContext) {
    let response = asked(
        cx,
        &[("w1:p1", AgentStatus::Working, 4)],
        AgentEntry::Briefing,
        "w1:p1",
    );
    let value = serde_json::to_value(&response).unwrap();
    assert_eq!(value["reply"]["status"]["label"], "working");
    // No prompt, terminal cell, path, draft or session key has a field to sit
    // in, so a caller that prints the answer cannot quote one.
    assert_eq!(keys(&value["reply"]), ["kind", "pane_id", "status"]);
    assert_eq!(
        keys(&value["reply"]["status"]),
        ["age_ms", "gaps", "label", "unread"]
    );
}

/// The field names of one JSON object, sorted.
fn keys(value: &serde_json::Value) -> Vec<&str> {
    let mut keys: Vec<&str> = value
        .as_object()
        .unwrap_or_else(|| panic!("{value} is not an object"))
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    keys
}

#[gpui::test]
fn briefing_turned_off_is_refused_as_unsupported(cx: &mut TestAppContext) {
    let response = asked(
        cx,
        &[("w1:p1", AgentStatus::Working, 4)],
        AgentEntry::Existing,
        "w1:p1",
    );
    assert_eq!(refusal(&response), Some(ErrorCode::Unsupported));
    assert!(message(&response).contains("agent_entry briefing"));
}

#[gpui::test]
fn a_pane_the_reading_does_not_list_is_not_found(cx: &mut TestAppContext) {
    let response = asked(
        cx,
        &[("w1:p1", AgentStatus::Working, 4)],
        AgentEntry::Briefing,
        "w1:p9",
    );
    assert_eq!(refusal(&response), Some(ErrorCode::NotFound));
    assert!(
        message(&response).contains("w1:p9"),
        "{}",
        message(&response)
    );
}

#[gpui::test]
fn a_pane_listed_twice_is_ambiguous(cx: &mut TestAppContext) {
    let response = asked(
        cx,
        &[
            ("w1:p1", AgentStatus::Working, 4),
            ("w1:p1", AgentStatus::Blocked, 9),
        ],
        AgentEntry::Briefing,
        "w1:p1",
    );
    assert_eq!(refusal(&response), Some(ErrorCode::Ambiguous));
    assert!(message(&response).contains("more than once"));
    assert!(
        message(&response).contains("w1:p1"),
        "{}",
        message(&response)
    );
}
