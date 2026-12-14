// ABOUTME: Attach a private Mac qualification worker to one verified Rex terminal.
// ABOUTME: Keep user input on control and read paint only from the ticketed data stream.
use super::{Control, Error, Result, upgrade};
use crate::surface::Stream;
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use serde_json::{Value, json};
use spaceport_backend::{
    ClientMouseKind, ClientPaneInputEvent, Exit, KeyReporting, Size, SurfaceUpdate,
};
use spaceport_terminal::{Damage, Emulator, Event, MouseReporting, Scroll};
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
const SYNC_TIMEOUT: Duration = Duration::from_millis(150);

#[cfg(test)]
mod tests;

/// A single attachment. Drop it on its worker, including after any failed call.
/// Closing both channels explicitly releases the claim without stopping the shell.
pub struct Terminal {
    data: Data,
    display: Stream,
    keys: Option<KeyReporting>,
    mouse: Option<bool>,
    sync: Option<Instant>,
    target: Target,
}

struct Data(WebSocket<UnixStream>);

struct Target {
    block: String,
    client: String,
    control: Control<UnixStream>,
    session: String,
}

fn close(ws: &mut WebSocket<UnixStream>) {
    let _ = ws.close(Some(CloseFrame {
        code: CloseCode::Normal,
        reason: Default::default(),
    }));
}

impl Drop for Data {
    fn drop(&mut self) {
        close(&mut self.0);
    }
}

impl Drop for Target {
    fn drop(&mut self) {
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
        let response = self.control.call(method, payload)?;
        self.control.inbox.discard_observations();
        response.decode()
    }

    fn exclusive(&mut self) -> Result<()> {
        let reply = self.call("session.list_clients", json!({"session_id":self.session}))?;
        check_members(&reply, &self.client)
    }

    fn method(&mut self, method: &'static str, args: Value) -> Result<Value> {
        self.call(
            method,
            json!({"session_id":self.session,"block_id":self.block,"args":args}),
        )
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
        self.exclusive()?;
        let body = self.call("data.connect", json!({
            "session_id":self.session,"block_id":self.block,"subprotocol":DATA,"data_ref_id":"terminal"
        }))?;
        hello(body["ticket"].as_str().ok_or(Error::Handshake)?)
    }

    fn claim(&mut self) -> Result<()> {
        self.exclusive()?;
        let reply = self.call(
            "session.own_block",
            json!({
                "session_id":self.session,"block_ids":[self.block],"mode":"request"
            }),
        )?;
        check_owner(&reply, &self.block, &self.client)
    }

    // Service control pings even when the program only produces output.
    fn drain(&mut self) -> Result<()> {
        self.control.socket.get_ref().set_nonblocking(true)?;
        let result = self.read_events();
        self.control.socket.get_ref().set_nonblocking(false)?;
        result
    }

    fn read_events(&mut self) -> Result<()> {
        for _ in 0..32 {
            match self.control.socket.read().map_err(Error::from) {
                Err(err) if err.is_timeout() => return Ok(()),
                Err(err) => return Err(err.into()),
                Ok(Message::Ping(_)) => self.control.socket.flush().map_err(Error::from)?,
                Ok(Message::Pong(_)) => {}
                Ok(Message::Text(text)) => {
                    self.control.inbox.receive(&text, "")?;
                    self.control.inbox.discard_observations();
                }
                _ => return Err(crate::Error::Disconnected),
            }
        }
        Err(Error::Backlog.into())
    }
}

impl Data {
    // Apply queued modes and notice transport loss before encoding a key.
    // Never guess at the screen if a busy sender exhausts this bounded batch.
    fn before_command(&mut self, display: &mut Stream) -> Result<()> {
        self.0.get_ref().set_nonblocking(true)?;
        let result = self.drain(display);
        self.0.get_ref().set_nonblocking(false)?;
        result
    }

    fn drain(&mut self, display: &mut Stream) -> Result<()> {
        for _ in 0..32 {
            if display.exit_code.is_some() {
                return Err(crate::Error::Disconnected);
            }
            match self.read() {
                Ok(Some(bytes)) => display.feed(&bytes)?,
                Ok(None) => {}
                Err(crate::Error::Control(err)) if err.is_timeout() => return Ok(()),
                Err(err) => return Err(err),
            }
        }
        Err(Error::Backlog.into())
    }

    fn read(&mut self) -> Result<Option<tungstenite::Bytes>> {
        match self.0.read().map_err(Error::from)? {
            Message::Binary(bytes) if (1..=LIMIT).contains(&bytes.len()) => Ok(Some(bytes)),
            Message::Ping(_) => {
                self.0.flush().map_err(Error::from)?;
                Ok(None)
            }
            Message::Pong(_) => Ok(None),
            Message::Close(_) => Err(crate::Error::Disconnected),
            _ => Err(Error::Invalid.into()),
        }
    }

