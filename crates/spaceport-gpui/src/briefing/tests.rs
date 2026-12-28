// ABOUTME: Pins the desktop roster to one host and connection, replaced whole.
// ABOUTME: Keeps the clock injected, so every row names the time a test chose.
#![allow(clippy::expect_used, clippy::unwrap_used)]
use super::*;
use crate::{
    ago,
    briefing::{
        history::Records,
        selection::{Key, Selection},
    },
    i18n::fl,
};
use gpui::VisualTestContext;
use serde_json::Value;
use spaceport_client::{
    briefing_observation::{Coverage, Reading, Report},
    protocol::AgentStatus,
    session_key::Place,
};

mod detail;
mod history;
mod list;
mod mark;
mod notices;
mod open;
mod question;
mod question_draft;
mod question_input;
mod question_submit;
mod return_path;
mod roster_detail;
mod roster_list;
mod selection;
mod shortcut;
mod status;
mod surface;
mod visit;

/// The time every test reads at, so the clock in a row is the test's own.
const OBSERVED_MS: u64 = 1_766_016_000_000;

/// A synthetic long agent name written right to left, wider than the rows and
/// headings these tests draw at a narrow width.
pub(crate) const LONG_RTL_NAME: &str = "ليلى عبد الرحمن بنت محمد الهاشمي ليلى عبد الرحمن بنت محمد الهاشمي ليلى عبد الرحمن بنت محمد الهاشمي";

/// What a row or a detail announces for a screen reader: the caller's name, the
/// status word and the age of the report, from the same messages it draws with.
pub(crate) fn spoken(name: &str, status: &str, age_ms: u64) -> String {
    fl!(
        "briefing-row-spoken",
        name = name,
        status = status,
        age = fl!("briefing-row-age", age = ago::text(age_ms / 1_000))
    )
}

/// The target these tests read unless a test is about the target itself.
fn local() -> ConnectTarget {
    ConnectTarget::Local
}

fn ssh(host: &str) -> ConnectTarget {
    ConnectTarget::Ssh {
        target: host.into(),
        session: "default".into(),
    }
}

/// One snapshot of `boot` at `revision`, listing `agents` in the daemon's
/// order: a pane, the status that agent reported and its own sequence.
pub(crate) fn listing(
    boot: &str,
    revision: u64,
    agents: &[(&str, AgentStatus, u64)],
) -> ClientShellSnapshot {
    let mut snapshot = crate::sidebar::layout_tests::snapshot(1);
    let template = snapshot
        .agents
        .first()
        .cloned()
        .expect("the fixture's agent");
    snapshot.boot_id = boot.to_owned();
    snapshot.revision = revision;
    snapshot.agents = agents
        .iter()
        .map(|&(pane, status, sequence)| {
            let mut agent = template.clone();
            agent.pane_id = pane.to_owned();
            agent.agent_status = status;
            agent.state_change_seq = sequence;
            agent
        })
        .collect();
    snapshot
}

/// A roster pinned to `target`'s connection `generation`, holding nothing yet.
fn attached(target: &ConnectTarget, generation: u64) -> Roster {
    Roster::new(target.clone(), generation)
}

/// Reads `snapshot` into `roster` at [`OBSERVED_MS`], as every test decides its
/// time.
fn read(
    roster: &mut Roster,
    target: &ConnectTarget,
    generation: u64,
    snapshot: &ClientShellSnapshot,
) {
    roster.read(target, generation, Some(snapshot), OBSERVED_MS);
}

/// The panes a roster lists, in the daemon's order.
fn panes(held: &Held) -> Vec<&str> {
    held.rows()
        .iter()
        .map(|row| match row.session().location().place() {
            Some(Place::Herdr { pane, .. }) => pane.as_str(),
            _ => panic!("every row names a Herdr 1 pane"),
        })
        .collect()
}

/// What one snapshot reports about one pane, as a row reads it.
fn reported(status: AgentStatus) -> Reading {
    Reading::Reported(Report::new(status, OBSERVED_MS))
}

/// The roster `snapshot` publishes for `target`'s connection.
pub(crate) fn published(target: &ConnectTarget, snapshot: &ClientShellSnapshot) -> Roster {
    let mut roster = attached(target, 3);
    read(&mut roster, target, 3, snapshot);
    roster
}

/// Reads `snapshot` into `records` as the endpoint does, and answers the roster
/// the reading was kept from.
pub(crate) fn keep(
    records: &mut Records,
    target: &ConnectTarget,
    snapshot: &ClientShellSnapshot,
) -> Roster {
    let roster = published(target, snapshot);
    records.observe(roster.held());
    roster
}

