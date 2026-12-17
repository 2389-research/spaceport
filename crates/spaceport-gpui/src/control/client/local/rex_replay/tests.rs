//! One recorded exchange per case, read from a file the way a caller has it.
#![allow(clippy::unwrap_used)]
use super::*;
use crate::cli::control::{ReplayPlan, RexReplayCommand};
use crate::control::client::{exit, status};
use std::path::{Path, PathBuf};

const EPOCH_EMPTY: &str =
    include_str!("../../../../../../spaceport-rex-client/tests/fixtures/replay/epoch-empty.json");
const ONE_SESSION: &str =
    include_str!("../../../../../../spaceport-rex-client/tests/fixtures/replay/one-session.json");

/// One capture on disk, named as a caller would name it.
fn write(dir: &Path, json: &str) -> PathBuf {
    let path = dir.join("capture.json");
    std::fs::write(&path, json).unwrap();
    path
}

/// A committed capture as JSON, changed like a value.
fn edited(capture: &str, change: impl FnOnce(&mut serde_json::Value)) -> String {
    let mut value: serde_json::Value = serde_json::from_str(capture).unwrap();
    change(&mut value);
    serde_json::to_string_pretty(&value).unwrap()
}

/// The index of the one frame whose text holds `needle`.
fn frame(value: &serde_json::Value, needle: &str) -> usize {
    value["frames"]
        .as_array()
        .unwrap()
        .iter()
        .position(|frame| frame["text"].as_str().unwrap().contains(needle))
        .unwrap_or_else(|| panic!("no captured frame holds {needle}"))
}

/// The committed capture as if a person recorded it, still a valid fixture.
fn person() -> String {
    edited(EPOCH_EMPTY, |value| {
        value["target"]["account"] = serde_json::json!("jane");
        value["target"]["endpoint"] = serde_json::json!("unix:///Users/jane/rex.sock");
        let index = frame(value, "\"account\":\"account\"");
        let text = value["frames"][index]["text"].as_str().unwrap().to_owned();
        value["frames"][index]["text"] =
            serde_json::json!(text.replace("\"account\":\"account\"", "\"account\":\"jane\""));
    })
}

/// The committed capture with a credential a caller must not commit.
fn with_credential() -> String {
    edited(EPOCH_EMPTY, |value| {
        let index = frame(value, "\"method\":\"server.status\"");
        value["frames"][index]["text"] = serde_json::json!(
            "{\"type\":\"request\",\"id\":\"1\",\"method\":\"server.status\",\
             \"payload\":{\"password\":\"hunter2\"}}"
        );
    })
}

#[test]
fn inspect_names_what_a_capture_holds_without_replaying_it() {
    let dir = tempfile::tempdir().unwrap();
    let path = write(dir.path(), ONE_SESSION);
    let output = rex_replay(RexReplayCommand::Inspect { path }).unwrap();
    let fixture = Fixture::decode(ONE_SESSION.as_bytes()).unwrap();
    assert_eq!(output.status, 0);
    assert!(
        output
            .text
            .contains("protocol: rex.control.v1 (api 31, unix)"),
        "{}",
        output.text
    );
    assert!(
        output.text.contains("fixture: one-session"),
        "{}",
        output.text
    );
    assert_eq!(output.json["name"], "one-session");
    assert_eq!(output.json["transport"], "unix");
    assert_eq!(
        output.json["frames"].as_u64(),
        Some(fixture.frames.len() as u64)
    );
    assert_eq!(
        output.json["methods"].as_array().unwrap().len(),
        fixture.methods().len()
    );
    assert_eq!(
        output.json["checkpoints"],
        serde_json::json!(fixture.checkpoints())
    );
}

#[test]
fn sanitize_redacts_the_identities_a_capture_records_and_keeps_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = write(dir.path(), &person());
    let output = rex_replay(RexReplayCommand::Sanitize {
        path: path.clone(),
        out: None,
    })
    .unwrap();
    assert_eq!(output.status, 0);
    // Printing the redacted copy is what leaves the caller's capture alone.
    assert_eq!(std::fs::read_to_string(&path).unwrap(), person());
    assert!(!output.text.contains("jane"), "{}", output.text);
    assert!(output.text.contains("/Users/redacted"), "{}", output.text);
    // What it printed is a capture again, and a second pass changes nothing.
    let committed = Fixture::decode(output.text.as_bytes()).unwrap();
    assert_eq!(output.json["name"], "epoch-empty");
    assert!(sanitize(&committed).is_ok());
}

#[test]
fn sanitize_writes_the_capture_only_where_it_is_asked_to() {
    let dir = tempfile::tempdir().unwrap();
    let path = write(dir.path(), EPOCH_EMPTY);
    let out = dir.path().join("committed.json");
    let output = rex_replay(RexReplayCommand::Sanitize {
        path,
        out: Some(out.clone()),
    })
    .unwrap();
    assert_eq!(output.status, 0);
    assert!(output.text.starts_with("Wrote "), "{}", output.text);
    assert_eq!(output.json["path"], out.display().to_string());
    assert!(Fixture::decode(&std::fs::read(&out).unwrap()).is_ok());
}

