// ABOUTME: Stand in for a Rex server on one in-memory stream, frame for frame.
// ABOUTME: Apply the planned fault at its checkpoint and journal every client write.

use super::error::{Error, Result};
use super::fixture::{Direction, Fixture};
use super::plan::{Fault, Injection, Plan};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::io::{self, ErrorKind, Read, Write};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tungstenite::{
    Error as SocketError, Message,
    handshake::derive_accept_key,
    protocol::{Role, WebSocket},
};

/// A client frame that does not match the capture at the position it was expected.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mismatch {
    /// The capture holds no further client frame.
    Unexpected,
    /// The client's frame differs from the captured frame at this index.
    Frame(usize),
}

/// What the peer saw, read by the driver once the exchange ends.
#[derive(Default)]
pub(crate) struct Journal {
    pub(crate) handshakes: usize,
    pub(crate) mismatch: Option<Mismatch>,
    /// Receipts the capture still held when the exchange ended.
    pub(crate) receipts: usize,
    /// Whether the transport refused a write the capture expected.
    pub(crate) refused: bool,
    /// Client frames that matched the capture.
    pub(crate) writes: usize,
}

#[derive(Default)]
struct Wire {
    /// Bytes the peer wrote and the client has not read.
    to_client: VecDeque<u8>,
    /// Bytes the client wrote and the peer has not read.
    to_server: VecDeque<u8>,
}

type Shared = Rc<RefCell<Wire>>;

/// Silent turns a stream may wait out before it is closed: far more than any
/// capture needs, so only a clock that stopped moving reaches it.
const WAITS: usize = 8;

/// The replay's own clock: where the capture begins, moved on by the elapsed
/// time each delivered frame names. A control connection reads its deadlines
/// against it, so a replay never waits on the process clock.
#[derive(Clone)]
pub(crate) struct Clock(Arc<Mutex<Instant>>);

impl Clock {
    pub(crate) fn new() -> Self {
        Self(Arc::new(Mutex::new(Instant::now())))
    }

    fn advance(&self, by: Duration) {
        let mut at = self
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        // A frame's elapsed time is untrusted capture input: a value that
        // cannot be added leaves the clock where it stands instead of panicking.
        if let Some(moved) = at.checked_add(by) {
            *at = moved;
        }
    }

    fn now(&self) -> Instant {
        *self
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// The clock a control connection reads its deadlines against.
    pub(crate) fn reader(&self) -> Arc<dyn Fn() -> Instant + Send + Sync> {
        let clock = self.clone();
        Arc::new(move || clock.now())
    }
}

/// Serve a capture as the client's stream. Both ends live on the calling thread.
pub(crate) struct ReplayStream<'a> {
    peer: Peer<'a>,
    wire: Shared,
}

impl<'a> ReplayStream<'a> {
    /// Answer each written frame with the captured reply, at the capture's pace.
    pub(crate) fn connect(
        fixture: &'a Fixture,
        plan: &Plan,
        clock: Clock,
    ) -> Result<(Self, Rc<RefCell<Journal>>)> {
        let (steps, injection) = steps(fixture, plan)?;
        let wire = Shared::default();
        let journal = Rc::new(RefCell::new(Journal::default()));
        let peer = Peer {
            fixture,
            held: None,
            injection,
            journal: journal.clone(),
            shared: wire.clone(),
            socket: None,
            stage: Stage::Handshake,
            steps,
            cursor: 0,
            clock,
            waits: 0,
        };
        Ok((Self { peer, wire }, journal))
    }
}

impl Read for ReplayStream<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        loop {
            let taken = take(&mut self.wire.borrow_mut().to_client, buf);
            if taken > 0 {
                return Ok(taken);
            }
            match self.peer.advance() {
                Ready::Progress => continue,
                // A capture with nothing ready has waited out the client's own
                // deadline: the replay's clock steps past it, so the pending
                // request ends on time and no test reads a real clock.
                Ready::Waiting => {
                    if !self.peer.wait_out() {
                        return Ok(0);
                    }
                    return Err(io::Error::from(ErrorKind::WouldBlock));
                }
                Ready::Closed => return Ok(0),
            }
        }
    }
}

