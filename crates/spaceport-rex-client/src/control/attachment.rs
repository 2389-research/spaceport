// ABOUTME: Bind a Mac terminal worker to a verified Rex session and block.
// ABOUTME: Keep user input on control and read paint only from the ticketed data stream.
use super::{Control, Error, Result, upgrade};
use crate::{device::Channel, surface::Stream};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use serde_json::{Value, json};
use spaceport_backend::{
    ClientMouseKind, ClientPaneInputEvent, Exit, KeyReporting, Refusal, Size, SurfaceUpdate,
};
use spaceport_terminal::{Damage, Emulator, Event, MouseEncoding, MouseReporting, Scroll};
use std::{
    os::unix::net::UnixStream,
    time::{Duration, Instant},
};
use tungstenite::{
    Message, WebSocket,
    protocol::{CloseFrame, frame::coding::CloseCode},
};

const DATA: &str = "rex.data.terminal.v1";
const LIMIT: usize = 65536;
const PAINT_BATCH: usize = 8;
const SYNC_TIMEOUT: Duration = Duration::from_millis(150);

#[cfg(test)]
mod tests;

/// A single attachment. Drop it on its worker, including after any failed call.
/// Closing both channels explicitly releases the claim without stopping the shell.
pub struct Terminal {
    data: Data,
    display: Stream,
    input_yielded: bool,
    keys: Option<KeyReporting>,
    last_hover: Option<(MouseReporting, MouseEncoding, String)>,
    mouse: Option<bool>,
    sync: Option<Instant>,
    target: Target,
}

struct Data {
    frame_ready: bool,
    read_timeout: Option<Duration>,
    socket: WebSocket<Channel>,
    tail: Option<tungstenite::Bytes>,
}

enum Drain {
    Command,
    WorkerInput,
    Paint,
}

struct Target {
    access: Access,
    block: String,
    client: String,
    control: Control<Channel>,
    session: String,
    window: Option<String>,
}

enum Access {
    Shared(std::sync::Weak<()>),
    Exclusive(Size),
}

fn close(ws: &mut WebSocket<Channel>) {
    let _ = ws.close(Some(CloseFrame {
        code: CloseCode::Normal,
        reason: Default::default(),
    }));
}

impl Drop for Data {
    fn drop(&mut self) {
        close(&mut self.socket);
    }
}

impl Drop for Target {
    fn drop(&mut self) {
        // A dropped SSH pipe leaves a lost client in Rex. Leave this session
        // explicitly while the transport is still owned by the worker.
        if matches!(self.access, Access::Shared(_)) && !self.client.is_empty() {
            let _ = self
                .control
                .call("session.detach", json!({"session_id":self.session}));
        }
        close(&mut self.control.socket);
    }
}

pub(super) fn check_members(body: &Value, client: &str) -> Result<()> {
    match body["clients"].as_array().map(Vec::as_slice) {
        Some([only]) if only["client_id"] == client => Ok(()),
        _ => Err(Error::Denied.into()),
    }
}

pub(super) fn check_owner(body: &Value, block: &str, client: &str) -> Result<()> {
    match body["blocks"].as_array().map(Vec::as_slice) {
        Some([only]) if only["block_id"] == block && only["owner"] == client => Ok(()),
        _ => Err(Error::Denied.into()),
    }
}

pub(super) fn hello(ticket: &str) -> Result<Vec<u8>> {
    let mut bytes = vec![1; 17];
    if URL_SAFE_NO_PAD
        .decode_slice(ticket, &mut bytes[1..])
        .map_err(|_| Error::Handshake)?
        != 16
    {
        return Err(Error::Handshake.into());
    }
    Ok(bytes)
}

pub(super) fn nonce(welcome: &[u8]) -> Result<u64> {
    if welcome.len() != 32 || welcome[0] != 0x81 || welcome[17..20] != [0; 3] {
        return Err(Error::Handshake.into());
    }
    let nonce = u64::from_le_bytes(welcome[24..].try_into().map_err(|_| Error::Handshake)?);
    if nonce == 0 {
        return Err(Error::Handshake.into());
    }
    Ok(nonce)
}

impl Target {
    fn call(&mut self, method: &'static str, payload: Value) -> Result<Value> {
        // Recheck selection before every request. Never replay an uncertain write.
        if let Access::Shared(selection) = &self.access
            && selection.strong_count() == 0
        {
            return Err(crate::Error::Disconnected);
        }
        let response = self.control.call(method, payload)?;
        self.control.inbox.discard_observations();
        response.decode()
    }