#[test]
fn a_capture_holding_a_credential_is_refused_and_nothing_is_written() {
    let dir = tempfile::tempdir().unwrap();
    let path = write(dir.path(), &with_credential());
    let out = dir.path().join("committed.json");
    let Err(error) = rex_replay(RexReplayCommand::Sanitize {
        path,
        out: Some(out.clone()),
    }) else {
        panic!("a capture holding a password was sanitized");
    };
    assert!(
        matches!(
            &error,
            crate::Error::Replay(spaceport_rex_client::replay::Error::Private(
                spaceport_rex_client::replay::Private::Field("password")
            ))
        ),
        "{error:?}"
    );
    assert_eq!(status(&error), exit::REFUSED);
    assert!(!out.exists());
}

#[test]
fn replay_of_a_capture_converges_on_the_roster_it_recorded() {
    let dir = tempfile::tempdir().unwrap();
    let path = write(dir.path(), EPOCH_EMPTY);
    let output = rex_replay(RexReplayCommand::Replay {
        path,
        plan: ReplayPlan::Clean,
    })
    .unwrap();
    assert_eq!(output.status, 0);
    assert!(
        output.text.contains("outcome: converged"),
        "{}",
        output.text
    );
    assert_eq!(output.json["converged"], true);
    assert_eq!(output.json["plan"], serde_json::json!({ "kind": "clean" }));
    assert_eq!(output.json["divergence"], serde_json::Value::Null);
    assert_eq!(output.json["fixture"]["name"], "epoch-empty");
}

#[test]
fn a_reordered_reply_ends_the_epoch_and_names_the_plan_it_ran() {
    let dir = tempfile::tempdir().unwrap();
    let path = write(dir.path(), ONE_SESSION);
    let output = rex_replay(RexReplayCommand::Replay {
        path,
        plan: ReplayPlan::At {
            checkpoint: "status-reply".to_owned(),
            fault: Fault::Reorder,
        },
    })
    .unwrap();
    assert_eq!(output.status, exit::REFUSED);
    assert_eq!(output.json["converged"], false);
    assert_eq!(output.json["outcome"], "ended");
    assert_eq!(
        output.json["plan"],
        serde_json::json!({
            "checkpoint": "status-reply",
            "fault": "reorder",
            "kind": "inject",
            "seed": 0,
        })
    );
    assert!(
        output
            .text
            .contains("plan: reorder at status-reply (seed 0)"),
        "{}",
        output.text
    );
    assert!(output.text.contains("outcome: ended:"), "{}", output.text);
    assert!(
        output.json["divergence"]["error"].as_str().is_some(),
        "{}",
        output.json
    );
}

#[test]
fn a_seeded_replay_reports_the_fault_and_checkpoint_it_drew() {
    let dir = tempfile::tempdir().unwrap();
    let path = write(dir.path(), ONE_SESSION);
    let fixture = Fixture::decode(ONE_SESSION.as_bytes()).unwrap();
    let seed = (0..64u64)
        .find(|seed| Plan::seeded(&fixture, *seed).is_ok())
        .unwrap();
    let Plan::Inject {
        checkpoint, fault, ..
    } = Plan::seeded(&fixture, seed).unwrap()
    else {
        panic!("a seed draws one fault");
    };
    let output = rex_replay(RexReplayCommand::Replay {
        path,
        plan: ReplayPlan::Seeded(seed),
    })
    .unwrap();
    assert_eq!(output.json["plan"]["fault"], fault.name());
    assert_eq!(output.json["plan"]["checkpoint"], checkpoint.as_str());
    assert_eq!(output.json["plan"]["seed"], seed);
}

#[test]
fn a_fixture_or_checkpoint_this_capture_cannot_hold_exits_2() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("missing.json");
    let Err(error) = rex_replay(RexReplayCommand::Inspect {
        path: missing.clone(),
    }) else {
        panic!("a missing fixture was inspected");
    };
    assert!(
        matches!(&error, crate::Error::FixtureRead { path, .. } if *path == missing),
        "{error:?}"
    );
    assert!(error.to_string().contains("missing.json"), "{error}");
    assert_eq!(status(&error), exit::USAGE);

    let junk = write(dir.path(), "not a fixture");
    let Err(error) = rex_replay(RexReplayCommand::Inspect { path: junk }) else {
        panic!("an unreadable fixture was inspected");
    };
    assert!(
        matches!(
            &error,
            crate::Error::Replay(spaceport_rex_client::replay::Error::Json(_))
        ),
        "{error:?}"
    );
    assert_eq!(status(&error), exit::USAGE);

    let path = write(dir.path(), ONE_SESSION);
    let Err(error) = rex_replay(RexReplayCommand::Replay {
        path,
        plan: ReplayPlan::At {
            checkpoint: "no-such-checkpoint".to_owned(),
            fault: Fault::Restart,
        },
    }) else {
        panic!("a replay used a checkpoint the capture does not name");
    };
    assert!(
        matches!(
            &error,
            crate::Error::Replay(spaceport_rex_client::replay::Error::Unknown(name))
                if name == "no-such-checkpoint"
        ),
        "{error:?}"
    );
    assert_eq!(status(&error), exit::USAGE);
}
