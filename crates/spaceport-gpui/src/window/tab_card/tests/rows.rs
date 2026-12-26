// ABOUTME: Checks what a tab's card lists for Herdr, herdr-core and Rex panes.
// ABOUTME: Covers the order, missing fields, untrusted text and rows that go away.
use super::*;
use crate::rex::Monitor;
use spaceport_backend::{Exit, RunState, TerminalId, TerminalInfo};
use spaceport_client::protocol::{AgentStatus, ClientShellSnapshot};

/// The fixture's tab with one pane for each `(agent, status)`; a pane without
/// an agent is a plain shell.
pub(super) fn snapshot(panes: &[Option<AgentStatus>]) -> ClientShellSnapshot {
    let mut snapshot: ClientShellSnapshot = serde_json::from_str(include_str!(
        "../../../../../spaceport-protocol/tests/fixtures/endpoint-snapshot-v1.json"
    ))
    .unwrap();
    let (pane, agent) = (snapshot.panes[0].clone(), snapshot.agents[0].clone());
    snapshot.panes.clear();
    snapshot.agents.clear();
    for (index, status) in panes.iter().enumerate() {
        let mut pane = pane.clone();
        pane.pane_id = format!("w1:p{}", index + 1);
        pane.label = None;
        if let Some(status) = status {
            let mut agent = agent.clone();
            agent.pane_id = pane.pane_id.clone();
            agent.agent_status = *status;
            agent.state_labels.clear();
            agent.terminal_title_stripped = Some(format!("Task {}", index + 1));
            snapshot.agents.push(agent);
        }
        snapshot.panes.push(pane);
    }
    snapshot
}

fn ids(rows: &[PaneRow]) -> Vec<&str> {
    rows.iter()
        .map(|row| match &row.target {
            PaneTarget::Herdr(id) => id.as_str(),
            _ => panic!("not a Herdr pane"),
        })
        .collect()
}

#[::std::prelude::v1::test]
fn blocked_panes_lead_and_the_rest_keep_their_order() {
    let snapshot = snapshot(&[
        Some(AgentStatus::Working),
        None,
        Some(AgentStatus::Blocked),
        Some(AgentStatus::Done),
        Some(AgentStatus::Blocked),
    ]);
    let rows = herdr_rows(&snapshot, "w1:t1");
    assert_eq!(ids(&rows), ["w1:p3", "w1:p5", "w1:p1", "w1:p2", "w1:p4"]);
}

#[::std::prelude::v1::test]
fn another_tabs_panes_are_left_out() {
    let mut snapshot = snapshot(&[None, None]);
    snapshot.panes[1].tab_id = "w1:t2".into();
    assert_eq!(ids(&herdr_rows(&snapshot, "w1:t1")), ["w1:p1"]);
}

#[::std::prelude::v1::test]
fn a_missing_field_is_left_out() {
    let mut snapshot = snapshot(&[None]);
    snapshot.panes[0].cwd = None;
    snapshot.panes[0].foreground_cwd = Some("  ".into());
    let row = &herdr_rows(&snapshot, "w1:t1")[0];
    assert_eq!(
        (&row.folder, &row.message, &row.word),
        (&None, &None, &None)
    );
    assert_eq!(row.status, AgentStatus::Unknown);
    assert!(!row.program.is_empty());
}

#[::std::prelude::v1::test]
fn the_foreground_folder_wins_and_the_integration_words_the_status() {
    let mut snapshot = snapshot(&[Some(AgentStatus::Blocked)]);
    snapshot.panes[0].cwd = Some("/work".into());
    snapshot.panes[0].foreground_cwd = Some("/work/web".into());
    snapshot.agents[0].state_labels = vec![("blocked".into(), "needs a decision".into())];
    let row = &herdr_rows(&snapshot, "w1:t1")[0];
    assert_eq!(row.folder.as_deref(), Some("/work/web"));
    assert_eq!(row.word.as_deref(), Some("needs a decision"));
    assert_eq!(row.message.as_deref(), Some("Task 1"));
}

#[::std::prelude::v1::test]
fn untrusted_text_is_one_bounded_line() {
    let mut snapshot = snapshot(&[Some(AgentStatus::Idle)]);
    let hostile = format!("a\u{202e}b\u{1b}[31m\nc{}", "x".repeat(9_000));
    snapshot.panes[0].foreground_cwd = Some(hostile.clone());
    snapshot.agents[0].display_agent = Some(hostile.clone());
    snapshot.agents[0].name = Some(hostile.clone());
    snapshot.agents[0].terminal_title_stripped = Some(hostile);
    let row = &herdr_rows(&snapshot, "w1:t1")[0];
    for text in [
        Some(&row.program),
        row.folder.as_ref(),
        row.message.as_ref(),
    ] {
        let text = text.unwrap();
        assert!(text.chars().count() <= LINE_LIMIT * 4, "{}", text.len());
        assert!(!text.chars().any(spaceport_client::text::unsafe_char));
    }
}

/// A long folder keeps its end, which is the part that tells panes apart.
#[::std::prelude::v1::test]
fn a_folder_past_the_limit_keeps_its_end() {
    let mut snapshot = snapshot(&[None]);
    snapshot.panes[0].foreground_cwd = Some(format!("/{}/the-end", "x".repeat(900)));
    let folder = herdr_rows(&snapshot, "w1:t1")[0].folder.clone().unwrap();
    assert!(folder.starts_with('\u{2026}') && folder.ends_with("/the-end"));
}

