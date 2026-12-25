// ABOUTME: Pin the creation faults on paired streams: a dropped reply, a cut answer, a lost write.
// ABOUTME: Assert at most one session.create is ever written and reconcile only reads the roster.
use super::*;
use std::os::unix::net::UnixStream;
use std::thread::JoinHandle;

/// The saved identity a creation is verified against; the fake server answers
/// as the same account, host and instance.
fn pin() -> Vec<u8> {
    json!({
        "account": "account",
        "api_revision": 31,
        "endpoint": "unix:///run/user/1000/rex/server.sock",
        "host_id": "host",
        "instance_id": "instance",
        "principal": {"gid": 1000, "kind": "peer", "transport": "unix", "uid": 1000},
        "rex_version": "1.0.1"
    })
    .to_string()
    .into_bytes()
}

/// How the fake server settles the one `session.create` request it may be sent.
#[derive(Clone, Copy, Debug)]
enum Answer {
    /// Answer with one workspace and its terminal.
    Created,
    /// Answer with the server's refusal of the request.
    Refused,
    /// Read the request and close the stream without answering it.
    Lost,
    /// Answer with only the first half of the reply, then close the stream.
    Truncated,
    /// Read the request, then close the stream as a policy refusal.
    Dropped,
}

/// What the fake server does besides the handshake and identity exchange.
#[derive(Clone, Copy, Debug)]
enum Behavior {
    /// Settle the one `session.create` request with `answer`.
    Create(Answer),
    /// Serve one empty roster read, the reconcile step a lost reply needs.
    Roster,
}

/// What the fake server read from the client.
#[derive(Default)]
struct Served {
    /// `session.create` requests the server received, whether or not it
    /// answered them.
    creates: usize,
    /// The retry key each `session.create` payload carried.
    keys: Vec<Value>,
    /// Every request method the client wrote, in order.
    methods: Vec<String>,
}

/// The reply payload that confirms one workspace with one terminal.
fn created_payload() -> Value {
    json!({"session_id": "s9", "initial_windows": [{"block_ids": ["b9"]}]})
}

/// The hello answer every connection receives.
fn welcome() -> Value {
    json!({
        "type": "welcome",
        "protocol": "rex.control.v1",
        "api_revision": 31,
        "limits": {"max_message_bytes": 4194304}
    })
}

/// The answer to one identity request, so the client verifies the saved pin.
fn identity(method: &str) -> Option<Value> {
    match method {
        "server.status" => Some(json!({
            "api_revision": 31,
            "host_id": "host",
            "instance_id": "instance",
            "listeners": [{
                "admission": "peer_credentials",
                "endpoint": "unix:///run/user/1000/rex/server.sock",
                "primary": true,
                "transport": "unix"
            }],
            "tailscale": null
        })),
        "server.version" => Some(json!({"api_revision": 31, "rex_version": "1.0.1"})),
        "server.whoami" => Some(json!({
            "account": "account",
            "principal": {"gid": 1000, "kind": "peer", "transport": "unix", "uid": 1000}
        })),
        _ => None,
    }
}

/// Answer one request frame, or stop when the client closes or the behavior
/// has no answer for this method.
fn answer(
    peer: &mut WebSocket<UnixStream>,
    method: &str,
    id: &str,
    request: &Value,
    behavior: Behavior,
    served: &mut Served,
) -> Result<bool> {
    if let Some(payload) = identity(method) {
        let reply = json!({"type": "response", "id": id, "seq": 0, "payload": payload});
        send(peer, &reply)?;
        return Ok(true);
    }
    let payload = if method == "session.create" {
        served.creates += 1;
        if let Some(key) = request.get("idempotency_key") {
            served.keys.push(key.clone());
        }
        let Behavior::Create(answer) = behavior else {
            // A reconcile read has no business writing a creation.
            return Ok(false);
        };
        match answer {
            Answer::Lost => return Ok(false),
            Answer::Dropped => {
                let frame = tungstenite::protocol::CloseFrame {
                    code: tungstenite::protocol::frame::coding::CloseCode::Policy,
                    reason: Default::default(),
                };
                peer.close(Some(frame)).map_err(Error::from)?;
                return Ok(false);
            }
            Answer::Refused => {
                let reply = json!({
                    "type": "response",
                    "id": id,
                    "seq": 0,
                    "error": {"code": "refused", "status": 403}
                });
                send(peer, &reply)?;
                return Ok(true);
            }
            Answer::Created => created_payload(),
            Answer::Truncated => {
                let reply = json!({
                    "type": "response",
                    "id": id,
                    "seq": 0,
                    "payload": created_payload()
                });
                let text = reply.to_string();
                // Only the first half of the reply reaches the client.
                let cut = &text[..text.len() / 2];
                peer.send(Message::text(cut.to_owned()))
                    .map_err(Error::from)?;
                return Ok(false);
            }
        }
    } else {
        match (behavior, method) {
            (Behavior::Roster, "session.attach_all" | "session.list") => {
                json!({"sessions": []})
            }
            _ => return Ok(false),
        }
    };
    let reply = json!({"type": "response", "id": id, "seq": 0, "payload": payload});
    send(peer, &reply)?;
    Ok(true)
}