    fn initial(&mut self, ticket: Vec<u8>) -> Result<Stream> {
        self.0
            .send(Message::Binary(ticket.into()))
            .map_err(Error::from)?;
        let started = Instant::now();
        let mut stream: Option<Stream> = None;
        while started.elapsed() < Duration::from_secs(4) {
            let Some(bytes) = self.read()? else { continue };
            if let Some(display) = &mut stream {
                display.feed(&bytes)?;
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
        let mut control = Control::open(control)?;
        control.authenticate(pin)?;
        control.verify_target(session, block)?;
        let mut target = Target {
            block: block.to_owned(),
            client: String::new(),
            control,
            session: session.to_owned(),
        };
        let ticket = target.join()?;
        let mut data = Data(upgrade(data, "ws://localhost/api/data", DATA, LIMIT)?);
        let display = data.initial(ticket)?;
        if display.exit_code.is_some() {
            return Err(crate::Error::Disconnected);
        }
        target.claim()?;
        let mut terminal = Self {
            data,
            display,
            keys: None,
            mouse: None,
            sync: None,
            target,
        };
        spaceport_backend::Terminal::resize(&mut terminal, size)?;
        Ok(terminal)
    }

    fn updates(&mut self) -> Result<Vec<SurfaceUpdate>> {
        let exit_code = self.display.exit_code;
        let emulator = self.display.emulator().ok_or(Error::Invalid)?;
        if !emulator.sync_pending() {
            self.sync = None;
        } else if self.sync.get_or_insert_with(Instant::now).elapsed() >= SYNC_TIMEOUT
            || exit_code.is_some()
        {
            emulator.end_sync();
            self.sync = None;
        }
        let mut updates = Vec::new();
        for event in emulator.take_events() {
            if let Event::Bell { .. } = event {
                updates.push(SurfaceUpdate::Bell);
            }
        }
        let modes = emulator.modes();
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
        if let Some(code) = exit_code {
            updates.push(SurfaceUpdate::Ended(Exit {
                code: (code >= 0).then_some(code),
            }));
        }
        Ok(updates)
    }
}

fn encode(term: &mut Emulator, input: &ClientPaneInputEvent) -> Result<String> {
    let bytes = term.encode(input);
    if bytes.is_empty() {
        if let ClientPaneInputEvent::Mouse { kind, lines, .. } = input {
            let count = i32::from((*lines).max(1));
            match kind {
                ClientMouseKind::ScrollUp => term.scroll(Scroll::Lines(count)),
                ClientMouseKind::ScrollDown => term.scroll(Scroll::Lines(-count)),
                _ => {}
            }
        }
    } else if !matches!(input, ClientPaneInputEvent::Mouse { .. })
        && term.scroll_metrics().offset > 0
    {
        term.scroll(Scroll::Bottom);
    }
    String::from_utf8(bytes).map_err(|_| Error::Invalid.into())
}

impl spaceport_backend::Terminal for Terminal {
    type Error = crate::Error;

    fn input(&mut self, input: &ClientPaneInputEvent) -> Result<()> {
        self.data.before_command(&mut self.display)?;
        let text = encode(self.display.emulator().ok_or(Error::Invalid)?, input)?;
        if text.is_empty() {
            return Ok(());
        }
        self.target.exclusive()?;
        let reply = self
            .target
            .method("com.superlogical.terminal.write", json!({"data":text}))?;
        if reply["bytes_written"].as_u64() != Some(text.len() as u64) {
            return Err(Error::Invalid.into());
        }
        Ok(())
    }

    fn resize(&mut self, size: Size) -> Result<()> {
        if size.cols() < 2 {
            return Err(Error::Invalid.into());
        }
        self.data.before_command(&mut self.display)?;
        self.target.exclusive()?;
        let dimensions = self
            .target
            .method("com.superlogical.terminal.size", json!({}))?;
        if dimensions["owner"] != self.target.client {
            return Err(Error::Denied.into());
        }
        self.target.method(
            "com.superlogical.terminal.resize",
            json!({"columns":size.cols(),"rows":size.rows()}),
        )?;
        // Only the ordered data-channel resize may change the emulator.
        Ok(())
    }

    fn focus(&mut self, focused: bool) -> Result<()> {
        self.data.before_command(&mut self.display)?;
        self.target.exclusive()?;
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
        self.target.drain()?;
        let pending = self.updates()?;
        if !pending.is_empty() {
            return Ok(pending);
        }
        self.data
            .0
            .get_ref()
            .set_read_timeout(Some(timeout.max(Duration::from_micros(1))))?;
        match self.data.read() {
            Ok(Some(bytes)) => self.display.feed(&bytes)?,
            Ok(None) => {}
            Err(crate::Error::Control(err)) if err.is_timeout() => {}
            Err(err) => return Err(err),
        }
        self.updates()
    }
}
