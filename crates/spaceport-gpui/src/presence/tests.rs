//! Deterministic tests of the presence publisher, its key state file and its
//! snapshot counts: a temporary state directory and a fixed clock, never a
//! sleep or the wall clock.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use super::{
    Error, KEY_FILE, SHARE_DIR, app, counts as from_snapshots,
    key::{KEY_LIMIT, State as KeyState},
    publisher::{Action, CHANGE_SECS, Publisher, REFRESH_SECS, WINDOW_SECS},
};
use spaceport_client::protocol::{AgentStatus, ClientShellSnapshot};
use spaceport_control_protocol::presence::{
    Counts, Directory, InstanceKey, MAX_LIFETIME_SECS, Poll, PresenceRecord, RecordDirectory, Tier,
};
use std::{fs, path::PathBuf};

mod key_state;
mod ownership;
mod peers;
mod publishing;
mod snapshot_counts;
mod window_counts;

/// The fixed moment every record in these tests is issued at.
const NOW: u64 = 1_700_000_000;

fn counted(working: u32, blocked: u32, done: u32, sessions: u32) -> Counts {
    Counts {
        working,
        blocked,
        done,
        sessions,
        ..Counts::default()
    }
}

/// One snapshot with `panes` and `agents` in it, as the daemon lists them.
fn snapshot(boot: &str, panes: &[&str], agents: &[(&str, AgentStatus)]) -> ClientShellSnapshot {
    serde_json::from_value(serde_json::json!({
        "boot_id": boot, "revision": 3,
        "update_install_command": "", "latest_release_notes_available": false,
        "integration_updates_available": false, "worktree_directory": "",
        "tab_bar_right": [], "tab_bar_right_separator": "", "agent_order": [],
        "workspaces": [
            {"workspace_id": "w0", "active_tab_id": "t0", "new_workspace_cwd": "/tmp",
             "number": 1, "label": "spaceport", "custom_label": false, "branch": "main",
             "worktree": null, "tokens": [], "focused": true, "agent_status": "idle"},
        ],
        "tabs": [
            {"tab_id": "t0", "workspace_id": "w0", "number": 1, "label": "build",
             "custom_label": false, "zoomed": false, "focused": true, "agent_status": "working"},
        ],
        "panes": panes.iter().map(|pane| serde_json::json!({
            "pane_id": pane, "workspace_id": "w0", "tab_id": "t0", "label": null,
            "cwd": null, "foreground_cwd": null, "focused": false,
            "right_click_passthrough": false,
        })).collect::<Vec<_>>(),
        "agents": agents.iter().map(|(pane, status)| serde_json::json!({
            "pane_id": pane, "workspace_id": "w0", "tab_id": "t0", "name": "agent",
            "display_agent": "Claude Code", "agent": "claude", "title": null,
            "terminal_title": null, "terminal_title_stripped": null,
            "agent_status": status.as_str(), "state_change_seq": 1,
            "state_labels": [], "tokens": [], "focused": false,
        })).collect::<Vec<_>>(),
        "commands": [],
    }))
    .expect("a snapshot")
}

/// A temporary state directory and the paths the publisher writes.
struct State {
    state: PathBuf,
    share: PathBuf,
    key: PathBuf,
    _temp: tempfile::TempDir,
}

impl State {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let state = temp.path().join("spaceport");
        Self {
            share: state.join(SHARE_DIR),
            key: state.join(KEY_FILE),
            state,
            _temp: temp,
        }
    }

    fn publisher(&self) -> Publisher {
        Publisher::new(&self.share, &self.key)
    }

    fn poll(&self, now: u64) -> Poll {
        RecordDirectory::in_directory(&self.share)
            .poll(now)
            .unwrap()
    }

    fn one(&self, now: u64) -> PresenceRecord {
        let poll = self.poll(now);
        assert_eq!(poll.records().len(), 1, "one record: {poll:?}");
        poll.records()[0]
    }

    fn record_path(&self, instance: InstanceKey) -> PathBuf {
        self.share.join(format!("{instance}.presence"))
    }

    #[cfg(unix)]
    fn lock_path(&self) -> PathBuf {
        self.key.with_extension("lock")
    }

    fn instance(&self) -> InstanceKey {
        KeyState::load_or_create(&self.key).unwrap().key.instance()
    }
}

#[cfg(unix)]
fn mode(path: &std::path::Path) -> u32 {
    use std::os::unix::fs::PermissionsExt as _;
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}
