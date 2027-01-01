// ABOUTME: Owns bounded Core stream inboxes and channel cleanup.
// ABOUTME: Exposes terminal attachments and event subscriptions with credit flow.
//! Stream channels: an attached terminal's bytes and a subscription's event
//! lines. The connection worker parks what arrives in a route's inbox and
//! never waits for its reader, so a stalled view cannot block channel 0 or
//! another stream; credit flows back only as the reader takes bytes.

use crate::{
    Error, Result, Violation,
    connection::{Shared, wake},
    event::{self, Lines, Notice},
    frame::{self, Kind, MAX_PAYLOAD},
    wire::{Display, Terminal},
};
use crossbeam_channel::{Receiver, Sender, TrySendError};
use serde::Deserialize;
use spaceport_backend::Size;
use std::{
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, AtomicU32, Ordering},
    },
    time::Duration,
};

/// Bytes a stream may hold before its reader takes them. The core grants
/// 256 KiB of credit and sends a fresh paint past 4 MiB of lag, so this is
/// only reached by a core that ignores credit.
pub const MAX_BUFFERED: usize = 8 << 20;
const MAX_RESIZES: usize = 4096;

/// Why a stream ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum End {
    /// The core closed the channel: the program ended, or it answered a detach.
    Closed(Closed),
    /// The connection to the core dropped; the program most likely still runs.
    Lost,
}

/// The core's reason for a CLOSE; every field is empty for a detach answer.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Closed {
    #[serde(default)]
    pub exit_code: Option<i32>,
    /// `exited`, `killed`, `server_stop`, ...
    #[serde(default)]
    pub reason: Option<String>,
}

impl Closed {
    fn parse(payload: &[u8]) -> Self {
        if payload.is_empty() {
            return Self::default();
        }
        serde_json::from_slice(payload).unwrap_or_default()
    }
}

/// What a stream delivered since the last read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Resize {
    /// The next DATA byte starts after this grid change.
    pub at: usize,
    pub size: Size,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Chunk {
    pub bytes: Vec<u8>,
    /// Grid changes interleaved with DATA at byte offsets.
    pub resizes: Vec<Resize>,
    /// Set once; nothing follows it.
    pub end: Option<End>,
}

#[derive(Default)]
struct Inbox {
    bytes: Vec<u8>,
    end: Option<End>,
    resizes: Vec<Resize>,
    taken_end: bool,
}

/// One channel's inbox and the wake signal its reader waits on.
pub(crate) struct Route {
    inbox: Mutex<Inbox>,
    pending_credit: AtomicU32,
    released: AtomicBool,
    resize_notifications: bool,
    wake: (Sender<()>, Receiver<()>),
}

impl Route {
    pub(crate) fn new(resize_notifications: bool) -> Self {
        Self {
            inbox: Mutex::default(),
            pending_credit: AtomicU32::new(0),
            released: AtomicBool::new(false),
            resize_notifications,
            wake: crossbeam_channel::bounded(1),
        }
    }

    /// Accumulates consumed bytes onto this route, saturating at `u32::MAX`.
    /// Returns `true` when pending credit moved from zero to non-zero.
    pub(crate) fn add_credit(&self, bytes: u32) -> bool {
        let mut current = self.pending_credit.load(Ordering::Relaxed);
        loop {
            let next = current.saturating_add(bytes);
            match self.pending_credit.compare_exchange_weak(
                current,
                next,
                Ordering::AcqRel,
                Ordering::Relaxed,
            ) {
                Ok(_) => return current == 0,
                Err(observed) => current = observed,
            }
        }
    }

    /// Takes all accumulated pending credit for this route.
    pub(crate) fn take_credit(&self) -> u32 {
        self.pending_credit.swap(0, Ordering::AcqRel)
    }

    pub(crate) fn mark_released(&self) {
        self.released.store(true, Ordering::Release);
    }

    pub(crate) fn is_released(&self) -> bool {
        self.released.load(Ordering::Acquire)
    }

