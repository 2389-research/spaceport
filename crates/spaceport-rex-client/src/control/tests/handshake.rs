// ABOUTME: Check which servers the control handshake opens on, and how a refusal reads.
// ABOUTME: Take the agreed revision from the welcome, never from the server's own newest one.
use super::*;
use std::os::unix::net::UnixStream;
use tungstenite::protocol::{CloseFrame, frame::coding::CloseCode};

/// Open one control connection to a server that answers the hello with `reply`.
fn open(reply: Message) -> Result<()> {
    let (client, server) = UnixStream::pair()?;
    for socket in [&client, &server] {
        socket.set_read_timeout(Some(Duration::from_secs(4)))?;
        socket.set_write_timeout(Some(Duration::from_secs(4)))?;
    }
    let peer = std::thread::spawn(move || -> Result<Value> {
        let mut peer = tungstenite::accept_hdr(
            server,
            |_: &tungstenite::handshake::server::Request,
             mut response: tungstenite::handshake::server::Response| {
                response.headers_mut().insert(
                    SEC_WEBSOCKET_PROTOCOL,
                    tungstenite::http::HeaderValue::from_static(PROTOCOL),
                );
                Ok(response)
            },
        )
        .map_err(|_| Error::Handshake)?;
        let hello = peer.read().map_err(Error::from)?.into_data();
        peer.send(reply).map_err(Error::from)?;
        Ok(serde_json::from_slice(&hello)?)
    });
    let opened = Control::open_at(client, "").map(drop);
    let hello = peer.join().map_err(|_| Error::Invalid)??;
    assert_eq!(hello["api_revision"], 31);
    assert_eq!(hello["api_min_revision"], 31);
    opened
}

fn welcome(agreed: u32, server: u32) -> Message {
    Message::text(
        json!({
            "type": "welcome",
            "protocol": PROTOCOL,
            "api_revision": agreed,
            "api_server_revision": server,
            "limits": {"max_message_bytes": 1_048_576}
        })
        .to_string(),
    )
}

fn refusal(reason: &'static str) -> Message {
    Message::Close(Some(CloseFrame {
        code: CloseCode::Policy,
        reason: reason.into(),
    }))
}

#[test]
fn a_newer_server_that_agrees_on_this_revision_opens() {
    for server in [31, 69] {
        assert!(open(welcome(31, server)).is_ok(), "server {server}");
    }
    // An answer other than the one revision asked for is no agreement.
    for agreed in [30, 32] {
        assert!(matches!(
            open(welcome(agreed, 69)),
            Err(crate::Error::Incompatible(revision)) if revision == agreed
        ));
    }
}

#[test]
fn a_server_without_this_revision_is_not_an_access_refusal() {
    // Rex 1.0.1 and 1.1.0-preview.4 both start the reason this way.
    for reason in [
        "no common API revision: server speaks 0 to 30, client needs 31 to 31; update the server",
        "no common API revision: server speaks 40 to 69, client needs 31 to 31; update the client",
    ] {
        assert!(matches!(
            open(refusal(reason)),
            Err(crate::Error::NoSharedRevision)
        ));
    }
    assert!(matches!(
        open(refusal("this device is not approved")),
        Err(crate::Error::Control(Error::Denied))
    ));
}

/// Verify a pin against a server whose newest revision is 69, as
/// 1.1.0-preview.4 reports it, over a connection that agreed on 31.
fn authenticate(pinned: Value) -> Result<Roster> {
    let (mut client, mut peer) = support::paired()?;
    let server = std::thread::spawn(move || {
        while let Ok(message) = peer.read() {
            let Ok(request) = serde_json::from_slice::<Value>(&message.into_data()) else {
                break;
            };
            let payload = match request["method"].as_str() {
                Some("server.status") => json!({
                    "api_revision": 69,
                    "host_id": "host",
                    "instance_id": "instance",
                    "listeners": [{
                        "admission": "peer_credentials",
                        "endpoint": "unix:///run/rex.sock",
                        "primary": true,
                        "transport": "unix"
                    }]
                }),
                Some("server.version") => {
                    json!({"api_revision": 69, "rex_version": "1.1.0-preview.4"})
                }
                _ => json!({"account": "account", "principal": principal()}),
            };
            let reply = json!({"type":"response","id":request["id"],"seq":0,"payload":payload});
            if peer.send(Message::text(reply.to_string())).is_err() {
                break;
            }
        }
    });
    let verified = client.authenticate(pinned.to_string().as_bytes());
    drop(client);
    server.join().map_err(|_| Error::Invalid)?;
    verified
}

fn principal() -> Value {
    json!({"gid": 20, "kind": "peer", "transport": "unix", "uid": 501})
}

#[test]
fn a_newer_server_verifies_against_its_own_pin_only() -> Result<()> {
    let pin = |revision: u32| {
        json!({
            "account": "account",
            "api_revision": revision,
            "endpoint": "unix:///run/rex.sock",
            "host_id": "host",
            "instance_id": "instance",
            "principal": principal(),
            "rex_version": "1.1.0-preview.4"
        })
    };
    let verified = authenticate(pin(69))?;
    assert_eq!(verified.api_revision, 69);
    assert_eq!(verified.rex_version, "1.1.0-preview.4");
    // The pin still names one exact server: its revision is part of it.
    assert!(matches!(authenticate(pin(70)), Err(crate::Error::Identity)));
    Ok(())
}