    fn check_membership(&mut self) -> Result<()> {
        let reply = self.call("session.list_clients", json!({"session_id":self.session}))?;
        if matches!(self.access, Access::Shared(_)) {
            let clients = reply["clients"].as_array().ok_or(Error::Invalid)?;
            if clients
                .iter()
                .filter(|c| c["client_id"] == self.client)
                .count()
                != 1
            {
                return Err(Error::Denied.into());
            }
            return Ok(());
        }
        check_members(&reply, &self.client)
    }

    fn method(&mut self, method: &'static str, args: Value) -> Result<Value> {
        self.call(
            method,
            json!({"session_id":self.session,"block_id":self.block,"args":args}),
        )
    }

    // Rex checks this connection's session membership when executing each action.
    fn shared_action(&mut self, action: &'static str, args: Value) -> Result<Value> {
        let mut envelope = self.call(
            "client.action",
            json!({
                "session_id":self.session, "block_id":self.block,
                "action":action, "args":args
            }),
        )?;
        Ok(envelope.get_mut("result").ok_or(Error::Invalid)?.take())
    }

    fn write(&mut self, text: &str) -> Result<()> {
        const WRITE: &str = "com.superlogical.terminal.write";
        let args = json!({"data":text});
        let reply = match self.access {
            Access::Shared(_) => self.shared_action(WRITE, args)?,
            Access::Exclusive(_) => {
                self.check_membership()?;
                self.method(WRITE, args)?
            }
        };
        if reply["bytes_written"].as_u64() != Some(text.len() as u64) {
            return Err(Error::Invalid.into());
        }
        Ok(())
    }

    fn join(&mut self) -> Result<Vec<u8>> {
        let attached = self.call("session.attach", json!({"session_id":self.session}))?;
        if attached["view"]["session_id"] != self.session {
            return Err(crate::Error::Identity);
        }
        self.client = attached["client_id"]
            .as_str()
            .filter(|id| crate::valid_id(id))
            .ok_or(Error::Invalid)?
            .to_owned();
        if matches!(self.access, Access::Shared(_)) {
            let view = self.control.verify_target(&self.session, &self.block)?;
            self.window = view
                .blocks
                .into_iter()
                .find(|block| block.block_id == self.block)
                .and_then(|block| block.window_id);
        }
        self.check_membership()?;
        let body = self.call("data.connect", json!({
            "session_id":self.session,"block_id":self.block,"subprotocol":DATA,"data_ref_id":"terminal"
        }))?;
        hello(body["ticket"].as_str().ok_or(Error::Handshake)?)
    }

    fn claim(&mut self) -> Result<()> {
        self.check_membership()?;
        let reply = self.call(
            "session.own_block",
            json!({
                "session_id":self.session,"block_ids":[self.block],"mode":"request"
            }),
        )?;
        check_owner(&reply, &self.block, &self.client)
    }
}

impl Control<Channel> {
    // Service control pings even when the program only produces output.
    pub(super) fn drain(&mut self) -> Result<()> {
        self.socket.get_ref().set_nonblocking(true)?;
        let mut pong_pending = false;
        let result = self.read_events(&mut pong_pending);
        self.socket.get_ref().set_nonblocking(false)?;
        result?;
        if pong_pending {
            self.socket.flush().map_err(Error::from)?;
        }
        Ok(())
    }

    fn read_events(&mut self, pong_pending: &mut bool) -> Result<()> {
        for _ in 0..32 {
            match self.socket.read().map_err(Error::from) {
                Err(err) if err.is_timeout() => return Ok(()),
                Err(err) => return Err(err.into()),
                Ok(Message::Ping(_)) => *pong_pending = true,
                Ok(Message::Pong(_)) => {}
                Ok(Message::Text(text)) => {
                    self.inbox.receive(&text, "")?;
                    self.inbox.discard_observations();
                }
                Ok(Message::Close(frame)) => return Err(super::closed(frame)),
                _ => return Err(Error::Invalid.into()),
            }
        }
        Ok(())
    }
}

impl Data {
    fn new(socket: WebSocket<Channel>) -> Self {
        Self {
            frame_ready: false,
            read_timeout: None,
            socket,
            tail: None,
        }
    }

