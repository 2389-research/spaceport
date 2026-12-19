// ABOUTME: Pins the two backend adapters: one owner key per pane, and no path between them.
// ABOUTME: Covers the scope tuple and its escaping, and the IDs a key never reads.
use super::*;

use crate::sidebar::layout_tests::snapshot;
use owner::{CoreKey, Herdr1Key};
use spaceport_client::protocol::ClientShellAgent;
use spaceport_endpoint::{LOCAL, SAVED_PREFIX};

/// Herdr 1's record for the pane `pane_id` in `workspace_id`, carrying the
/// title, the status and the state change sequence an owner key never reads.
fn agent(pane_id: &str, workspace_id: &str) -> ClientShellAgent {
    ClientShellAgent {
        display_agent: Some("Claude Code".to_owned()),
        name: Some("claude".to_owned()),
        pane_id: pane_id.to_owned(),
        state_change_seq: 17,
        tab_id: "t0".to_owned(),
        title: Some("Fix the sidebar".to_owned()),
        workspace_id: workspace_id.to_owned(),
        ..snapshot(1).agents[0].clone()
    }
}

/// The Herdr 1 lookup: only a Herdr 1 key fits it.
fn herdr1_pane(key: Herdr1Key) -> String {
    key.owner().id.clone()
}

/// The Core lookup: only a Core key fits it. No `From`, `Into` or `Deref`
/// joins the two key types, so a Core terminal is never looked up as a Herdr 1
/// pane (ID-01).
fn core_terminal(key: CoreKey) -> String {
    key.owner().id.clone()
}

#[test]
fn the_scope_is_the_compact_json_array_of_runtime_endpoint_and_workspace() {
    let pane = owner::herdr1(LOCAL, &agent("t7", "w0"));
    assert_eq!(pane.owner().scope, r#"["herdr1","local","w0"]"#);
    assert_eq!(pane.owner().id, "t7");
    let terminal = owner::core(LOCAL, "w0", "box/t7");
    assert_eq!(terminal.owner().scope, r#"["core","local","w0"]"#);
    assert_eq!(terminal.owner().id, "box/t7");
}

/// Two endpoints spell their scopes with JSON escaping, so a quote or a
/// backslash in an ID never lets one endpoint take another's place.
#[test]
fn an_endpoint_that_needs_escaping_stays_one_scope_field() {
    let endpoint = format!(r#"{SAVED_PREFIX}a"b\c"#);
    let pane = owner::herdr1(&endpoint, &agent("t7", "w0"));
    assert_eq!(
        pane.owner().scope,
        "[\"herdr1\",\"ssh:a\\\"b\\\\c\",\"w0\"]"
    );
}

/// A quote or a backslash in any field of the key stays inside that field: the
/// pane ID is opaque and unescaped, the workspace is one escaped scope field,
/// and a Core address is opaque the same way.
#[test]
fn ids_that_need_escaping_stay_one_field() {
    let pane = owner::herdr1(LOCAL, &agent("a\"b\\c", "w\"0"));
    assert_eq!(pane.owner().id, "a\"b\\c");
    assert_eq!(pane.owner().scope, "[\"herdr1\",\"local\",\"w\\\"0\"]");
    let terminal = owner::core(LOCAL, "w0", "box/\"t7\"");
    assert_eq!(terminal.owner().id, "box/\"t7\"");
    assert_eq!(terminal.owner().scope, "[\"core\",\"local\",\"w0\"]");
}

/// A Core terminal and a Herdr 1 pane whose literal IDs are both `t7` are two
/// owners with two hashes: the runtime namespace is part of the key.
#[test]
fn one_literal_id_on_two_backends_is_two_owners() {
    let pane = owner::herdr1(LOCAL, &agent("t7", "w0"));
    let terminal = owner::core(LOCAL, "w0", "t7");
    assert_eq!(pane.owner().id, terminal.owner().id);
    assert_ne!(pane.owner(), terminal.owner());
    assert_ne!(pane.hash(), terminal.hash());
}

/// The two adapters answer two types, and only their own lookup accepts one:
/// uncommenting either line here would not compile.
#[test]
fn the_two_adapters_share_no_conversion() {
    let pane = owner::herdr1(LOCAL, &agent("t7", "w0"));
    let terminal = owner::core(LOCAL, "w0", "t7");
    assert_eq!(herdr1_pane(pane), "t7");
    assert_eq!(core_terminal(terminal), "t7");
    // core_terminal(owner::herdr1(LOCAL, &agent("t7", "w0")));
    // herdr1_pane(owner::core(LOCAL, "w0", "t7"));
}

/// A status change, a new attachment and a projection revision all leave the
/// key alone: they fence asynchronous work and do not change a mark.
#[test]
fn the_key_ignores_the_state_sequence_and_the_attachment() {
    let before = owner::herdr1(LOCAL, &agent("p0", "w0"));
    let mut later = agent("p0", "w0");
    later.state_change_seq = 400;
    assert_eq!(owner::herdr1(LOCAL, &later), before);
    let mut reattached = snapshot(1);
    reattached.boot_id = "boot-after-a-reconnect".to_owned();
    reattached.revision = 41;
    assert_eq!(owner::herdr1(LOCAL, &reattached.agents[0]), before);
}

#[test]
fn one_pane_id_in_two_workspaces_or_on_two_endpoints_is_two_owners() {
    let other_workspace = owner::herdr1(LOCAL, &agent("p0", "w1"));
    let other_endpoint = owner::herdr1(&format!("{SAVED_PREFIX}build"), &agent("p0", "w0"));
    let local = owner::herdr1(LOCAL, &agent("p0", "w0"));
    assert_ne!(local.owner(), other_workspace.owner());
    assert_ne!(local.owner(), other_endpoint.owner());
    assert_ne!(other_workspace.owner(), other_endpoint.owner());
}
