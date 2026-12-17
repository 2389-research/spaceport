// ABOUTME: Exercises observed idle age through the window-targeted control request.
// ABOUTME: Checks first-seen agents and cross-workspace pane targeting.
use super::*;
use crate::sidebar::layout_tests::{fixture_window, snapshot};
use spaceport_client::protocol::{AgentStatus, ClientShellPane};
use std::sync::Arc;

#[gpui::test]
fn idle_read_uses_only_the_agent_in_the_callers_workspace(cx: &mut gpui::TestAppContext) {
    let (_view, cx) = cx.add_window_view(|window, cx| {
        let mut view = fixture_window(window, cx);
        let mut snap = snapshot(2);
        for agent in &snap.agents {
            snap.panes.push(ClientShellPane {
                pane_id: agent.pane_id.clone(),
                workspace_id: agent.workspace_id.clone(),
                tab_id: agent.tab_id.clone(),
                label: None,
                cwd: None,
                foreground_cwd: None,
                focused: false,
                right_click_passthrough: false,
            });
        }
        view.live.apply(
            spaceport_client::ClientEvent::Snapshot(Arc::new(snap.clone())),
            crate::state::describe,
            crate::state::localize,
        );
        snap.revision += 1;
        snap.agents[0].agent_status = AgentStatus::Idle;
        snap.agents[0].state_change_seq += 1;
        view.live.apply(
            spaceport_client::ClientEvent::Snapshot(Arc::new(snap)),
            crate::state::describe,
            crate::state::localize,
        );
        view
    });
    cx.cx.update(|cx| {
        let mut request = call(UiOp::AgentIdle { pane: None });
        request.caller.workspace_id = Some("w0".into());
        request.caller.pane_id = Some("p0".into());
        assert!(matches!(ui(request.clone(), cx), Response::App {
            reply: Reply::AgentIdle { pane, age: Some(age) }
        } if pane == "p0" && !age.lower_bound));
        request.op = UiOp::AgentIdle {
            pane: Some("p1".into()),
        };
        assert_eq!(code(&ui(request, cx)), Some(ErrorCode::NotFound));
    });
}

#[gpui::test]
fn a_core_terminals_address_falls_through_to_the_focused_pane(cx: &mut gpui::TestAppContext) {
    let (_view, cx) = cx.add_window_view(|window, cx| {
        let mut view = fixture_window(window, cx);
        let mut snap = snapshot(2);
        for agent in &snap.agents {
            snap.panes.push(ClientShellPane {
                pane_id: agent.pane_id.clone(),
                workspace_id: agent.workspace_id.clone(),
                tab_id: agent.tab_id.clone(),
                label: None,
                cwd: None,
                foreground_cwd: None,
                focused: false,
                right_click_passthrough: false,
            });
        }
        snap.focused_pane_id = Some("p0".into());
        view.live.apply(
            spaceport_client::ClientEvent::Snapshot(Arc::new(snap)),
            crate::state::describe,
            crate::state::localize,
        );
        view
    });
    cx.cx.update(|cx| {
        let mut request = call(UiOp::AgentIdle { pane: None });
        request.caller.workspace_id = Some("w0".into());
        // herdr-core names a core terminal here, whose address is nobody's
        // Herdr pane: the workspace's focused pane answers instead.
        request.caller.pane_id = Some("t7".into());
        assert!(matches!(ui(request, cx), Response::App {
            reply: Reply::AgentIdle { pane, .. }
        } if pane == "p0"));
    });
}

#[gpui::test]
fn a_pane_with_no_agent_is_answered_by_name_rather_than_a_null_age(cx: &mut gpui::TestAppContext) {
    let (_view, cx) = cx.add_window_view(|window, cx| {
        let mut view = fixture_window(window, cx);
        let mut snap = snapshot(2);
        for agent in &snap.agents {
            snap.panes.push(ClientShellPane {
                pane_id: agent.pane_id.clone(),
                workspace_id: agent.workspace_id.clone(),
                tab_id: agent.tab_id.clone(),
                label: None,
                cwd: None,
                foreground_cwd: None,
                focused: false,
                right_click_passthrough: false,
            });
        }
        // A second terminal of the caller's workspace, running no agent.
        snap.panes.push(ClientShellPane {
            pane_id: "w1:p2".into(),
            workspace_id: "w0".into(),
            tab_id: "t1".into(),
            label: None,
            cwd: None,
            foreground_cwd: None,
            focused: false,
            right_click_passthrough: false,
        });
        view.live.apply(
            spaceport_client::ClientEvent::Snapshot(Arc::new(snap)),
            crate::state::describe,
            crate::state::localize,
        );
        view
    });
    cx.cx.update(|cx| {
        let mut request = call(UiOp::AgentIdle {
            pane: Some("w1:p2".into()),
        });
        request.caller.workspace_id = Some("w0".into());
        let response = ui(request, cx);
        assert_eq!(code(&response), Some(ErrorCode::NotFound), "{response:?}");
        assert_eq!(message(&response), "No agent is listed in pane w1:p2");
    });
}