fn send(peer: &mut WebSocket<UnixStream>, reply: &Value) -> Result<()> {
    peer.send(Message::text(reply.to_string()))
        .map_err(Error::from)?;
    Ok(())
}

/// A fake Rex server on one paired stream: it answers the handshake and the
/// identity exchange, then `behavior`.
fn serve(stream: UnixStream, behavior: Behavior) -> Result<Served> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(4)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(4)));
    // Echo the subprotocol the client asked for, as a real Rex server does.
    let mut peer = tungstenite::accept_hdr(
        stream,
        |request: &tungstenite::handshake::server::Request,
         mut response: tungstenite::handshake::server::Response| {
            if let Some(protocol) = request.headers().get("Sec-WebSocket-Protocol") {
                response
                    .headers_mut()
                    .insert("Sec-WebSocket-Protocol", protocol.clone());
            }
            Ok(response)
        },
    )
    .map_err(|_| Error::Handshake)?;
    let mut served = Served::default();
    loop {
        let Ok(Message::Text(text)) = peer.read() else {
            break;
        };
        let Ok(request) = serde_json::from_str::<Value>(&text) else {
            break;
        };
        let Some(id) = request["id"].as_str() else {
            let welcome = welcome();
            send(&mut peer, &welcome)?;
            continue;
        };
        let method = request["method"].as_str().unwrap_or_default().to_owned();
        served.methods.push(method.clone());
        if !answer(
            &mut peer,
            &method,
            id,
            &request["payload"],
            behavior,
            &mut served,
        )? {
            break;
        }
    }
    Ok(served)
}

/// Run one creation against a fake server and report what both ends saw.
fn attempt(
    behavior: Behavior,
    cancelled: bool,
) -> Result<(std::result::Result<CreatedSession, crate::Error>, Served)> {
    let (client, server) = UnixStream::pair()?;
    let handle: JoinHandle<Result<Served>> = std::thread::spawn(move || serve(server, behavior));
    let result = create_session(client, &pin(), None, Some("key"), || cancelled);
    let served = handle.join().map_err(|_| Error::Invalid)??;
    Ok((result, served))
}

#[test]
fn a_lost_create_reply_is_unknown_and_never_resent() -> Result<()> {
    let (result, served) = attempt(Behavior::Create(Answer::Lost), false)?;
    assert!(
        matches!(
            result,
            Err(crate::Error::Control(Error::CreationUnknown(_)))
        ),
        "a lost reply was not an unknown outcome"
    );
    assert_eq!(served.creates, 1, "{:?}", served.methods);
    Ok(())
}

#[test]
fn a_refused_create_names_the_refusal_and_stops() -> Result<()> {
    let (result, served) = attempt(Behavior::Create(Answer::Refused), false)?;
    assert!(
        matches!(result, Err(crate::Error::Control(Error::Denied))),
        "a refusal was not the server's answer"
    );
    assert_eq!(served.creates, 1, "{:?}", served.methods);
    Ok(())
}

