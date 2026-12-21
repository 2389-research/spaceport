// ABOUTME: Check the fleet view of every connected Rex device's agents.
// ABOUTME: Keep shared IDs, child reports, freshness and searches apart from connection state.
#![allow(
    clippy::unwrap_used,
    reason = "2026-12-13: fixtures and assertions must fail on unexpected errors"
)]
use super::*;
use crate::rex::Observation;
use serde_json::json;
use spaceport_control_protocol::protocol::rex::Failure;

/// One session whose blocks the caller chooses, as the app receives them.
fn roster(blocks: Value) -> Observation {
    roster_of("i", blocks)
}

/// One session on the server instance `instance`, whose blocks the caller
/// chooses.
fn roster_of(instance: &str, blocks: Value) -> Observation {
    let bytes = serde_json::to_vec(&json!({
        "account":"guest","api_revision":31,"endpoint":"unix:///demo",
        "host_id":"host","instance_id":instance,"rex_version":"1.0.1",
        "principal":{"uid":22,"gid":1,"kind":"peer","transport":"unix"},
        "sessions":[{"session_id":"s","label":"web","member_count":0,"revision":3,
            "blocks":blocks}]
    }))
    .unwrap();
    Observation::prepare(&spaceport_rex_client::Roster::decode(&bytes).unwrap()).unwrap()
}

/// A terminal that reports one blocked child under an idle one, and names itself.
fn blocked() -> Value {
    json!([{
        "block_id":"a","label":"build","creator_name":"com.superlogical.terminal",
        "window_id":"w","layer_id":"l",
        "status":{"records":[
            {"id":"build","state":"idle","updated_at":"2026-12-13T15:44:32Z"},
            {"id":"build/approve","kind":"permission","state":"blocked",
             "effective_app":"pi","title":"rm -rf build","msg":"waiting for approval",
             "updated_at":"2026-12-13T15:45:32.173483-06:00"}
        ]}
    }])
}

/// A device under its own target, holding the roster `blocks` describes.
fn device(target: &str, blocks: Value) -> Monitor {
    let mut monitor = Monitor::alongside_herdr();
    monitor.device = Some(target.into());
    monitor.publish(roster(blocks));
    monitor
}

fn seconds(at: &str) -> u64 {
    chrono::DateTime::parse_from_rfc3339(at)
        .unwrap()
        .timestamp() as u64
}

#[test]
fn a_blocked_child_keeps_its_reason_under_its_idle_parent() {
    let fleet = Fleet::of([&device("lab", blocked())]);
    let [device] = fleet.devices.as_slice() else {
        panic!("expected one device, got {:?}", fleet.devices.len());
    };
    assert_eq!(device.target.as_deref(), Some("lab"));
    assert_eq!(device.state, Health::Live);
    assert!(device.observed_at.is_some());
    assert_eq!(device.sessions, 1);
    let [agent] = device.agents.as_slice() else {
        panic!("expected one agent, got {:?}", device.agents.len());
    };
    assert_eq!(agent.state, State::Blocked);
    assert_eq!(state_word(agent.state, agent.reported), "blocked");
    assert_eq!(
        (agent.session_id.as_str(), agent.block_id.as_str()),
        ("s", "a")
    );
    assert_eq!(
        (agent.label.as_str(), agent.session.as_str()),
        ("build", "web")
    );
    assert!(agent.reported && !agent.detached);
    // The newest child, read in its own offset, is how fresh this row is.
    assert_eq!(
        agent.updated_at,
        Some(seconds("2026-12-13T15:45:32.173483-06:00"))
    );
    // A child that parses, and the parent, both stay attributed.
    assert_eq!(agent.reports.len(), 2);
    let child = &agent.reports[1];
    assert_eq!(child.id, "build/approve");
    assert_eq!(child.kind.as_deref(), Some("permission"));
    assert_eq!(child.state, State::Blocked);
    assert_eq!(child.reason.as_deref(), Some("waiting for approval"));
    assert_eq!(child.title.as_deref(), Some("rm -rf build"));
}

