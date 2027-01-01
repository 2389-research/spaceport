// ABOUTME: Read the revision 31 Rex control channel over a caller-verified stream.
// ABOUTME: Own one WebSocket with one in-flight request and no reconnect token.
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod attachment;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub use attachment::Terminal;
mod error;
mod inbox;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod layout;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub use layout::{end_session, transfer_window};
mod projection;
mod resume;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod screens;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub use screens::Screens;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod session;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub use session::{CreatedSession, create_session};
#[cfg(all(test, any(target_os = "macos", target_os = "linux")))]
mod tests;

use crate::{API_REVISION, MAX_ROSTER_BYTES, Object, Result, Roster, watch::History};
pub use error::Error;
use inbox::Reply;
pub(crate) use inbox::{Inbox, Outcome};
pub use projection::Pin;
use projection::Rescanned;
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tungstenite::{
    Message, WebSocket,
    client::{IntoClientRequest, client_with_config},
    http::header::SEC_WEBSOCKET_PROTOCOL,
    protocol::WebSocketConfig,
};

pub(crate) const PROTOCOL: &str = "rex.control.v1";

/// How long one request waits for its reply, read against the connection's own
/// clock: a ping or an event never extends a pending request past it.
pub(crate) const REQUEST_DEADLINE: Duration = Duration::from_secs(4);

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
// A full catalog pass catches changes no event names: a label on a detached
// block, a missed status report, a layout that moved silently. It runs this
// long after the last pass while a window shows the device, and a hidden
// device waits `HIDDEN_RECONCILE` times longer because no window reads it.
const RECONCILE_AFTER: Duration = Duration::from_secs(30);
const HIDDEN_RECONCILE: u32 = 4;

/// Whether a window shows the device an observation feeds. An event applies at
/// once either way; only the silent reconciliation waits longer when hidden.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Visibility {
    Shown,
    Hidden,
}

impl Visibility {
    /// How long this visibility goes between full catalog passes.
    pub(crate) fn reconcile_after(self) -> Duration {
        match self {
            Self::Shown => RECONCILE_AFTER,
            Self::Hidden => RECONCILE_AFTER.saturating_mul(HIDDEN_RECONCILE),
        }
    }
}

/// One verified connection generation's roster cache: the sequence the last
/// catalog pass came from, each terminal's own status boundary, and when that
/// pass ran. Each session keeps its published revision in the roster, so an
/// event at or below it never re-reads that session; a new generation begins
/// with a fresh catalog pass instead of reusing this cache.
struct Cache {
    marks: HashMap<String, u64>,
    reconciled: Duration,
    start: u64,
}

impl Cache {
    fn due(&self, now: Duration, visibility: Visibility) -> bool {
        now.saturating_sub(self.reconciled) >= visibility.reconcile_after()
    }
}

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
    // Test seam: this many reads return an idle window before the socket is
    // read, so a cadence test steps time without waiting for a read timeout.
    #[cfg(test)]
    idle: usize,
    inbox: Inbox,
    limit: usize,
    request: u64,
    socket: WebSocket<S>,
    /// Where deadlines are read from: the process clock in production, a
    /// capture's own elapsed time in a replay.
    now: Arc<dyn Fn() -> Instant + Send + Sync>,
}

