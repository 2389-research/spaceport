// ABOUTME: Pins which exact pane one Briefing row opens, and which opens none.
// ABOUTME: Resolves through the client's resolver, so a replaced pane is refused.
#![allow(clippy::expect_used, clippy::unwrap_used)]
use super::*;
use crate::briefing::open::{Refusal, pane_to_focus, selection_to_focus};
use spaceport_client::{
    navigation::Missing,
    protocol::{ClientShellPane, ClientShellSnapshot},
};

/// A reading of one host that lists `agents`, with a pane row in the workspace
/// and tab that hold each one, so every row has a place to open.
fn reading(boot: &str, agents: &[(&str, AgentStatus, u64)]) -> (Roster, ClientShellSnapshot) {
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
    let roster = published(&local(), &snapshot);
    (roster, snapshot)
}

#[test]
fn a_listed_pane_opens_that_same_pane() {
    let (roster, snapshot) = reading("boot-v1", &[("w1:p1", AgentStatus::Working, 4)]);
    assert_eq!(
        pane_to_focus(&roster, Some(&snapshot), "w1:p1"),
        Ok("w1:p1".to_owned()),
        "the row's own pane is the one the window focuses"
    );
}

#[test]
fn a_reading_that_has_not_arrived_opens_nothing() {
    let (_, snapshot) = reading("boot-v1", &[("w1:p1", AgentStatus::Working, 4)]);
    let unread = Roster::new(local(), 3);
    assert_eq!(
        pane_to_focus(&unread, Some(&snapshot), "w1:p1"),
        Err(Refusal::Unread)
    );
}

#[test]
fn a_pane_the_reading_does_not_list_opens_nothing() {
    let (roster, snapshot) = reading("boot-v1", &[("w1:p1", AgentStatus::Working, 4)]);
    assert_eq!(
        pane_to_focus(&roster, Some(&snapshot), "w1:p9"),
        Err(Refusal::Unlisted),
        "a pane no agent session was listed for names no session to open"
    );
}

#[test]
fn a_pane_the_reading_listed_twice_opens_nothing() {
    // Two readings of one pane identify no single session, so neither gets a
    // row and the pane opens nothing.
    let (roster, snapshot) = reading(
        "boot-v1",
        &[
            ("w1:p1", AgentStatus::Working, 4),
            ("w1:p1", AgentStatus::Blocked, 9),
        ],
    );
    assert_eq!(
        pane_to_focus(&roster, Some(&snapshot), "w1:p1"),
        Err(Refusal::Ambiguous)
    );
}

#[test]
fn a_pane_a_restarted_daemon_left_opens_nothing() {
    let (roster, _) = reading("boot-v1", &[("w1:p1", AgentStatus::Working, 4)]);
    // The same pane id under another boot is another session, and a focus
    // request naming the old boot would reach nothing.
    let (_, restarted) = reading("boot-v2", &[("w1:p1", AgentStatus::Working, 4)]);
    assert_eq!(
        pane_to_focus(&roster, Some(&restarted), "w1:p1"),
        Err(Refusal::Elsewhere)
    );
}

#[test]
fn a_window_showing_no_live_reading_opens_nothing() {
    let (roster, _) = reading("boot-v1", &[("w1:p1", AgentStatus::Working, 4)]);
    assert_eq!(
        pane_to_focus(&roster, None, "w1:p1"),
        Err(Refusal::Unverified)
    );
}

#[test]
fn a_pane_the_snapshot_no_longer_holds_opens_nothing() {
    let (roster, snapshot) = reading("boot-v1", &[("w1:p1", AgentStatus::Working, 4)]);
    // The daemon still lists the agent, but the pane row that placed it is
    // gone, so nothing says where to focus.
    let mut closed = snapshot;
    closed.panes.clear();
    assert_eq!(
        pane_to_focus(&roster, Some(&closed), "w1:p1"),
        Err(Refusal::Missing(Missing::Pane))
    );
}

#[test]
fn a_pane_whose_workspace_left_opens_nothing() {
    let (roster, snapshot) = reading("boot-v1", &[("w1:p1", AgentStatus::Working, 4)]);
    let mut gone = snapshot;
    gone.workspaces.clear();
    assert_eq!(
        pane_to_focus(&roster, Some(&gone), "w1:p1"),
        Err(Refusal::Missing(Missing::Workspace))
    );
}

#[test]
fn a_selected_key_opens_its_own_pane_and_a_stale_key_opens_nothing() {
    let (roster, snapshot) = reading("boot-v1", &[("w1:p1", AgentStatus::Working, 4)]);
    let selection = selecting(&roster, "w1:p1");
    assert_eq!(
        selection_to_focus(&roster, Some(&snapshot), &selection),
        Ok("w1:p1".to_owned()),
        "the selected row's own pane opens"
    );
    // The same pane id under another boot is another session, so the old key
    // never opens the replacement pane that now holds its id.
    let (restarted, next) = reading("boot-v2", &[("w1:p1", AgentStatus::Idle, 1)]);
    assert_eq!(
        selection_to_focus(&restarted, Some(&next), &selection),
        Err(Refusal::Unlisted),
        "a stale key opens no pane, however alike the two pane ids look"
    );
    assert_eq!(
        selection_to_focus(&roster, None, &selection),
        Err(Refusal::Unverified),
        "a reading with no snapshot cannot verify the place"
    );
}