#[::std::prelude::v1::test]
fn one_pane_that_only_repeats_its_tab_adds_nothing() {
    let mut snapshot = snapshot(&[Some(AgentStatus::Idle)]);
    snapshot.panes[0].cwd = None;
    snapshot.panes[0].foreground_cwd = None;
    let rows = herdr_rows(&snapshot, "w1:t1");
    assert!(!worth_showing(&rows, "Task 1"));
    assert!(worth_showing(&rows, "Another name"));
    snapshot.panes[0].cwd = Some("/work".into());
    assert!(worth_showing(&herdr_rows(&snapshot, "w1:t1"), "Task 1"));
    assert!(!worth_showing(&[], "Task 1"));
}

/// Nearly every shell tab has a folder, so a card for it would open over the
/// terminal all day and say little.
#[::std::prelude::v1::test]
fn a_lone_shell_gets_no_card() {
    let mut snapshot = snapshot(&[None, None]);
    snapshot.panes[0].cwd = Some("/work".into());
    assert!(worth_showing(&herdr_rows(&snapshot, "w1:t1"), "Docs"));
    snapshot.panes.pop();
    assert!(!worth_showing(&herdr_rows(&snapshot, "w1:t1"), "Docs"));
}

#[::std::prelude::v1::test]
fn an_update_keeps_each_row_in_place() {
    let old = snapshot(&[Some(AgentStatus::Working), Some(AgentStatus::Working)]);
    let mut rows = herdr_rows(&old, "w1:t1");
    let new = snapshot(&[
        Some(AgentStatus::Working),
        Some(AgentStatus::Blocked),
        Some(AgentStatus::Blocked),
    ]);
    update(&mut rows, herdr_rows(&new, "w1:t1"));
    assert_eq!(ids(&rows), ["w1:p1", "w1:p2", "w1:p3"]);
    assert_eq!(rows[1].status, AgentStatus::Blocked);
}

#[::std::prelude::v1::test]
fn a_closed_pane_keeps_its_place_and_says_so() {
    let mut old = snapshot(&[None, None]);
    let mut rows = herdr_rows(&old, "w1:t1");
    let whole = herdr_rows(&old, "w1:t1");
    old.panes.remove(0);
    update(&mut rows, herdr_rows(&old, "w1:t1"));
    assert_eq!(ids(&rows), ["w1:p1", "w1:p2"]);
    assert!(rows[0].closed && !rows[1].closed);
    update(&mut rows, whole);
    assert!(!rows[0].closed, "a pane that is back is open again");
}

#[::std::prelude::v1::test]
fn a_core_pane_shows_only_what_core_reported() {
    let id = TerminalId::new("term-1").unwrap();
    let bare = core_row(TabId::test(1), &id, None, "term-1", AgentStatus::Unknown);
    assert_eq!(
        (&bare.folder, &bare.message, &bare.word),
        (&None, &None, &None)
    );
    let info = TerminalInfo {
        agent: AgentStatus::Working,
        close_status: Some(AgentStatus::Working),
        cwd: Some("/work/core".into()),
        foreground: None,
        id: id.clone(),
        labels: Default::default(),
        name: Some("builder".into()),
        pid: None,
        state: RunState::Running,
        title: Some("Building".into()),
    };
    let row = core_row(TabId::test(1), &id, Some(&info), "Building", info.agent);
    assert_eq!(row.program, "builder");
    assert_eq!(row.message.as_deref(), Some("Building"));
    assert_eq!(row.folder.as_deref(), Some("/work/core"));
    assert_eq!(row.status, AgentStatus::Working);
    assert!(!row.urgent);
    let failed = TerminalInfo {
        state: RunState::Exited(Exit { code: Some(2) }),
        ..info
    };
    let row = core_row(
        TabId::test(1),
        &id,
        Some(&failed),
        "Building",
        AgentStatus::Done,
    );
    assert!(row.urgent, "a program that failed needs attention");
}

#[::std::prelude::v1::test]
fn a_rex_tab_lists_its_blocks_without_a_folder() {
    let mut monitor = Monitor::default();
    monitor.publish(crate::rex::tests::spaces::workspace_sample());
    let observation = monitor.observation.as_ref().unwrap();
    let tab = &observation.spaces[0].tabs[1];
    let rows = rex_rows(None, tab, &observation.rows);
    assert_eq!(rows.len(), tab.panes.len());
    assert!(rows.iter().all(|row| row.folder.is_none()));
}

#[::std::prelude::v1::test]
fn a_failed_rex_pane_leads_beside_a_blocked_one() {
    let mut monitor = Monitor::default();
    monitor.publish(crate::rex::tests::spaces::workspace_sample());
    let observation = monitor.observation.as_mut().unwrap();
    let tab = &observation.spaces[0].tabs[1];
    let last = tab.panes.last().unwrap().key.clone();
    for row in &mut observation.rows {
        row.state = Some(match row.key == last {
            true => spaceport_rex_client::State::Error,
            false => spaceport_rex_client::State::Working,
        });
    }
    let rows = rex_rows(None, tab, &observation.rows);
    assert!(rows[0].urgent && !rows[1].urgent);
    assert_eq!(rows[0].target, PaneTarget::Rex(None, last));
}
