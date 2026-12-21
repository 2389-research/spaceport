// ABOUTME: Exercise the Rex roster boundary with captured vendor replies.
// ABOUTME: Cover ambiguous identities, status precedence and invalid Lua shapes.
use super::*;
use serde_json::{Value, json};

pub(super) fn sample() -> Value {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../../../docs/spaceport/evidence/rex-revision-31.json"
    ))
    .unwrap();
    json!({
        "account":"fixture", "endpoint":"unix:///test/rex.sock", "rex_version":"1.0.1",
        "api_revision": 31, "host_id": "host", "instance_id": "instance",
        "principal": {"kind":"peer", "transport":"unix", "uid":501, "gid":20},
        "sessions":[{"session_id":"session:fixture", "label":"same", "revision":1, "member_count":0,
            "blocks":[
                {"block_id":"block:one", "creator_name":"com.superlogical.terminal",
                 "label":"same", "status":fixture["results"]["com.superlogical.terminal.program_status"]},
                {"block_id":"block:two", "creator_name":"com.superlogical.terminal",
                 "label":"same", "status":fixture["lua_empty"]},
                {"block_id":"block:other", "creator_name":"plugin", "label":"same"}
            ]}]
    })
}

fn decode(value: &Value) -> Result<Roster> {
    Roster::decode(value.to_string().as_bytes())
}

#[test]
fn blocked_child_survives_idle_parent_and_empty_neighbors() {
    let roster = decode(&sample()).unwrap();
    let blocks = &roster.sessions[0].blocks;
    assert_eq!(blocks[0].attention(), Some(State::Blocked));
    let child = &blocks[0].status.as_ref().unwrap().records[1];
    assert_eq!(child.id, "build/test");
    assert_eq!(child.kind.as_deref(), Some("permission"));
    assert_eq!(blocks[1].attention(), Some(State::Unknown));
    assert_eq!(blocks[2].attention(), None);
}

#[test]
fn reports_keep_unknown_and_error_distinct_from_idle_and_approval() {
    let mut value = sample();
    for (states, expected) in [
        (vec!["future"], State::Unknown),
        (vec!["idle", "done"], State::Done),
        (vec!["done", "working"], State::Working),
        (vec!["working", "error"], State::Error),
        (vec!["error", "blocked"], State::Blocked),
    ] {
        value["sessions"][0]["blocks"][0]["status"]["records"] = Value::Array(
            states
                .iter()
                .enumerate()
                .map(|(i, state)| {
                    json!({"state":state, "id":i.to_string(),
                "updated_at":"2026-12-13T00:00:00Z"})
                })
                .collect(),
        );
        assert_eq!(
            decode(&value).unwrap().sessions[0].blocks[0].attention(),
            Some(expected)
        );
    }
}

#[test]
fn unspecified_block_creator_stays_unsupported() {
    let mut input = sample();
    input["sessions"][0]["blocks"][2]
        .as_object_mut()
        .unwrap()
        .remove("creator_name");
    let roster = decode(&input).unwrap();
    assert_eq!(roster.sessions[0].blocks[2].attention(), None);
}

#[test]
fn a_report_keeps_its_reason_and_title() {
    let mut value = sample();
    value["sessions"][0]["blocks"][0]["status"]["records"] = json!([{
        "id":"build/test", "state":"blocked", "kind":"permission",
        "msg":"waiting for approval", "title":"rm -rf build",
        "updated_at":"2026-12-13T15:44:32Z"
    }]);
    let roster = decode(&value).unwrap();
    let status = roster.sessions[0].blocks[0].status.as_ref().unwrap();
    let record = &status.records[0];
    assert_eq!(record.msg.as_deref(), Some("waiting for approval"));
    assert_eq!(record.title.as_deref(), Some("rm -rf build"));
    assert_eq!(record.kind.as_deref(), Some("permission"));
}