impl Write for ReplayStream<'_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if self.peer.refuse() {
            return Err(io::Error::new(
                ErrorKind::BrokenPipe,
                "the replay refused this write",
            ));
        }
        self.wire.borrow_mut().to_server.extend(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// What one walk of the capture can do next.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Ready {
    Closed,
    Progress,
    Waiting,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Stage {
    Closed,
    Exchanging,
    Handshake,
    Silent,
}

/// One position in the capture: a client frame to match, or a server frame to write.
#[derive(Clone, Copy, Debug)]
enum Step {
    Deliver(usize),
    Expect(usize),
}

struct Peer<'a> {
    cursor: usize,
    fixture: &'a Fixture,
    /// The capture's elapsed time, moved on by each frame either side crosses
    /// the wire with and by a stream that has nothing more to give.
    clock: Clock,
    /// Silent waits since the last progress. A stream that has said nothing for
    /// this long is closed instead of spinning should its clock stop moving.
    waits: usize,
    /// A receipt held for one turn, still unread when the exchange ends.
    held: Option<usize>,
    injection: Option<Injection>,
    journal: Rc<RefCell<Journal>>,
    shared: Shared,
    socket: Option<WebSocket<PeerSide>>,
    stage: Stage,
    steps: Vec<Step>,
}

/// The peer's half of the wire, read by the WebSocket decoder.
struct PeerSide(Shared);

impl<'a> Peer<'a> {
    fn advance(&mut self) -> Ready {
        match self.stage {
            Stage::Handshake => self.handshake(),
            Stage::Exchanging => self.exchange(),
            Stage::Silent => Ready::Waiting,
            Stage::Closed => Ready::Closed,
        }
    }

    fn handshake(&mut self) -> Ready {
        let Some(request) = self.request() else {
            return Ready::Waiting;
        };
        let Some(key) = header(&request, "sec-websocket-key") else {
            self.stage = Stage::Closed;
            return Ready::Closed;
        };
        let response = format!(
            "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n\
             Sec-WebSocket-Accept: {}\r\nSec-WebSocket-Protocol: {}\r\n\r\n",
            derive_accept_key(key.as_bytes()),
            crate::control::PROTOCOL,
        );
        self.push(response.as_bytes());
        self.journal.borrow_mut().handshakes += 1;
        self.socket = Some(WebSocket::from_raw_socket(
            PeerSide(self.shared.clone()),
            Role::Server,
            None,
        ));
        self.stage = Stage::Exchanging;
        Ready::Progress
    }

    fn exchange(&mut self) -> Ready {
        // A held receipt is offered on the next attempt, after one silent turn.
        if let Some(index) = self.held.take() {
            self.deliver(index);
            return Ready::Progress;
        }
        match self.receive() {
            Received::Closed => {
                self.stage = Stage::Closed;
                Ready::Closed
            }
            Received::Text(text) => {
                self.accept(&text);
                Ready::Progress
            }
            Received::Waiting => self.walk(),
        }
    }

    /// Write the captured server frames that come next, stopping at a client frame.
    fn walk(&mut self) -> Ready {
        let Some(Step::Deliver(index)) = self.steps.get(self.cursor).copied() else {
            return Ready::Waiting;
        };
        self.cursor += 1;
        match self.inject(index) {
            Some(ready) => ready,
            None => {
                self.deliver(index);
                Ready::Progress
            }
        }
    }

