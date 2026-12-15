// ABOUTME: Proves one recorded Briefing session opens only its own terminal.
// ABOUTME: Pins every refusal, and the two places a terminal is still right.
use super::*;
use crate::{
    briefing_target::{Destination, Reading, Refusal, RouteContext, Target, resolve},
    navigation::Missing,
    session_key::{ConnectionGeneration, Location, Match, SessionKey},
};

/// Every test here reads plain strings as its ids.
type Answer = Result<Target<&'static str, &'static str>, Refusal>;
type Key = SessionKey<&'static str, &'static str, &'static str>;

/// One Herdr 1 daemon report: the protocol's own snapshot, which holds one
/// workspace `w1`, one tab `w1:t1` and one pane `w1:p1`, all focused, from
/// boot `boot-v1`.
fn snapshot() -> ClientShellSnapshot {
    serde_json::from_str(SNAPSHOT).expect("the fixture snapshot")
}

fn pane(pane: &str, workspace: &str, tab: &str) -> ClientShellPane {
    serde_json::from_value(json!({
        "pane_id": pane,
        "workspace_id": workspace,
        "tab_id": tab,
        "label": null,
        "cwd": null,
        "foreground_cwd": null,
        "focused": false,
        "right_click_passthrough": false,
    }))
    .expect("a pane")
}

/// A pane of one daemon boot on one host, holding one identified conversation.
fn key(
    host: &'static str,
    boot: &'static str,
    pane: &'static str,
    conversation: Option<&'static str>,
) -> Key {
    let location = Location::herdr(host, boot, pane).expect("a named pane");
    SessionKey::new(location, conversation).expect("a pane or a conversation")
}

/// A terminal in one herdr-core store, holding one identified conversation.
fn core(host: &'static str, terminal: &'static str, conversation: Option<&'static str>) -> Key {
    SessionKey::new(Location::core(host, terminal), conversation).expect("a terminal")
}

/// A conversation the caller identified with no terminal of its own.
fn conversation(host: &'static str, conversation: &'static str) -> Key {
    SessionKey::new(Location::unplaced(host), Some(conversation)).expect("a conversation")
}

/// One reading of `key`, in the connection that has started `started` times.
fn reading(key: Key, started: u64) -> Reading<&'static str, &'static str, &'static str> {
    Reading::new(key, ConnectionGeneration::new(started))
}

/// The fixture's one pane, in the workspace and tab that hold it.
fn pane_destination(pane: &str) -> Destination<&'static str, &'static str> {
    Destination::Pane {
        boot: "boot-v1".to_owned(),
        workspace: "w1".to_owned(),
        tab: "w1:t1".to_owned(),
        pane: pane.to_owned(),
    }
}

#[test]
fn an_exact_pane_opens_with_the_workspace_and_tab_that_hold_it() {
    let recorded = reading(key("laptop", "boot-v1", "w1:p1", Some("codex-1")), 1);
    let live = reading(key("laptop", "boot-v1", "w1:p1", Some("codex-1")), 1);
    let answer: Answer = resolve(&recorded, &live, RouteContext::Herdr(&snapshot()));
    assert_eq!(
        answer,
        Ok(Target {
            matched: Match::Conversation,
            destination: pane_destination("w1:p1"),
        })
    );
}

#[test]
fn a_replaced_conversation_in_the_same_pane_still_opens_that_pane() {
    // The agent restarted in the live pane, so the terminal is still that
    // pane. What ended is the conversation, and whoever recorded it decides
    // that no draft or answer follows.
    let recorded = reading(key("laptop", "boot-v1", "w1:p1", Some("codex-1")), 1);
    let live = reading(key("laptop", "boot-v1", "w1:p1", Some("codex-2")), 1);
    let answer: Answer = resolve(&recorded, &live, RouteContext::Herdr(&snapshot()));
    assert_eq!(
        answer,
        Ok(Target {
            matched: Match::Terminal,
            destination: pane_destination("w1:p1"),
        })
    );
}

#[test]
fn the_focused_pane_is_never_a_substitute() {
    let mut snapshot = snapshot();
    snapshot.panes.push(pane("w1:p2", "w1", "w1:t1"));
    snapshot.focused_pane_id = Some("w1:p2".to_owned());
    let recorded = reading(key("laptop", "boot-v1", "w1:p1", Some("codex-1")), 1);
    let live = reading(key("laptop", "boot-v1", "w1:p1", Some("codex-1")), 1);
    let answer: Answer = resolve(&recorded, &live, RouteContext::Herdr(&snapshot));
    assert_eq!(
        answer,
        Ok(Target {
            matched: Match::Conversation,
            destination: pane_destination("w1:p1"),
        })
    );
}