#[test]
fn identical_ids_on_two_devices_stay_two_rows() {
    let first = device("a@lab", blocked());
    let second = device("b@lab", blocked());
    let fleet = Fleet::of([&first, &second]);
    let targets: Vec<_> = fleet
        .devices
        .iter()
        .filter_map(|device| device.target.clone())
        .collect();
    assert_eq!(targets, ["a@lab", "b@lab"]);
    for device in &fleet.devices {
        let [agent] = device.agents.as_slice() else {
            panic!("expected one agent on {:?}", device.target);
        };
        assert_eq!(agent.block_id, "a");
        // Names match across hosts too: only the target tells the rows apart.
        assert_eq!(agent.name.as_deref(), Some("pi"));
        assert_eq!(agent.label, "build");
    }
}

#[test]
fn a_silent_terminal_is_unknown_and_never_idle() {
    let silent = roster(json!([{
        "block_id":"a","label":"shell","creator_name":"com.superlogical.terminal",
        "status":{"records":[]}
    }]));
    let mut monitor = Monitor::alongside_herdr();
    monitor.device = Some("lab".into());
    monitor.publish(silent);
    let fleet = Fleet::of([&monitor]);
    let agent = &fleet.devices[0].agents[0];
    assert_eq!(agent.state, State::Unknown);
    assert!(!agent.reported);
    assert_eq!(agent.updated_at, None);
    assert_eq!(state_word(agent.state, agent.reported), "no report");
}

#[test]
fn a_lost_connection_stales_the_device_and_keeps_its_rows() {
    let mut monitor = device("lab", blocked());
    monitor.fail(Failure::Unreachable);
    let fleet = Fleet::of([&monitor]);
    let [device] = fleet.devices.as_slice() else {
        panic!("expected one device");
    };
    assert_eq!(device.state, Health::Stale);
    assert_eq!(connection_word(device.state), "stale");
    assert_eq!(device.agents.len(), 1);
}

#[test]
fn a_search_keeps_matching_agents_and_the_devices_that_hold_them() {
    let fleet = |filter: Filter| {
        let mut fleet = Fleet::of([&device("a@lab", blocked()), &device("b@office", blocked())]);
        fleet.retain(&filter);
        fleet
    };
    let query = |query: &str| Filter {
        query: Some(query.into()),
        ..Filter::default()
    };
    // No search keeps everything.
    assert_eq!(fleet(Filter::default()).devices.len(), 2);
    // A host matches by target, with every agent it has.
    let by_host = fleet(query("b@OFFICE"));
    assert_eq!(by_host.devices.len(), 1);
    assert_eq!(by_host.devices[0].agents.len(), 1);
    // A child's reason reaches the device that holds it.
    let by_reason = fleet(query("approval"));
    assert_eq!(by_reason.devices.len(), 2);
    // A state word matches as the row shows it.
    assert_eq!(fleet(query("blocked")).devices.len(), 2);
    assert!(fleet(query("nothing here")).devices.is_empty());
    // A state filter narrows the agents, and a device left with none goes.
    let working = working();
    let mut mixed = Fleet::of([&device("a@lab", blocked()), &working]);
    mixed.retain(&Filter {
        state: Some(StateFilter::Working),
        ..Filter::default()
    });
    assert_eq!(mixed.devices.len(), 1);
    assert_eq!(mixed.devices[0].target.as_deref(), Some("b@office"));
    // A named device keeps its own even when the query names no agent.
    let mut named = Fleet::of([&device("a@lab", blocked()), &working]);
    named.retain(&Filter {
        query: Some("a@lab".into()),
        state: Some(StateFilter::Blocked),
        ..Filter::default()
    });
    assert_eq!(named.devices.len(), 1);
    assert_eq!(named.devices[0].target.as_deref(), Some("a@lab"));
    // The target filter names one device exactly.
    let mut targeted = Fleet::of([&device("a@lab", blocked()), &working]);
    targeted.retain(&Filter {
        target: Some("b@office".into()),
        ..Filter::default()
    });
    assert_eq!(targeted.devices.len(), 1);
    assert_eq!(targeted.devices[0].target.as_deref(), Some("b@office"));
    targeted.retain(&Filter {
        target: Some("missing".into()),
        ..Filter::default()
    });
    assert!(targeted.devices.is_empty());
}