#[test]
fn ambiguous_identity_or_status_fails_the_whole_read() {
    // Seed the optional report fields so the pointer patches below can
    // corrupt them.
    let mut base = sample();
    let record = &mut base["sessions"][0]["blocks"][0]["status"]["records"][0];
    record["app"] = json!("pi");
    record["msg"] = json!("waiting");
    record["owner"] = json!({"name":"node","pid":1});
    record["progress"] = json!(1);
    record["title"] = json!("running tests");
    for (field, invalid) in [
        ("/instance_id", json!("")),
        ("/account", json!("")),
        ("/endpoint", json!("ssh://host")),
        ("/endpoint", json!("unix://relative")),
        ("/endpoint", json!("unix:///")),
        ("/endpoint", json!("unix:///bad\nsocket")),
        ("/rex_version", json!("1.0.2-preview.1")),
        ("/principal/gid", Value::Null),
        ("/principal/kind", json!("anonymous")),
        ("/principal/transport", json!("ssh")),
        ("/principal/uid", Value::Null),
        ("/api_revision", json!(32)),
        ("/sessions/0/session_id", json!("\n")),
        ("/sessions/0/blocks/1/block_id", json!("block:one")),
        (
            "/sessions/0/blocks/1/status/records",
            json!({"unexpected":1}),
        ),
        ("/sessions/0/blocks/0/status/records/1/id", json!("")),
        (
            "/sessions/0/blocks/0/status/records/0/state",
            json!({"blocked":null}),
        ),
        ("/sessions/0/blocks/0/status", Value::Null),
        ("/sessions/0/blocks/0/creator_name", json!("plugin")),
        ("/sessions/0/blocks/0/status/records/0/app", json!(7)),
        ("/sessions/0/blocks/0/status/records/0/msg", json!(7)),
        ("/sessions/0/blocks/0/status/records/0/title", json!(7)),
        (
            "/sessions/0/blocks/0/status/records/0/owner",
            json!({"name":"node","pid":"4242"}),
        ),
        (
            "/sessions/0/blocks/0/status/records/0/owner",
            json!({"name":"node","pid":-1}),
        ),
        (
            "/sessions/0/blocks/0/status/records/0/owner",
            json!({"name":7,"pid":4242}),
        ),
        (
            "/sessions/0/blocks/0/status/records/0/progress",
            json!(40.5),
        ),
        (
            "/sessions/0/blocks/0/status/records/0/progress",
            json!("40"),
        ),
        ("/sessions/0/blocks/0/status/records/0/progress", json!(256)),
    ] {
        let mut input = base.clone();
        *input.pointer_mut(field).unwrap() = invalid;
        assert!(decode(&input).is_err(), "{field}");
    }
}

#[test]
fn empty_server_and_size_boundary() {
    let mut empty = sample();
    empty["sessions"] = json!({});
    assert!(decode(&empty).unwrap().sessions.is_empty());
    let mut bytes = empty.to_string().into_bytes();
    bytes.resize(MAX_ROSTER_BYTES, b' ');
    assert!(Roster::decode(&bytes).is_ok());
    bytes.push(b' ');
    assert!(matches!(Roster::decode(&bytes), Err(Error::TooLarge)));
    assert!(Roster::decode(b"{").is_err());
}

#[test]
fn report_ids_follow_the_rex_hierarchy_limits() {
    let mut value = sample();
    for id in [
        "test//a",
        "a/b/c/d/e/f/g/h/i",
        "bad name",
        &"x".repeat(33),
        &vec!["a".repeat(32); 4].join("/"),
    ] {
        value["sessions"][0]["blocks"][0]["status"]["records"][1]["id"] = json!(id);
        assert!(matches!(decode(&value), Err(Error::Status)), "{id}");
    }
    value["sessions"][0]["blocks"][0]["status"]["records"][1]["id"] = json!("a/b/c/d/e/f/g/h+._-");
    assert!(decode(&value).is_ok());
}

#[test]
fn only_lists_accept_arrays_in_a_roster() {
    let data = sample();
    let session = &data["sessions"][0];
    let block = &session["blocks"][0];
    assert!(decode(&data).is_ok());
    for (path, array) in [
        (
            "",
            json!([
                "fixture",
                31,
                "unix:///test/rex.sock",
                "host",
                "instance",
                data["principal"],
                "1.0.1",
                data["sessions"]
            ]),
        ),
        ("/principal", json!([20, "peer", "unix", 501])),
        (
            "/sessions/0",
            json!([session["blocks"], "same", 0, 1, "session:fixture"]),
        ),
        (
            "/sessions/0/blocks/0",
            json!([
                "block:one",
                "com.superlogical.terminal",
                null,
                "same",
                null,
                block["status"],
                null
            ]),
        ),
        (
            "/sessions/0/blocks/0/status",
            json!([block["status"]["records"]]),
        ),
        (
            "/sessions/0/blocks/0/status/records/1",
            json!([
                null,
                "build/test",
                "permission",
                "blocked",
                "2030-01-01T00:00:00Z"
            ]),
        ),
    ] {
        let mut bad = data.clone();
        *bad.pointer_mut(path).unwrap() = array;
        assert!(matches!(decode(&bad), Err(Error::Malformed(_))), "{path}");
    }
}

