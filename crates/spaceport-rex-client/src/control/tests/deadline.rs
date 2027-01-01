// ABOUTME: Keep a single request deadline across WebSocket pings and control events.
// ABOUTME: Leave an unanswered request fenced so shutdown cannot transmit another command.
use super::*;
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicUsize, Ordering};
use tungstenite::protocol::Role;

#[test]
fn keepalive_cannot_extend_a_pending_request() -> Result<()> {
    for expired in [false, true] {
        let (client, peer) = UnixStream::pair()?;
        client.set_read_timeout(Some(Duration::from_secs(1)))?;
        let mut server = WebSocket::from_raw_socket(peer, Role::Server, None);
        // The connection reads its deadlines against this clock and never the
        // process clock: the test says what time it is.
        let at = Instant::now();
        let mut control = Control {
            idle: 0,
            inbox: Default::default(),
            limit: MAX_ROSTER_BYTES,
            request: 1,
            socket: WebSocket::from_raw_socket(client, Role::Client, None),
            now: Arc::new(move || at),
        };
        control.inbox.pending = true;
        server
            .send(Message::Ping(Default::default()))
            .map_err(Error::from)?;
        let reply = json!({"type":"response","id":"1","seq":0,"payload":{}});
        server
            .send(Message::text(reply.to_string()))
            .map_err(Error::from)?;
        let deadline = if expired {
            at
        } else {
            at + Duration::from_secs(1)
        };
        let outcome = control.receive_reply("1", deadline);
        assert_eq!(outcome.is_err(), expired);
        assert_eq!(control.inbox.pending, expired);
        if expired {
            assert!(matches!(
                control.call("session.detach", json!({})),
                Err(crate::Error::Control(Error::Correlation))
            ));
        }
    }
    Ok(())
}

#[test]
fn welcome_cannot_stall_past_request_deadline_on_pings() -> Result<()> {
    let (client, server) = UnixStream::pair()?;
    for socket in [&client, &server] {
        socket.set_read_timeout(Some(Duration::from_secs(2)))?;
        socket.set_write_timeout(Some(Duration::from_secs(2)))?;
    }
    let peer = std::thread::spawn(move || -> Result<()> {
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
        let _hello = peer.read().map_err(Error::from)?;
        peer.send(Message::Ping(Default::default()))
            .map_err(Error::from)?;
        let _pong = peer.read().map_err(Error::from)?;
        Ok(())
    });
    let base = Instant::now();
    let ticks = Arc::new(AtomicUsize::new(0));
    let clock_ticks = Arc::clone(&ticks);
    // Call 0 sets the deadline; call 1 runs before reading the Ping; call 2
    // runs after handling the Ping and advances past REQUEST_DEADLINE.
    let now: Arc<dyn Fn() -> Instant + Send + Sync> = Arc::new(move || {
        if clock_ticks.fetch_add(1, Ordering::Relaxed) >= 2 {
            base + REQUEST_DEADLINE
        } else {
            base
        }
    });
    let outcome = Control::open_reading(client, "", now);
    peer.join().map_err(|_| Error::Invalid)??;
    assert!(matches!(outcome, Err(crate::Error::Disconnected)));
    Ok(())
}

#[test]
fn refresh_event_drain_cannot_stall_past_request_deadline_on_pings() -> Result<()> {
    let (client, peer) = UnixStream::pair()?;
    for socket in [&client, &peer] {
        socket.set_read_timeout(Some(Duration::from_secs(2)))?;
        socket.set_write_timeout(Some(Duration::from_secs(2)))?;
    }
    let mut server = WebSocket::from_raw_socket(peer, Role::Server, None);
    let base = Instant::now();
    let ticks = Arc::new(AtomicUsize::new(0));
    let clock_ticks = Arc::clone(&ticks);
    let worker = std::thread::spawn(move || -> Result<()> {
        for (id, seq) in [("1", 0u64), ("2", 1u64)] {
            let _request = server.read().map_err(Error::from)?;
            let reply = json!({
                "type": "response",
                "id": id,
                "seq": seq,
                "payload": {"sessions": []}
            });
            server
                .send(Message::text(reply.to_string()))
                .map_err(Error::from)?;
        }
        server
            .send(Message::Ping(Default::default()))
            .map_err(Error::from)?;
        let _pong = server.read().map_err(Error::from)?;
        Ok(())
    });
    // Each of the two `call()` requests reads the clock twice (deadline + 1
    // check = 4 ticks). In `refresh()`'s drain loop, tick 4 sets the deadline,
    // tick 5 reads the Ping, and tick 6 expires past REQUEST_DEADLINE.
    let now: Arc<dyn Fn() -> Instant + Send + Sync> = Arc::new(move || {
        if clock_ticks.fetch_add(1, Ordering::Relaxed) >= 6 {
            base + REQUEST_DEADLINE
        } else {
            base
        }
    });
    let mut control = Control {
        idle: 0,
        inbox: Default::default(),
        limit: MAX_ROSTER_BYTES,
        request: 0,
        socket: WebSocket::from_raw_socket(client, Role::Client, None),
        now,
    };
    let mut roster = Roster::decode(
        br#"{"account":"account","api_revision":31,
        "endpoint":"unix:///run/user/1000/rex/server.sock","host_id":"host",
        "instance_id":"instance",
        "principal":{"gid":1000,"kind":"peer","transport":"unix","uid":1000},
        "rex_version":"1.0.1","sessions":[]}"#,
    )?;
    let outcome = control.refresh(&mut roster, true);
    worker.join().map_err(|_| Error::Invalid)??;
    assert!(matches!(outcome, Err(crate::Error::Disconnected)));
    Ok(())
}
