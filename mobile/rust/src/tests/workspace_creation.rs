// ABOUTME: Checks that creation authorizes input only for a new daemon-assigned destination.
// ABOUTME: Exercises creating from the directory while another workspace owns focus.
use super::*;
use crate::projection::FocusAction;
use serde_json::json;

#[test]
fn workspace_creation_needs_no_existing_workspace_and_tab_creation_needs_no_existing_tab() {
    let mut snap = snapshot();
    snap.focused_workspace_id = None;
    snap.focused_tab_id = None;
    snap.tabs.clear();
    let tab = FocusAction::CreateTab {
        workspace: "w1".into(),
        source_tab: None,
    };
    assert!(tab.reachable_in(&snap));
    snap.workspaces.clear();
    assert!(!tab.reachable_in(&snap));
    assert!(
        FocusAction::CreateWorkspace {
            label: "first".into()
        }
        .reachable_in(&snap)
    );
}

#[test]
fn a_receipt_cannot_claim_an_existing_background_tab_as_new() {
    let mut original = snapshot();
    let mut other = original.tabs[0].clone();
    other.tab_id = "already-open".into();
    original.tabs.push(other);
    let mut state = Projection::new(geometry(3, 2, 8, 16).unwrap());
    state.snapshot(Arc::new(original));
    state.start_fence(
        "create".into(),
        FocusAction::CreateTab {
            workspace: "w1".into(),
            source_tab: Some("w1:t1".into()),
        },
        Ok("barrier".into()),
    );
    state.receipt(
        "create",
        &json!({"result":{"type":"tab_created","tab":{"tab_id":"already-open","workspace_id":"w1"}}}),
    );
    assert!(state.disconnected);
}

#[test]
fn a_terminal_receipt_must_name_the_browsed_workspace() {
    for tab in [
        json!({"tab_id":"new"}),
        json!({"tab_id":"new","workspace_id":null}),
        json!({"tab_id":"new","workspace_id":"wrong"}),
    ] {
        let mut state = Projection::new(geometry(3, 2, 8, 16).unwrap());
        state.snapshot(Arc::new(snapshot()));
        state.start_fence(
            "create".into(),
            FocusAction::CreateTab {
                workspace: "w1".into(),
                source_tab: None,
            },
            Ok("barrier".into()),
        );
        state.receipt(
            "create",
            &json!({"result":{"type":"tab_created","tab":tab}}),
        );
        assert!(state.disconnected, "{tab}");
    }
}

#[test]
fn a_created_workspace_waits_for_its_own_tab_and_pane() {
    let mut state = Projection::new(geometry(3, 2, 8, 16).unwrap());
    let mut snap = snapshot();
    state.snapshot(Arc::new(snap.clone()));
    state.start_fence(
        "create".into(),
        FocusAction::CreateWorkspace {
            label: "project".into(),
        },
        Ok("barrier".into()),
    );
    state.receipt(
        "create",
        &json!({"result":{"type":"workspace_created","workspace":{"workspace_id":"new"}}}),
    );
    state.receipt("barrier", &json!({"result":{"type":"client_shell_surface_set","active":true,"projection_revision":8}}));
    snap.revision = 8;
    let mut ws = snap.workspaces[0].clone();
    ws.workspace_id = "new".into();
    snap.workspaces.push(ws);
    snap.focused_workspace_id = Some("new".into());
    let mut frame = surface();
    frame.projection_revision = snap.revision;
    state.snapshot(Arc::new(snap.clone()));
    state.surface(Arc::new(frame.clone()));
    assert!(state.navigating());
    assert!(state.target().is_none());

    snap.tabs[0].workspace_id = "new".into();
    snap.panes[0].workspace_id = "new".into();
    state.snapshot(Arc::new(snap));
    state.surface(Arc::new(frame));
    assert!(state.target().is_some());
}