#[test]
fn reject_half_placed_blocks_and_invalid_block_hosts() {
    let mut value = sample();
    let block = &mut value["sessions"][0]["blocks"][0];
    block["host_id"] = json!("remote");
    block["window_id"] = json!("window");
    block["layer_id"] = json!("layer");
    assert!(decode(&value).is_ok());
    for (field, bad) in [
        ("window_id", Value::Null),
        ("layer_id", Value::Null),
        ("layer_id", json!(" ")),
        ("host_id", json!("bad\nhost")),
    ] {
        let mut broken = value.clone();
        broken["sessions"][0]["blocks"][0][field] = bad;
        assert!(matches!(decode(&broken), Err(Error::Identity)), "{field}");
    }
}

#[test]
fn a_record_keeps_process_owner_progress_and_unknown_fields() {
    let mut value = sample();
    value["sessions"][0]["blocks"][0]["status"]["records"] = json!([{
        "app":"pi", "effective_app":"pi", "id":"build/test", "state":"working",
        "owner":{"name":"node","pid":4242}, "progress":40,
        "title":"running tests", "future":{"n":1}, "note":"future",
        "updated_at":"2026-12-13T15:44:32Z"
    }]);
    let roster = decode(&value).unwrap();
    let record = &roster.sessions[0].blocks[0]
        .status
        .as_ref()
        .unwrap()
        .records[0];
    assert_eq!(record.app.as_deref(), Some("pi"));
    assert_eq!(
        record
            .owner
            .as_ref()
            .map(|owner| (owner.name.as_str(), owner.pid)),
        Some(("node", 4242))
    );
    assert_eq!(record.progress, Some(40));
    assert_eq!(record.unknown.0.get("future"), Some(&json!({"n":1})));
    assert_eq!(record.unknown.0.get("note"), Some(&json!("future")));
    // Unknown fields survive the roster's own serialization too.
    let round = serde_json::to_value(&roster).unwrap();
    assert_eq!(
        round["sessions"][0]["blocks"][0]["status"]["records"][0]["future"],
        json!({"n":1})
    );
}

#[test]
fn unknown_record_fields_are_bounded_and_never_fail_the_read() {
    let mut value = sample();
    let mut record = json!({"state":"idle","updated_at":"2026-12-13T00:00:00Z"});
    for index in 0..12 {
        record[format!("f{index}")] = json!(index);
    }
    // Serialized JSON of a string of `MAX_UNKNOWN_BYTES - 2` bytes is exactly
    // the bound (two quote bytes included): the last size that survives.
    record["edge"] = json!("x".repeat(MAX_UNKNOWN_BYTES - 2));
    record["big"] = json!("x".repeat(MAX_UNKNOWN_BYTES - 1));
    record["bad\nkey"] = json!(1);
    value["sessions"][0]["blocks"][0]["status"]["records"] = json!([record]);
    let roster = decode(&value).unwrap();
    let unknown = &roster.sessions[0].blocks[0]
        .status
        .as_ref()
        .unwrap()
        .records[0]
        .unknown;
    assert_eq!(unknown.0.len(), MAX_UNKNOWN_FIELDS);
    let edge = unknown
        .0
        .get("edge")
        .unwrap_or_else(|| panic!("the exactly-{MAX_UNKNOWN_BYTES}-byte field survives"));
    assert_eq!(serde_json::to_vec(edge).unwrap().len(), MAX_UNKNOWN_BYTES);
    assert!(
        unknown
            .0
            .values()
            .all(|value| serde_json::to_vec(value).unwrap().len() <= MAX_UNKNOWN_BYTES)
    );
    assert!(!unknown.0.contains_key("big"));
    assert!(!unknown.0.contains_key("bad\nkey"));
    assert!(unknown.0.keys().all(|key| key != "f7"));
    assert!(
        unknown
            .0
            .keys()
            .all(|key| key.chars().count() <= MAX_UNKNOWN_KEY_CHARS)
    );
}
