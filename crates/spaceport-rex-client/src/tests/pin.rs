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
    assert_eq!(peer.principal.uid, Some(501));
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

#[test]
fn direct_identity_requires_a_tailnet_url_and_a_stable_user() {
    let mut value = roster::sample();
    value["endpoint"] = json!("https://studio.example.ts.net");
    value["principal"] = json!({"kind":"tailscale","transport":"tailscale","user_id":"u123"});
    let decode = |v: &serde_json::Value| crate::control::Pin::decode(v.to_string().as_bytes());
    assert!(decode(&value).is_ok());
    for (key, invalid) in [
        ("/principal/user_id", json!("")),
        ("/principal/transport", json!("tcp")),
        ("/endpoint", json!("https://outside.example")),
        ("/endpoint", json!("https://lab.example.ts.net.evil.test")),
        ("/endpoint", json!("http://studio.example.ts.net")),
        ("/endpoint", json!("https://user@studio.example.ts.net")),
    ] {
        let mut altered = value.clone();
        *altered.pointer_mut(key).unwrap() = invalid;
        assert!(decode(&altered).is_err(), "{key}");
    }
    value["principal"]["tags"] = json!(["tag:ci"]);
    assert!(decode(&value).is_err());
}

#[test]
fn missing_peer_ids_do_not_become_root() {
    for id in ["uid", "gid"] {
        let mut value = roster::sample();
        value["principal"].as_object_mut().unwrap().remove(id);
        assert!(crate::control::Pin::decode(value.to_string().as_bytes()).is_err());
    }
}
