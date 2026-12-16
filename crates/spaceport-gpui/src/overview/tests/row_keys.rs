//! A row's key names the pane its agent runs in, so two agents of one name in
//! one checkout keep their own marks.
use super::*;
use crate::{
    overview::{
        Marks,
        model::{Since, agent_rows},
    },
    state::{ConnectionStatus, LiveState},
};
use spaceport_client::protocol::ClientShellSnapshot;
use std::sync::Arc;

/// One host with two agents of one name in one workspace.
fn twins() -> (crate::endpoint::Endpoint, LiveState) {
    let snapshot: ClientShellSnapshot = serde_json::from_value(serde_json::json!({
        "boot_id": "twins", "revision": 1,
        "update_install_command": "", "latest_release_notes_available": false,
        "integration_updates_available": false, "worktree_directory": "",
        "tab_bar_right": [], "tab_bar_right_separator": "", "agent_order": [],
        "tabs": [{"tab_id": "t0", "workspace_id": "w0", "number": 1,
            "label": "tab 1", "custom_label": false, "zoomed": false,
            "focused": true, "agent_status": "working"}],
        "panes": [], "commands": [],
        "workspaces": [{"workspace_id": "w0", "active_tab_id": "t0",
            "new_workspace_cwd": "/work/herdr", "number": 1, "label": "herdr",
            "custom_label": false, "branch": "main", "worktree": null,
            "tokens": [], "focused": true, "agent_status": "working"}],
        "agents": vec!["p1", "p2"].into_iter().map(|pane| serde_json::json!({
            "pane_id": pane, "workspace_id": "w0", "tab_id": "t0",
            "name": "review", "display_agent": "Claude Code", "agent": "claude",
            "agent_status": "working", "state_change_seq": 0, "state_labels": [],
            "tokens": [], "focused": false
        })).collect::<Vec<_>>()
    }))
    .expect("snapshot");
    let endpoint = crate::endpoint::Endpoint::new(
        "local".into(),
        "MacBook Pro".into(),
        spaceport_client::ConnectTarget::Local,
        true,
    );
    let live = LiveState {
        status: ConnectionStatus::Connected,
        snapshot: Some(Arc::new(snapshot)),
        ..LiveState::default()
    };
    (endpoint, live)
}

fn twin_rows() -> (crate::endpoint::Endpoint, LiveState, Vec<Row>) {
    let (endpoint, live) = twins();
    let rows = agent_rows(&endpoint, &live, &Since::default(), None);
    (endpoint, live, rows)
}

#[test]
fn twin_agents_of_one_checkout_hold_their_own_marks() {
    let (_, _, rows) = twin_rows();
    assert_eq!(rows.len(), 2);
    assert_ne!(rows[0].key, rows[1].key, "{:?}", rows[0].key);

    // Pinning one leaves the other alone, which a key of name and checkout
    // alone could not do.
    let mut marks = Marks::default();
    assert!(marks.toggle_pin(&rows[0].key));
    let pinned: Vec<bool> = rows
        .iter()
        .map(|row| marks.get(&row.key).is_some_and(|mark| mark.pinned))
        .collect();
    assert_eq!(pinned, [true, false]);
}

#[test]
fn agent_marks_keyed_without_a_pane_are_dropped_on_upgrade() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("overview-marks.json");
    // An earlier build keyed an agent by its host, checkout and name only.
    let saved = serde_json::json!({"marks": [
        {"key": {"kind": "agent", "endpoint": "local", "checkout": "herdr", "agent": "review"}, "pinned": true}
    ]});
    std::fs::write(&path, serde_json::to_vec(&saved).unwrap()).unwrap();

    let marks = Marks::at(Some(path));
    let (_, _, rows) = twin_rows();
    assert!(
        rows.iter().all(|row| marks.get(&row.key).is_none()),
        "an old pin landed on one of the twins"
    );
}

/// The Dock badge looks a row up by the same key the page collects.
#[test]
fn the_badge_looks_up_the_same_key_the_page_lists() {
    let (endpoint, live, rows) = twin_rows();
    let snapshot = live.snapshot.as_deref().unwrap();
    for (row, agent) in rows.iter().zip(&snapshot.agents) {
        assert_eq!(
            row.key,
            crate::overview::agent_key(&endpoint.id, snapshot, agent)
        );
    }
}
