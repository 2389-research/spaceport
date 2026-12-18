// ABOUTME: Read the revision 31 Rex control channel over a caller-verified stream.
// ABOUTME: Own one WebSocket with one in-flight request and no reconnect token.
#[cfg(all(any(target_os = "macos", target_os = "linux"), feature = "terminal"))]
mod attachment;
#[cfg(all(any(target_os = "macos", target_os = "linux"), feature = "terminal"))]
pub use attachment::Terminal;
mod error;
mod inbox;
mod projection;
#[cfg(all(any(target_os = "macos", target_os = "linux"), feature = "terminal"))]
mod screens;
#[cfg(all(any(target_os = "macos", target_os = "linux"), feature = "terminal"))]
pub use screens::Screens;
#[cfg(all(any(target_os = "macos", target_os = "linux"), feature = "terminal"))]
mod session;
#[cfg(all(any(target_os = "macos", target_os = "linux"), feature = "terminal"))]
pub use session::{CreatedSession, create_session};
#[cfg(all(
    test,
    any(target_os = "macos", target_os = "linux"),
    feature = "terminal"
))]
mod tests;

use crate::{MAX_ROSTER_BYTES, Object, Result, Roster, watch::History};
pub use error::Error;
use inbox::Reply;
pub(crate) use inbox::{Inbox, Outcome};
pub use projection::Pin;
use projection::Rescanned;
use serde::Deserialize;
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::time::{Duration, Instant};
use tungstenite::{
    Message, WebSocket,
    client::{IntoClientRequest, client_with_config},
    http::header::SEC_WEBSOCKET_PROTOCOL,
    protocol::WebSocketConfig,
};

pub(crate) const PROTOCOL: &str = "rex.control.v1";

/// Smallest message limit a server may advertise at handshake. A welcome below
/// it cannot carry one roster scan, so the connection is refused at the
/// handshake instead of reading a message that cannot complete: a violation is
/// a `Handshake` error, never a partial read.
const MIN_MESSAGE_BYTES: usize = 65536;

// A layout that changes under every read is not transport loss. Retry while the
// connection stays healthy so the published roster and its streams survive.
const MOVING_RETRIES: usize = 64;
const MOVING_BACKOFF: Duration = Duration::from_millis(5);
const MOVING_BACKOFF_CAP: Duration = Duration::from_millis(80);
// A burst of view changes re-reads at most this many sessions before the epoch
// reads the catalog again. Each re-read is four requests plus one per terminal.
const RESCANS_PER_SETTLE: usize = 8;

/// What one publish from an observation epoch carries. A refreshing frame
/// repeats no roster: the last complete frame stands until a scan settles.
pub enum Observed<'a> {
    Refreshing,
    Settled(&'a Roster),
}

#[derive(Deserialize)]
struct Welcome {
    #[serde(rename = "type")]
    kind: String,
    protocol: String,
    api_revision: u32,
    limits: Object<Limits>,
}
#[derive(Deserialize)]
struct Limits {
    max_message_bytes: usize,
}

pub(crate) struct Control<S> {
    inbox: Inbox,
    limit: usize,
    request: u64,
    socket: WebSocket<S>,
}

