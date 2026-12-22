// ABOUTME: Prove the shipped binary never redacts, inspects or replays a refused capture.
// ABOUTME: A credential-bearing fixture stays byte-for-byte unchanged on disk.
use super::*;

/// The committed refused captures from the rex client's replay corpus.
const REFUSED: [(&str, &str); 7] = [
    (
        "refused-credential-field",
        include_str!(
            "../../../spaceport-rex-client/tests/fixtures/replay/refused/refused-credential-field.json"
        ),
    ),
    (
        "refused-token-prefix",
        include_str!(
            "../../../spaceport-rex-client/tests/fixtures/replay/refused/refused-token-prefix.json"
        ),
    ),
    (
        "refused-key-material",
        include_str!(
            "../../../spaceport-rex-client/tests/fixtures/replay/refused/refused-key-material.json"
        ),
    ),
    (
        "refused-unknown-format",
        include_str!(
            "../../../spaceport-rex-client/tests/fixtures/replay/refused/refused-unknown-format.json"
        ),
    ),
    (
        "refused-wrong-protocol",
        include_str!(
            "../../../spaceport-rex-client/tests/fixtures/replay/refused/refused-wrong-protocol.json"
        ),
    ),
    (
        "refused-wrong-api-revision",
        include_str!(
            "../../../spaceport-rex-client/tests/fixtures/replay/refused/refused-wrong-api-revision.json"
        ),
    ),
    (
        "refused-transport-mismatch",
        include_str!(
            "../../../spaceport-rex-client/tests/fixtures/replay/refused/refused-transport-mismatch.json"
        ),
    ),
];

#[test]
fn a_refused_capture_is_neither_sanitized_nor_rewritten_by_the_binary() {
    let state = tempfile::Builder::new()
        .prefix("spcli-refused")
        .tempdir()
        .unwrap();
    for (name, json) in REFUSED {
        let path = state.path().join(format!("{name}.json"));
        std::fs::write(&path, json).unwrap();
        let path = path.to_str().unwrap();
        for verb in ["sanitize", "inspect", "replay"] {
            let output = cli_in(&["rex", verb, path], Some(state.path()));
            assert_eq!(output.status.code(), Some(2), "{verb} {name}: {output:?}");
            assert!(
                String::from_utf8_lossy(&output.stderr).contains("Unknown rex command"),
                "{verb} {name}: {output:?}"
            );
            assert_eq!(
                std::fs::read_to_string(path).unwrap(),
                json,
                "{verb} {name} rewrote the refused capture"
            );
        }
    }
}
