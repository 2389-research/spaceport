// ABOUTME: Pin the session.destroy faults on paired streams: a lost reply, a cut answer, a wrong identity.
// ABOUTME: Assert one session.destroy is ever written and that a lost end is never resent.
use super::*;
use std::os::unix::net::UnixStream;
use std::thread::JoinHandle;

/// The saved identity an end is verified against; the fake server answers as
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

/// How the fake server settles the one `session.destroy` request it may be sent.
#[derive(Clone, Copy, Debug)]
enum Answer {
    /// Answer with an empty object, as a confirmed end.
    Ended,
    /// Answer with the server's refusal of the request.
    Refused,
    /// Answer that the named session is no longer there, which Rex reports as
    /// `session_not_found`.
    NotFound,
    /// Read the request and close the stream without answering it.
    Lost,
    /// Answer with only the first half of the reply, then close the stream.
    Truncated,
}

/// What the fake server read from the client.
#[derive(Default)]
struct Served {
    /// `session.destroy` requests the server received, whether or not it
    /// answered them.
    ends: usize,
    /// `session.create` requests the server received, which an end never writes.
    creates: usize,
    /// The session ID each `session.destroy` payload named.
    subjects: Vec<String>,
    /// Every request method the client wrote, in order.
    methods: Vec<String>,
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
    served: &mut Served,
) -> Result<bool> {
    if let Some(payload) = identity(method) {
        let reply = json!({"type": "response", "id": id, "seq": 0, "payload": payload});
        send(peer, &reply)?;
        return Ok(true);
    }
    match method {
        "session.create" => {
            served.creates += 1;
            return Ok(false);
        }
        "session.destroy" => {
            served.ends += 1;
            if let Some(subject) = payload["session_id"].as_str() {
                served.subjects.push(subject.to_owned());
            }
            match behavior {
                Answer::Lost => return Ok(false),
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
                Answer::NotFound => {
                    let reply = json!({
                        "type": "response",
                        "id": id,
                        "seq": 0,
                        "error": {"code": "session_not_found", "status": 404}
                    });
                    send(peer, &reply)?;
                    return Ok(true);
                }
                Answer::Ended => {}
                Answer::Truncated => {
                    let reply = json!({
                        "type": "response",
                        "id": id,
                        "seq": 0,
                        "payload": {}
                    });
                    let text = reply.to_string();
                    // Only the first half of the reply reaches the client.
                    let cut = &text[..text.len() / 2];
                    peer.send(Message::text(cut.to_owned()))
                        .map_err(Error::from)?;
                    return Ok(false);
                }
            }
        }
        _ => return Ok(false),
    }
    let reply = json!({"type": "response", "id": id, "seq": 0, "payload": {}});
    send(peer, &reply)?;
    Ok(true)
}

/// A fake Rex server on one paired stream: it answers the handshake and the
/// identity exchange, then `behavior` for the one `session.destroy`.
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
        if !answer(&mut peer, &method, id, payload, behavior, &mut served)? {
            break;
        }
    }
    Ok(served)
}

/// Run one end against a fake server and report what both ends saw.
fn attempt(
    behavior: Answer,
    cancelled: bool,
) -> Result<(std::result::Result<(), crate::Error>, Served)> {
    let (client, server) = UnixStream::pair()?;
    let handle: JoinHandle<Result<Served>> = std::thread::spawn(move || serve(server, behavior));
    let result = end_session(client, &pin(), "session:fixture", || cancelled);
    let served = handle.join().map_err(|_| Error::Invalid)??;
    Ok((result, served))
}

#[test]
fn an_end_writes_one_session_destroy_and_never_a_second() -> Result<()> {
    let (result, served) = attempt(Answer::Ended, false)?;
    assert!(result.is_ok(), "a confirmed end was refused: {result:?}");
    assert_eq!(served.ends, 1, "{:?}", served.methods);
    assert_eq!(served.creates, 0, "{:?}", served.methods);
    assert_eq!(served.subjects, ["session:fixture"]);
    Ok(())
}

#[test]
fn an_end_for_another_identity_writes_nothing() -> Result<()> {
    let (client, server) = UnixStream::pair()?;
    let handle: JoinHandle<Result<Served>> =
        std::thread::spawn(move || serve(server, Answer::Ended));
    // Another server than the saved record was verified against.
    let saved = String::from_utf8(pin()).map_err(|_| Error::Invalid)?;
    let other = saved.replace("\"account\":\"account\"", "\"account\":\"other\"");
    let result = end_session(client, other.as_bytes(), "session:fixture", || false);
    let served = handle.join().map_err(|_| Error::Invalid)??;
    assert!(
        matches!(result, Err(crate::Error::Identity)),
        "another identity was not refused"
    );
    assert_eq!(served.ends, 0, "{:?}", served.methods);
    Ok(())
}

#[test]
fn a_lost_end_reply_is_unknown_and_never_resent() -> Result<()> {
    let (result, served) = attempt(Answer::Lost, false)?;
    assert!(
        matches!(result, Err(crate::Error::Control(Error::EndUnknown(_)))),
        "a lost reply was not an unknown outcome"
    );
    assert_eq!(served.ends, 1, "{:?}", served.methods);
    assert_eq!(served.creates, 0, "{:?}", served.methods);
    Ok(())
}

#[test]
fn a_truncated_end_reply_is_an_unknown_outcome() -> Result<()> {
    let (result, served) = attempt(Answer::Truncated, false)?;
    assert!(
        matches!(result, Err(crate::Error::Control(Error::EndUnknown(_)))),
        "a cut reply was not an unknown outcome"
    );
    assert_eq!(served.ends, 1, "{:?}", served.methods);
    Ok(())
}

#[test]
fn a_refused_end_names_the_refusal_and_stops() -> Result<()> {
    let (result, served) = attempt(Answer::Refused, false)?;
    assert!(
        matches!(result, Err(crate::Error::Control(Error::Denied))),
        "a refusal was not the server's answer"
    );
    assert_eq!(served.ends, 1, "{:?}", served.methods);
    Ok(())
}

#[test]
fn a_gone_target_reply_is_unknown_for_a_fresh_roster_settle() -> Result<()> {
    let (result, served) = attempt(Answer::NotFound, false)?;
    assert!(
        matches!(result, Err(crate::Error::Control(Error::EndUnknown(_)))),
        "a gone target was not left for the roster to settle: {result:?}"
    );
    assert_eq!(served.ends, 1, "{:?}", served.methods);
    Ok(())
}

#[test]
fn a_cancelled_end_writes_no_session_request() -> Result<()> {
    let (result, served) = attempt(Answer::Ended, true)?;
    assert!(
        matches!(result, Err(crate::Error::Control(Error::Cancelled))),
        "a cancelled end was not refused before sending"
    );
    assert_eq!(
        served.ends, 0,
        "a cancelled request still wrote session.destroy: {:?}",
        served.methods
    );
    Ok(())
}

#[test]
fn an_end_refuses_an_empty_or_control_session_id_before_opening_control() -> Result<()> {
    for subject in ["", "a\nb"] {
        let (stream, peer) = UnixStream::pair()?;
        drop(peer);
        assert!(matches!(
            end_session(stream, &pin(), subject, || false),
            Err(crate::Error::Control(Error::Invalid))
        ));
    }
    Ok(())
}
