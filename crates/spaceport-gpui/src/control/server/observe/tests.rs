// ABOUTME: Checks observe answers from the snapshots every window's hosts hold.
// ABOUTME: Pins the paging, the coverage, and that no foreign target resolves.
#![allow(clippy::expect_used, clippy::unwrap_used)]
use super::*;
use crate::{
    control::{
        main_windows,
        protocol::{Caller, Request, observe},
        server,
    },
    endpoint::tests::briefing::{endpoint_with_reading, reread},
    sidebar::layout_tests::fixture_window,
};
use gpui::{Entity, TestAppContext};
use spaceport_client::ConnectTarget;

mod agents;

/// The page this test asks for, from its first row.
fn asking() -> ObserveOp {
    ObserveOp::Sessions {
        offset: 0,
        limit: observe::MAX_PAGE,
        status: None,
    }
}

/// Sends `call` through a real control socket and answers it at once; a
/// request the server parks instead fails the test.
fn serve(call: Call<ObserveOp>, cx: &mut App) -> Response {
    let address = socket::test_address();
    let server = socket::Server::bind(&address.path).unwrap();
    let path = address.path.clone();
    let result = std::thread::spawn(move || socket::call(&path, &Request::Observe(call)));
    let incoming = server.next().unwrap();
    let mut state = server::State::default();
    server::serve(incoming, &mut state, cx);
    assert!(
        state.watches.0.is_empty(),
        "an observe request is answered at once"
    );
    result.join().unwrap().unwrap()
}

/// A window holding `endpoints`, with the first of them selected.
fn showing(cx: &mut TestAppContext, endpoints: Vec<Endpoint>) -> Entity<SpaceportWindow> {
    let (view, _) = cx.add_window_view(fixture_window);
    cx.update(|cx| {
        view.update(cx, |view, _| {
            view.endpoints = endpoints;
            view.selected_endpoint = 0;
            if let Some(selected) = view.endpoints.first() {
                view.live = selected.live().clone();
            }
        });
    });
    view
}

/// Answers `op` over the windows `caller` reaches.
fn observed(cx: &mut TestAppContext, caller: Caller, op: ObserveOp) -> Response {
    cx.update(|cx| serve(Call { caller, op }, cx))
}

/// A snapshot of two labelled workspaces with `panes` and `agents` in them.
///
/// A pane is `(pane id, workspace id, tab id)`; an agent is `(pane id, name,
/// status)` in the pane it names. A pane naming a workspace or tab the snapshot
/// does not list keeps no label, as one mid-reconciliation does.
fn snapshot(
    boot: &str,
    panes: &[(&str, &str, &str)],
    agents: &[(&str, &str, AgentStatus)],
) -> ClientShellSnapshot {
    serde_json::from_value(serde_json::json!({
        "boot_id": boot, "revision": 3,
        "update_install_command": "", "latest_release_notes_available": false,
        "integration_updates_available": false, "worktree_directory": "",
        "tab_bar_right": [], "tab_bar_right_separator": "", "agent_order": [],
        "workspaces": [
            {"workspace_id": "w0", "active_tab_id": "t0", "new_workspace_cwd": "/tmp",
             "number": 1, "label": "spaceport", "custom_label": false, "branch": "main",
             "worktree": null, "tokens": [], "focused": true, "agent_status": "idle"},
            {"workspace_id": "w1", "active_tab_id": "t1", "new_workspace_cwd": "/tmp",
             "number": 2, "label": "herdr", "custom_label": false, "branch": null,
             "worktree": null, "tokens": [], "focused": false, "agent_status": "idle"},
        ],
        "tabs": [
            {"tab_id": "t0", "workspace_id": "w0", "number": 1, "label": "build",
             "custom_label": false, "zoomed": false, "focused": true, "agent_status": "working"},
            {"tab_id": "t1", "workspace_id": "w1", "number": 1, "label": "logs",
             "custom_label": false, "zoomed": false, "focused": false, "agent_status": "idle"},
        ],
        "panes": panes.iter().map(|(pane, workspace, tab)| serde_json::json!({
            "pane_id": pane, "workspace_id": workspace, "tab_id": tab, "label": null,
            "cwd": null, "foreground_cwd": null, "focused": false,
            "right_click_passthrough": false,
        })).collect::<Vec<_>>(),
        "agents": agents.iter().map(|(pane, name, status)| serde_json::json!({
            "pane_id": pane, "workspace_id": "w0", "tab_id": "t0", "name": name,
            "display_agent": "Claude Code", "agent": "claude", "title": null,
            "terminal_title": null, "terminal_title_stripped": null,
            "agent_status": status.as_str(), "state_change_seq": 1,
            "state_labels": [], "tokens": [], "focused": false,
        })).collect::<Vec<_>>(),
        "commands": [],
    }))
    .expect("a snapshot")
}

