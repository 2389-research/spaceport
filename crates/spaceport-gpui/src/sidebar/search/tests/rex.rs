// ABOUTME: Check Rex search hits across hosts, reports and exact terminals.
// ABOUTME: Keep identical names and IDs apart and match what the fleet rows match.
#![allow(
    clippy::unwrap_used,
    reason = "2026-12-18: fixtures and assertions must fail on unexpected errors"
)]
use super::*;

/// One session on one device whose two terminals report: one blocked child
/// under an idle parent, and one working agent. Both have the same program
/// name and IDs, so only their device and block tell them apart.
fn observation() -> crate::rex::Observation {
    let bytes = serde_json::to_vec(&serde_json::json!({
        "account":"guest","api_revision":31,"endpoint":"unix:///demo",
        "host_id":"host","instance_id":"i","rex_version":"1.0.1",
        "principal":{"uid":22,"gid":1,"kind":"peer","transport":"unix"},
        "sessions":[{"session_id":"s","label":"studio","member_count":0,"revision":3,
            "blocks":[
                {"block_id":"a","label":"build","creator_name":"com.superlogical.terminal",
                 "window_id":"w","layer_id":"l","status":{"records":[
                    {"id":"build","effective_app":"pi","state":"idle",
                     "updated_at":"2026-12-13T15:44:32Z"},
                    {"id":"build/approve","app":"node","effective_app":"pi","kind":"permission",
                     "state":"blocked","title":"rm -rf build","msg":"waiting for approval",
                     "owner":{"name":"node","pid":4242},"progress":40,
                     "updated_at":"2026-12-13T15:45:32Z"}
                 ]}},
                {"block_id":"b","label":"tests","creator_name":"com.superlogical.terminal",
                 "window_id":"x","layer_id":"m","status":{"records":[
                    {"id":"","effective_app":"pi","state":"working","title":"running tests",
                     "updated_at":"2026-12-13T15:46:32Z"}
                 ]}}
            ]}]
    }))
    .unwrap();
    crate::rex::Observation::prepare(&spaceport_rex_client::Roster::decode(&bytes).unwrap())
        .unwrap()
}

fn hit(hits: Vec<Hit>, block: Option<&str>) -> Hit {
    hits.into_iter()
        .find(|hit| matches!(&hit.target, Target::Rex { block: b, .. } if b.as_deref() == block))
        .unwrap_or_else(|| panic!("no hit for block {block:?}"))
}

#[test]
fn a_report_reason_kind_and_state_word_each_reach_a_hit() {
    let observation = observation();
    let reason = hit(rex_hits(&observation, Some("a@lab"), "approval"), Some("a"));
    assert_eq!(reason.text, "waiting for approval");
    assert_eq!(reason.range, 12..20);
    assert_eq!(reason.context, "a@lab · studio");
    assert_eq!(reason.status, Some(AgentStatus::Blocked));

    let kind = hit(
        rex_hits(&observation, Some("a@lab"), "permission"),
        Some("a"),
    );
    assert_eq!(kind.text, "permission");
    assert_eq!(kind.status, Some(AgentStatus::Blocked));

    let state = hit(rex_hits(&observation, Some("a@lab"), "blocked"), Some("a"));
    assert_eq!(state.text, "blocked");

    let working = hit(
        rex_hits(&observation, Some("a@lab"), "running tests"),
        Some("b"),
    );
    assert_eq!(working.context, "a@lab · studio");
    assert_eq!(working.status, Some(AgentStatus::Working));
}

#[test]
fn a_process_owner_and_progress_reach_the_same_hit() {
    let observation = observation();
    // The fleet and CLI match the owner pid and progress; the sidebar does too.
    let pid = hit(rex_hits(&observation, Some("a@lab"), "4242"), Some("a"));
    assert_eq!(pid.text, "4242");
    let progress = hit(rex_hits(&observation, Some("a@lab"), "40"), Some("a"));
    assert_eq!(progress.text, "40");
}

#[test]
fn every_matching_terminal_in_a_workspace_is_a_hit() {
    let observation = observation();
    let hits = rex_hits(&observation, Some("a@lab"), "pi");
    assert_eq!(hits.len(), 2);
    let mut blocks: Vec<_> = hits
        .iter()
        .map(|hit| match &hit.target {
            Target::Rex { block, .. } => block.as_deref(),
            target => panic!("unexpected target {target:?}"),
        })
        .collect();
    blocks.sort();
    assert_eq!(blocks, [Some("a"), Some("b")]);
}

#[test]
fn a_device_name_reaches_every_terminal_on_it() {
    let observation = observation();
    let hits = rex_hits(&observation, Some("a@lab"), "LAB");
    assert_eq!(hits.len(), 2);
    assert!(hits.iter().all(|hit| hit.context == "a@lab · studio"));
}

#[test]
fn identical_names_and_ids_on_two_hosts_stay_apart_in_search() {
    let observation = observation();
    let mut hits = rex_hits(&observation, Some("a@lab"), "approval");
    hits.extend(rex_hits(&observation, Some("b@lab"), "approval"));
    assert_eq!(hits.len(), 2);
    let hosts: Vec<_> = hits
        .iter()
        .map(|hit| match &hit.target {
            Target::Rex {
                device,
                session,
                block,
            } => (device.as_deref(), session.as_ref(), block.as_deref()),
            target => panic!("unexpected target {target:?}"),
        })
        .collect();
    assert_eq!(
        hosts,
        [
            (Some("a@lab"), "s", Some("a")),
            (Some("b@lab"), "s", Some("a"))
        ]
    );
    assert_eq!(hits[0].text, hits[1].text);
}

#[test]
fn a_named_workspace_keeps_one_hit_and_does_not_repeat_its_terminals() {
    let observation = observation();
    let hits = rex_hits(&observation, Some("a@lab"), "studio");
    assert_eq!(hits.len(), 1);
    assert!(matches!(&hits[0].target, Target::Rex { block: None, .. }));
}
