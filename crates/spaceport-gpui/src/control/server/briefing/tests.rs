// ABOUTME: Checks briefing status, open and mark answer from the window's reading.
// ABOUTME: Pins each refusal, and that a refusal leaves the window asking nobody.
#![allow(clippy::expect_used, clippy::unwrap_used)]
use super::*;
use crate::control::{
    main_windows,
    protocol::{Caller, Request},
};
use crate::{
    briefing::tests::listing,
    config::AgentEntry,
    control::server,
    endpoint::{
        Endpoint,
        tests::briefing::{endpoint_with_reading, reread},
    },
    navigation::OwnedNavigationTarget,
    sidebar::layout_tests::fixture_window,
};
use gpui::{App, Entity, TestAppContext};
use spaceport_client::{
    ConnectTarget,
    protocol::{AgentStatus, ClientShellPane, ClientShellSnapshot},
};
use std::sync::Arc;

/// The status of the session listed for Herdr pane `pane`.
fn asking(pane: &str) -> BriefingOp {
    BriefingOp::Status {
        pane_id: pane.into(),
    }
}

/// A mark of the session listed for Herdr pane `pane`, through `through`.
fn marking(pane: &str, through: &str) -> BriefingOp {
    BriefingOp::Mark {
        pane_id: pane.into(),
        through: through.into(),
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
    assert!(
        state.watches.0.is_empty(),
        "a briefing request is answered at once"
    );
    result.join().unwrap().unwrap()
}

/// A window whose one endpoint has read `agents` of `boot-v1`, with
/// `agent_entry` set as the person's setting says.
fn showing(
    cx: &mut TestAppContext,
    agents: &[(&str, AgentStatus, u64)],
    enabled: AgentEntry,
) -> Entity<SpaceportWindow> {
    let (view, _) = cx.add_window_view(fixture_window);
    cx.update(|cx| {
        view.update(cx, |view, _| {
            view.endpoints = vec![reading(agents)];
            view.selected_endpoint = 0;
            view.config.agent_entry = enabled;
        });
    });
    view
}

/// Answers `op` in the window the test opened, named by the ID `window list`
/// reports so the answer never depends on which window is frontmost.
fn served(cx: &mut TestAppContext, op: BriefingOp) -> Response {
    let caller = Caller {
        window: Some(only_window(cx)),
        ..Caller::default()
    };
    cx.update(|cx| serve(Call { caller, op }, cx))
}

/// The ID `window list` reports for the one window a briefing test opens.
fn only_window(cx: &mut TestAppContext) -> u64 {
    cx.update(|cx| {
        let windows = main_windows(cx);
        assert_eq!(windows.len(), 1, "a briefing test opens one window");
        windows[0].window_id().as_u64()
    })
}

/// A window whose one endpoint has read `agents`, and one request answered in
/// it.
fn asked(
    cx: &mut TestAppContext,
    agents: &[(&str, AgentStatus, u64)],
    enabled: AgentEntry,
    op: BriefingOp,
) -> Response {
    let _window = showing(cx, agents, enabled);
    served(cx, op)
}

/// A window whose one endpoint has read `agents` of `boot`, with `agent_entry`
/// set as the person's setting says.
fn reading(agents: &[(&str, AgentStatus, u64)]) -> Endpoint {
    endpoint_with_reading(listing("boot-v1", 7, agents))
}

fn status(response: Response) -> (String, String, BriefingStatus) {
    match response {
        Response::Briefing {
            reply:
                Reply::Status {
                    pane_id,
                    through,
                    status,
                },
        } => (pane_id, through, *status),
        response => panic!("{response:?}"),
    }
}

fn marked(response: Response) -> (String, String, Outcome) {
    match response {
        Response::Briefing {
            reply:
                Reply::Marked {
                    pane_id,
                    through,
                    outcome,
                },
        } => (pane_id, through, outcome),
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

/// The boundary in `through`, with its position moved forward by one: a place
/// this window's record has not observed yet.
fn past(through: &str) -> String {
    let (issuer, ordinal) = through
        .split_once(':')
        .unwrap_or_else(|| panic!("{through} names a record and a position"));
    let ordinal: u64 = ordinal
        .parse()
        .unwrap_or_else(|_| panic!("{through} counts its positions"));
    format!("{issuer}:{}", ordinal + 1)
}

#[gpui::test]
fn workspace_mode_uses_the_same_cli_review_boundary(cx: &mut TestAppContext) {
    let (pane, through, report) = status(asked(
        cx,
        &[("w1:p1", AgentStatus::Blocked, 4)],
        AgentEntry::Workspace,
        asking("w1:p1"),
    ));
    assert_eq!(pane, "w1:p1");
    assert_eq!(report.label, "waiting");
    assert_eq!(report.unread, 1);
    assert!(through.contains(':'));
}

#[gpui::test]
fn a_status_reports_the_windows_reading_of_the_pane(cx: &mut TestAppContext) {
    let (pane, through, status) = status(asked(
        cx,
        &[("w1:p1", AgentStatus::Blocked, 4)],
        AgentEntry::Briefing,
        asking("w1:p1"),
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
    assert!(
        through.contains(':'),
        "the answer names the boundary it counted through: {through}"
    );
}

#[gpui::test]
fn an_answer_carries_the_four_facts_its_boundary_and_nothing_else(cx: &mut TestAppContext) {
    let response = asked(
        cx,
        &[("w1:p1", AgentStatus::Working, 4)],
        AgentEntry::Briefing,
        asking("w1:p1"),
    );
    let value = serde_json::to_value(&response).unwrap();
    assert_eq!(value["reply"]["status"]["label"], "working");
    // No prompt, terminal cell, path, draft or session key has a field to sit
    // in, so a caller that prints the answer cannot quote one.
    assert_eq!(
        keys(&value["reply"]),
        ["kind", "pane_id", "status", "through"]
    );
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
        asking("w1:p1"),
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
        asking("w1:p9"),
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
        asking("w1:p1"),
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

#[gpui::test]
fn a_mark_reads_exactly_what_the_status_counted(cx: &mut TestAppContext) {
    let agents = [("w1:p1", AgentStatus::Blocked, 4)];
    let _window = showing(cx, &agents, AgentEntry::Briefing);
    let (pane, through, before) = status(served(cx, asking("w1:p1")));
    assert_eq!(before.unread, 1);

    let (name, reached, outcome) = marked(served(cx, marking(&pane, &through)));
    assert_eq!(name, "w1:p1", "the answer names the pane that was marked");
    assert_eq!(
        reached, through,
        "the answer echoes the boundary it was given"
    );
    assert_eq!(outcome, Outcome::Advanced);

    let (_, _, after) = status(served(cx, asking("w1:p1")));
    assert_eq!(after.unread, 0, "what the boundary covered is read");
    assert!(
        after.gaps.is_empty(),
        "the interval the mark covered was kept whole"
    );
    assert_eq!(
        after.label, before.label,
        "a mark reads the interval and changes nothing the daemon said"
    );

    // A second call of the same boundary moves nothing, and answers that it did.
    let (_, _, again) = marked(served(cx, marking(&pane, &through)));
    assert_eq!(again, Outcome::Unchanged);
    let (_, _, unchanged) = status(served(cx, asking("w1:p1")));
    assert_eq!(unchanged.unread, 0);
}

#[gpui::test]
fn a_change_that_arrives_after_the_boundary_stays_unread(cx: &mut TestAppContext) {
    let view = showing(
        cx,
        &[("w1:p1", AgentStatus::Working, 4)],
        AgentEntry::Briefing,
    );
    let (pane, through, _) = status(served(cx, asking("w1:p1")));

    // The daemon reports another status, and this window keeps it, before the
    // person marks what they read.
    cx.update(|cx| {
        view.update(cx, |view, _| {
            reread(
                &mut view.endpoints[0],
                listing("boot-v1", 8, &[("w1:p1", AgentStatus::Blocked, 5)]),
            );
        });
    });

    let (_, _, outcome) = marked(served(cx, marking(&pane, &through)));
    assert_eq!(
        outcome,
        Outcome::Advanced,
        "the mark reaches the boundary it was given"
    );

    let (_, _, after) = status(served(cx, asking("w1:p1")));
    assert_eq!(
        after.unread, 1,
        "the status that arrived after the boundary is unread"
    );
    assert_eq!(after.label, "waiting", "and it is the label shown now");

    // The boundary the caller saw is still the place it was: marking the newer
    // fact needs a status of its own.
    let (_, _, still) = marked(served(cx, marking(&pane, &through)));
    assert_eq!(still, Outcome::Unchanged);
}

#[gpui::test]
fn a_boundary_another_record_issued_is_refused_and_moves_nothing(cx: &mut TestAppContext) {
    let agents = [("w1:p1", AgentStatus::Working, 4)];
    let view = showing(cx, &agents, AgentEntry::Briefing);
    let (pane, through, _) = status(served(cx, asking("w1:p1")));

    // The endpoint starts its records again, as a reconnect does. The same pane
    // under the same daemon boot is another record then, so a position in the
    // one it left names no place in this one and is no substitute for a fresh
    // boundary.
    cx.update(|cx| {
        view.update(cx, |view, _| {
            view.endpoints = vec![reading(&agents)];
            view.selected_endpoint = 0;
        });
    });

    let response = served(cx, marking(&pane, &through));
    assert_eq!(
        refusal(&response),
        Some(ErrorCode::InvalidRequest),
        "another record's boundary is not read into this one's record"
    );
    assert!(
        message(&response).contains("w1:p1"),
        "{}",
        message(&response)
    );

    let (_, fresh, _) = status(served(cx, asking("w1:p1")));
    assert_ne!(
        fresh, through,
        "each record names itself, so two boundaries differ"
    );
    let (_, _, unchanged) = status(served(cx, asking("w1:p1")));
    assert_eq!(
        unchanged.unread, 1,
        "the refused mark read nothing in the record it was sent to"
    );
    let (_, _, moved) = marked(served(cx, marking(&pane, &fresh)));
    assert_eq!(
        moved,
        Outcome::Advanced,
        "the boundary this record issued does reach it"
    );
}

#[gpui::test]
fn a_boundary_ahead_of_every_observed_fact_is_refused(cx: &mut TestAppContext) {
    let _window = showing(
        cx,
        &[("w1:p1", AgentStatus::Working, 4)],
        AgentEntry::Briefing,
    );
    let (pane, through, _) = status(served(cx, asking("w1:p1")));

    let response = served(cx, marking(&pane, &past(&through)));
    assert_eq!(
        refusal(&response),
        Some(ErrorCode::InvalidRequest),
        "a fact nobody has seen has nothing to read up to it"
    );
    let (_, _, unchanged) = status(served(cx, asking("w1:p1")));
    assert_eq!(unchanged.unread, 1, "the refused mark moved no marker");
}

#[gpui::test]
fn a_boundary_that_names_no_position_is_refused(cx: &mut TestAppContext) {
    let _window = showing(
        cx,
        &[("w1:p1", AgentStatus::Working, 4)],
        AgentEntry::Briefing,
    );
    for text in ["", "w1:p1", "7", "7:", "a:b", "1:2:3"] {
        let response = served(cx, marking("w1:p1", text));
        assert_eq!(
            refusal(&response),
            Some(ErrorCode::InvalidRequest),
            "{text:?}"
        );
    }
}

#[gpui::test]
fn a_mark_reads_nothing_while_briefing_is_off_or_the_pane_is_gone(cx: &mut TestAppContext) {
    let view = showing(
        cx,
        &[("w1:p1", AgentStatus::Working, 4)],
        AgentEntry::Existing,
    );
    let response = served(cx, marking("w1:p1", "1:1"));
    assert_eq!(refusal(&response), Some(ErrorCode::Unsupported));

    cx.update(|cx| {
        view.update(cx, |view, _| {
            view.config.agent_entry = AgentEntry::Briefing;
        });
    });
    let (_, through, _) = status(served(cx, asking("w1:p1")));
    let gone = served(cx, marking("w1:p9", &through));
    assert_eq!(refusal(&gone), Some(ErrorCode::NotFound));
    assert!(message(&gone).contains("w1:p9"), "{}", message(&gone));
}

#[gpui::test]
fn a_pane_the_reading_lists_twice_is_not_marked(cx: &mut TestAppContext) {
    let _window = showing(
        cx,
        &[
            ("w1:p1", AgentStatus::Working, 4),
            ("w1:p1", AgentStatus::Blocked, 9),
        ],
        AgentEntry::Briefing,
    );
    let response = served(cx, marking("w1:p1", "1:1"));
    assert_eq!(
        refusal(&response),
        Some(ErrorCode::Ambiguous),
        "two readings of one session identify no single one of them to mark"
    );
}

#[gpui::test]
fn a_marked_answer_carries_the_boundary_and_what_it_did_and_nothing_else(cx: &mut TestAppContext) {
    let _window = showing(
        cx,
        &[("w1:p1", AgentStatus::Working, 4)],
        AgentEntry::Briefing,
    );
    let (pane, through, _) = status(served(cx, asking("w1:p1")));
    let response = served(cx, marking(&pane, &through));
    let value = serde_json::to_value(&response).unwrap();
    assert_eq!(
        keys(&value["reply"]),
        ["kind", "outcome", "pane_id", "through"]
    );
    assert_eq!(value["reply"]["outcome"], "advanced");
    assert_eq!(value["reply"]["through"], through.as_str());
}