/// An endpoint named `id` that has read `snapshot`.
fn hosting(id: &str, snapshot: ClientShellSnapshot) -> Endpoint {
    let mut endpoint = endpoint_with_reading(snapshot);
    endpoint.id = id.to_owned();
    endpoint.label = id.to_owned();
    endpoint
}

/// The page a response carries.
fn listed(response: Response) -> (Vec<Session>, usize, Option<usize>, Vec<Coverage>) {
    match response {
        Response::Observe {
            reply:
                Reply::Sessions {
                    sessions,
                    total,
                    next,
                    coverage,
                },
        } => (sessions, total, next, coverage),
        response => panic!("{response:?}"),
    }
}

/// The one row a response carries.
fn shown(response: Response) -> Session {
    match response {
        Response::Observe {
            reply: Reply::Session { session },
        } => *session,
        response => panic!("{response:?}"),
    }
}

fn refusal(response: &Response) -> Option<ErrorCode> {
    match response {
        Response::Error { code, .. } => Some(*code),
        _ => None,
    }
}

/// The ID `window list` reports for the one window a test opened.
fn only_window(cx: &mut TestAppContext) -> u64 {
    cx.update(|cx| {
        let windows = main_windows(cx);
        assert_eq!(windows.len(), 1, "this test opens one window");
        windows[0].window_id().as_u64()
    })
}

#[gpui::test]
fn a_page_lists_the_sessions_the_window_has_read(cx: &mut TestAppContext) {
    let _window = showing(
        cx,
        vec![hosting(
            "local",
            snapshot(
                "boot-v1",
                &[("w0:p1", "w0", "t0"), ("w1:p2", "w1", "t1")],
                &[("w0:p1", "review", AgentStatus::Blocked)],
            ),
        )],
    );

    let (sessions, total, next, coverage) = listed(observed(cx, Caller::default(), asking()));
    assert_eq!(total, 2, "both panes are sessions, agent or not");
    assert_eq!(next, None, "a page of the whole list asks for nothing more");
    assert_eq!(sessions.len(), 2);
    let row = &sessions[0];
    assert_eq!(row.window, only_window(cx));
    assert_eq!(row.host, "local");
    assert_eq!(row.host_label, "local");
    assert_eq!(row.boot, "boot-v1");
    assert_eq!(row.revision, 3);
    assert_eq!(row.pane, "w0:p1");
    assert_eq!(row.workspace.as_deref(), Some("spaceport"));
    assert_eq!(row.tab.as_deref(), Some("build"));
    assert_eq!(
        row.agent.as_deref(),
        Some("Claude Code"),
        "the agent is named as the sidebar shows it"
    );
    assert_eq!(
        row.status,
        Some(AgentStatus::Blocked),
        "the status is the daemon's own word, not a verdict on it"
    );
    assert!(
        row.observed_ms.is_some(),
        "the row states when this app read it"
    );
    assert_eq!(
        row.target.as_str().len(),
        16,
        "a target is one digest: {}",
        row.target.as_str()
    );
    assert_eq!(sessions[1].agent, None, "a pane without an agent is one");
    assert_eq!(coverage.len(), 1);
    assert_eq!(
        coverage[0].host.as_ref().map(|host| host.id.as_str()),
        Some("local")
    );
    assert_eq!(coverage[0].sessions, 2);
    assert_eq!(coverage[0].unread, None);
}

#[gpui::test]
fn a_page_keeps_only_the_status_it_was_asked_for(cx: &mut TestAppContext) {
    let _window = showing(
        cx,
        vec![hosting(
            "local",
            snapshot(
                "boot-v1",
                &[("w0:p1", "w0", "t0"), ("w0:p2", "w0", "t0")],
                &[
                    ("w0:p1", "review", AgentStatus::Blocked),
                    ("w0:p2", "build", AgentStatus::Working),
                ],
            ),
        )],
    );

    let (sessions, total, _, coverage) = listed(observed(
        cx,
        Caller::default(),
        ObserveOp::Sessions {
            offset: 0,
            limit: observe::MAX_PAGE,
            status: Some(AgentStatus::Blocked),
        },
    ));
    assert_eq!(total, 1);
    assert_eq!(sessions.len(), 1);
    assert_eq!(sessions[0].pane, "w0:p1");
    assert_eq!(
        coverage[0].sessions, 1,
        "a host's count is what the filter kept, not what it holds"
    );
}