    fn apply_read_timeout(&mut self, timeout: Duration) -> Result<()> {
        let timeout = timeout.max(Duration::from_micros(1));
        if self.read_timeout == Some(timeout) {
            return Ok(());
        }
        match self.socket.get_ref().set_read_timeout(Some(timeout)) {
            Ok(()) => {
                self.read_timeout = Some(timeout);
                Ok(())
            }
            // macOS returns EINVAL (`InvalidInput`) when setting `SO_RCVTIMEO`
            // on a socket whose peer already closed. Proceed so buffered frames
            // such as `ChildExited` are still read before EOF.
            Err(error) if error.kind() == std::io::ErrorKind::InvalidInput => Ok(()),
            Err(error) => Err(error.into()),
        }
    }

    // An end and another start can arrive in the same packet. Retain at most
    // the unread suffix of one bounded packet, without copying its payload.
    fn feed(&mut self, display: &mut Stream, bytes: tungstenite::Bytes) -> Result<()> {
        let Some(rest) = display.feed_frame(&bytes)? else {
            return Ok(());
        };
        self.frame_ready = true;
        if !rest.is_empty() {
            self.tail = Some(bytes.slice(bytes.len() - rest.len()..));
        }
        Ok(())
    }

    // Apply queued modes and notice transport loss before encoding a key.
    // False yields to painting before the worker considers the unsent input again.
    fn drain_ready(&mut self, display: &mut Stream, purpose: Drain) -> Result<bool> {
        // Input or a size query can already be queued before the first paint.
        if self.frame_ready && !matches!(purpose, Drain::Command) {
            return Ok(false);
        }
        self.socket.get_ref().set_nonblocking(true)?;
        let mut pong_pending = false;
        let result = self.drain(display, purpose, &mut pong_pending);
        self.socket.get_ref().set_nonblocking(false)?;
        let ready = result?;
        if pong_pending {
            self.socket.flush().map_err(Error::from)?;
        }
        Ok(ready)
    }

    fn drain(
        &mut self,
        display: &mut Stream,
        purpose: Drain,
        pong_pending: &mut bool,
    ) -> Result<bool> {
        let budget = match purpose {
            Drain::Command | Drain::WorkerInput => 32,
            // The blocking read already consumed one frame. Never wait for a batch.
            Drain::Paint => PAINT_BATCH - 1,
        };
        for _ in 0..budget {
            if display.exit_code.is_some() {
                return match purpose {
                    Drain::Command => Err(crate::Error::Disconnected),
                    Drain::WorkerInput | Drain::Paint => Ok(false),
                };
            }
            match self.read_frame(pong_pending) {
                Ok(Some(bytes)) => {
                    if matches!(purpose, Drain::Command) {
                        display.feed(&bytes)?;
                    } else {
                        self.feed(display, bytes)?;
                        if self.frame_ready {
                            return Ok(false);
                        }
                    }
                }
                Ok(None) => {}
                Err(crate::Error::Control(err)) if err.is_timeout() => return Ok(true),
                Err(err) => return Err(err),
            }
        }
        match purpose {
            Drain::Command => Err(Error::Backlog.into()),
            Drain::Paint | Drain::WorkerInput => Ok(false),
        }
    }

    fn read_frame(&mut self, pong_pending: &mut bool) -> Result<Option<tungstenite::Bytes>> {
        if let Some(tail) = self.tail.take() {
            return Ok(Some(tail));
        }
        match self.socket.read().map_err(Error::from)? {
            Message::Binary(bytes) if (1..=LIMIT).contains(&bytes.len()) => Ok(Some(bytes)),
            Message::Ping(_) => {
                *pong_pending = true;
                Ok(None)
            }
            Message::Pong(_) => Ok(None),
            Message::Close(frame) => Err(super::closed(frame)),
            _ => Err(Error::Invalid.into()),
        }
    }

    fn read(&mut self) -> Result<Option<tungstenite::Bytes>> {
        let mut pong_pending = false;
        let frame = self.read_frame(&mut pong_pending)?;
        if pong_pending {
            self.socket.flush().map_err(Error::from)?;
        }
        Ok(frame)
    }

