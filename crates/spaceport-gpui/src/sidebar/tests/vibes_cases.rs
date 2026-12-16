// ABOUTME: Runs the desktop half of the agent-status pilot against the shared set.
// ABOUTME: Names rows with the sidebar's own functions and records what is absent.
//! The desktop half of the agent-status pilot ([#639], part of [#633]): the ten
//! synthetic cases [`docs/vibes-fixtures`] records, put through the sidebar's
//! own name and status functions.
//!
//! Only the daemon-shaped input each case carries is read: its `snapshot`
//! excerpt. No expected value is ever written back into an input, so a case
//! cannot pass by being fed its own answer. The excerpt leaves out the daemon
//! fields its publishable form drops; those are filled with blanks here, and
//! the row reads none of them.
//!
//! The names below are composed by the functions a row calls. The `rendered`
//! submodule asks the same cases of a drawn frame instead, reading the
//! accessibility tree GPUI builds for the platform: a name is checked from the
//! row whether or not these functions were the ones that wrote it. What a
//! platform announces, and what a row looks like, still needs a person at a
//! machine: `desktop.md` beside the fixtures names each gap, and what was not
//! run.
//!
//! [#639]: https://github.com/2389-research/spaceport/issues/639
//! [#633]: https://github.com/2389-research/spaceport/issues/633
//! [`docs/vibes-fixtures`]: ../../../../../docs/vibes-fixtures/README.md

use super::*;
use crate::preferences::AgentSort;
use crate::sidebar::agents::panel_agents;
use crate::sidebar::{accessibility, state_label, status_text};
use crate::state::LiveState;
use spaceport_settings::QuietAfter;
use spaceport_sidebar::agents::status_key;
use std::sync::Arc;

mod rendered;

/// The shared set, at the path its README names.
const AGENT_STATUS: &str = include_str!("../../../../../docs/vibes-fixtures/agent-status.json");

/// Every case, in the set's own order.
fn cases() -> Vec<serde_json::Value> {
    let set: serde_json::Value = serde_json::from_str(AGENT_STATUS).unwrap();
    set["cases"].as_array().unwrap().clone()
}

/// One case by the name the fixture README uses for it.
fn case(id: &str) -> serde_json::Value {
    cases()
        .into_iter()
        .find(|case| case["id"].as_str() == Some(id))
        .unwrap()
}

/// The parts a case records for a desktop row's name, in spoken order.
fn recorded_parts(case: &serde_json::Value) -> Vec<String> {
    case["expect"]["desktop_accessible_name"]
        .as_array()
        .unwrap()
        .iter()
        .map(|part| part.as_str().unwrap().to_owned())
        .collect()
}

/// Those parts joined as the sidebar joins a row's name.
fn spoken(parts: &[String]) -> String {
    parts.join(&crate::i18n::fl!("sidebar-spoken-separator"))
}

/// A case's daemon input, or `None` when no daemon answered it (`offline`).
fn daemon(case: &serde_json::Value) -> Option<ClientShellSnapshot> {
    let excerpt = case.get("snapshot")?.as_object()?;
    let mut complete = serde_json::json!({
        "agent_order": [],
        "agent_view_label": null,
        "commands": [],
        "config_diagnostic": null,
        "focused_tab_id": null,
        "focused_workspace_id": null,
        "integration_updates_available": false,
        "latest_release_notes_available": false,
        "product_announcement": null,
        "release_notes": null,
        "server_keybindings_toml": null,
        "tab_bar_right": [],
        "tab_bar_right_separator": "",
        "update_available": null,
        "update_install_command": "",
        "worktree_directory": "",
    });
    {
        let fields = complete.as_object_mut().unwrap();
        for (key, value) in excerpt {
            fields.insert(key.clone(), completed(key, value.clone()));
        }
    }
    Some(serde_json::from_value(complete).unwrap())
}

/// One excerpt list, each item completed with the daemon fields its own
/// excerpt leaves out: the sidebar's row reads none of them.
fn completed(key: &str, value: serde_json::Value) -> serde_json::Value {
    let fields = match key {
        "agents" => serde_json::json!({
            "tokens": [],
            "terminal_title": null,
            "terminal_title_stripped": null,
        }),
        "panes" => serde_json::json!({ "right_click_passthrough": false }),
        "tabs" => serde_json::json!({ "focused": false, "zoomed": false }),
        "workspaces" => serde_json::json!({
            "active_tab_id": "",
            "branch": null,
            "custom_label": false,
            "focused": false,
            "git_ahead_behind": null,
            "new_workspace_cwd": "",
            "number": 1,
            "tokens": [],
            "worktree": null,
        }),
        _ => return value,
    };
    let items = match value {
        serde_json::Value::Array(items) => items,
        other => return other,
    };
    serde_json::Value::Array(
        items
            .into_iter()
            .map(|item| fill(item, fields.clone()))
            .collect(),
    )
}