#[gpui::test]
fn every_window_is_read_and_a_named_one_narrows_it(cx: &mut TestAppContext) {
    let _first = showing(
        cx,
        vec![hosting(
            "local",
            snapshot("boot-v1", &[("w0:p1", "w0", "t0")], &[]),
        )],
    );
    let _second = showing(
        cx,
        vec![hosting(
            "studio",
            snapshot("boot-v2", &[("w0:p9", "w0", "t0")], &[]),
        )],
    );

    let (sessions, total, _, coverage) = listed(observed(cx, Caller::default(), asking()));
    assert_eq!(total, 2, "a session in another window is still observed");
    let hosts: Vec<&str> = sessions.iter().map(|row| row.host.as_str()).collect();
    assert_eq!(hosts, vec!["local", "studio"]);
    let studio = coverage
        .iter()
        .find(|host| host.host.as_ref().is_some_and(|host| host.id == "studio"))
        .expect("the second window's host");

    let (sessions, total, _, coverage) = listed(observed(
        cx,
        Caller {
            window: Some(studio.window),
            ..Caller::default()
        },
        asking(),
    ));
    assert_eq!(total, 1, "only the named window's host was read");
    assert_eq!(sessions[0].host, "studio");
    assert_eq!(coverage.len(), 1, "the other window contributes nothing");
}

#[gpui::test]
fn a_host_this_app_could_not_read_says_why(cx: &mut TestAppContext) {
    let mut off = hosting("off", snapshot("boot-v1", &[], &[]));
    off.set_enabled_for_test(false);
    let mut quiet = Endpoint::new("quiet".into(), "quiet".into(), ConnectTarget::Local, true);
    quiet.never_connect();
    let _window = showing(cx, vec![off, quiet]);

    let (sessions, total, _, coverage) = listed(observed(cx, Caller::default(), asking()));
    assert!(sessions.is_empty(), "neither host offered a session");
    assert_eq!(total, 0);
    assert_eq!(
        coverage.iter().map(|host| host.unread).collect::<Vec<_>>(),
        vec![Some(Unread::Disabled), Some(Unread::NoSnapshot)],
        "a host turned off is not the same answer as one not read yet"
    );
}

#[gpui::test]
fn a_window_showing_no_herdr_host_says_so(cx: &mut TestAppContext) {
    let _window = showing(cx, Vec::new());

    let (_, total, _, coverage) = listed(observed(cx, Caller::default(), asking()));
    assert_eq!(total, 0);
    assert_eq!(coverage.len(), 1);
    assert_eq!(coverage[0].window, only_window(cx));
    assert_eq!(coverage[0].host, None);
    assert_eq!(
        coverage[0].unread,
        Some(Unread::NoHost),
        "a window with no host never reads as a session host with none running"
    );
}

#[gpui::test]
fn a_pane_only_an_agent_names_is_still_a_session(cx: &mut TestAppContext) {
    let _window = showing(
        cx,
        vec![hosting(
            "local",
            snapshot("boot-v1", &[], &[("w0:p7", "review", AgentStatus::Done)]),
        )],
    );

    let (sessions, total, _, _) = listed(observed(cx, Caller::default(), asking()));
    assert_eq!(total, 1, "the daemon reporting an agent names a session");
    assert_eq!(sessions[0].pane, "w0:p7");
    assert_eq!(sessions[0].workspace, None, "no label is invented for it");
    assert_eq!(sessions[0].status, Some(AgentStatus::Done));
}

#[gpui::test]
fn a_pane_the_snapshot_lists_twice_is_one_session(cx: &mut TestAppContext) {
    let _window = showing(
        cx,
        vec![hosting(
            "local",
            snapshot(
                "boot-v1",
                &[("w0:p1", "w0", "t0"), ("w0:p1", "w0", "t0")],
                &[],
            ),
        )],
    );

    let (sessions, total, _, coverage) = listed(observed(cx, Caller::default(), asking()));
    assert_eq!(total, 1, "one pane names one session whatever it repeats");
    assert_eq!(sessions.len(), 1);
    assert_eq!(coverage[0].sessions, 1);
}