    fn initial(&mut self, ticket: Vec<u8>) -> Result<Stream> {
        self.socket
            .send(Message::Binary(ticket.into()))
            .map_err(Error::from)?;
        let started = Instant::now();
        let mut stream: Option<Stream> = None;
        while started.elapsed() < Duration::from_secs(4) {
            let Some(bytes) = self.read()? else { continue };
            if let Some(display) = &mut stream {
                self.feed(display, bytes)?;
                if display.emulator().is_some() {
                    return stream.ok_or(Error::Invalid.into());
                }
            } else {
                stream = Some(Stream::new(nonce(&bytes)?)?);
            }
        }
        Err(crate::Error::Truncated)
    }
}

impl Terminal {
    /// Check the fresh session view before giving the worker its input queue.
    pub fn check_window(&self, expected: &str) -> Result<()> {
        if self.target.window.as_deref() != Some(expected) {
            return Err(crate::Error::Identity);
        }
        Ok(())
    }

    /// Join the selected terminal without claiming its size or changing remote focus.
    /// Both streams must come from the same freshly verified server instance.
    pub fn attach_shared(
        control: impl Into<Channel>,
        data: impl Into<Channel>,
        pin: &[u8],
        session: &str,
        block: &str,
        selection: std::sync::Weak<()>,
    ) -> Result<Self> {
        Self::connect(
            control.into(),
            data.into(),
            pin,
            session,
            block,
            Access::Shared(selection),
        )
    }

    /// Both sockets must be independent, bounded connections to the same verified test server.
    /// The caller selects the native IDs explicitly. Refuse any competing session member.
    pub fn attach(
        control: UnixStream,
        data: UnixStream,
        pin: &[u8],
        session: &str,
        block: &str,
        size: Size,
    ) -> Result<Self> {
        Self::connect(
            control.into(),
            data.into(),
            pin,
            session,
            block,
            Access::Exclusive(size),
        )
    }

    fn connect(
        control: Channel,
        data: Channel,
        pin: &[u8],
        session: &str,
        block: &str,
        access: Access,
    ) -> Result<Self> {
        let endpoint = super::Pin::decode(pin)?.endpoint;
        let mut control = Control::open_at(control, &endpoint)?;
        control.authenticate(pin)?;
        if !crate::valid_id(session) || !crate::valid_id(block) {
            return Err(crate::Error::Identity);
        }
        // Only the exclusive fixture needs a view before joining. On a shared
        // connection attach_all would authorize client.action even after detach.
        if matches!(access, Access::Exclusive(_)) {
            control.call("session.attach_all", json!({"event_scope":"session"}))?;
            if control.verify_target(session, block)?.member_count != 0 {
                return Err(Error::Denied.into());
            }
        }
        let mut target = Target {
            access,
            block: block.to_owned(),
            client: String::new(),
            control,
            session: session.to_owned(),
            window: None,
        };
        let ticket = target.join()?;
        let mut data = Data::new(upgrade(
            data,
            &super::websocket_url(&endpoint, "data"),
            DATA,
            LIMIT,
        )?);
        let display = data.initial(ticket)?;
        if display.exit_code.is_some() {
            return Err(crate::Error::Disconnected);
        }
        let mut terminal = Self {
            data,
            display,
            input_yielded: false,
            keys: None,
            last_hover: None,
            mouse: None,
            sync: None,
            target,
        };
        if let Access::Exclusive(size) = terminal.target.access {
            terminal.target.claim()?;
            spaceport_backend::Terminal::resize(&mut terminal, size)?;
        }
        Ok(terminal)
    }

    fn send_input(&mut self, input: &ClientPaneInputEvent) -> Result<()> {
        let emulator = self.display.emulator().ok_or(Error::Invalid)?;
        let text = encode(emulator, input)?;
        let previous = self.last_hover.take();
        if text.is_empty() {
            return Ok(());
        }
        if matches!(
            input,
            ClientPaneInputEvent::Mouse {
                kind: ClientMouseKind::Moved,
                ..
            }
        ) {
            let modes = emulator.modes();
            let current = (modes.mouse, modes.mouse_encoding, text);
            let changed = previous.as_ref() != Some(&current);
            if changed {
                self.target.write(&current.2)?;
            }
            self.last_hover = Some(current);
            return Ok(());
        }
        self.target.write(&text)
    }

