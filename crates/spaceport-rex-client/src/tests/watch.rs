// ABOUTME: Check the passive watcher across frame boundaries and changing identities.
// ABOUTME: Verify full replacement, cancellation and refusal without reconnecting.
use super::*;
use serde_json::json;
use std::io::{self, BufReader};

#[test]
fn fragmented_reads_publish_only_changes_including_removal() {
    let first = roster::sample();
    let mut cleared = first.clone();
    cleared["sessions"][0]["blocks"][0]["status"]["records"] = json!({});
    let mut empty = cleared.clone();
    empty["sessions"] = json!({});
    let frames = format!("{first}\n{first}\n{cleared}\n{empty}\n");
    let mut seen = Vec::new();
    let result = watch(BufReader::with_capacity(1, frames.as_bytes()), |snapshot| {
        seen.push(
            snapshot
                .sessions
                .first()
                .and_then(|s| s.blocks[0].attention()),
        );
        Ok(())
    });
    assert!(matches!(result, Err(Error::Disconnected)));
    assert_eq!(seen, [Some(State::Blocked), Some(State::Unknown), None]);
}

#[test]
fn refuse_a_changed_source_or_older_view_before_publication() {
    let first = roster::sample();
    for (pointer, replacement) in [
        ("/instance_id", json!("replacement")),
        ("/host_id", json!("replacement")),
        ("/account", json!("other")),
        ("/endpoint", json!("unix:///different.sock")),
        ("/principal/gid", json!(21)),
        ("/principal/uid", json!(502)),
        ("/sessions/0/revision", json!(0)),
    ] {
        let mut next = first.clone();
        *next.pointer_mut(pointer).unwrap() = replacement;
        let frames = format!("{first}\n{next}\n{first}\n");
        let mut count = 0;
        let result = watch(frames.as_bytes(), |_| {
            count += 1;
            Ok(())
        });
        assert_eq!(count, 1, "{pointer}");
        assert!(
            matches!(result, Err(Error::Identity | Error::StaleView)),
            "{pointer}"
        );
    }
}

#[test]
fn truncated_malformed_and_overlong_frames_never_publish() {
    let reject = |_: &Roster| panic!("invalid observation reached consumer");
    assert!(matches!(
        watch(roster::sample().to_string().as_bytes(), reject),
        Err(Error::Truncated)
    ));
    assert!(matches!(
        watch(&b"{\n"[..], reject),
        Err(Error::Malformed(_))
    ));
    let mut bytes = roster::sample().to_string().into_bytes();
    bytes.resize(MAX_ROSTER_BYTES, b' ');
    bytes.push(b'\n');
    let mut count = 0;
    let result = watch(bytes.as_slice(), |_| {
        count += 1;
        Ok(())
    });
    assert!(matches!(result, Err(Error::Disconnected)));
    assert_eq!(count, 1);
    bytes.insert(0, b' ');
    assert!(matches!(
        watch(bytes.as_slice(), reject),
        Err(Error::TooLarge)
    ));
}

#[test]
fn consumer_cancellation_leaves_the_next_frame_unread() {
    let first = roster::sample();
    let frames = format!("{first}\nnext\n");
    let mut input = frames.as_bytes();
    let result = watch(&mut input, |_| {
        Err(io::Error::from(io::ErrorKind::BrokenPipe).into())
    });
    assert!(matches!(result, Err(Error::Stream(_))));
    assert_eq!(input, b"next\n");
}

#[test]
fn a_hidden_session_can_return_but_cannot_rewind() {
    let first = roster::sample();
    let mut empty = first.clone();
    empty["sessions"] = json!([]);
    for (revision, accepted) in [(1, true), (0, false)] {
        let mut restored = first.clone();
        restored["sessions"][0]["revision"] = json!(revision);
        let frames = format!("{first}\n{empty}\n{restored}\n");
        let mut count = 0;
        let result = watch(frames.as_bytes(), |_| {
            count += 1;
            Ok(())
        });
        if accepted {
            assert!(matches!(result, Err(Error::Disconnected)));
            assert_eq!(count, 3);
        } else {
            assert!(matches!(result, Err(Error::StaleView)));
            assert_eq!(count, 2);
        }
    }
}

#[test]
fn stop_instead_of_forgetting_revisions_when_the_history_is_full() {
    let mut frame = roster::sample();
    let mut frames = String::new();
    for suffix in ["a", "b", "c"] {
        frame["sessions"][0]["session_id"] =
            json!(format!("{}{suffix}", "x".repeat(MAX_ROSTER_BYTES / 2 - 1)));
        frames.push_str(&format!("{frame}\n"));
    }
    let mut count = 0;
    let result = watch(frames.as_bytes(), |_| {
        count += 1;
        Ok(())
    });
    assert_eq!(count, 2);
    assert!(matches!(result, Err(Error::HistoryFull)));
}
