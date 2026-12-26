// ABOUTME: Reject partial screen exports and malformed terminal dimensions.
// ABOUTME: Verify independent redraws keep colors but cannot carry parser state forward.
use super::*;
use std::os::unix::net::UnixStream;
use std::sync::Arc;
use std::time::Instant;
#[cfg(target_os = "macos")]
mod live;

#[test]
fn malformed_or_excessive_dimensions_are_rejected() -> Result<()> {
    for (cols, rows) in [(1, 24), (80, 0), (4097, 8), (1000, 1001)] {
        assert!(
            Dimensions {
                columns: cols,
                rows
            }
            .size()
            .is_err()
        );
    }
    let size = Dimensions {
        columns: 143,
        rows: 54,
    }
    .size()?;
    assert_eq!((size.cols(), size.rows()), (143, 54));
    Ok(())
}

fn frame(body: Value) -> Result<FrameData> {
    let reply = Reply {
        body: serde_json::value::to_raw_value(&body)?,
        seq: 0,
    };
    decode_frame(Size::new(10, 2).map_err(|_| Error::Invalid)?, &reply)
}

#[test]
fn independent_redraws() -> Result<()> {
    use spaceport_terminal::BOLD;
    let first = frame(json!({"content":"\u{1b}[1;31mA\u{1b}]52;c;dGVzdA==\u{7}\u{1b}[6n\u{1b}["}))?;
    assert_eq!((first.width, first.height), (10, 2));
    assert_eq!(first.cells[0].symbol, "A");
    assert_ne!(first.cells[0].modifier & BOLD, 0);
    let plain = frame(json!({"content":"B", "eof":true,"total":1}))?;
    assert_eq!(plain.cells[0].symbol, "B");
    assert_eq!(plain.cells[0].modifier & BOLD, 0);
    assert_ne!(first.cells[0].fg, plain.cells[0].fg);
    Ok(())
}

#[test]
fn alternate_screen_export_preserves_the_empty_bottom_row() -> Result<()> {
    let content = "\x1b[?1049h\x1b[0m\x1b[38;5;1mALT\x1b[0m\r\n\x1b[1;4H\x1b[0m";
    let screen = frame(json!({"content":content,"total":content.len(),"eof":true}))?;
    assert_eq!(screen.cells[0].symbol, "A");
    assert_eq!(screen.cells[0].fg, (1 << 24) | 1);
    assert!(
        screen.cells[10..]
            .iter()
            .all(|cell| cell.symbol.trim().is_empty())
    );
    assert!(
        screen
            .cursor
            .is_some_and(|cursor| cursor.x == 3 && cursor.y == 0)
    );
    Ok(())
}

#[test]
fn partial_exports_never_reach_the_painter() {
    for payload in [
        json!({"content":"a", "id":0}),
        json!({"content":"a", "eof":false}),
        json!({"content":"a", "total":2}),
        json!({"content":"a", "total":0}),
    ] {
        assert!(matches!(frame(payload), Err(crate::Error::Truncated)));
    }
    assert!(frame(json!({"content": 42})).is_err());
    assert!(matches!(
        frame(json!({"content":"x".repeat(MAX_EXPORT+1)})),
        Err(crate::Error::TooLarge)
    ));
}

#[test]
fn screen_read_checks_order_without_buffering_idle_roster_events() -> Result<()> {
    use tungstenite::{Message, WebSocket, protocol::Role};
    let (a, b) = UnixStream::pair()?;
    for s in [&a, &b] {
        s.set_read_timeout(Some(Duration::from_secs(4)))?;
        s.set_write_timeout(Some(Duration::from_secs(4)))?;
    }
    let mut screen = Screens(Control {
        idle: 0,
        socket: WebSocket::from_raw_socket(a.into(), Role::Client, None),
        inbox: Default::default(),
        limit: MAX_EXPORT,
        request: 0,
        now: Arc::new(Instant::now),
    });
    let mut peer = WebSocket::from_raw_socket(b, Role::Server, None);
    for seq in 1..=34 {
        let event = json!({"type":"event","seq":seq,"payload":{"type":"session_event"}});
        peer.send(Message::text(event.to_string()))
            .map_err(Error::from)?;
    }
    peer.send(Message::Ping(vec![1].into()))
        .map_err(Error::from)?;
    screen.service()?;
    screen.service()?;
    assert_eq!(
        peer.read().map_err(Error::from)?,
        Message::Pong(vec![1].into())
    );
    let server = std::thread::spawn(move || -> Result<()> {
        peer.read().map_err(Error::from)?;
        for seq in 35..=300 {
            let event = json!({"type":"event","seq":seq,"payload":{"type":"session_event"}});
            peer.send(Message::text(event.to_string()))
                .map_err(Error::from)?;
        }
        let reply = json!({"type":"response","id":"1","seq":300,"payload":{}});
        peer.send(Message::text(reply.to_string()))
            .map_err(Error::from)?;
        let gap = json!({"type":"event","seq":302,"payload":{"type":"session_event"}});
        peer.send(Message::text(gap.to_string()))
            .map_err(Error::from)?;
        peer.read().map_err(Error::from)?;
        Ok(())
    });
    let result = screen.call("session.view", json!({}));
    assert!(
        result.is_ok(),
        "read after burst failed: {:?}",
        result.err()
    );
    assert!(matches!(
        screen.call("session.view", json!({})),
        Err(crate::Error::Control(Error::Sequence))
    ));
    assert!(server.join().is_ok_and(|r| r.is_ok()));
    Ok(())
}