    fn updates(&mut self) -> Result<Vec<SurfaceUpdate>> {
        self.data.frame_ready = false;
        let exit_code = self.display.exit_code;
        if std::mem::take(&mut self.display.sync_started) {
            self.sync = None;
        }
        let emulator = self.display.emulator().ok_or(Error::Invalid)?;
        if !emulator.sync_pending() {
            self.sync = None;
        } else if self.sync.get_or_insert_with(Instant::now).elapsed() >= SYNC_TIMEOUT
            || exit_code.is_some()
        {
            emulator.end_sync();
            self.sync = None;
        } else {
            // Graphics can advance the hidden cursor inside a synchronized
            // frame. Publish its text and tiles together at the boundary.
            if self.keys.is_none() {
                return Ok(Vec::new());
            }
            return Ok(self.display.take_graphics().into_iter().collect());
        }
        let mut updates = Vec::new();
        for event in emulator.take_events() {
            if let Event::Bell { .. } = event {
                updates.push(SurfaceUpdate::Bell);
            }
        }
        let modes = emulator.modes();
        if self
            .last_hover
            .as_ref()
            .is_some_and(|(reporting, encoding, _)| {
                *reporting != modes.mouse || *encoding != modes.mouse_encoding
            })
        {
            self.last_hover = None;
        }
        let keys = KeyReporting {
            every_key: modes.reports_every_key(),
            releases: modes.reports_key_releases(),
        };
        if self.keys.replace(keys) != Some(keys) {
            updates.push(SurfaceUpdate::KeyReporting(keys));
        }
        let reporting = modes.mouse != MouseReporting::Off;
        if self.mouse.replace(reporting) != Some(reporting) {
            updates.push(SurfaceUpdate::MouseReporting(reporting));
        }
        match emulator.take_damage() {
            Damage::Full(frame) => updates.push(SurfaceUpdate::Frame(frame)),
            damage if damage.is_empty() => {}
            Damage::Rows { rows, cursor } => updates.push(SurfaceUpdate::Rows { cursor, rows }),
        }
        if let Some(image) = self.display.take_graphics() {
            updates.push(image);
        }
        if let Some(code) = exit_code {
            updates.push(SurfaceUpdate::Ended(Exit {
                code: (code >= 0).then_some(code),
            }));
        }
        Ok(updates)
    }
}

fn encode(term: &mut Emulator, input: &ClientPaneInputEvent) -> Result<String> {
    // A queued drag can enter history before the UI sees the new offset.
    // Keep subsequent pointer events local, but release any earlier live press.
    let history = term.scroll_metrics().offset > 0;
    let bytes = if history
        && matches!(input, ClientPaneInputEvent::Mouse {kind, ..} if !matches!(kind, ClientMouseKind::Up(_)))
    {
        Vec::new()
    } else {
        term.encode(input)
    };
    if bytes.is_empty() {
        if let ClientPaneInputEvent::Mouse { kind, lines, .. } = input {
            let count = i32::from((*lines).max(1));
            match kind {
                ClientMouseKind::ScrollUp => term.scroll(Scroll::Lines(count)),
                ClientMouseKind::ScrollDown => term.scroll(Scroll::Lines(-count)),
                _ => {}
            }
        }
    } else if !matches!(input, ClientPaneInputEvent::Mouse { .. }) && history {
        term.scroll(Scroll::Bottom);
    }
    String::from_utf8(bytes).map_err(|_| Error::Invalid.into())
}

/// What a Rex answer that turns the size down means. Rex replies on a live
/// control channel, so a method this build does not know, or an action it
/// will not take for this block, leaves the attachment and its keys working.
/// A lost or unreadable channel is not a refusal: it ends the attachment.
fn refusal(error: &crate::Error) -> Option<Refusal> {
    match error {
        crate::Error::Control(Error::Unsupported) => Some(Refusal::Unsupported),
        crate::Error::Control(Error::Denied) => Some(Refusal::Denied),
        // Answered with a status this client reads by no name: the reply
        // proves the channel is alive, so only the size failed.
        crate::Error::Control(Error::Refused(_)) => Some(Refusal::Denied),
        _ => None,
    }
}

impl spaceport_backend::Terminal for Terminal {
    type Error = crate::Error;

    fn scroll_metrics(&mut self) -> Option<spaceport_backend::PaneSurfaceScrollMetrics> {
        let metrics = self.display.emulator()?.scroll_metrics();
        Some(spaceport_backend::PaneSurfaceScrollMetrics {
            offset_from_bottom: metrics.offset as u64,
            max_offset_from_bottom: metrics.history as u64,
            viewport_rows: u64::from(metrics.rows),
        })
    }

