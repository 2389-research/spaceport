// ABOUTME: Every refused capture has a committed fixture and a named refusal.
// ABOUTME: Assert the refusal by variant, never by the wording of the error.

use super::*;

/// One committed capture the harness must refuse: its file name and its bytes.
fn refused(name: &str) -> Error {
    const REFUSED: [(&str, &str); 7] = [
        (
            "refused-credential-field",
            include_str!("../../../tests/fixtures/replay/refused/refused-credential-field.json"),
        ),
        (
            "refused-token-prefix",
            include_str!("../../../tests/fixtures/replay/refused/refused-token-prefix.json"),
        ),
        (
            "refused-key-material",
            include_str!("../../../tests/fixtures/replay/refused/refused-key-material.json"),
        ),
        (
            "refused-unknown-format",
            include_str!("../../../tests/fixtures/replay/refused/refused-unknown-format.json"),
        ),
        (
            "refused-wrong-protocol",
            include_str!("../../../tests/fixtures/replay/refused/refused-wrong-protocol.json"),
        ),
        (
            "refused-wrong-api-revision",
            include_str!("../../../tests/fixtures/replay/refused/refused-wrong-api-revision.json"),
        ),
        (
            "refused-transport-mismatch",
            include_str!("../../../tests/fixtures/replay/refused/refused-transport-mismatch.json"),
        ),
    ];
    let json = REFUSED
        .iter()
        .find(|(case, _)| *case == name)
        .unwrap_or_else(|| panic!("no committed refusal is named {name}"))
        .1;
    // A capture the reader refuses fails here; one that only the sanitizer
    // refuses decodes first and is refused by sanitize.
    match Fixture::decode(json.as_bytes()) {
        Ok(fixture) => sanitize(&fixture)
            .err()
            .unwrap_or_else(|| panic!("{name}: a committed refusal was accepted by sanitize")),
        Err(error) => error,
    }
}

#[::std::prelude::v1::test]
fn a_credential_field_a_token_and_key_material_are_refused_by_kind() {
    assert!(matches!(
        refused("refused-credential-field"),
        Error::Private(Private::Field("authorization"))
    ));
    assert!(matches!(
        refused("refused-token-prefix"),
        Error::Private(Private::Token("sk-"))
    ));
    assert!(matches!(
        refused("refused-key-material"),
        Error::Private(Private::Key)
    ));
}

#[::std::prelude::v1::test]
fn a_capture_of_another_version_protocol_revision_or_transport_is_refused_by_kind() {
    assert!(matches!(
        refused("refused-unknown-format"),
        Error::Format(2)
    ));
    assert!(matches!(
        refused("refused-wrong-protocol"),
        Error::Protocol(protocol) if protocol == "rex.control.v2"
    ));
    assert!(matches!(
        refused("refused-wrong-api-revision"),
        Error::Target
    ));
    assert!(matches!(
        refused("refused-transport-mismatch"),
        Error::Transport(Transport::Unix)
    ));
}

#[::std::prelude::v1::test]
fn no_committed_refusal_ever_yields_a_replayable_capture() {
    for name in [
        "refused-credential-field",
        "refused-token-prefix",
        "refused-key-material",
        "refused-unknown-format",
        "refused-wrong-protocol",
        "refused-wrong-api-revision",
        "refused-transport-mismatch",
    ] {
        let _ = refused(name);
        // And the refusal never leaks the recorded secret into the report.
        let text = refused(name).to_string();
        for secret in ["abc123", "sk-live-9f2a", "MIIB"] {
            assert!(!text.contains(secret), "{name}: {text}");
        }
    }
}