    /// Fire the planned fault, if this is the frame it belongs to.
    fn inject(&mut self, index: usize) -> Option<Ready> {
        let Injection { fault, frame } = self.injection?;
        if frame != index {
            return None;
        }
        let ready = match fault {
            Fault::HalfOpen => {
                self.stage = Stage::Silent;
                Ready::Waiting
            }
            Fault::LateReceipt => {
                self.held = Some(index);
                Ready::Waiting
            }
            Fault::Restart => {
                self.stage = Stage::Closed;
                Ready::Closed
            }
            Fault::Truncate { bytes } => {
                let encoded = frame_bytes(&self.fixture.frames[index].text);
                self.push(&encoded[..bytes.min(encoded.len())]);
                self.stage = Stage::Closed;
                Ready::Progress
            }
            // Losing a write and reordering the capture are decided on other paths.
            Fault::LossAfterWrite | Fault::LossBeforeWrite | Fault::Reorder => return None,
        };
        self.injection = None;
        self.journal.borrow_mut().receipts = usize::from(self.held.is_some());
        Some(ready)
    }

    fn deliver(&mut self, index: usize) {
        self.waits = 0;
        let after = self.fixture.frames[index].after_ms.unwrap_or(0);
        self.clock.advance(Duration::from_millis(after));
        self.push(&frame_bytes(&self.fixture.frames[index].text));
    }

    /// A stream that has nothing ready waits out one request deadline: the
    /// client's pending request ends on the clock the capture carries. A stream
    /// still waiting after [`WAITS`] silent turns is closed, so a clock that
    /// stopped moving fails the run instead of spinning it.
    fn wait_out(&mut self) -> bool {
        self.clock.advance(crate::control::REQUEST_DEADLINE);
        self.waits += 1;
        self.waits < WAITS
    }

    /// Match one written frame against the capture, and lose a reply after a lost write.
    fn accept(&mut self, text: &str) {
        let Some(Step::Expect(frame)) = self.steps.get(self.cursor).copied() else {
            self.mismatch(Mismatch::Unexpected);
            return;
        };
        self.cursor += 1;
        self.waits = 0;
        // A client frame's own elapsed time is part of the capture's pace too.
        let after = self.fixture.frames[frame].after_ms.unwrap_or(0);
        self.clock.advance(Duration::from_millis(after));
        let recorded = self.fixture.frames[frame].text.as_str();
        if !same_json(recorded, text) {
            self.mismatch(Mismatch::Frame(frame));
            return;
        }
        self.journal.borrow_mut().writes += 1;
        if self.injection.is_some_and(|injection| {
            injection.frame == frame && injection.fault == Fault::LossAfterWrite
        }) {
            // The request reached the server; the reply never comes back.
            self.injection = None;
            self.skip_delivery();
        }
    }

    fn skip_delivery(&mut self) {
        if matches!(self.steps.get(self.cursor), Some(Step::Deliver(_))) {
            self.cursor += 1;
        }
    }

    fn mismatch(&mut self, mismatch: Mismatch) {
        self.journal.borrow_mut().mismatch = Some(mismatch);
        self.stage = Stage::Closed;
    }

    /// Refuse the write the capture expects, if the plan loses it before it is sent.
    fn refuse(&mut self) -> bool {
        if self.stage != Stage::Exchanging {
            return false;
        }
        let Some(Step::Expect(frame)) = self.steps.get(self.cursor).copied() else {
            return false;
        };
        let Some(injection) = self.injection else {
            return false;
        };
        if injection.frame != frame || injection.fault != Fault::LossBeforeWrite {
            return false;
        }
        self.injection = None;
        self.stage = Stage::Closed;
        self.journal.borrow_mut().refused = true;
        true
    }

    /// Read one decoded client message without waiting for it.
    fn receive(&mut self) -> Received {
        let Some(socket) = self.socket.as_mut() else {
            return Received::Closed;
        };
        loop {
            match socket.read() {
                Ok(Message::Text(text)) => return Received::Text(text.to_string()),
                Ok(Message::Close(_)) => return Received::Closed,
                Ok(_) => {}
                Err(SocketError::Io(error)) if error.kind() == ErrorKind::WouldBlock => {
                    return Received::Waiting;
                }
                Err(_) => return Received::Closed,
            }
        }
    }