/// Observe a caller-authenticated fixture on a blocking worker. Supply the independently
/// obtained whoami identity. Return false from publish to close at a complete observation.
/// Any error invalidates the last result. Never replay or reconnect this stream.
pub fn observe<S: Read + Write>(
    stream: S,
    pin: &[u8],
    publish: impl FnMut(Observed<'_>) -> Result<bool>,
) -> Result<()> {
    observe_with(stream, pin, || Visibility::Shown, publish)
}

/// [`observe`] with the caller's answer to whether a window shows this device.
/// A hidden device keeps applying events at once and reconciles silently less
/// often; every other rule, including the one-in-flight request and the event
/// ordering, is the same.
pub fn observe_with<S: Read + Write>(
    stream: S,
    pin: &[u8],
    visibility: impl Fn() -> Visibility,
    mut publish: impl FnMut(Observed<'_>) -> Result<bool>,
) -> Result<()> {
    let client = Control::open_at(stream, &Pin::decode(pin)?.endpoint)?;
    observe_client(client, pin, visibility, &mut publish)
}

/// [`observe_with`] reading every deadline against `now` instead of the
/// process clock: the replay harness steps a capture's own elapsed time
/// through it, so a half-open stream ends on its deadline without waiting.
#[cfg(test)]
pub(crate) fn observe_with_clock<S: Read + Write>(
    stream: S,
    pin: &[u8],
    visibility: impl Fn() -> Visibility,
    now: Arc<dyn Fn() -> Instant + Send + Sync>,
    mut publish: impl FnMut(Observed<'_>) -> Result<bool>,
) -> Result<()> {
    let client = Control::open_reading(stream, &Pin::decode(pin)?.endpoint, now)?;
    observe_client(client, pin, visibility, &mut publish)
}

/// Run one opened connection to its end and close its socket.
fn observe_client<S: Read + Write>(
    mut client: Control<S>,
    pin: &[u8],
    visibility: impl Fn() -> Visibility,
    publish: &mut impl FnMut(Observed<'_>) -> Result<bool>,
) -> Result<()> {
    let result = client.run(pin, visibility, publish);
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
    #[cfg(all(test, target_os = "macos"))]
    fn open(stream: S) -> Result<Self> {
        Self::open_at(stream, "")
    }

    pub(crate) fn open_at(stream: S, endpoint: &str) -> Result<Self> {
        Self::open_reading(stream, endpoint, Arc::new(Instant::now))
    }

    fn open_reading(
        stream: S,
        endpoint: &str,
        now: Arc<dyn Fn() -> Instant + Send + Sync>,
    ) -> Result<Self> {
        let socket = upgrade(
            stream,
            &websocket_url(endpoint, "control"),
            PROTOCOL,
            MAX_ROSTER_BYTES,
        )?;
        let mut client = Self {
            #[cfg(test)]
            idle: 0,
            inbox: Inbox::default(),
            limit: MAX_ROSTER_BYTES,
            request: 0,
            socket,
            now,
        };
        client.send(
            json!({"type":"hello","api_revision":API_REVISION,"api_min_revision":API_REVISION,
            "client":{"kind":"cli","name":"spaceport-roster"}}),
        )?;
        let welcome = client.text_until(Some((client.now)() + REQUEST_DEADLINE))?;
        let Object(welcome): Object<Welcome> = serde_json::from_str(&welcome)?;
        if welcome.kind != "welcome"
            || welcome.protocol != PROTOCOL
            || welcome.limits.0.max_message_bytes < MIN_MESSAGE_BYTES
        {
            return Err(Error::Handshake.into());
        }
        if welcome.api_revision != API_REVISION {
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
            if deadline.is_some_and(|end| (self.now)() >= end) {
                return Err(crate::Error::Disconnected);
            }
            let message = match self.socket.read() {
                Ok(message) => message,
                // A signal that reaches this thread interrupts the socket read
                // without ending the stream, and a read that timed out before
                // its deadline has nothing yet: read again instead of calling
                // the connection lost. The deadline above still bounds the
                // wait; a read with no deadline is the attempt that ran out of
                // time.
                Err(tungstenite::Error::Io(error))
                    if error.kind() == std::io::ErrorKind::Interrupted
                        || (error.kind() == std::io::ErrorKind::WouldBlock
                            && deadline.is_some()) =>
                {
                    continue;
                }
                Err(error) => return Err(Error::from(error).into()),
            };
            match message {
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
        self.receive_reply(&id, (self.now)() + REQUEST_DEADLINE)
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
        visibility: impl Fn() -> Visibility,
        publish: &mut impl FnMut(Observed<'_>) -> Result<bool>,
    ) -> Result<()> {
        let roster = self.authenticate(pin)?;
        let clock = Arc::clone(&self.now);
        let began = clock();
        let mut now = move || clock().saturating_duration_since(began);
        self.follow_with(roster, publish, &visibility, &mut now)
    }

    #[cfg(all(test, any(target_os = "macos", target_os = "linux")))]
    fn follow(
        &mut self,
        roster: Roster,
        publish: &mut impl FnMut(Observed<'_>) -> Result<bool>,
    ) -> Result<()> {
        let clock = Arc::clone(&self.now);
        let began = clock();
        let mut now = move || clock().saturating_duration_since(began);
        self.follow_with(roster, publish, &|| Visibility::Shown, &mut now)
    }

    fn follow_with(
        &mut self,
        mut roster: Roster,
        publish: &mut impl FnMut(Observed<'_>) -> Result<bool>,
        visibility: &impl Fn() -> Visibility,
        now: &mut impl FnMut() -> Duration,
    ) -> Result<()> {
        let mut history = History::default();
        let mut initial = true;
        let mut moves = 0usize;
        loop {
            let Some(mut cache) = self.reconcile_full(
                &mut roster,
                publish,
                &mut history,
                &mut initial,
                &mut moves,
                now,
            )?
            else {
                return Ok(());
            };
            // A busy connection reconciles silently too, between its events.
            if !self.apply_events(
                &mut roster,
                publish,
                &mut history,
                &mut cache,
                now,
                visibility,
            )? {
                return Ok(());
            }
        }
    }

    // One full catalog pass, with the retry for a layout that moves under it.
    // The subscription is requested once per epoch, before the first scan; a
    // retry only re-reads, so it never replays that request. A mixed snapshot
    // is discarded and the last complete roster kept; the connection and its
    // independently verified streams are never released here. Returns `None`
    // when publish closed the epoch at a complete observation.
    fn reconcile_full(
        &mut self,
        roster: &mut Roster,
        publish: &mut impl FnMut(Observed<'_>) -> Result<bool>,
        history: &mut History,
        initial: &mut bool,
        moves: &mut usize,
        now: &mut impl FnMut() -> Duration,
    ) -> Result<Option<Cache>> {
        loop {
            let previous = std::mem::take(&mut roster.sessions);
            let (start, marks) = match self.refresh(roster, *initial && *moves == 0) {
                Ok(settled) => {
                    *moves = 0;
                    settled
                }
                Err(crate::Error::Control(Error::Moving)) if *moves < MOVING_RETRIES => {
                    roster.sessions = previous;
                    if *moves == 0 && !publish(Observed::Refreshing)? {
                        return Ok(None);
                    }
                    std::thread::sleep(moving_backoff(*moves));
                    *moves += 1;
                    continue;
                }
                Err(error) => return Err(error),
            };
            let cache = Cache {
                marks,
                reconciled: now(),
                start,
            };
            history.observe(roster)?;
            if (*initial || previous != roster.sessions) && !publish_bounded(roster, publish)? {
                return Ok(None);
            }
            *initial = false;
            return Ok(Some(cache));
        }
    }

    // Apply events as they arrive for as long as the connection stands. Return
    // true when a full catalog pass is due: creation, removal and ordering, a
    // spent rescan burst or the reconcile cadence. A detached label can change
    // silently even while events arrive, so the cadence bounds it; a quiet
    // device spends no catalog calls until it elapses. Request timeouts end the
    // epoch, idle windows never do. Return false when publish closed the epoch.
    fn apply_events(
        &mut self,
        roster: &mut Roster,
        publish: &mut impl FnMut(Observed<'_>) -> Result<bool>,
        history: &mut History,
        cache: &mut Cache,
        now: &mut impl FnMut() -> Duration,
        visibility: &impl Fn() -> Visibility,
    ) -> Result<bool> {
        loop {
            let mut refresh = false;
            let mut settled = false;
            for _ in 0..RESCANS_PER_SETTLE {
                match self.inbox.reconcile(roster, cache.start, &cache.marks)? {
                    // Creation, removal and ordering belong to one catalog read.
                    Outcome::Refresh => {
                        refresh = true;
                        settled = true;
                        break;
                    }
                    Outcome::Unchanged => {
                        settled = true;
                        break;
                    }
                    Outcome::Changed => {
                        if !publish_bounded(roster, publish)? {
                            return Ok(false);
                        }
                        settled = true;
                        break;
                    }
                    // A view change names its session, so re-read only that one
                    // and then settle the events that queued up behind it.
                    Outcome::Rescan(session) => {
                        match self.rescan(roster, &session, &mut cache.marks)? {
                            Rescanned::Refresh => {
                                refresh = true;
                                settled = true;
                                break;
                            }
                            Rescanned::Unchanged => {}
                            Rescanned::Changed => {
                                // The highest revision this connection published
                                // guards a restored session even after it leaves.
                                history.observe(roster)?;
                                if !publish_bounded(roster, publish)? {
                                    return Ok(false);
                                }
                            }
                        }
                    }
                }
            }
            // A burst that spent its rescan budget hands the rest to the catalog.
            if !settled {
                refresh = true;
            }
            if refresh || cache.due(now(), visibility()) {
                return Ok(true);
            }
            // An idle window, or the next frame, starts another pass over the queue.
            if let Some(text) = self.next()? {
                self.inbox.receive(&text, "")?;
            }
        }
    }

    // The next frame, or `None` for an idle window: nothing arrived before the
    // connection's read timeout. A partial frame survives an idle window.
    fn next(&mut self) -> Result<Option<tungstenite::Utf8Bytes>> {
        #[cfg(test)]
        if self.idle > 0 {
            self.idle -= 1;
            return Ok(None);
        }
        match self.text() {
            Err(crate::Error::Control(error)) if error.is_timeout() => Ok(None),
            result => result.map(Some),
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
    // Rex closes a hello it cannot serve with the policy code it also uses for
    // refused access. Only the reason it sends tells them apart, and a
    // revision refusal names the range the server speaks.
    let no_shared_revision = frame
        .as_ref()
        .filter(|frame| frame.reason.starts_with("no common API revision"))
        .map(|frame| crate::Span::from_close_reason(&frame.reason));
    match frame.map(|frame| frame.code) {
        None
        | Some(CloseCode::Normal | CloseCode::Away | CloseCode::Restart | CloseCode::Again) => {
            crate::Error::Disconnected
        }
        Some(CloseCode::Policy) => match no_shared_revision {
            Some(speaks) => crate::Error::NoSharedRevision(speaks),
            None => Error::Denied.into(),
        },
        Some(_) => Error::Invalid.into(),
    }
}
