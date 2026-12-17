// ABOUTME: Record the text frames of one control exchange as they cross a stream.
// ABOUTME: Read both directions with the same decoder the replay peer uses.
//!
//! A recording is the raw material of a [`Fixture`](super::Fixture): wrap the
//! stream a control client opens, let one observation run, and the frames that
//! crossed it are there to be committed beside the identity the client verified.
//! Nothing here waits, spawns or reconnects; a frame is recorded once its bytes
//! have arrived.

use super::fixture::{Direction, Frame};
use std::{
    cell::RefCell,
    collections::VecDeque,
    io::{self, ErrorKind, Read, Write},
    rc::Rc,
};
use tungstenite::{Message, WebSocket, protocol::Role};

/// The client's half of the stream: the frames it writes.
const CLIENT: usize = 0;
/// The server's half: the frames it sends.
const SERVER: usize = 1;
/// The end of an HTTP upgrade, which both ends speak before any frame.
const HEAD_END: &[u8] = b"\r\n\r\n";

/// The frames a [`Recording`] has taken so far, readable while it runs.
#[derive(Clone, Default)]
pub struct Recorded(Rc<RefCell<Vec<Frame>>>);

impl Recorded {
    /// Every frame that crossed the stream, in the order it did.
    pub fn frames(&self) -> Vec<Frame> {
        self.0.borrow().clone()
    }
}

/// A stream that keeps the control frames that cross it.
pub struct Recording<S> {
    /// The client's bytes, decoded from the server's side: it masks them.
    client: WebSocket<Queue>,
    /// Whether each direction's HTTP upgrade has gone by, client first.
    framed: [bool; 2],
    frames: Rc<RefCell<Vec<Frame>>>,
    inner: S,
    /// The server's bytes, decoded from the client's side.
    server: WebSocket<Queue>,
    wire: [Rc<RefCell<VecDeque<u8>>>; 2],
}

impl<S> Recording<S> {
    /// Wrap the stream a control client is about to open.
    pub fn new(stream: S) -> (Self, Recorded) {
        let wire: [Rc<RefCell<VecDeque<u8>>>; 2] = Default::default();
        let queue = |side: usize| Queue(wire[side].clone());
        let frames = Recorded::default();
        let recording = Self {
            client: WebSocket::from_raw_socket(queue(CLIENT), Role::Server, None),
            framed: [false, false],
            frames: frames.0.clone(),
            inner: stream,
            server: WebSocket::from_raw_socket(queue(SERVER), Role::Client, None),
            wire,
        };
        (recording, frames)
    }
}

impl<S: Read> Read for Recording<S> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let taken = self.inner.read(buf)?;
        if taken > 0 {
            self.record(SERVER, &buf[..taken]);
        }
        Ok(taken)
    }
}

impl<S: Write> Write for Recording<S> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let written = self.inner.write(buf)?;
        if written > 0 {
            self.record(CLIENT, &buf[..written]);
        }
        Ok(written)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

impl<S> Recording<S> {
    /// Take the HTTP upgrade out of one direction, then keep what it framed.
    fn record(&mut self, side: usize, bytes: &[u8]) {
        let mut wire = self.wire[side].borrow_mut();
        wire.extend(bytes);
        if !self.framed[side] {
            // An upgrade is not a frame: a fixture starts after both ends
            // have spoken it.
            let head = wire
                .iter()
                .copied()
                .collect::<Vec<u8>>()
                .windows(HEAD_END.len())
                .position(|window| window == HEAD_END);
            let Some(head) = head else {
                return;
            };
            wire.drain(..head + HEAD_END.len());
            self.framed[side] = true;
        }
        drop(wire);
        let direction = if side == CLIENT {
            Direction::Out
        } else {
            Direction::In
        };
        loop {
            // A partial frame waits for the rest of its bytes; a frame the
            // decoder refuses is one the exchange has already ended on.
            let socket = if side == CLIENT {
                &mut self.client
            } else {
                &mut self.server
            };
            let Ok(message) = socket.read() else {
                return;
            };
            if let Message::Text(text) = message {
                self.frames.borrow_mut().push(Frame {
                    at: None,
                    direction,
                    text: text.to_string(),
                });
            }
        }
    }
}

/// The bytes one decoder has not read yet.
struct Queue(Rc<RefCell<VecDeque<u8>>>);

impl Read for Queue {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let mut wire = self.0.borrow_mut();
        if buf.is_empty() || wire.is_empty() {
            return Err(io::Error::from(ErrorKind::WouldBlock));
        }
        let taken = wire.len().min(buf.len());
        for (slot, byte) in buf.iter_mut().zip(wire.drain(..taken)) {
            *slot = byte;
        }
        Ok(taken)
    }
}

impl Write for Queue {
    /// A decoder answers a ping by itself; a recording keeps only text.
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