    /// Take the HTTP upgrade request once every byte of it has been written.
    fn request(&mut self) -> Option<String> {
        let mut wire = self.shared.borrow_mut();
        let written: Vec<u8> = wire.to_server.iter().copied().collect();
        let end = written.windows(4).position(|four| four == b"\r\n\r\n")? + 4;
        wire.to_server.drain(..end);
        Some(String::from_utf8_lossy(&written[..end]).into_owned())
    }

    fn push(&mut self, bytes: &[u8]) {
        self.shared.borrow_mut().to_client.extend(bytes);
    }
}

enum Received {
    Closed,
    Text(String),
    Waiting,
}

impl Read for PeerSide {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        let taken = take(&mut self.0.borrow_mut().to_server, buf);
        if taken == 0 {
            // The client has not written: the decoder keeps its partial frame.
            return Err(io::Error::from(ErrorKind::WouldBlock));
        }
        Ok(taken)
    }
}

impl Write for PeerSide {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.borrow_mut().to_client.extend(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// The capture as wire order: what the client must send, and what the server answers.
fn steps(fixture: &Fixture, plan: &Plan) -> Result<(Vec<Step>, Option<Injection>)> {
    let mut steps: Vec<Step> = fixture
        .frames
        .iter()
        .enumerate()
        .map(|(index, frame)| match frame.direction {
            Direction::In => Step::Deliver(index),
            Direction::Out => Step::Expect(index),
        })
        .collect();
    let Some(injection) = plan.injection(fixture)? else {
        return Ok((steps, None));
    };
    if injection.fault == Fault::Reorder {
        let from = position(&steps, injection.frame).ok_or(Error::Fault(injection.fault))?;
        let to = steps
            .iter()
            .enumerate()
            .skip(from + 1)
            .find(|(_, step)| matches!(step, Step::Deliver(_)))
            .map(|(index, _)| index)
            .ok_or(Error::Fault(injection.fault))?;
        steps.swap(from, to);
        return Ok((steps, None));
    }
    Ok((steps, Some(injection)))
}

fn position(steps: &[Step], frame: usize) -> Option<usize> {
    steps.iter().position(|step| match step {
        Step::Deliver(index) | Step::Expect(index) => *index == frame,
    })
}

/// Encode one unmasked server text message, so a truncated frame is byte-exact.
fn frame_bytes(text: &str) -> Vec<u8> {
    let payload = text.as_bytes();
    let mut bytes = Vec::with_capacity(payload.len() + 10);
    bytes.push(0x81);
    match payload.len() {
        len if len < 126 => bytes.push(len as u8),
        len if len <= u16::MAX as usize => {
            bytes.push(126);
            bytes.extend((len as u16).to_be_bytes());
        }
        len => {
            bytes.push(127);
            bytes.extend((len as u64).to_be_bytes());
        }
    }
    bytes.extend(payload);
    bytes
}

fn take(queue: &mut VecDeque<u8>, buf: &mut [u8]) -> usize {
    let taken = queue.len().min(buf.len());
    for (slot, byte) in buf.iter_mut().zip(queue.drain(..taken)) {
        *slot = byte;
    }
    taken
}

fn header<'a>(request: &'a str, name: &str) -> Option<&'a str> {
    request.lines().skip(1).find_map(|line| {
        let (key, value) = line.split_once(':')?;
        key.trim().eq_ignore_ascii_case(name).then(|| value.trim())
    })
}

// Compare what a message says, so a client that reformats a request still matches it.
fn same_json(recorded: &str, written: &str) -> bool {
    let recorded = serde_json::from_str::<serde_json::Value>(recorded).ok();
    recorded.is_some() && recorded == serde_json::from_str::<serde_json::Value>(written).ok()
}
