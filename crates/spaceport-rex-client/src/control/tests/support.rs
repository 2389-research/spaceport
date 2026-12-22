// ABOUTME: Give the control topics one paired-stream connection to drive.
// ABOUTME: Keep the socket shape and its fail-fast timeouts in one place.
use super::*;
use std::os::unix::net::UnixStream;
use tungstenite::protocol::Role;

pub(super) type Peer = WebSocket<UnixStream>;

/// One client connection and the fixture server's end of the same socket.
/// Reaching the timeouts fails the test instead of hanging it.
pub(super) fn paired() -> Result<(Control<UnixStream>, Peer)> {
    let (local, remote) = UnixStream::pair()?;
    for socket in [&local, &remote] {
        socket.set_read_timeout(Some(Duration::from_secs(4)))?;
        socket.set_write_timeout(Some(Duration::from_secs(4)))?;
    }
    Ok((
        Control {
            idle: 0,
            inbox: Default::default(),
            limit: MAX_ROSTER_BYTES,
            request: 0,
            socket: WebSocket::from_raw_socket(local, Role::Client, None),
            now: Arc::new(Instant::now),
        },
        WebSocket::from_raw_socket(remote, Role::Server, None),
    ))
}