#[gpui::test]
fn a_page_past_its_last_row_names_no_next(cx: &mut TestAppContext) {
    let _window = showing(
        cx,
        vec![hosting(
            "local",
            snapshot(
                "boot-v1",
                &[
                    ("w0:p1", "w0", "t0"),
                    ("w0:p2", "w0", "t0"),
                    ("w0:p3", "w0", "t0"),
                ],
                &[],
            ),
        )],
    );

    let (sessions, total, next, _) = listed(observed(
        cx,
        Caller::default(),
        ObserveOp::Sessions {
            offset: 1,
            limit: 1,
            status: None,
        },
    ));
    assert_eq!(sessions.len(), 1);
    assert_eq!(total, 3);
    assert_eq!(next, Some(2), "the rest of the walk is one offset away");

    let (sessions, _, next, _) = listed(observed(
        cx,
        Caller::default(),
        ObserveOp::Sessions {
            offset: 2,
            limit: observe::MAX_PAGE,
            status: None,
        },
    ));
    assert_eq!(sessions.len(), 1);
    assert_eq!(next, None, "the last page asks for nothing more");
}

#[gpui::test]
fn a_target_answers_the_row_a_page_printed(cx: &mut TestAppContext) {
    let _window = showing(
        cx,
        vec![hosting(
            "local",
            snapshot(
                "boot-v1",
                &[("w0:p1", "w0", "t0")],
                &[("w0:p1", "review", AgentStatus::Blocked)],
            ),
        )],
    );

    let (sessions, _, _, _) = listed(observed(cx, Caller::default(), asking()));
    let page = sessions.into_iter().next().expect("the page's one row");
    let row = shown(observed(
        cx,
        Caller::default(),
        ObserveOp::Show {
            target: page.target.clone(),
        },
    ));
    assert_eq!(row, page, "one target names exactly what the page printed");
}

#[gpui::test]
fn a_target_another_run_issued_names_no_row(cx: &mut TestAppContext) {
    let _window = showing(
        cx,
        vec![hosting(
            "local",
            snapshot("boot-v1", &[("w0:p1", "w0", "t0")], &[]),
        )],
    );

    let (sessions, _, _, _) = listed(observed(cx, Caller::default(), asking()));
    let row = &sessions[0];
    let elsewhere = target(
        server::instance() ^ 1,
        row.window,
        &row.host,
        &row.boot,
        &row.pane,
    );
    let response = observed(cx, Caller::default(), ObserveOp::Show { target: elsewhere });
    assert_eq!(refusal(&response), Some(ErrorCode::NotFound));
}

#[gpui::test]
fn a_target_from_before_a_daemon_restart_names_no_row(cx: &mut TestAppContext) {
    let window = showing(
        cx,
        vec![hosting(
            "local",
            snapshot("boot-v1", &[("w0:p1", "w0", "t0")], &[]),
        )],
    );

    let (sessions, _, _, _) = listed(observed(cx, Caller::default(), asking()));
    let stale = sessions[0].target.clone();
    cx.update(|cx| {
        window.update(cx, |view, _| {
            reread(
                &mut view.endpoints[0],
                snapshot("boot-v2", &[("w0:p1", "w0", "t0")], &[]),
            );
            view.live = view.endpoints[0].live().clone();
        });
    });

    let response = observed(cx, Caller::default(), ObserveOp::Show { target: stale });
    assert_eq!(
        refusal(&response),
        Some(ErrorCode::NotFound),
        "a pane id names a session only inside one boot, so the old target is gone"
    );
}

#[gpui::test]
fn a_request_that_could_read_nothing_is_refused_before_a_walk(cx: &mut TestAppContext) {
    let _window = showing(
        cx,
        vec![hosting(
            "local",
            snapshot("boot-v1", &[("w0:p1", "w0", "t0")], &[]),
        )],
    );

    // The wire lets unissued target text through, as only this app writes one:
    // the family refuses it rather than walking every window for it.
    let unissued: ObserveOp =
        serde_json::from_value(serde_json::json!({"op": "show", "target": "not a target"}))
            .expect("a target is text on the wire");

    for op in [
        ObserveOp::Sessions {
            offset: observe::MAX_OFFSET + 1,
            limit: 1,
            status: None,
        },
        ObserveOp::Sessions {
            offset: 0,
            limit: 0,
            status: None,
        },
        unissued,
    ] {
        let response = observed(cx, Caller::default(), op.clone());
        assert_eq!(
            refusal(&response),
            Some(ErrorCode::InvalidRequest),
            "{op:?} names nothing to read"
        );
    }
}