    fn inbox(&self) -> MutexGuard<'_, Inbox> {
        self.inbox.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn signal(&self) {
        // A full signal already wakes the reader.
        let _ = self.wake.0.try_send(());
    }

    pub(crate) fn push(&self, bytes: &[u8]) -> Result<(), Violation> {
        let mut inbox = self.inbox();
        if inbox.end.is_some() {
            return Ok(());
        }
        if inbox.bytes.len() + bytes.len() > MAX_BUFFERED {
            return Err(Violation::PastCredit);
        }
        inbox.bytes.extend_from_slice(bytes);
        drop(inbox);
        self.signal();
        Ok(())
    }

    pub(crate) fn push_resize(&self, payload: &[u8]) -> Result<(), Violation> {
        let [col_low, col_high, row_low, row_high] = payload else {
            return Err(Violation::InvalidResize);
        };
        let size = Size::new(
            u16::from_le_bytes([*col_low, *col_high]),
            u16::from_le_bytes([*row_low, *row_high]),
        )
        .map_err(|_| Violation::InvalidResize)?;
        if !self.resize_notifications {
            return Err(Violation::UnexpectedResize);
        }
        let mut inbox = self.inbox();
        if inbox.end.is_some() {
            return Ok(());
        }
        let at = inbox.bytes.len();
        if let Some(last) = inbox.resizes.last_mut()
            && last.at == at
        {
            last.size = size;
        } else {
            if inbox.resizes.len() >= MAX_RESIZES {
                return Err(Violation::TooManyResizes);
            }
            inbox.resizes.push(Resize { at, size });
        }
        drop(inbox);
        self.signal();
        Ok(())
    }

    pub(crate) fn end(&self, end: End) {
        self.inbox().end.get_or_insert(end);
        self.signal();
    }

    /// Everything waiting, after at most `timeout` for something to arrive.
    fn take(&self, timeout: Duration) -> Chunk {
        let ready = |inbox: &Inbox| {
            !inbox.bytes.is_empty()
                || !inbox.resizes.is_empty()
                || (inbox.end.is_some() && !inbox.taken_end)
        };
        if !ready(&self.inbox()) {
            let _ = self.wake.1.recv_timeout(timeout);
        }
        let mut inbox = self.inbox();
        let bytes = std::mem::take(&mut inbox.bytes);
        let resizes = std::mem::take(&mut inbox.resizes);
        let end = if inbox.taken_end {
            None
        } else {
            inbox.end.clone()
        };
        inbox.taken_end |= end.is_some();
        Chunk {
            bytes,
            resizes,
            end,
        }
    }
}

/// The writing half every stream shares with its connection.
#[derive(Clone)]
pub(crate) struct Link {
    outbound: Sender<Vec<u8>>,
    wake: wake::Wake,
}

impl Link {
    pub(crate) fn new(outbound: Sender<Vec<u8>>, wake: wake::Wake) -> Self {
        Self { outbound, wake }
    }

    pub(crate) fn send(&self, channel: u32, kind: Kind, payload: &[u8]) -> Result<()> {
        let frame = frame::encode(channel, kind, payload)?;
        self.outbound.try_send(frame).map_err(|error| match error {
            TrySendError::Full(_) => Error::Busy,
            TrySendError::Disconnected(_) => Error::Lost,
        })?;
        // Only an accepted frame needs the worker; a full queue already has a
        // wake pending or owed.
        self.wake.wake();
        Ok(())
    }

    /// Ends the worker's wait now rather than at its idle cap.
    pub(crate) fn wake(&self) {
        self.wake.wake();
    }
}

/// A stream channel: reads take what arrived and give its credit back.
pub(crate) struct Stream {
    pub(crate) channel: u32,
    pub(crate) link: Link,
    pub(crate) route: Arc<Route>,
    /// Where dropping the stream records its release for the worker.
    pub(crate) shared: Arc<Shared>,
}