/// A device whose one terminal is working, with a program name.
fn working() -> Monitor {
    device(
        "b@office",
        json!([{
            "block_id":"a","label":"build","creator_name":"com.superlogical.terminal",
            "window_id":"w","layer_id":"l",
            "status":{"records":[
                {"id":"build","effective_app":"pi","state":"working",
                 "updated_at":"2026-12-13T15:44:32Z"}
            ]}
        }]),
    )
}

#[test]
fn a_state_filter_names_the_word_the_row_shows() {
    let mut silent = device(
        "lab",
        json!([{
            "block_id":"a","label":"shell","creator_name":"com.superlogical.terminal",
            "status":{"records":[]}
        }]),
    );
    let fleet = Fleet::of([&silent]);
    let agent = &fleet.devices[0].agents[0];
    assert!(StateFilter::NoReport.matches(agent));
    assert!(!StateFilter::Unknown.matches(agent));
    assert_eq!(StateFilter::parse("no-report"), Some(StateFilter::NoReport));
    assert_eq!(StateFilter::parse("unknown"), Some(StateFilter::Unknown));
    assert_eq!(StateFilter::parse("bogus"), None);
    assert_eq!(
        StateFilter::parse(StateFilter::Done.word()),
        Some(StateFilter::Done)
    );
    // A reported unknown is the `unknown` filter, not `no-report`.
    silent.publish(roster(json!([{
        "block_id":"a","label":"shell","creator_name":"com.superlogical.terminal",
        "status":{"records":[{"id":"","state":"future","updated_at":"2026-12-13T00:00:00Z"}]}
    }])));
    let reported = Fleet::of([&silent]);
    let agent = &reported.devices[0].agents[0];
    assert_eq!(agent.state, State::Unknown);
    assert!(agent.reported);
    assert!(StateFilter::Unknown.matches(agent));
    assert!(!StateFilter::NoReport.matches(agent));
}

#[test]
fn process_owner_progress_and_unknown_fields_stay_beside_the_agent_state() {
    let monitor = device(
        "lab",
        json!([{
            "block_id":"a","label":"build","creator_name":"com.superlogical.terminal",
            "window_id":"w","layer_id":"l",
            "status":{"records":[{
                "id":"build","state":"working","app":"node","effective_app":"pi",
                "owner":{"name":"node","pid":4242},"progress":40,
                "title":"running tests","future":{"kept":1},
                "updated_at":"2026-12-13T15:44:32Z"
            }]}
        }]),
    );
    let mut fleet = Fleet::of([&monitor]);
    let report = &fleet.devices[0].agents[0].reports[0];
    assert_eq!(report.state, State::Working);
    assert_eq!(report.app.as_deref(), Some("node"));
    assert_eq!(
        report
            .owner
            .as_ref()
            .map(|owner| (owner.name.as_str(), owner.pid)),
        Some(("node", 4242))
    );
    assert_eq!(report.progress, Some(40));
    assert_eq!(report.unknown.0.get("future"), Some(&json!({"kept":1})));
    // The agent state is its own report: a process owner never changes it.
    assert_eq!(fleet.devices[0].agents[0].state, State::Working);
    assert_eq!(fleet.devices[0].state, Health::Live);
    // Losing the connection changes the connection alone.
    let mut lost = monitor;
    lost.fail(Failure::Unreachable);
    fleet = Fleet::of([&lost]);
    assert_eq!(fleet.devices[0].state, Health::Stale);
    assert_eq!(fleet.devices[0].agents[0].state, State::Working);
    assert_eq!(
        fleet.devices[0].agents[0].reports[0]
            .owner
            .as_ref()
            .map(|owner| owner.pid),
        Some(4242)
    );
    // The process shows in JSON beside the state, as data.
    let json = serde_json::to_value(&fleet).unwrap();
    assert_eq!(
        json["devices"][0]["agents"][0]["reports"][0]["owner"]["name"],
        "node"
    );
    assert_eq!(
        json["devices"][0]["agents"][0]["reports"][0]["progress"],
        40
    );
}

