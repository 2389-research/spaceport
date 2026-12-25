// ABOUTME: Pin the session.transfer_window faults on paired streams: a lost reply, a cut answer, a refusal.
// ABOUTME: Assert one transfer is ever written, that it names both workspaces and the tab, and that a lost move is never resent.
use super::*;
use std::os::unix::net::UnixStream;
use std::thread::JoinHandle;

/// The saved identity a move is verified against; the fake server answers as
/// the same account, host and instance.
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

/// How the fake server settles the one `session.transfer_window` it may be
/// sent.
#[derive(Clone, Copy, Debug)]
enum Answer {
    /// Answer with the destination's view, as a confirmed move.
    Moved,
    /// Answer with the server's refusal, as a destination that is full.
    Refused,
    /// Answer that the workspace or tab is no longer there, which Rex reports
    /// as `session_not_found`.
    NotFound,
    /// Read the request and close the stream without answering it.
    Lost,
    /// Answer with only the first half of the reply, then close the stream.
    Truncated,
    /// Read the request, then close the stream as a policy refusal.
    Dropped,
}

/// What the fake server read from the client.
#[derive(Default)]
struct Served {
    /// The payload of every `session.transfer_window` the server received.
    moves: Vec<Value>,
    /// Every request method the client wrote, in order.
    methods: Vec<String>,
    /// Whether this connection ever attached, which a move never needs.
    attached: bool,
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

fn send(peer: &mut WebSocket<UnixStream>, reply: &Value) -> Result<()> {
    peer.send(Message::text(reply.to_string()))
        .map_err(Error::from)?;
    Ok(())
}

/// Answer one request frame, or stop when the client closes or the behavior
/// has no answer for this method.
fn answer(
    peer: &mut WebSocket<UnixStream>,
    method: &str,
    id: &str,
    payload: &Value,
    behavior: Answer,
) -> Result<bool> {
    if let Some(payload) = identity(method) {
        let reply = json!({"type": "response", "id": id, "seq": 0, "payload": payload});
        send(peer, &reply)?;
        return Ok(true);
    }
    if method == "session.attach" {
        let reply =
            json!({"type": "response", "id": id, "seq": 0, "payload": {"client_id": "client"}});
        send(peer, &reply)?;
        return Ok(true);
    }
    if method != "session.transfer_window" {
        return Ok(false);
    }
    let view = json!({"session_id": payload["to_session_id"], "revision": 1, "windows": []});
    match behavior {
        Answer::Moved => {
            let reply = json!({"type": "response", "id": id, "seq": 0, "payload": {"view": view}});
            send(peer, &reply)?;
        }
        Answer::Refused => send(
            peer,
            &json!({
                "type": "response",
                "id": id,
                "seq": 0,
                "error": {"code": "refused", "status": 403}
            }),
        )?,
        Answer::NotFound => send(
            peer,
            &json!({
                "type": "response",
                "id": id,
                "seq": 0,
                "error": {"code": "session_not_found", "status": 404}
            }),
        )?,
        Answer::Lost => return Ok(false),
        Answer::Dropped => {
            let frame = tungstenite::protocol::CloseFrame {
                code: tungstenite::protocol::frame::coding::CloseCode::Policy,
                reason: Default::default(),
            };
            peer.close(Some(frame)).map_err(Error::from)?;
            return Ok(false);
        }
        Answer::Truncated => {
            let reply = json!({
                "type": "response",
                "id": id,
                "seq": 0,
                "payload": {"view": view}
            });
            let text = reply.to_string();
            // Only the first half of the reply reaches the client.
            peer.send(Message::text(text[..text.len() / 2].to_owned()))
                .map_err(Error::from)?;
            return Ok(false);
        }
    }
    Ok(true)
}

/// A fake Rex server on one paired stream: it answers the handshake and the
/// identity exchange, then `behavior` for the one transfer.
fn serve(stream: UnixStream, behavior: Answer) -> Result<Served> {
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
        let payload = &request["payload"];
        served.methods.push(method.clone());
        if method == "session.attach" {
            served.attached = true;
        }
        if method == "session.transfer_window" {
            served.moves.push(payload.clone());
        }
        if !answer(&mut peer, &method, id, payload, behavior)? {
            break;
        }
    }
    Ok(served)
}

/// Run one move against a fake server and report what both ends saw.
fn attempt(
    behavior: Answer,
    cancelled: bool,
) -> Result<(std::result::Result<(), crate::Error>, Served)> {
    let (client, server) = UnixStream::pair()?;
    let handle: JoinHandle<Result<Served>> = std::thread::spawn(move || serve(server, behavior));
    let result = transfer_window(
        client,
        &pin(),
        "session:source",
        "window:fixture",
        "session:destination",
        || cancelled,
    );
    let served = handle.join().map_err(|_| Error::Invalid)??;
    Ok((result, served))
}