impl Stream {
    fn read(&self, timeout: Duration) -> Result<Chunk> {
        let chunk = self.route.take(timeout);
        if !chunk.bytes.is_empty() && chunk.end.is_none() {
            let credit = u32::try_from(chunk.bytes.len()).unwrap_or(u32::MAX);
            if self.shared.credit(self.channel, &self.route, credit) {
                self.link.wake();
            }
        }
        Ok(chunk)
    }
}

impl Drop for Stream {
    /// The worker writes the CLOSE behind this stream's queued frames; a
    /// destructor must not wait for a full queue or drop the close.
    fn drop(&mut self) {
        self.shared.release(self.channel, &self.route);
        // The release is recorded, so the worker can write its CLOSE now.
        self.link.wake();
    }
}

/// One attached terminal: its first paint and live output, and the viewer's
/// keys, size, focus, and display facts going back.
pub struct Attachment {
    resize_notifications: bool,
    stream: Stream,
    /// The terminal as it was when attached.
    pub terminal: Terminal,
}

impl Attachment {
    pub(crate) fn new(stream: Stream, terminal: Terminal, resize_notifications: bool) -> Self {
        Self {
            resize_notifications,
            stream,
            terminal,
        }
    }

    pub fn resize_notifications(&self) -> bool {
        self.resize_notifications
    }

    pub fn channel(&self) -> u32 {
        self.stream.channel
    }

    /// What arrived, waiting at most `timeout`. Blocking: worker threads only.
    pub fn read(&self, timeout: Duration) -> Result<Chunk> {
        self.stream.read(timeout)
    }

    /// Bytes for the program: keys already encoded for its modes.
    pub fn write(&self, bytes: &[u8]) -> Result<()> {
        bytes.chunks(MAX_PAYLOAD).try_for_each(|chunk| {
            self.stream
                .link
                .send(self.stream.channel, Kind::Data, chunk)
        })
    }

    pub fn resize(&self, cols: u16, rows: u16) -> Result<()> {
        let mut payload = [0; 4];
        payload[..2].copy_from_slice(&cols.to_le_bytes());
        payload[2..].copy_from_slice(&rows.to_le_bytes());
        self.stream
            .link
            .send(self.stream.channel, Kind::Resize, &payload)
    }

    pub fn focus(&self, focused: bool) -> Result<()> {
        self.stream
            .link
            .send(self.stream.channel, Kind::Focus, &[u8::from(focused)])
    }

    pub fn facts(&self, display: &Display) -> Result<()> {
        let payload = serde_json::to_vec(display)?;
        self.stream
            .link
            .send(self.stream.channel, Kind::Facts, &payload)
    }
}

/// Terminal events after a snapshot.
pub struct Subscription {
    ended: bool,
    lines: Lines,
    stream: Stream,
    /// Events after this sequence follow.
    pub seq: u64,
    /// Every matching terminal when the subscription started.
    pub terminals: Vec<Terminal>,
}

impl Subscription {
    pub(crate) fn new(stream: Stream, seq: u64, terminals: Vec<Terminal>) -> Self {
        Self {
            ended: false,
            lines: Lines::default(),
            stream,
            seq,
            terminals,
        }
    }

    /// The notices that arrived, waiting at most `timeout`. The stream
    /// ending is `Error::Lost`. Blocking: worker threads only.
    pub fn next(&mut self, timeout: Duration) -> Result<Vec<Notice>> {
        if self.ended {
            return Err(Error::Lost);
        }
        let chunk = self.stream.read(timeout)?;
        let mut notices = Vec::new();
        for line in self.lines.push(&chunk.bytes)? {
            match event::parse(&line) {
                Ok(Some(notice)) => notices.push(notice),
                Ok(None) => {}
                // One unreadable event must not end every later one.
                Err(error) => tracing::warn!(%error, "Skipped an unreadable herdr-core event"),
            }
        }
        self.ended = chunk.end.is_some();
        if self.ended && notices.is_empty() {
            return Err(Error::Lost);
        }
        Ok(notices)
    }
}

pub(crate) fn closed(payload: &[u8]) -> End {
    End::Closed(Closed::parse(payload))
}