    fn scroll_to(&mut self, offset: u64) {
        if let Some(term) = self.display.emulator() {
            let metrics = term.scroll_metrics();
            let target = offset.min(metrics.history as u64);
            // Both offsets are bounded by the emulator's history limit.
            term.scroll(Scroll::Lines(target as i32 - metrics.offset as i32));
        }
    }

    fn input(&mut self, input: &ClientPaneInputEvent) -> Result<()> {
        self.data.drain_ready(&mut self.display, Drain::Command)?;
        self.send_input(input)
    }

    fn try_input(&mut self, input: &ClientPaneInputEvent) -> Result<bool> {
        // Give a busy stream one paint and a second bounded read for queued
        // mode changes. Continuous output must not require a quiet socket.
        let caught_up = self
            .data
            .drain_ready(&mut self.display, Drain::WorkerInput)?;
        // Yield without writing. The worker consumes Ended and discards the deferred key.
        if self.display.exit_code.is_some() {
            return Ok(false);
        }
        if !caught_up && !self.input_yielded {
            self.input_yielded = true;
            return Ok(false);
        }
        self.input_yielded = false;
        self.send_input(input).map(|()| true)
    }

    fn resize(&mut self, size: Size) -> Result<()> {
        const SIZE: &str = "com.superlogical.terminal.size";
        const RESIZE: &str = "com.superlogical.terminal.resize";
        if size.cols() < 2 {
            return Err(Error::Invalid.into());
        }
        let args = json!({"columns":size.cols(),"rows":size.rows()});
        if matches!(self.target.access, Access::Shared(_)) {
            // Unlike a key, a size request does not depend on the latest VT modes.
            self.data.drain_ready(&mut self.display, Drain::Paint)?;
            if self.display.exit_code.is_some() {
                // The final grid belongs to the exited program. Leave it intact for next().
                return Ok(());
            }
            let dimensions = self.target.shared_action(SIZE, json!({}))?;
            // Never claim the block. Rex defers a racing request if another client takes it.
            if dimensions.get("owner") == Some(&Value::Null)
                && (dimensions["columns"] != size.cols() || dimensions["rows"] != size.rows())
            {
                self.target.shared_action(RESIZE, args)?;
            }
            return Ok(());
        }
        self.data.drain_ready(&mut self.display, Drain::Command)?;
        self.target.check_membership()?;
        let dimensions = self.target.method(SIZE, json!({}))?;
        if dimensions["owner"] != self.target.client {
            return Err(Error::Denied.into());
        }
        self.target.method(RESIZE, args)?;
        // Only the ordered data-channel resize may change the emulator.
        Ok(())
    }

    fn resize_refused(&self, error: &crate::Error) -> Option<Refusal> {
        refusal(error)
    }

    fn focus(&mut self, focused: bool) -> Result<()> {
        if matches!(self.target.access, Access::Shared(_)) {
            return Ok(());
        }
        self.data.drain_ready(&mut self.display, Drain::Command)?;
        self.target.check_membership()?;
        self.target.call(
            "block.event",
            json!({
                "session_id":self.target.session,"block_id":self.target.block,
                "event":{"type":"focus","payload":{"action":if focused{"in"}else{"out"}}}
            }),
        )?;
        Ok(())
    }

    fn next(&mut self, timeout: Duration) -> Result<Vec<SurfaceUpdate>> {
        // An exit observed during a command survives the control stream closing.
        if self.display.exit_code.is_some() {
            return self.updates();
        }
        // Yield to data after each control batch. A full batch is not a sequence gap.
        self.target.control.drain()?;
        let pending = self.updates()?;
        if !pending.is_empty() {
            return Ok(pending);
        }
        if self.data.tail.is_none() {
            self.data.apply_read_timeout(timeout)?;
        }
        match self.data.read() {
            Ok(Some(bytes)) => {
                self.data.feed(&mut self.display, bytes)?;
                self.data.drain_ready(&mut self.display, Drain::Paint)?;
            }
            Ok(None) => {}
            Err(crate::Error::Control(err)) if err.is_timeout() => {}
            Err(err) => return Err(err),
        }
        self.updates()
    }
}