/// A screen channel on one end of a paired socket, and the fixture server's
/// end of it.
fn pair() -> Result<(Screens, tungstenite::WebSocket<UnixStream>)> {
    let (local, remote) = UnixStream::pair()?;
    for socket in [&local, &remote] {
        socket.set_read_timeout(Some(Duration::from_secs(4)))?;
        socket.set_write_timeout(Some(Duration::from_secs(4)))?;
    }
    Ok((
        Screens(Control {
            idle: 0,
            socket: tungstenite::WebSocket::from_raw_socket(
                local.into(),
                tungstenite::protocol::Role::Client,
                None,
            ),
            inbox: Default::default(),
            limit: MAX_EXPORT,
            request: 0,
            now: Arc::new(Instant::now),
        }),
        tungstenite::WebSocket::from_raw_socket(remote, tungstenite::protocol::Role::Server, None),
    ))
}

#[test]
fn a_resume_read_asks_for_records_alone_and_keeps_no_command() -> Result<()> {
    use spaceport_backend::resume::{Reason, Resume};
    use tungstenite::Message;
    const SECRET: &str = "export API_TOKEN=sk-live-not-a-real-secret-1234";
    let (mut screens, mut peer) = pair()?;
    let server = std::thread::spawn(move || -> Result<Vec<(String, Value)>> {
        let mut asked = Vec::new();
        for (seq, answer) in [
            (
                1,
                json!({"records":[{
                    "program":"claude","chosen":true,"trusted":true,
                    "command":SECRET,"reported_command":SECRET,"paths":["/home/clint/.ssh/id_ed25519"],
                }]}),
            ),
            (
                2,
                json!({"records":[{
                    "program":"vim","chosen":true,"trusted":false,"reason":"untrusted",
                    "command":SECRET,
                }]}),
            ),
        ] {
            let Message::Text(text) = peer.read().map_err(Error::from)? else {
                return Err(Error::Invalid.into());
            };
            let request: Value = serde_json::from_str(text.as_str())?;
            let method = request["method"].as_str().ok_or(Error::Invalid)?.to_owned();
            asked.push((method, request["payload"].clone()));
            let id = request["id"].as_str().ok_or(Error::Invalid)?.to_owned();
            let reply = json!({"type":"response","id":id,"seq":seq,"payload":answer});
            peer.send(Message::text(reply.to_string()))
                .map_err(Error::from)?;
        }
        // A server that has no such method refuses it, and nothing else.
        let Message::Text(text) = peer.read().map_err(Error::from)? else {
            return Err(Error::Invalid.into());
        };
        let request: Value = serde_json::from_str(text.as_str())?;
        asked.push((
            request["method"].as_str().ok_or(Error::Invalid)?.to_owned(),
            request["payload"].clone(),
        ));
        let id = request["id"].as_str().ok_or(Error::Invalid)?.to_owned();
        let refused = json!({"type":"response","id":id,"seq":3,
            "error":{"code":"method_not_found","status":400}});
        peer.send(Message::text(refused.to_string()))
            .map_err(Error::from)?;
        // The connection still answers after the refusal.
        let Message::Text(text) = peer.read().map_err(Error::from)? else {
            return Err(Error::Invalid.into());
        };
        let request: Value = serde_json::from_str(text.as_str())?;
        asked.push((
            request["method"].as_str().ok_or(Error::Invalid)?.to_owned(),
            request["payload"].clone(),
        ));
        let id = request["id"].as_str().ok_or(Error::Invalid)?.to_owned();
        let reply = json!({"type":"response","id":id,"seq":4,"payload":{"records":[]}});
        peer.send(Message::text(reply.to_string()))
            .map_err(Error::from)?;
        Ok(asked)
    });
    let expected = screens.resume("session:web", "block:b-4f2a")?;
    assert_eq!(
        expected,
        Resume::Expected {
            program: "claude".into()
        }
    );
    let shell = screens.resume("session:web", "block:b-9c31")?;
    assert_eq!(
        shell,
        Resume::Shell {
            program: "vim".into(),
            reason: Reason::Untrusted
        }
    );
    assert!(matches!(
        screens.resume("session:web", "block:b-1c07"),
        Err(crate::Error::Control(Error::Unsupported))
    ));
    let empty = screens.resume("session:web", "block:b-1c07")?;
    assert_eq!(
        empty,
        Resume::Unknown {
            gap: spaceport_backend::resume::Gap::NoRecord
        }
    );
    // Every read asked for records alone: no session joined, no focus taken
    // and no size asked for or set.
    let asked = server.join().map_err(|_| Error::Invalid)??;
    assert_eq!(asked.len(), 4);
    for (method, payload) in &asked {
        assert_eq!(method, "program_resume_records");
        let mut keys: Vec<&String> = payload.as_object().ok_or(Error::Invalid)?.keys().collect();
        keys.sort();
        assert_eq!(keys, ["block_id", "session_id"]);
    }
    // Nothing the answers carried is kept by the channel.
    assert!(!format!("{expected:?}{shell:?}{empty:?}").contains("API_TOKEN"));
    Ok(())
}

#[test]
fn a_resume_change_event_is_noticed_and_a_status_one_is_not() -> Result<()> {
    use tungstenite::Message;
    let (mut screens, mut peer) = pair()?;
    for (seq, name) in [
        (1, crate::control::resume::RESUME_CHANGED),
        (2, "program_status_changed"),
    ] {
        let event = json!({"type":"event","seq":seq,"payload":{"type":"session_event","payload":{
            "session_id":"session:web",
            "event":{"type":"block_event","payload":{
                "block_id":"block:b-4f2a",
                "creator_name":"com.superlogical.terminal",
                "name":name,
                "payload":{},
            }}
        }}});
        peer.send(Message::text(event.to_string()))
            .map_err(Error::from)?;
    }
    screens.0.inbox.discard_observations();
    screens.0.drain()?;
    assert!(screens.take_resume_changed());
    assert!(!screens.take_resume_changed());
    Ok(())
}
