// ABOUTME: Check Rex status, detached blocks and the distinction between stale and absent data.
// ABOUTME: Keep terminal text safe and JSON round-trippable even for hostile labels.
use super::*;
use serde_json::{Value, json};

#[test]
fn rex_text_shows_placement_and_attention_without_interpreting_labels() {
    let report = json!({
        "state":"stale", "observed_at":42,
        "roster":{
            "account":"user", "api_revision":31, "endpoint":"unix:///fixture",
            "host_id":"host", "instance_id":"instance", "rex_version":"1.0.1",
            "principal":{"uid":42,"gid":20,"kind":"peer","transport":"unix"},
            "sessions":[{"session_id":"s1","label":"bu\nild","member_count":0,"revision":2,
                "blocks":[
                    {"block_id":"b1","label":"test\u{1b}\u{9b}\u{202e}",
                     "creator_name":"com.superlogical.terminal",
                     "status":{"records":[{"state":"blocked","updated_at":"now"}]}},
                    {"block_id":"b2","label":"docs","creator_name":"plugin",
                     "window_id":"w2","layer_id":"l2"}
                ]
            }]
        }
    });
    let output = rex::output(report.clone()).unwrap();
    assert_eq!(
        output.text,
        "Rex stale  observed 42\ns1  build\n  b1  detached  blocked  test\n  b2  w2/l2  unsupported  docs"
    );
    let line = json_line(&output.json);
    assert!(!line.contains(crate::notifications::unsafe_char));
    assert_eq!(serde_json::from_str::<Value>(&line).unwrap(), report);
}

#[test]
fn rex_reports_connection_state_without_a_roster() {
    let report = json!({"state":"connecting","observed_at":null,"roster":null});
    let output = rex::output(report.clone()).unwrap();
    assert_eq!(output.text, "Rex connecting");
    assert_eq!(output.json, report);
    assert!(rex::output(json!({"state":"live","roster":"invalid"})).is_err());
}

#[test]
fn rex_device_list_identifies_the_roster_and_other_connections() {
    let report = json!({
        "target": "lab",
        "state":"live", "observed_at":42, "roster":null,
        "devices":[
            {"target":"lab", "state":"live", "sessions":2},
            {"target":"office\u{1b}", "state":"stale", "sessions":1},
            {"target":"studio", "state":"disconnected", "sessions":null}
        ]
    });
    let output = rex::output(report.clone()).unwrap();
    assert_eq!(
        output.text,
        "Rex live  lab  observed 42\nlab  live  2 sessions\noffice  stale  1 session\nstudio  disconnected"
    );
    assert_eq!(output.json, report);
}
