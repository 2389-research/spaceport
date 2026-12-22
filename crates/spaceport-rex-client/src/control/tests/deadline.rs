// ABOUTME: Keep a single request deadline across WebSocket pings and control events.
// ABOUTME: Leave an unanswered request fenced so shutdown cannot transmit another command.
use super::*;
use std::os::unix::net::UnixStream;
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
