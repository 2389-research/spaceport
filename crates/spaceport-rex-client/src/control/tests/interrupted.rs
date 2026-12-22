// ABOUTME: A signal that interrupts a control read is not a lost connection.
// ABOUTME: Read again through the interruption and still receive the reply.
use super::*;
use std::io;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use tungstenite::protocol::Role;

/// One socket whose first read is interrupted by a signal before the real one.
struct Interrupted {
    inner: UnixStream,
    once: bool,
}

impl Read for Interrupted {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if self.once {
            self.once = false;
            return Err(io::Error::from(io::ErrorKind::Interrupted));
        }
        self.inner.read(buffer)
    }
}

impl Write for Interrupted {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        self.inner.write(buffer)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

#[test]
fn a_reply_reads_through_an_interrupted_socket_read() -> Result<()> {
    let (client, peer) = UnixStream::pair()?;
    client.set_read_timeout(Some(Duration::from_secs(1)))?;
    let mut server = WebSocket::from_raw_socket(peer, Role::Server, None);
    let mut control = Control {
        idle: 0,
        inbox: Default::default(),
        limit: MAX_ROSTER_BYTES,
        request: 1,
        socket: WebSocket::from_raw_socket(
            Interrupted {
                inner: client,
                once: true,
            },
            Role::Client,
            None,
        ),
        now: Arc::new(Instant::now),
    };
    control.inbox.pending = true;
    let reply = json!({"type":"response","id":"1","seq":0,"payload":{}});
    server
        .send(Message::text(reply.to_string()))
        .map_err(Error::from)?;
    let outcome = control.receive_reply("1", Instant::now() + Duration::from_secs(1));
    assert!(
        outcome.is_ok(),
        "an interrupted read is not a lost connection"
    );
    assert!(!control.inbox.pending);
    Ok(())
}
