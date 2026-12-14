// ABOUTME: Replay recorded Rex terminal changes from the first synthetic report.
// ABOUTME: Check replacement, exact routing and bounded failure against the server's final read.
use super::*;
use serde_json::{Value, json};
use std::io::{self, BufReader};

fn capture() -> Value {
    serde_json::from_str(include_str!(
        "../../../../docs/spaceport/evidence/rex-revision-31.json"
    ))
    .unwrap()
}

fn stream(events: &[Value]) -> String {
    events.iter().map(|event| format!("{event}\n")).collect()
}

fn removal(fixture: &Value) -> Value {
    fixture["events"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["payload"]["event"]["payload"]["name"] == "program_status_removed")
        .unwrap()
        .clone()
}

fn replay(events: &[Value], publish: impl FnMut(&Status) -> Result<()>) -> Result<()> {
    let frames = stream(events);
    trace_status(
        BufReader::with_capacity(3, frames.as_bytes()),
        "session:fixture",
        "block:fixture",
        publish,
    )
}

#[test]
fn capture_matches_the_independent_status_read_after_prompt() {
    let fixture = capture();
    let events = fixture["events"].as_array().unwrap();
    let mut seen = Vec::new();
    let mut last = None;
    replay(events, |status| {
        assert!(status.records.windows(2).all(|w| w[0].id < w[1].id));
        seen.push(status.attention());
        last = Some(serde_json::to_value(status).unwrap());
        Ok(())
    })
    .unwrap();
    assert_eq!(
        seen,
        [
            State::Idle,
            State::Blocked,
            State::Done,
            State::Working,
            State::Error,
            State::Blocked,
            State::Error,
            State::Done
        ]
    );
    let expected: Status = serde_json::from_value(fixture["after"].clone()).unwrap();
    assert_eq!(last.unwrap(), serde_json::to_value(expected).unwrap());
}

#[test]
fn duplicate_changes_and_removals_do_not_republish() {
    let fixture = capture();
    let mut event = fixture["events"][1].clone();
    let mut removal = removal(&fixture);
    let payload = &mut event["payload"]["event"]["payload"]["payload"];
    payload["record"]["state"] = json!("error");
    payload["record"]["future"] = json!(true);
    removal["payload"]["event"]["payload"]["payload"]["ids"] = json!(["build/test"]);
    let mut states = Vec::new();
    replay(
        &[event.clone(), event, removal.clone(), removal],
        |status| {
            states.push(status.attention());
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(states, [State::Error, State::Unknown]);
}

#[test]
fn ambiguous_events_never_reach_the_consumer() {
    let fixture = capture();
    for (path, bad) in [
        ("/type", "other"),
        ("/payload/session_id", "session:other"),
        ("/payload/event/type", "other"),
        ("/payload/event/payload/block_id", "block:other"),
        ("/payload/event/payload/creator_name", "plugin"),
        ("/payload/event/payload/name", "program_status_other"),
        ("/payload/event/payload/payload/id", "wrong"),
        ("/payload/event/payload/payload/record/updated_at", ""),
    ] {
        let mut event = fixture["events"][1].clone();
        *event.pointer_mut(path).unwrap() = json!(bad);
        assert!(
            replay(&[event], |_| panic!("published {path}")).is_err(),
            "{path}"
        );
    }
    let mut removal = removal(&fixture);
    removal["payload"]["event"]["payload"]["payload"]["ids"] = json!(["next", "bad//child"]);
    assert!(matches!(
        replay(&[removal], |_| panic!()),
        Err(Error::Status)
    ));
}

#[test]
fn a_full_terminal_accepts_replacements_and_refuses_an_extra_record() {
    let mut event = capture()["events"][1].clone();
    let mut frames = Vec::new();
    for (index, id) in (0..256).chain([0, 256]).enumerate() {
        let change = &mut event["payload"]["event"]["payload"]["payload"];
        change["id"] = json!(id.to_string());
        change["record"]["id"] = json!(id.to_string());
        if index == 256 {
            change["record"]["state"] = json!("done");
        }
        frames.push(event.clone());
    }
    let mut seen = 0;
    let result = replay(&frames, |_| {
        seen += 1;
        Ok(())
    });
    assert_eq!(seen, 257);
    assert!(matches!(result, Err(Error::Status)));
}

#[test]
fn event_limit_excludes_the_delimiter() {
    let mut frame = capture()["events"][0].to_string().into_bytes();
    frame.resize(64 * 1024, b' ');
    frame.push(b'\n');
    let mut seen = 0;
    trace_status(frame.as_slice(), "session:fixture", "block:fixture", |_| {
        seen += 1;
        Ok(())
    })
    .unwrap();
    assert_eq!(seen, 1);
    frame.insert(0, b' ');
    assert!(matches!(
        trace_status(
            frame.as_slice(),
            "session:fixture",
            "block:fixture",
            |_| panic!()
        ),
        Err(Error::TooLarge)
    ));
}

#[test]
fn interrupted_or_truncated_trace_never_continues() {
    let event = capture()["events"][1].to_string();
    let bytes = format!("{event}\n{event}");
    let mut reader = bytes.as_bytes();
    let result = trace_status(&mut reader, "session:fixture", "block:fixture", |_| {
        Err(io::Error::from(io::ErrorKind::BrokenPipe).into())
    });
    assert!(matches!(result, Err(Error::Stream(_))));
    assert_eq!(reader, event.as_bytes());
    assert!(matches!(
        trace_status(reader, "session:fixture", "block:fixture", |_| panic!()),
        Err(Error::Truncated)
    ));
}

#[test]
fn positional_arrays_cannot_fabricate_a_permission_request() {
    let event = &capture()["events"][1];
    let payload = &event["payload"];
    let block = &payload["event"];
    let report = &block["payload"]["payload"];
    let mut published = 0;
    replay(std::slice::from_ref(event), |_| {
        published += 1;
        Ok(())
    })
    .unwrap();
    assert_eq!(published, 1);
    for (path, array) in [
        ("", json!([event["type"], payload])),
        ("/payload", json!([payload["session_id"], block])),
        ("/payload/event", json!([block["type"], block["payload"]])),
        (
            "/payload/event/payload/payload",
            json!([report["id"], report["record"]]),
        ),
        (
            "/payload/event/payload/payload/record",
            json!([
                null,
                "build/test",
                "permission",
                "blocked",
                "2030-01-01T00:00:00Z"
            ]),
        ),
    ] {
        let mut bad = event.clone();
        *bad.pointer_mut(path).unwrap() = array;
        assert!(
            matches!(
                replay(&[bad], |_| panic!("published array at {path}")),
                Err(Error::Malformed(_))
            ),
            "{path}"
        );
    }
}