/// The key of the row naming `pane` in `roster`, as selecting that row records
/// it.
pub(crate) fn key_of(roster: &Roster, pane: &str) -> Key {
    let rows = roster.held().expect("the reading's roster").rows();
    let listed = rows
        .iter()
        .find(|row| {
            matches!(
                row.session().location().place(),
                Some(Place::Herdr { pane: named, .. }) if named.as_str() == pane
            )
        })
        .expect("a row naming that pane");
    listed.session().clone()
}

/// The selection of the row naming `pane` in `roster`.
pub(crate) fn selecting(roster: &Roster, pane: &str) -> Selection {
    Selection::new(key_of(roster, pane))
}

/// Refresh and draw one frame of the harness.
pub(crate) fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
}

/// The tree the last drawn frame leaves for the platform's accessibility
/// adapter.
pub(crate) fn drawn_tree(cx: &mut VisualTestContext) -> Value {
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .unwrap_or_else(|| panic!("accessibility was not activated"));
    serde_json::from_str(&tree)
        .unwrap_or_else(|error| panic!("the tree GPUI dumps is JSON: {error}"))
}

/// Every node of a drawn tree.
pub(crate) fn nodes(tree: &Value) -> impl Iterator<Item = &Value> {
    tree["nodes"]
        .as_object()
        .unwrap_or_else(|| panic!("the tree GPUI dumps holds nodes: {tree}"))
        .values()
}

/// The one node a listener hears as `label`. Two nodes are two announcements.
pub(crate) fn named<'a>(tree: &'a Value, label: &str) -> &'a Value {
    let wanted = plain(label);
    let found = nodes(tree)
        .filter(|node| {
            node["aria"]["label"]
                .as_str()
                .is_some_and(|text| plain(text) == wanted)
        })
        .collect::<Vec<_>>();
    assert_eq!(found.len(), 1, "{label} is announced {} times", found.len());
    found[0]
}

/// How many nodes a listener hears as `label`.
pub(crate) fn announced(tree: &Value, label: &str) -> usize {
    let wanted = plain(label);
    nodes(tree)
        .filter(|node| {
            node["aria"]["label"]
                .as_str()
                .is_some_and(|text| plain(text) == wanted)
        })
        .count()
}

/// The words inside a label: Fluent wraps each placeable in bidi isolates, and
/// the tree keeps them.
fn plain(text: &str) -> String {
    text.replace(['\u{2068}', '\u{2069}'], "")
}

#[test]
fn one_row_per_listed_session_in_the_daemons_order() {
    let mut roster = attached(&local(), 3);
    let snapshot = listing(
        "boot-v1",
        7,
        &[
            ("w1:p1", AgentStatus::Working, 4),
            ("w1:p2", AgentStatus::Blocked, 11),
        ],
    );
    read(&mut roster, &local(), 3, &snapshot);
    let held = roster.held().expect("the reading's roster");

    assert_eq!(held.attachment().host(), &local());
    assert_eq!(held.attachment().generation(), ConnectionGeneration::new(3));
    assert_eq!(held.boot(), "boot-v1");
    assert_eq!(held.revision(), 7);
    assert_eq!(held.observed_at_ms(), OBSERVED_MS);
    assert_eq!(held.unidentified(), 0);
    assert_eq!(panes(held), ["w1:p1", "w1:p2"]);

    let first = &held.rows()[0];
    assert_eq!(first.observed_at_ms(), OBSERVED_MS);
    assert_eq!(first.reading(), &reported(AgentStatus::Working));
    assert_eq!(first.coverage(), Coverage::None);
    assert_eq!(first.source().boot_id(), "boot-v1");
    assert_eq!(first.source().revision(), 7);
    assert_eq!(first.source().sequence(), 4);
    assert_eq!(held.rows()[1].source().sequence(), 11);
    assert!(
        held.rows().iter().all(|row| row.request().is_none()),
        "a snapshot reports a status and never asks a question"
    );
}

#[test]
fn a_newer_revision_replaces_the_roster_whole() {
    let mut roster = attached(&local(), 3);
    read(
        &mut roster,
        &local(),
        3,
        &listing(
            "boot-v1",
            7,
            &[
                ("w1:p1", AgentStatus::Working, 4),
                ("w1:p2", AgentStatus::Blocked, 11),
            ],
        ),
    );
    let newer = listing("boot-v1", 8, &[("w1:p2", AgentStatus::Idle, 12)]);
    read(&mut roster, &local(), 3, &newer);
    let held = roster.held().expect("the newer roster");

    assert_eq!(held.revision(), 8);
    assert_eq!(
        panes(held),
        ["w1:p2"],
        "no row of the older revision is kept"
    );
    assert_eq!(held.rows()[0].reading(), &reported(AgentStatus::Idle));
}