/// One excerpt item, its own fields winning over any blank.
fn fill(item: serde_json::Value, fields: serde_json::Value) -> serde_json::Value {
    let mut filled = match fields {
        serde_json::Value::Object(fields) => fields,
        other => return other,
    };
    if let serde_json::Value::Object(item) = item {
        for (key, value) in item {
            filled.insert(key, value);
        }
    }
    serde_json::Value::Object(filled)
}

/// The name one agent's flat row gives a screen reader with the sidebar's own
/// configured rows: the parts `agent_cell` joins through
/// `sidebar::accessibility`, in its order, with no device part since the set
/// lists one host. The age an idle row carries is the client's own
/// observation, and no snapshot holds one, so it is absent here; see
/// `an_idle_row_speaks_the_parts_the_snapshot_carries`.
fn configured_name(agent: &ClientShellAgent, snapshot: &ClientShellSnapshot) -> String {
    let name = agent_name(agent);
    let pane = pane_name(agent, snapshot, name);
    let place = agent_place(agent, snapshot);
    let status = status_text(agent.agent_status);
    let state = state_label(agent, &status);
    accessibility::agent_name(name, pane.as_deref(), &state, place, None)
}

/// The agents the panel paints for a host, named as a flat list names them.
/// `None` is a host that answered nothing, which paints no rows at all.
fn panel_names(snapshot: Option<&ClientShellSnapshot>) -> Vec<String> {
    let live = LiveState {
        snapshot: snapshot.map(|snapshot| Arc::new(snapshot.clone())),
        ..LiveState::default()
    };
    let rows = panel_agents([(0, &live)], AgentSort::Grouped, 0, QuietAfter::default());
    let snapshot = live.snapshot.as_deref();
    rows.into_iter()
        .filter_map(|(_, agent)| snapshot.map(|snapshot| configured_name(agent, snapshot)))
        .collect()
}

/// Every row the panel paints speaks the parts its case records, and the state
/// it says is the daemon's own name for the status it sent: no word comes from
/// a color, an icon or a clock.
#[test]
fn agent_rows_speak_the_parts_their_cases_record() {
    for case in cases() {
        let id = case["id"].as_str().unwrap();
        let Some(daemon) = daemon(&case) else {
            // `offline`: nothing answered, so the panel lists no agent.
            continue;
        };
        for agent in &daemon.agents {
            assert_eq!(
                status_key(agent.agent_status),
                case["status"].as_str().unwrap(),
                "{id}"
            );
        }
        let names = panel_names(Some(&daemon));
        assert_eq!(
            names.len() as u64,
            case["expect"]["agent_rows"].as_u64().unwrap(),
            "{id}"
        );
        if names.is_empty() {
            // `missing-state`: a pane with no agent projection leaves the
            // workspace's row to name the place, which
            // `a_workspace_row_says_nothing_for_an_unknown_status` checks.
            continue;
        }
        if id == "idle" {
            // Its age is the client's own observation, not the snapshot's.
            continue;
        }
        assert_eq!(names, vec![spoken(&recorded_parts(&case))], "{id}");
    }
}

/// Check the snapshot fields only. The client tracks idle time separately;
/// this test cannot verify the age that `agent_cell` adds to the state.
#[test]
fn an_idle_row_speaks_the_parts_the_snapshot_carries() {
    let case = case("idle");
    let daemon = daemon(&case).unwrap();
    let agent = &daemon.agents[0];
    let word = status_text(agent.agent_status);
    assert_eq!(
        state_label(agent, &word),
        case["expect"]["state_word"].as_str().unwrap(),
        "the snapshot's idle state, in the set's own recorded word"
    );
    assert_eq!(
        panel_names(Some(&daemon)),
        vec![spoken(&recorded_parts(&case))]
    );
}

/// `unknown` is spoken on an agent's row and silent on a workspace's, so a
/// status the client cannot name never becomes a guess about the place. An
/// empty roster leaves that workspace row as the pane's only name.
#[test]
fn a_workspace_row_says_nothing_for_an_unknown_status() {
    let unknown = daemon(&case("unknown")).unwrap();
    let workspace = &unknown.workspaces[0];
    assert_eq!(
        accessibility::workspace_name(&workspace.label, false, workspace.agent_status, false, None),
        workspace.label,
        "the agent's row says `unknown`; its workspace's row says nothing"
    );
    assert_eq!(
        panel_names(Some(&unknown)),
        vec![spoken(&recorded_parts(&case("unknown")))]
    );

    let empty = daemon(&case("missing-state")).unwrap();
    assert!(empty.agents.is_empty());
    assert_eq!(panel_names(Some(&empty)), Vec::<String>::new());
    let workspace = &empty.workspaces[0];
    assert_eq!(
        vec![accessibility::workspace_name(
            &workspace.label,
            false,
            workspace.agent_status,
            false,
            None
        )],
        recorded_parts(&case("missing-state"))
    );
}

