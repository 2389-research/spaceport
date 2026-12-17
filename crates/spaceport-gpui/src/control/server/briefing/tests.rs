// ABOUTME: Checks briefing status and open answer from the window's own reading.
// ABOUTME: Pins each refusal, and that a refusal leaves the window asking nobody.
#![allow(clippy::expect_used, clippy::unwrap_used)]
use super::*;
use crate::control::protocol::{Caller, Request};
use crate::{
    briefing::tests::listing,
    config::AgentEntry,
    control::server,
    endpoint::{Endpoint, tests::briefing::endpoint_with_reading},
    navigation::OwnedNavigationTarget,
    sidebar::layout_tests::fixture_window,
};
use gpui::{App, TestAppContext};
use spaceport_client::{
    ConnectTarget,
    protocol::{AgentStatus, ClientShellPane, ClientShellSnapshot},
};
use std::sync::Arc;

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

// # Opening a pane
//
// The same window, asked to open instead of report: the pane it focuses is the
// one its own reading lists, and every refusal sends no focus request at all.

fn open_call(pane: &str) -> Call<BriefingOp> {
    Call {
        caller: Caller::default(),
        op: BriefingOp::Open {
            pane_id: pane.into(),
        },
    }
}

/// One snapshot of `boot` at revision 7 listing `agents`, with a pane row in the
/// workspace and tab that hold each of them.
fn shown(boot: &str, agents: &[(&str, AgentStatus, u64)]) -> ClientShellSnapshot {
    let mut snapshot = listing(boot, 7, agents);
    let mut panes: Vec<ClientShellPane> = Vec::new();
    for pane in snapshot.agents.iter().map(|agent| agent.pane_id.as_str()) {
        if panes.iter().any(|row| row.pane_id == pane) {
            continue;
        }
        panes.push(ClientShellPane {
            pane_id: pane.to_owned(),
            workspace_id: "w0".into(),
            tab_id: "t0".into(),
            label: None,
            cwd: None,
            foreground_cwd: None,
            focused: panes.is_empty(),
            right_click_passthrough: false,
        });
    }
    snapshot.panes = panes;
    snapshot
}

/// A window whose one endpoint read `snapshot`, and `pane` asked to open in it.
/// The pane the window queued to focus, if it queued one, comes back beside the
/// answer.
fn open_asked(
    cx: &mut TestAppContext,
    snapshot: ClientShellSnapshot,
    pane: &str,
) -> (Response, Option<OwnedNavigationTarget>) {
    let (view, cx) = cx.add_window_view(fixture_window);
    cx.update(|_, cx| {
        view.update(cx, |view, _| {
            view.endpoints = vec![endpoint_with_reading(snapshot)];
            view.selected_endpoint = 0;
        });
    });
    let response = cx.cx.update(|cx| serve(open_call(pane), cx));
    let queued = cx.update(|_, cx| view.read(cx).pending_navigation.clone());
    (response, queued)
}

fn queued_nothing(queued: &Option<OwnedNavigationTarget>) {
    assert_eq!(queued, &None, "no window asked a host for anything");
}

#[gpui::test]
fn an_open_names_the_pane_the_reading_lists(cx: &mut TestAppContext) {
    let (response, _) = open_asked(
        cx,
        shown("boot-v1", &[("w1:p1", AgentStatus::Working, 4)]),
        "w1:p1",
    );
    // The window has no connection to ask in this fixture, so it says what it
    // would have asked for and sends nothing: the pane is the reading's own.
    assert_eq!(refusal(&response), Some(ErrorCode::Failed));
    assert!(
        message(&response).contains("w1:p1"),
        "{}",
        message(&response)
    );
}

#[gpui::test]
fn a_window_showing_no_host_opens_nothing(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_window);
    cx.update(|_, cx| {
        view.update(cx, |view, _| view.endpoints.clear());
    });
    let response = cx.cx.update(|cx| serve(open_call("w1:p1"), cx));
    let queued = cx.update(|_, cx| view.read(cx).pending_navigation.clone());
    assert_eq!(refusal(&response), Some(ErrorCode::NotFound));
    queued_nothing(&queued);
}

#[gpui::test]
fn a_host_the_window_has_not_read_opens_nothing(cx: &mut TestAppContext) {
    let mut unread = Endpoint::new("local".into(), "Local".into(), ConnectTarget::Local, true);
    unread.never_connect();
    let (view, cx) = cx.add_window_view(fixture_window);
    cx.update(|_, cx| {
        view.update(cx, |view, _| {
            view.endpoints = vec![unread];
            view.selected_endpoint = 0;
        });
    });
    let response = cx.cx.update(|cx| serve(open_call("w1:p1"), cx));
    let queued = cx.update(|_, cx| view.read(cx).pending_navigation.clone());
    assert_eq!(refusal(&response), Some(ErrorCode::NotFound));
    assert!(message(&response).contains("has not read"));
    queued_nothing(&queued);
}

#[gpui::test]
fn a_pane_the_reading_does_not_list_opens_nothing(cx: &mut TestAppContext) {
    let (response, queued) = open_asked(
        cx,
        shown("boot-v1", &[("w1:p1", AgentStatus::Working, 4)]),
        "w1:p9",
    );
    assert_eq!(refusal(&response), Some(ErrorCode::NotFound));
    assert!(
        message(&response).contains("w1:p9"),
        "{}",
        message(&response)
    );
    queued_nothing(&queued);
}

#[gpui::test]
fn a_pane_the_reading_listed_twice_opens_neither(cx: &mut TestAppContext) {
    let (response, queued) = open_asked(
        cx,
        shown(
            "boot-v1",
            &[
                ("w1:p1", AgentStatus::Working, 4),
                ("w1:p1", AgentStatus::Blocked, 9),
            ],
        ),
        "w1:p1",
    );
    assert_eq!(refusal(&response), Some(ErrorCode::Ambiguous));
    assert!(message(&response).contains("more than once"));
    queued_nothing(&queued);
}

#[gpui::test]
fn a_pane_a_restarted_daemon_left_opens_nothing(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_window);
    cx.update(|_, cx| {
        view.update(cx, |view, _| {
            let mut endpoint =
                endpoint_with_reading(shown("boot-v1", &[("w1:p1", AgentStatus::Working, 4)]));
            // The window now shows another daemon boot than the reading was
            // taken from, so the pane id names nothing this window verifies.
            endpoint.live_mut().snapshot = Some(Arc::new(shown(
                "boot-v2",
                &[("w1:p1", AgentStatus::Working, 4)],
            )));
            view.endpoints = vec![endpoint];
            view.selected_endpoint = 0;
        });
    });
    let response = cx.cx.update(|cx| serve(open_call("w1:p1"), cx));
    let queued = cx.update(|_, cx| view.read(cx).pending_navigation.clone());
    assert_eq!(refusal(&response), Some(ErrorCode::NotFound));
    assert!(
        message(&response).contains("restarted"),
        "{}",
        message(&response)
    );
    queued_nothing(&queued);
}