/// Observe a caller-authenticated fixture on a blocking worker. Supply the independently
/// obtained whoami identity. Return false from publish to close at a complete observation.
/// Any error invalidates the last result. Never replay or reconnect this stream.
pub fn observe<S: Read + Write>(
    stream: S,
    pin: &[u8],
    mut publish: impl FnMut(Observed<'_>) -> Result<bool>,
) -> Result<()> {
    let mut client = Control::open_at(stream, &Pin::decode(pin)?.endpoint)?;
    let result = client.run(pin, &mut publish);
    let closed = client.socket.close(None);
    result?;
    closed.map_err(Error::from)?;
    Ok(())
}

fn websocket_url(endpoint: &str, channel: &str) -> String {
    match crate::tailnet_host(endpoint) {
        Some(host) => format!("wss://{host}/api/{channel}"),
        None => format!("ws://localhost/api/{channel}"),
    }
}

fn upgrade<S: Read + Write>(
    stream: S,
    address: &str,
    protocol: &'static str,
    limit: usize,
) -> Result<WebSocket<S>> {
    let mut request = address.into_client_request().map_err(Error::from)?;
    request.headers_mut().insert(
        SEC_WEBSOCKET_PROTOCOL,
        protocol.parse().map_err(|_| Error::Handshake)?,
    );
    let config = WebSocketConfig::default()
        .max_frame_size(Some(limit))
        .max_message_size(Some(limit));
    let (socket, response) =
        client_with_config(request, stream, Some(config)).map_err(|e| match e {
            tungstenite::HandshakeError::Failure(tungstenite::Error::Http(reply))
                if matches!(reply.status().as_u16(), 401 | 403) =>
            {
                Error::Denied
            }
            tungstenite::HandshakeError::Failure(e @ tungstenite::Error::Io(_)) => Error::from(e),
            _ => Error::Handshake,
        })?;
    if response
        .headers()
        .get(SEC_WEBSOCKET_PROTOCOL)
        .is_none_or(|s| s != protocol)
    {
        return Err(Error::Handshake.into());
    }
    Ok(socket)
}

impl<S: Read + Write> Control<S> {
    #[cfg(all(test, target_os = "macos", feature = "terminal"))]
    fn open(stream: S) -> Result<Self> {
        Self::open_at(stream, "")
    }

    pub(crate) fn open_at(stream: S, endpoint: &str) -> Result<Self> {
        let socket = upgrade(
            stream,
            &websocket_url(endpoint, "control"),
            PROTOCOL,
            MAX_ROSTER_BYTES,
        )?;
        let mut client = Self {
            socket,
            inbox: Inbox::default(),
            limit: MAX_ROSTER_BYTES,
            request: 0,
        };
        client.send(
            json!({"type":"hello","api_revision":31,"api_min_revision":31,
            "client":{"kind":"cli","name":"spaceport-roster"}}),
        )?;
        let Object(welcome): Object<Welcome> = serde_json::from_str(&client.text()?)?;
        if welcome.kind != "welcome"
            || welcome.protocol != PROTOCOL
            || welcome.limits.0.max_message_bytes < MIN_MESSAGE_BYTES
        {
            return Err(Error::Handshake.into());
        }
        if welcome.api_revision != 31 {
            return Err(crate::Error::Incompatible(welcome.api_revision));
        }
        client.limit = MAX_ROSTER_BYTES.min(welcome.limits.0.max_message_bytes);
        let limit = client.limit;
        client.socket.set_config(|cfg| {
            cfg.max_message_size = Some(limit);
            cfg.max_frame_size = Some(limit)
        });
        Ok(client)
    }

    fn send(&mut self, value: Value) -> Result<()> {
        let text = value.to_string();
        if text.len() > self.limit {
            return Err(crate::Error::TooLarge);
        }
        self.socket
            .send(Message::Text(text.into()))
            .map_err(Error::from)?;
        Ok(())
    }

    fn text(&mut self) -> Result<tungstenite::Utf8Bytes> {
        self.text_until(None)
    }

    fn text_until(&mut self, deadline: Option<Instant>) -> Result<tungstenite::Utf8Bytes> {
        loop {
            if deadline.is_some_and(|end| Instant::now() >= end) {
                return Err(crate::Error::Disconnected);
            }
            match self.socket.read().map_err(Error::from)? {
                Message::Text(t) => return Ok(t),
                Message::Ping(_) => self.socket.flush().map_err(Error::from)?,
                Message::Pong(_) => {}
                Message::Close(frame) => return Err(closed(frame)),
                _ => return Err(Error::Invalid.into()),
            }
        }
    }

    fn call(&mut self, method: &'static str, payload: Value) -> Result<Reply> {
        // A failed send or missing reply leaves the outcome unknown. Even teardown
        // must not issue a second request on that connection.
        if self.inbox.pending {
            return Err(Error::Correlation.into());
        }
        self.request = self.request.checked_add(1).ok_or(Error::Correlation)?;
        let id = self.request.to_string();
        self.inbox.pending = true;
        self.send(json!({"type":"request","id":id,"method":method,"payload":payload}))?;
        self.receive_reply(&id, Instant::now() + Duration::from_secs(4))
    }

    fn receive_reply(&mut self, id: &str, deadline: Instant) -> Result<Reply> {
        loop {
            let text = self.text_until(Some(deadline))?;
            if let Some(reply) = self.inbox.receive(&text, id)? {
                return Ok(reply);
            }
        }
    }

    fn run(
        &mut self,
        pin: &[u8],
        publish: &mut impl FnMut(Observed<'_>) -> Result<bool>,
    ) -> Result<()> {
        let roster = self.authenticate(pin)?;
        self.follow(roster, publish)
    }

    fn follow(
        &mut self,
        mut roster: Roster,
        publish: &mut impl FnMut(Observed<'_>) -> Result<bool>,
    ) -> Result<()> {
        let mut history = History::default();
        let mut initial = true;
        let mut moves = 0usize;
        loop {
            let previous = std::mem::take(&mut roster.sessions);
            // The subscription is requested once per epoch, before the first scan.
            // A retry only re-reads, so it never replays that request.
            let (start, mut marks) = match self.refresh(&mut roster, initial && moves == 0) {
                Ok(settled) => {
                    moves = 0;
                    settled
                }
                // Discard the mixed snapshot, keep the last complete roster, and
                // retry once the server has had time to settle. The connection and
                // its independently verified streams are never released here.
                Err(crate::Error::Control(Error::Moving)) if moves < MOVING_RETRIES => {
                    roster.sessions = previous;
                    if moves == 0 && !publish(Observed::Refreshing)? {
                        return Ok(());
                    }
                    std::thread::sleep(moving_backoff(moves));
                    moves += 1;
                    continue;
                }
                Err(error) => return Err(error),
            };
            history.observe(&roster)?;
            if (initial || previous != roster.sessions) && !publish_bounded(&roster, publish)? {
                return Ok(());
            }
            drop(previous);
            initial = false;
            // A detached label can change silently even on a busy connection.
            // Keep partial frames across idle timeouts. Request timeouts end the epoch.
            let confirmed = Instant::now();
            'settle: while confirmed.elapsed() < Duration::from_secs(3) {
                let text = match self.text() {
                    Err(crate::Error::Control(error)) if error.is_timeout() => break,
                    result => result?,
                };
                self.inbox.receive(&text, "")?;
                for _ in 0..RESCANS_PER_SETTLE {
                    match self.inbox.reconcile(&mut roster, start, &marks)? {
                        // Creation, removal and ordering belong to one catalog read.
                        Outcome::Refresh => break 'settle,
                        Outcome::Unchanged => break,
                        Outcome::Changed => {
                            if !publish_bounded(&roster, publish)? {
                                return Ok(());
                            }
                            break;
                        }
                        // A view change names its session, so re-read only that one
                        // and then settle the events that queued up behind it.
                        Outcome::Rescan(session) => {
                            match self.rescan(&mut roster, &session, &mut marks)? {
                                Rescanned::Refresh => break 'settle,
                                Rescanned::Unchanged => {}
                                Rescanned::Changed => {
                                    if !publish_bounded(&roster, publish)? {
                                        return Ok(());
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn publish_bounded(
    roster: &Roster,
    publish: &mut impl FnMut(Observed<'_>) -> Result<bool>,
) -> Result<bool> {
    if serde_json::to_vec(roster)?.len() > MAX_ROSTER_BYTES {
        return Err(crate::Error::TooLarge);
    }
    publish(Observed::Settled(roster))
}

fn moving_backoff(moves: usize) -> Duration {
    MOVING_BACKOFF
        .saturating_mul(1 << moves.min(4))
        .min(MOVING_BACKOFF_CAP)
}
fn closed(frame: Option<tungstenite::protocol::CloseFrame>) -> crate::Error {
    use tungstenite::protocol::frame::coding::CloseCode;
    match frame.map(|frame| frame.code) {
        None
        | Some(CloseCode::Normal | CloseCode::Away | CloseCode::Restart | CloseCode::Again) => {
            crate::Error::Disconnected
        }
        Some(CloseCode::Policy) => Error::Denied.into(),
        Some(_) => Error::Invalid.into(),
    }
}
