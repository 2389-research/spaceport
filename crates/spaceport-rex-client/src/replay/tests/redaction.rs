// ABOUTME: Refuse a capture that carries a secret, and redact the identities it carries.
// ABOUTME: Redaction is idempotent, so a committed capture stays replayable.

use super::*;
use crate::replay::fixture::{Direction, Frame};
use serde_json::json;

const WELCOME: &str = r#"{"type":"welcome","protocol":"rex.control.v1","api_revision":31,"limits":{"max_message_bytes":65536},"recorded_by":"harper"}"#;

/// A capture recorded on one person's machine, with a name in every field that holds one.
fn personal() -> crate::Result<Fixture> {
    let capture = json!({
        "api_revision": 31,
        "expected": {"sessions": []},
        "format": 1,
        "frames": [
            {"after_ms": 0, "at": "hello", "direction": "out", "text": "{\"type\":\"hello\"}"},
            {"after_ms": 0, "at": "welcome", "direction": "in", "text": WELCOME},
        ],
        "name": "personal",
        "protocol": "rex.control.v1",
        "target": {
            "account": "harper",
            "api_revision": 31,
            "endpoint": "unix:///Users/harper/rex/server.sock",
            "host_id": "harper-mbp",
            "instance_id": "instance",
            "principal": {"gid": 501, "kind": "peer", "transport": "unix", "uid": 501},
            "rex_version": "1.0.1",
        },
        "transport": "unix",
    });
    Ok(Fixture::decode(&serde_json::to_vec(&capture)?)?)
}

/// The same capture with one more server frame carrying `field`.
fn carrying(field: &str, value: &str) -> crate::Result<Fixture> {
    let mut fixture = personal()?;
    fixture.frames.push(Frame {
        after_ms: Some(0),
        at: None,
        direction: Direction::In,
        text: json!({"seq": 1, "type": "event", "payload": {(field): value}}).to_string(),
    });
    Ok(fixture)
}

#[::std::prelude::v1::test]
fn a_capture_carrying_a_credential_is_refused() -> crate::Result<()> {
    let field = carrying("authorization", "Bearer abc123")?;
    assert!(matches!(
        sanitize::check(&field),
        Err(Error::Private(Private::Field("authorization")))
    ));
    let token = carrying("note", "sk-live-9f2a")?;
    assert!(matches!(
        sanitize::check(&token),
        Err(Error::Private(Private::Token("sk-")))
    ));
    let key = carrying("note", "-----BEGIN PRIVATE KEY-----")?;
    assert!(matches!(
        sanitize::check(&key),
        Err(Error::Private(Private::Key))
    ));
    // A nested value is scanned as carefully as a top-level one.
    let mut nested = carrying("note", "nothing to see")?;
    if let Some(frame) = nested.frames.last_mut() {
        frame.text = json!({"type": "event", "payload": {"items": [{"token": "x"}]}}).to_string();
    }
    assert!(matches!(
        sanitize::check(&nested),
        Err(Error::Private(Private::Field("token")))
    ));
    Ok(())
}

#[::std::prelude::v1::test]
fn a_replay_refuses_a_capture_that_must_not_be_committed() -> crate::Result<()> {
    let credential = carrying("cookie", "session=abc")?;
    assert!(matches!(
        replay(&credential, &Plan::Clean),
        Err(Error::Private(Private::Field("cookie")))
    ));
    // The harness itself reads the same capture without a credential, so the
    // refusal is about the secret alone.
    assert_eq!(replay(&personal()?, &Plan::Clean)?.handshakes, 1);
    Ok(())
}

#[::std::prelude::v1::test]
fn sanitizing_redacts_the_identities_the_capture_carries() -> crate::Result<()> {
    let sanitized = sanitize(&personal()?)?;
    assert_eq!(sanitized.target.account, "account");
    assert_eq!(sanitized.target.host_id, "host");
    assert_eq!(sanitized.target.instance_id, "instance");
    assert_eq!(
        sanitized.target.endpoint,
        "unix:///Users/redacted/rex/server.sock"
    );
    assert_eq!(sanitized.target.principal.uid, Some(1000));
    assert_eq!(sanitized.target.principal.gid, Some(1000));
    // The recorded frames are redacted too, not only the target.
    assert!(
        sanitized.frames[1]
            .text
            .contains("\"recorded_by\":\"account\""),
        "{}",
        sanitized.frames[1].text
    );
    assert!(
        sanitized
            .frames
            .iter()
            .all(|frame| !frame.text.contains("harper"))
    );
    assert_eq!(sanitized.name, "personal");
    Ok(())
}

#[::std::prelude::v1::test]
fn sanitizing_twice_changes_nothing() -> crate::Result<()> {
    let once = sanitize(&personal()?)?;
    let twice = sanitize(&once)?;
    assert_eq!(once.encode()?, twice.encode()?);
    assert!(sanitize::check(&twice).is_ok());
    Ok(())
}

#[::std::prelude::v1::test]
fn a_committed_capture_survives_sanitizing_unchanged() -> crate::Result<()> {
    for fixture in corpus() {
        let sanitized = sanitize(&fixture)?;
        assert_eq!(sanitized.encode()?, fixture.encode()?, "{}", fixture.name);
    }
    Ok(())
}