#[test]
fn the_row_says_what_the_agent_is_doing_from_its_most_urgent_report() {
    let monitor = device(
        "lab",
        json!([{
            "block_id":"a","label":"build","creator_name":"com.superlogical.terminal",
            "window_id":"w","layer_id":"l",
            "status":{"records":[
                {"id":"build","state":"idle","title":"idle root",
                 "updated_at":"2026-12-13T15:44:32Z"},
                {"id":"build/approve","kind":"permission","state":"blocked",
                 "title":"rm -rf build","msg":"waiting for approval",
                 "updated_at":"2026-12-13T15:45:32Z"}
            ]}
        }]),
    );
    let fleet = Fleet::of([&monitor]);
    let agent = &fleet.devices[0].agents[0];
    assert_eq!(agent.state, State::Blocked);
    assert_eq!(
        agent.activity().as_deref(),
        Some("rm -rf build · waiting for approval")
    );
    // The reason is part of the activity when it says more than the title.
    let reason = Report {
        title: Some("rm -rf build".into()),
        reason: Some("waiting for approval".into()),
        ..agent.reports[1].clone()
    };
    assert_eq!(
        reason.activity().as_deref(),
        Some("rm -rf build · waiting for approval")
    );
    // A terminal that says nothing has no activity to invent.
    let silent = device(
        "lab",
        json!([{
            "block_id":"a","label":"shell","creator_name":"com.superlogical.terminal",
            "status":{"records":[{"id":"","state":"idle","updated_at":"2026-12-13T00:00:00Z"}]}
        }]),
    );
    let fleet = Fleet::of([&silent]);
    assert_eq!(fleet.devices[0].agents[0].activity(), None);
}

#[test]
fn a_fresh_server_instance_replaces_the_rows_the_last_one_reported() {
    let mut monitor = Monitor::alongside_herdr();
    monitor.device = Some("lab".into());
    monitor.publish(roster_of("i1", blocked()));
    let before = Fleet::of([&monitor]);
    assert_eq!(before.devices[0].agents[0].reports[0].id, "build");
    // The same device answers as a new server instance with different rows.
    monitor.publish(roster_of(
        "i2",
        json!([{
            "block_id":"b","label":"tests","creator_name":"com.superlogical.terminal",
            "window_id":"w","layer_id":"l",
            "status":{"records":[{"id":"tests","state":"done",
                "updated_at":"2026-12-13T16:00:00Z"}]}
        }]),
    ));
    let after = Fleet::of([&monitor]);
    assert_eq!(after.devices[0].agents.len(), 1);
    assert_eq!(after.devices[0].agents[0].block_id, "b");
    assert_eq!(after.devices[0].agents[0].state, State::Done);
    // No row of the old instance carries over.
    assert!(
        after.devices[0]
            .agents
            .iter()
            .all(|agent| agent.block_id != "a" && agent.reports.iter().all(|r| r.id != "build"))
    );
}

#[test]
fn a_word_a_row_shows_is_the_one_the_json_carries() {
    for state in [
        State::Blocked,
        State::Error,
        State::Working,
        State::Done,
        State::Idle,
        State::Unknown,
    ] {
        assert_eq!(
            serde_json::to_value(state).unwrap().as_str(),
            Some(state_word(state, true))
        );
    }
    for state in [
        Health::Connecting,
        Health::Live,
        Health::Stale,
        Health::Denied,
        Health::Error,
    ] {
        assert_eq!(
            serde_json::to_value(state).unwrap().as_str(),
            Some(connection_word(state))
        );
    }
}

#[test]
fn a_report_time_is_read_in_its_own_offset_and_never_invented() {
    let utc = timestamp("2026-12-13T21:45:32Z");
    assert_eq!(utc, timestamp("2026-12-13T15:45:32-06:00"));
    assert_eq!(utc, Some(seconds("2026-12-13T21:45:32Z")));
    assert_eq!(timestamp("now"), None);
    assert_eq!(timestamp(""), None);
}

#[gpui::test]
fn the_answer_carries_every_connected_device(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| {
        device("lab", blocked()).register(cx);
        let reply = report(cx);
        assert_eq!(reply["devices"][0]["target"], "lab");
        assert_eq!(reply["devices"][0]["state"], "live");
        assert_eq!(reply["devices"][0]["agents"][0]["block_id"], "a");
        assert_eq!(
            reply["devices"][0]["agents"][0]["reports"][1]["reason"],
            "waiting for approval"
        );
        // No roster and no terminal contents travel with it.
        assert!(reply.get("roster").is_none());
        assert!(reply["devices"][0]["agents"][0].get("cells").is_none());
    })
}