#[test]
fn the_same_revision_read_again_changes_nothing() {
    let mut roster = attached(&local(), 3);
    let snapshot = listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]);
    read(&mut roster, &local(), 3, &snapshot);

    roster.read(&local(), 3, Some(&snapshot), OBSERVED_MS + 5_000);
    let held = roster.held().expect("the roster in hand");
    assert_eq!(held.revision(), 7);
    assert_eq!(
        held.observed_at_ms(),
        OBSERVED_MS,
        "a duplicate delivery is not a new reading"
    );
}

#[test]
fn an_older_revision_cannot_undo_the_roster() {
    let mut roster = attached(&local(), 3);
    read(
        &mut roster,
        &local(),
        3,
        &listing("boot-v1", 8, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    read(
        &mut roster,
        &local(),
        3,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Idle, 3)]),
    );
    let held = roster.held().expect("the newer roster");

    assert_eq!(held.revision(), 8);
    assert_eq!(held.rows()[0].reading(), &reported(AgentStatus::Working));
}

#[test]
fn a_connection_start_starts_a_new_reader() {
    let mut roster = attached(&local(), 3);
    read(
        &mut roster,
        &local(),
        3,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    read(
        &mut roster,
        &local(),
        4,
        &listing("boot-v1", 1, &[("w1:p2", AgentStatus::Idle, 1)]),
    );
    let held = roster.held().expect("the new connection's roster");

    assert_eq!(held.attachment().generation(), ConnectionGeneration::new(4));
    assert_eq!(
        held.revision(),
        1,
        "another connection reads from its own start"
    );
    assert_eq!(panes(held), ["w1:p2"]);
}

#[test]
fn another_target_never_joins_the_roster() {
    let mut roster = attached(&local(), 3);
    read(
        &mut roster,
        &local(),
        3,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let studio = ssh("studio");
    read(
        &mut roster,
        &studio,
        3,
        &listing("boot-v2", 1, &[("w1:p2", AgentStatus::Idle, 1)]),
    );
    let held = roster.held().expect("the other host's roster");

    assert_eq!(held.attachment().host(), &studio);
    assert_eq!(held.boot(), "boot-v2");
    assert_eq!(panes(held), ["w1:p2"]);
}

#[test]
fn another_daemon_boot_starts_a_new_reader() {
    let mut roster = attached(&local(), 3);
    read(
        &mut roster,
        &local(),
        3,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    read(
        &mut roster,
        &local(),
        3,
        &listing("boot-v2", 1, &[("w1:p2", AgentStatus::Idle, 1)]),
    );
    let held = roster.held().expect("the restarted daemon's roster");

    assert_eq!(held.boot(), "boot-v2");
    assert_eq!(held.revision(), 1);
    assert_eq!(panes(held), ["w1:p2"]);
}

#[test]
fn a_snapshot_naming_no_daemon_boot_leaves_no_roster() {
    let mut roster = attached(&local(), 3);
    read(
        &mut roster,
        &local(),
        3,
        &listing("", 1, &[("w1:p1", AgentStatus::Working, 4)]),
    );

    assert!(
        roster.held().is_none(),
        "nothing in such a snapshot can be attributed to a daemon"
    );
}

#[test]
fn a_switch_without_a_snapshot_drops_the_old_roster() {
    let mut roster = attached(&local(), 3);
    read(
        &mut roster,
        &local(),
        3,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );

    roster.read(&local(), 4, None, OBSERVED_MS);
    assert!(
        roster.held().is_none(),
        "a new connection shows no row of the one it replaced"
    );
}

#[test]
fn an_agent_without_a_place_is_counted_not_listed() {
    let mut roster = attached(&local(), 3);
    read(
        &mut roster,
        &local(),
        3,
        &listing(
            "boot-v1",
            7,
            &[
                ("w1:p1", AgentStatus::Working, 4),
                ("", AgentStatus::Idle, 2),
            ],
        ),
    );
    let held = roster.held().expect("the reading's roster");

    assert_eq!(panes(held), ["w1:p1"]);
    assert_eq!(
        held.unidentified(),
        1,
        "a roster never claims every listed session when it shows fewer"
    );
}