#[test]
fn a_move_writes_one_transfer_window_and_names_both_workspaces_and_the_tab() -> Result<()> {
    let (result, served) = attempt(Answer::Moved, false)?;
    assert!(result.is_ok(), "a confirmed move was refused: {result:?}");
    assert_eq!(served.moves.len(), 1, "{:?}", served.methods);
    assert_eq!(
        served.moves[0],
        json!({
            "session_id": "session:source",
            "to_session_id": "session:destination",
            "window_id": "window:fixture",
        }),
        "the payload is not the one the probe proved"
    );
    // The probe calls transfer_window on a connection that never attached, so
    // neither does this client.
    assert!(!served.attached, "the move joined a session");
    Ok(())
}

#[test]
fn a_lost_move_reply_is_unknown_and_never_resent() -> Result<()> {
    let (result, served) = attempt(Answer::Lost, false)?;
    assert!(
        matches!(
            result,
            Err(crate::Error::Control(Error::TransferUnknown(_)))
        ),
        "a lost reply was not an unknown outcome: {result:?}"
    );
    assert_eq!(served.moves.len(), 1, "{:?}", served.methods);
    Ok(())
}

#[test]
fn a_connection_closed_after_the_move_was_sent_is_unknown() -> Result<()> {
    let (result, served) = attempt(Answer::Dropped, false)?;
    assert!(
        matches!(
            result,
            Err(crate::Error::Control(Error::TransferUnknown(_)))
        ),
        "a close is not an answer to the move: {result:?}"
    );
    assert_eq!(served.moves.len(), 1, "{:?}", served.methods);
    Ok(())
}

#[test]
fn a_truncated_move_reply_is_unknown() -> Result<()> {
    let (result, served) = attempt(Answer::Truncated, false)?;
    assert!(
        matches!(
            result,
            Err(crate::Error::Control(Error::TransferUnknown(_)))
        ),
        "a cut reply was not an unknown outcome: {result:?}"
    );
    assert_eq!(served.moves.len(), 1, "{:?}", served.methods);
    Ok(())
}

#[test]
fn a_refused_move_names_the_refusal_and_moves_nothing() -> Result<()> {
    let (result, served) = attempt(Answer::Refused, false)?;
    assert!(
        matches!(result, Err(crate::Error::Control(Error::Denied))),
        "a refusal was not the server's answer: {result:?}"
    );
    assert_eq!(served.moves.len(), 1, "{:?}", served.methods);
    Ok(())
}

#[test]
fn a_workspace_or_tab_the_server_no_longer_has_is_settled_by_a_roster_read() -> Result<()> {
    let (result, served) = attempt(Answer::NotFound, false)?;
    assert!(
        matches!(
            result,
            Err(crate::Error::Control(Error::TransferUnknown(_)))
        ),
        "a gone target was not left for the roster to settle: {result:?}"
    );
    assert_eq!(served.moves.len(), 1, "{:?}", served.methods);
    Ok(())
}

#[test]
fn a_cancelled_move_writes_no_transfer() -> Result<()> {
    let (result, served) = attempt(Answer::Moved, true)?;
    assert!(
        matches!(result, Err(crate::Error::Control(Error::Cancelled))),
        "a cancelled move was not refused before sending: {result:?}"
    );
    assert!(
        served.moves.is_empty(),
        "a cancelled move still wrote session.transfer_window: {:?}",
        served.methods
    );
    Ok(())
}

#[test]
fn a_move_for_another_identity_writes_nothing() -> Result<()> {
    let (client, server) = UnixStream::pair()?;
    let handle: JoinHandle<Result<Served>> =
        std::thread::spawn(move || serve(server, Answer::Moved));
    // Another server than the saved record was verified against.
    let saved = String::from_utf8(pin()).map_err(|_| Error::Invalid)?;
    let other = saved.replace("\"account\":\"account\"", "\"account\":\"other\"");
    let result = transfer_window(
        client,
        other.as_bytes(),
        "session:source",
        "window:fixture",
        "session:destination",
        || false,
    );
    let served = handle.join().map_err(|_| Error::Invalid)??;
    assert!(
        matches!(result, Err(crate::Error::Identity)),
        "another identity was not refused: {result:?}"
    );
    assert!(served.moves.is_empty(), "{:?}", served.methods);
    Ok(())
}

#[test]
fn a_move_refuses_an_empty_or_control_id_before_opening_control() -> Result<()> {
    let ids = [
        ("", "window:fixture", "session:destination"),
        ("a\nb", "window:fixture", "session:destination"),
        ("session:source", "", "session:destination"),
        ("session:source", "window:fixture", "window\nfixture"),
    ];
    for (session_id, window_id, to_session_id) in ids {
        let (stream, peer) = UnixStream::pair()?;
        drop(peer);
        assert!(
            matches!(
                transfer_window(stream, &pin(), session_id, window_id, to_session_id, || {
                    false
                }),
                Err(crate::Error::Control(Error::Invalid))
            ),
            "{session_id:?} {window_id:?} {to_session_id:?} was not refused"
        );
    }
    Ok(())
}