#[test]
fn another_pane_observing_the_same_conversation_is_never_followed() {
    // Two panes may observe one CLI session. Each pane is its own session, so
    // a reading taken in the other pane is not the recording.
    let recorded = reading(key("laptop", "boot-v1", "w1:p1", Some("codex-1")), 1);
    let live = reading(key("laptop", "boot-v1", "w1:p2", Some("codex-1")), 1);
    let answer: Answer = resolve(&recorded, &live, RouteContext::Herdr(&snapshot()));
    assert_eq!(answer, Err(Refusal::Elsewhere));
}

#[test]
fn the_same_pane_id_on_another_host_is_refused() {
    let recorded = reading(key("laptop", "boot-v1", "w1:p1", Some("codex-1")), 1);
    let live = reading(key("box", "boot-v1", "w1:p1", Some("codex-1")), 1);
    let answer: Answer = resolve(&recorded, &live, RouteContext::Herdr(&snapshot()));
    assert_eq!(answer, Err(Refusal::Elsewhere));
}

#[test]
fn a_rebooted_daemon_is_refused() {
    let mut snapshot = snapshot();
    snapshot.boot_id = "boot-v2".to_owned();
    let recorded = reading(key("laptop", "boot-v1", "w1:p1", Some("codex-1")), 1);
    let live = reading(key("laptop", "boot-v2", "w1:p1", Some("codex-1")), 1);
    let answer: Answer = resolve(&recorded, &live, RouteContext::Herdr(&snapshot));
    assert_eq!(answer, Err(Refusal::Elsewhere));
}

#[test]
fn a_restarted_connection_is_named_before_the_place_it_also_lost() {
    // A restart ends every recording, so the counter is what the caller says
    // first, whatever else moved.
    let recorded = reading(key("laptop", "boot-v1", "w1:p1", Some("codex-1")), 1);
    let live = reading(key("laptop", "boot-v1", "w1:p2", Some("codex-1")), 2);
    let answer: Answer = resolve(&recorded, &live, RouteContext::Herdr(&snapshot()));
    assert_eq!(answer, Err(Refusal::Generation));
}

#[test]
fn a_pane_the_snapshot_lost_is_refused() {
    let mut snapshot = snapshot();
    snapshot.panes.clear();
    let recorded = reading(key("laptop", "boot-v1", "w1:p1", Some("codex-1")), 1);
    let live = reading(key("laptop", "boot-v1", "w1:p1", Some("codex-1")), 1);
    let answer: Answer = resolve(&recorded, &live, RouteContext::Herdr(&snapshot));
    assert_eq!(answer, Err(Refusal::Missing(Missing::Pane)));
}

#[test]
fn a_snapshot_from_another_daemon_boot_is_refused() {
    let mut snapshot = snapshot();
    snapshot.boot_id = "boot-v2".to_owned();
    let read = reading(key("laptop", "boot-v1", "w1:p1", Some("codex-1")), 1);
    let answer: Answer = resolve(&read, &read, RouteContext::Herdr(&snapshot));
    assert_eq!(answer, Err(Refusal::Missing(Missing::Session)));
}

#[test]
fn a_lost_workspace_or_tab_is_named_by_its_own_level() {
    let read = reading(key("laptop", "boot-v1", "w1:p1", Some("codex-1")), 1);
    let mut without_workspace = snapshot();
    without_workspace.workspaces.clear();
    let answer: Answer = resolve(&read, &read, RouteContext::Herdr(&without_workspace));
    assert_eq!(answer, Err(Refusal::Missing(Missing::Workspace)));
    let mut without_tab = snapshot();
    without_tab.tabs.clear();
    let answer: Answer = resolve(&read, &read, RouteContext::Herdr(&without_tab));
    assert_eq!(answer, Err(Refusal::Missing(Missing::Tab)));
}

#[test]
fn a_duplicate_route_parent_is_ambiguous() {
    let read = reading(key("laptop", "boot-v1", "w1:p1", None), 1);
    let mut duplicate_tab = snapshot();
    duplicate_tab.tabs.push(duplicate_tab.tabs[0].clone());
    let mut duplicate_workspace = snapshot();
    duplicate_workspace
        .workspaces
        .push(duplicate_workspace.workspaces[0].clone());
    for snapshot in [duplicate_tab, duplicate_workspace] {
        let answer: Answer = resolve(&read, &read, RouteContext::Herdr(&snapshot));
        assert_eq!(answer, Err(Refusal::Ambiguous));
    }
}