#[test]
fn a_connection_refused_after_the_create_was_sent_is_an_unknown_outcome() -> Result<()> {
    // Rex closed the connection without answering, so the creation may have run.
    let (result, served) = attempt(Behavior::Create(Answer::Dropped), false)?;
    assert!(
        matches!(
            result,
            Err(crate::Error::Control(Error::CreationUnknown(_)))
        ),
        "a close is not an answer to the request"
    );
    assert_eq!(served.creates, 1, "{:?}", served.methods);
    Ok(())
}

#[test]
fn a_truncated_create_reply_is_an_unknown_outcome() -> Result<()> {
    let (result, served) = attempt(Behavior::Create(Answer::Truncated), false)?;
    assert!(
        matches!(
            result,
            Err(crate::Error::Control(Error::CreationUnknown(_)))
        ),
        "a cut reply was not an unknown outcome"
    );
    assert_eq!(served.creates, 1, "{:?}", served.methods);
    Ok(())
}

#[test]
fn a_cancelled_create_writes_no_session_request() -> Result<()> {
    let (result, served) = attempt(Behavior::Create(Answer::Lost), true)?;
    assert!(
        matches!(result, Err(crate::Error::Control(Error::Cancelled))),
        "a cancelled creation was not refused before sending"
    );
    assert_eq!(
        served.creates, 0,
        "a cancelled request still wrote session.create: {:?}",
        served.methods
    );
    Ok(())
}

#[test]
fn a_create_for_another_identity_writes_nothing() -> Result<()> {
    let (client, server) = UnixStream::pair()?;
    let handle: JoinHandle<Result<Served>> =
        std::thread::spawn(move || serve(server, Behavior::Create(Answer::Lost)));
    // Another server than the saved record was verified against.
    let saved = String::from_utf8(pin()).map_err(|_| Error::Invalid)?;
    let other = saved.replace("\"account\":\"account\"", "\"account\":\"other\"");
    let result = create_session(client, other.as_bytes(), None, Some("key"), || false);
    let served = handle.join().map_err(|_| Error::Invalid)??;
    assert!(
        matches!(result, Err(crate::Error::Identity)),
        "another identity was not refused"
    );
    assert_eq!(served.creates, 0, "{:?}", served.methods);
    Ok(())
}

#[test]
fn a_lost_reply_and_its_reconcile_write_at_most_one_create() -> Result<()> {
    let (result, first) = attempt(Behavior::Create(Answer::Lost), false)?;
    assert!(
        matches!(
            result,
            Err(crate::Error::Control(Error::CreationUnknown(_)))
        ),
        "a lost reply was not an unknown outcome"
    );
    assert_eq!(first.creates, 1, "{:?}", first.methods);
    // The reconcile reads one fresh roster on its own connection, and writes
    // no second creation.
    let (client, server) = UnixStream::pair()?;
    let handle: JoinHandle<Result<Served>> =
        std::thread::spawn(move || serve(server, Behavior::Roster));
    let mut settled = false;
    observe(client, &pin(), |observed| {
        if let Observed::Settled(_) = observed {
            settled = true;
            return Ok(false);
        }
        Ok(true)
    })?;
    let second = handle.join().map_err(|_| Error::Invalid)??;
    assert!(settled, "the reconcile read published no roster");
    assert_eq!(second.creates, 0, "{:?}", second.methods);
    assert_eq!(first.creates + second.creates, 1);
    Ok(())
}

#[test]
fn a_confirmed_create_names_its_workspace_and_terminal_once() -> Result<()> {
    let (result, served) = attempt(Behavior::Create(Answer::Created), false)?;
    let Ok(created) = result else {
        panic!("a confirmed creation was refused")
    };
    assert_eq!(created.session_id, "s9");
    assert_eq!(created.block_id, "b9");
    assert_eq!(served.keys, ["key"]);
    assert_eq!(served.creates, 1, "{:?}", served.methods);
    Ok(())
}

#[test]
fn an_unkeyed_create_omits_the_field() -> Result<()> {
    let (client, server) = UnixStream::pair()?;
    let handle = std::thread::spawn(move || serve(server, Behavior::Create(Answer::Created)));
    let created = create_session(client, &pin(), None, None, || false)?;
    let served = handle.join().map_err(|_| Error::Invalid)??;
    assert_eq!(created.session_id, "s9");
    assert_eq!(served.creates, 1);
    assert!(served.keys.is_empty());
    Ok(())
}