/// A host that answered nothing holds no snapshot, and the panel paints no
/// agent rows for it. The connection is what the status bar names; nothing
/// here reads an absent roster as idle.
#[test]
fn a_host_with_no_snapshot_paints_no_agent_rows() {
    let case = case("offline");
    assert!(daemon(&case).is_none());
    let live = LiveState::default();
    assert!(live.snapshot.is_none());
    assert!(panel_agents([(0, &live)], AgentSort::Grouped, 0, QuietAfter::default()).is_empty());
}

/// The stale case is the working one read long after the daemon confirmed it.
/// The snapshot the desktop reads carries no observation time, so the two
/// cases give it the same input and its row cannot say anything different:
/// freshness lives only in the mobile view's `roster_observed_at_ms`.
#[test]
fn a_stale_row_is_named_the_same_as_the_live_one() {
    let live = daemon(&case("working")).unwrap();
    let stale = daemon(&case("stale")).unwrap();
    assert_eq!(stale, live, "the desktop input carries no freshness");
    assert_eq!(panel_names(Some(&stale)), panel_names(Some(&live)));
    assert_eq!(
        panel_names(Some(&stale)),
        vec![spoken(&recorded_parts(&case("stale")))]
    );
}

/// A blocked agent's own words for its state replace the app's word on its
/// row. Whatever the row offers, it offers what a working row offers: a
/// screen reader hears the words the daemon sent, unchanged.
#[test]
fn a_blocked_row_speaks_the_agents_own_words() {
    let case = case("blocked");
    let daemon = daemon(&case).unwrap();
    let agent = &daemon.agents[0];
    let word = status_text(agent.agent_status);
    let state = state_label(agent, &word).into_owned();
    assert_ne!(state.as_str(), word.as_str());
    assert_eq!(state, agent.state_labels[0].1);
    assert_eq!(
        panel_names(Some(&daemon)),
        vec![spoken(&recorded_parts(&case))]
    );
}

/// An agent whose identity has no artwork keeps its mark for decoration only:
/// the row still says the name, the state and the place.
#[test]
fn an_unbranded_agent_keeps_a_readable_name() {
    let case = case("unbranded");
    let daemon = daemon(&case).unwrap();
    let agent = &daemon.agents[0];
    assert_eq!(
        crate::icons::AgentIcon::from_identity(agent.agent.as_deref()),
        crate::icons::AgentIcon::Generic
    );
    assert_eq!(
        panel_names(Some(&daemon)),
        vec![spoken(&recorded_parts(&case))]
    );
}

/// A long right-to-left name is spoken once, whole, as the row's own text:
/// it is never shortened to fit the drawing and never reordered, and the state
/// follows it as its own part.
#[test]
fn a_long_right_to_left_name_is_spoken_once_and_unmirrored() {
    let case = case("long-right-to-left-name");
    let daemon = daemon(&case).unwrap();
    let agent = &daemon.agents[0];
    let name = agent_name(agent);
    assert_eq!(name, agent.display_agent.as_deref().unwrap());
    assert_eq!(name.matches(direction_control).count(), 0);
    let names = panel_names(Some(&daemon));
    assert_eq!(names, vec![spoken(&recorded_parts(&case))]);
    assert_eq!(names[0].matches(name).count(), 1);
}

/// The row a default sidebar draws is Herdr's own: a terminal title, then the
/// tab number and the directory. It names those where the shared set records
/// the workspace, so the recorded name is the configured-rows composition
/// above. `agent_cell` takes this path whenever its configured lines are
/// empty, which is every sidebar that has not replaced the agent rows, and
/// whenever the agent's pane is in the snapshot, which it always is against a
/// running daemon. `desktop.md` keeps the difference as a finding.
#[test]
fn the_default_row_names_the_tab_number_and_directory_not_the_workspace() {
    // The one host the set lists, named once: the row is asked for it and held
    // to it.
    const HOST: &str = "Fixture Host";
    let case = case("working");
    let daemon = daemon(&case).unwrap();
    let agent = &daemon.agents[0];
    let name = agent_name(agent);
    let pane = pane_name(agent, &daemon, name);
    let row = crate::sidebar::agents::terminal_row::TerminalRow::from_snapshot(
        agent,
        &daemon,
        pane.as_deref(),
    )
    .unwrap();
    let word = status_text(agent.agent_status);
    let state = state_label(agent, &word);
    let announced = row.spoken(name, HOST, &state);
    let parts = ["Fixture Builder", "working", "#1", "work", HOST];
    assert_eq!(announced, spoken(&parts.map(str::to_owned)));
    let workspace = daemon.workspaces[0].label.as_str();
    assert!(!announced.contains(workspace), "{announced}");
}

/// A character that overrides or marks text direction, which a row's name must
/// never carry: `sidebar::accessibility` strips them from what it joins.
fn direction_control(c: char) -> bool {
    matches!(
        c,
        '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'
    )
}