#[test]
fn a_pane_id_the_snapshot_holds_twice_is_ambiguous() {
    let mut snapshot = snapshot();
    snapshot.panes.push(pane("w1:p1", "w1", "w1:t1"));
    let read = reading(key("laptop", "boot-v1", "w1:p1", Some("codex-1")), 1);
    let answer: Answer = resolve(&read, &read, RouteContext::Herdr(&snapshot));
    assert_eq!(answer, Err(Refusal::Ambiguous));
}

#[test]
fn a_pane_whose_tab_sits_in_another_workspace_names_no_route() {
    // The pane and the tab are both listed, but the tab is not the one the
    // pane names, so no walk focuses workspace, tab and pane in that order.
    let mut snapshot = snapshot();
    snapshot.tabs[0].workspace_id = "w2".to_owned();
    let read = reading(key("laptop", "boot-v1", "w1:p1", Some("codex-1")), 1);
    let answer: Answer = resolve(&read, &read, RouteContext::Herdr(&snapshot));
    assert_eq!(answer, Err(Refusal::Context));
}

#[test]
fn a_conversation_without_a_pane_opens_no_terminal() {
    // `pane-less-return` in the fixture set. A conversation with no place is
    // not a terminal, and the focused pane in the snapshot belongs to nobody
    // in this reading.
    let recorded = reading(conversation("laptop", "codex-1"), 4);
    let live = reading(conversation("laptop", "codex-1"), 4);
    let answer: Answer = resolve(&recorded, &live, RouteContext::Herdr(&snapshot()));
    assert_eq!(answer, Err(Refusal::NoTerminal));
}

#[test]
fn a_replaced_conversation_without_a_pane_opens_no_terminal() {
    // `pane-less-replacement`: the conversation changed on both sides and
    // there is no place to fall back to.
    let recorded = reading(conversation("laptop", "codex-1"), 4);
    let live = reading(conversation("laptop", "codex-2"), 4);
    let answer: Answer = resolve(&recorded, &live, RouteContext::Herdr(&snapshot()));
    assert_eq!(answer, Err(Refusal::NoTerminal));
}

#[test]
fn a_core_terminal_opens_in_the_tab_the_store_holds_it_in() {
    let recorded = reading(core("laptop", "q7", Some("program-1")), 1);
    let live = reading(core("laptop", "q7", Some("program-1")), 1);
    let answer: Answer = resolve(&recorded, &live, RouteContext::Core(Some("t3")));
    assert_eq!(
        answer,
        Ok(Target {
            matched: Match::Conversation,
            destination: Destination::Terminal {
                tab: "t3",
                terminal: "q7",
            },
        })
    );
}

#[test]
fn a_core_terminal_that_moved_between_tabs_opens_in_its_new_tab() {
    // A herdr-core terminal keeps its identity across a tab move, and the
    // caller's store is what says where it is now.
    let recorded = reading(core("laptop", "q7", Some("program-1")), 1);
    let live = reading(core("laptop", "q7", Some("program-1")), 1);
    let answer: Answer = resolve(&recorded, &live, RouteContext::Core(Some("t9")));
    assert_eq!(
        answer,
        Ok(Target {
            matched: Match::Conversation,
            destination: Destination::Terminal {
                tab: "t9",
                terminal: "q7",
            },
        })
    );
}

#[test]
fn a_core_terminal_the_store_dropped_is_refused() {
    let recorded = reading(core("laptop", "q7", Some("program-1")), 1);
    let live = reading(core("laptop", "q7", Some("program-1")), 1);
    let answer: Answer = resolve(&recorded, &live, RouteContext::Core(None));
    assert_eq!(answer, Err(Refusal::Removed));
}

#[test]
fn a_core_terminal_id_on_another_host_is_refused() {
    let recorded = reading(core("laptop", "q7", Some("program-1")), 1);
    let live = reading(core("box", "q7", Some("program-1")), 1);
    let answer: Answer = resolve(&recorded, &live, RouteContext::Core(Some("t3")));
    assert_eq!(answer, Err(Refusal::Elsewhere));
}

#[test]
fn the_context_must_answer_for_the_place_it_is_asked_about() {
    // Neither answer may be read as the other's destination: a store's tab is
    // not a pane, and a snapshot's pane is not a stored terminal.
    let in_a_pane = reading(key("laptop", "boot-v1", "w1:p1", Some("codex-1")), 1);
    let answer: Answer = resolve(&in_a_pane, &in_a_pane, RouteContext::Core(Some("t3")));
    assert_eq!(answer, Err(Refusal::Context));
    let in_a_store = reading(core("laptop", "q7", Some("program-1")), 1);
    let answer: Answer = resolve(&in_a_store, &in_a_store, RouteContext::Herdr(&snapshot()));
    assert_eq!(answer, Err(Refusal::Context));
}
