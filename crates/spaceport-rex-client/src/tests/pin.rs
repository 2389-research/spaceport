// ABOUTME: Check direct Rex identity before using either forwarded control stream.
// ABOUTME: Keep roster and device trust on the same peer and protocol rules.
use super::*;
use serde_json::json;

#[test]
fn require_a_supported_unambiguous_peer() {
    let mut identity = roster::sample();
    identity.as_object_mut().unwrap().remove("sessions");
    let decode =
        |value: &serde_json::Value| crate::control::Pin::decode(value.to_string().as_bytes());
    let peer = decode(&identity).unwrap();
    assert_eq!(peer.principal.uid, 501);
    for (path, invalid) in [
        ("/api_revision", json!(32)),
        ("/rex_version", json!("2")),
        ("/account", json!("")),
        ("/host_id", json!("\n")),
        ("/instance_id", json!(" ")),
        ("/principal/kind", json!("token")),
        ("/principal/transport", json!("tcp")),
        ("/endpoint", json!("unix://relative")),
    ] {
        let mut altered = identity.clone();
        *altered.pointer_mut(path).unwrap() = invalid;
        assert!(decode(&altered).is_err(), "{path}");
    }
    assert!(matches!(
        crate::control::Pin::decode(&vec![0; MAX_ROSTER_BYTES + 1]),
        Err(Error::TooLarge)
    ));
}
