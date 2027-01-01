//! The channel behind `herdr-gpui <command>`: a Unix socket, or a named
//! pipe on Windows. A worker accepts connections and serves each on a
//! thread of its own, up to a bound: it reads one bounded request, hands it
//! to the UI through a bounded queue, and writes back the answer the UI
//! gives it. Waiting requests may take minutes, so connections cannot
//! share one thread.
#[cfg(windows)]
mod pipe;
#[cfg(unix)]
mod unix;

use crate::protocol::{ErrorCode, MAX_MESSAGE, Request, Response};
#[cfg(windows)]
use pipe as transport;
use std::{
    io::{self, BufRead, BufReader, Read, Write},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
        mpsc::{self, Receiver, SyncSender, TrySendError},
    },
    thread,
    time::{Duration, Instant},
};
use transport::Connection;
#[cfg(unix)]
use unix as transport;

const IO_TIMEOUT: Duration = Duration::from_secs(2);
/// How long a caller waits for the UI, which may be busy or have no window.
const ANSWER_TIMEOUT: Duration = Duration::from_secs(10);
/// Requests waiting for the UI. Each connection holds one, so this bounds
/// how many callers are answered `busy` rather than queued.
const QUEUE: usize = 4;
/// Connections served at once, waiting ones included.
const CONNECTIONS: usize = 8;

/// Where this user's app listens, given its state directory.
pub fn address(state: &Path) -> crate::Result<PathBuf> {
    transport::address(state)
}

#[cfg(any(windows, test))]
fn windows_pipe_name(sid: &str, isolated: Option<&Path>) -> PathBuf {
    let mut name = format!(r"\\.\pipe\spaceport-control-{sid}");
    if let Some(state) = isolated {
        // Normalize Windows path spelling before hashing an explicit state root.
        let state = state
            .to_string_lossy()
            .replace('/', r"\")
            .trim_end_matches('\\')
            .to_lowercase();
        // FNV-1a stays stable across processes and builds.
        let mut hash = 0xcbf2_9ce4_8422_2325_u64;
        for byte in state.as_bytes() {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x0100_0000_01b3);
        }
        name.push_str(&format!("-{hash:016x}"));
    }
    PathBuf::from(name)
}

/// How long the UI may take to answer `request`: one that waits for the
/// user, a page, or an event on purpose gets as long as it asked for.
fn answer_timeout(request: &Request) -> Duration {
    ANSWER_TIMEOUT + Duration::from_secs(request.wait_seconds())
}

/// A request waiting for the UI's answer.
pub struct Incoming {
    pub request: Request,
    reply: Arc<Mutex<Reply>>,
}

struct Reply {
    live: bool,
    sender: SyncSender<Response>,
}

pub enum Event {
    Request(Incoming),
}

impl Incoming {
    pub fn respond(self, response: Response) {
        let _ = self.try_respond(response);
    }

    pub fn is_live(&self) -> bool {
        self.reply
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .live
    }

    /// Return ownership if the worker stopped waiting.
    pub fn try_respond(self, response: Response) -> Result<(), Response> {
        let reply = self
            .reply
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if !reply.live {
            return Err(response);
        }
        reply
            .sender
            .try_send(response)
            .map_err(|error| match error {
                TrySendError::Full(response) | TrySendError::Disconnected(response) => response,
            })
    }
}

/// Owns the bound endpoint identity so cleanup only removes this server's
/// socket file.
#[derive(Clone, Debug)]
pub struct Lease {
    path: PathBuf,
    identity: transport::Identity,
}

impl Lease {
    /// Cleans up after the server when the app quits, only if `path` still
    /// names the socket bound by this server.
    pub fn release(&self) {
        transport::release_bound(&self.path, self.identity);
    }
}

pub struct Server {
    lease: Lease,
    requests: Receiver<Event>,
}

impl Server {
    /// Listens at `path`. Another live server keeps it and this one does
    /// not start.
    pub fn bind(path: &Path) -> crate::Result<Self> {
        let listener = transport::Listener::bind(path)?;
        let identity = listener.identity();
        let (sender, requests) = mpsc::sync_channel(QUEUE);
        // The worker blocks in accept for the life of the process. Nothing
        // joins it: the UI must never wait on it, and exit reclaims it.
        #[allow(
            clippy::cognitive_complexity,
            reason = "2026-12-22 tracing baseline: noq-udp's default tracing-log feature (via iroh) enables tracing/log workspace-wide on every target, complexity 26"
        )]
        thread::Builder::new()
            .name("control-socket".into())
            .spawn(move || {
                let open = Arc::new(AtomicUsize::new(0));
                loop {
                    let mut stream = match listener.accept() {
                        Ok(stream) => stream,
                        Err(error) => {
                            tracing::debug!(%error, "Control accept failed");
                            // A failure that repeats, such as a pipe instance
                            // that cannot be made, must not spin this thread.
                            thread::sleep(Duration::from_millis(100));
                            continue;
                        }
                    };
                    if let Err(error) = stream.prepare(IO_TIMEOUT) {
                        tracing::debug!(%error, "Control connection setup failed");
                        continue;
                    }
                    if open.fetch_add(1, Ordering::AcqRel) >= CONNECTIONS {
                        open.fetch_sub(1, Ordering::AcqRel);
                        refuse(&stream);
                        continue;
                    }
                    let (queue, done) = (sender.clone(), open.clone());
                    let spawned = thread::Builder::new()
                        .name("control-connection".into())
                        .spawn(move || {
                            serve(&stream, &queue);
                            done.fetch_sub(1, Ordering::AcqRel);
                        });
                    if let Err(error) = spawned {
                        tracing::debug!(%error, "Control connection thread failed");
                        open.fetch_sub(1, Ordering::AcqRel);
                    }
                }
            })?;
        Ok(Self {
            lease: Lease {
                path: path.to_owned(),
                identity,
            },
            requests,
        })
    }

    pub fn path(&self) -> &Path {
        &self.lease.path
    }

    pub fn lease(&self) -> Lease {
        self.lease.clone()
    }

    /// Requests that arrived since the last call.
    pub fn drain(&self) -> impl Iterator<Item = Event> + '_ {
        self.requests.try_iter()
    }

    /// The next request, waiting up to five seconds: for tests that play
    /// the UI.
    #[cfg(any(test, feature = "test-support"))]
    pub fn next(&self) -> Option<Incoming> {
        match self.requests.recv_timeout(Duration::from_secs(5)).ok()? {
            Event::Request(incoming) => Some(incoming),
        }
    }
}

/// Cleans up after the server at `path` when the app quits.
pub fn release(path: &Path) {
    transport::release(path);
}

/// A reader whose per-read timeout can be tightened to fit a total deadline.
trait TimedRead: Read {
    fn set_read_timeout(&self, timeout: Duration) -> io::Result<()>;
}

impl TimedRead for &Connection {
    fn set_read_timeout(&self, timeout: Duration) -> io::Result<()> {
        Connection::set_read_timeout(self, timeout)
    }
}

#[cfg(test)]
impl TimedRead for &[u8] {
    fn set_read_timeout(&self, _timeout: Duration) -> io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
impl TimedRead for io::Repeat {
    fn set_read_timeout(&self, _timeout: Duration) -> io::Result<()> {
        Ok(())
    }
}

struct DeadlineReader<R, N> {
    inner: R,
    deadline: Instant,
    now: N,
}

impl<R: TimedRead, N: FnMut() -> Instant> Read for DeadlineReader<R, N> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let remaining = self.deadline.saturating_duration_since((self.now)());
        if remaining.is_zero() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        match self
            .inner
            .set_read_timeout(remaining.max(Duration::from_micros(1)))
        {
            Ok(()) => {}
            // macOS returns EINVAL (InvalidInput) for SO_RCVTIMEO once the
            // peer has closed, even when unread bytes remain in the buffer.
            Err(error) if error.kind() == io::ErrorKind::InvalidInput => {}
            Err(error) => return Err(error),
        }
        match self.inner.read(buf) {
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                ) =>
            {
                Err(io::ErrorKind::TimedOut.into())
            }
            other => other,
        }
    }
}

/// Reads one line of at most `MAX_MESSAGE` bytes within `IO_TIMEOUT`, without
/// its newline.
#[cfg(test)]
fn read_line(reader: impl TimedRead) -> crate::Result<Vec<u8>> {
    read_line_with_timeout(reader, IO_TIMEOUT)
}

/// Reads one line of at most `MAX_MESSAGE` bytes within a single total
/// wall-clock `timeout`, without its newline.
fn read_line_with_timeout(reader: impl TimedRead, timeout: Duration) -> crate::Result<Vec<u8>> {
    read_line_before(reader, Instant::now() + timeout, Instant::now)
}

/// Reads one line of at most `MAX_MESSAGE` bytes before `deadline`, updating
/// the reader's per-read timeout to the remaining budget before each read.
fn read_line_before(
    reader: impl TimedRead,
    deadline: Instant,
    now: impl FnMut() -> Instant,
) -> crate::Result<Vec<u8>> {
    let mut line = Vec::new();
    let bounded = DeadlineReader {
        inner: reader,
        deadline,
        now,
    };
    BufReader::new(bounded.take(MAX_MESSAGE as u64 + 1)).read_until(b'\n', &mut line)?;
    if line.last() == Some(&b'\n') {
        line.pop();
    } else if line.len() > MAX_MESSAGE {
        return Err(crate::Error::MessageSize { limit: MAX_MESSAGE });
    }
    Ok(line)
}

fn write_line(mut writer: impl Write, message: &impl serde::Serialize) -> crate::Result<()> {
    let mut bytes = serde_json::to_vec(message)?;
    bytes.push(b'\n');
    writer.write_all(&bytes)?;
    writer.flush()?;
    Ok(())
}

fn answer(request: Request, queue: &SyncSender<Event>, stream: &Connection) -> Response {
    let timeout = answer_timeout(&request);
    let (sender, answer) = mpsc::sync_channel(1);
    let reply = Arc::new(Mutex::new(Reply { live: true, sender }));
    match queue.try_send(Event::Request(Incoming {
        request,
        reply: reply.clone(),
    })) {
        Ok(()) => {}
        Err(TrySendError::Full(_)) => {
            return Response::error(ErrorCode::Busy, "Spaceport is handling other requests");
        }
        Err(TrySendError::Disconnected(_)) => {
            return Response::error(ErrorCode::NoWindow, "Spaceport is shutting down");
        }
    }
    let until = Instant::now() + timeout;
    loop {
        if let Ok(response) = answer.recv_timeout(Duration::from_millis(50)) {
            return response;
        }
        if Instant::now() >= until || stream.peer_closed() {
            // No I/O under this lock. Serialize cancellation with try_respond,
            // retaining a response that raced the disconnect instead of dropping it.
            let mut reply = reply
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            reply.live = false;
            return answer.try_recv().unwrap_or_else(|_| {
                Response::error(ErrorCode::Timeout, "Spaceport did not answer in time")
            });
        }
    }
}

/// Answers a connection over the bound without reading it.
fn refuse(stream: &Connection) {
    let busy = Response::error(ErrorCode::Busy, "Spaceport is handling other requests");
    if let Err(error) = write_line(stream, &busy) {
        tracing::debug!(%error, "Control refusal failed");
    }
}

/// Serves one request on a connection whose timeouts are already set.
fn serve(stream: &Connection, queue: &SyncSender<Event>) {
    let request = read_line_with_timeout(stream, IO_TIMEOUT)
        .and_then(|line| Ok(serde_json::from_slice::<Request>(&line)?));
    let response = match request {
        Ok(request) => {
            if let Err(error) = stream.watch(true) {
                tracing::debug!(%error, "Control disconnect monitoring failed");
                return;
            }
            answer(request, queue, stream)
        }
        Err(error) => Response::error(ErrorCode::InvalidRequest, error.to_string()),
    };
    finish_response(stream, response);
}

/// Whether an answer fits the bound the caller reads with, newline included.
fn fits(response: &Response) -> bool {
    serde_json::to_vec(response).is_ok_and(|bytes| bytes.len() < MAX_MESSAGE)
}

fn finish_response(stream: &Connection, response: Response) {
    // A feature that would send more is refused here rather than cut off
    // mid-line.
    let response = if fits(&response) {
        response
    } else {
        tracing::warn!("Control answer over {MAX_MESSAGE} bytes refused");
        Response::error(
            ErrorCode::Failed,
            format!("Spaceport's answer is larger than {MAX_MESSAGE} bytes"),
        )
    };
    let written = stream
        .watch(false)
        .map_err(crate::Error::from)
        .and_then(|()| write_line(stream, &response));
    if let Err(error) = written {
        tracing::debug!(%error, "Control response failed");
    }
}

/// Sends one request to the server at `path` and returns its answer.
pub fn call(path: &Path, request: &Request) -> crate::Result<Response> {
    // The server waits this long for the UI before answering.
    let read_timeout = answer_timeout(request) + IO_TIMEOUT;
    let stream = transport::connect(path, IO_TIMEOUT, read_timeout)?;
    write_line(&stream, request)?;
    let line = read_line_with_timeout(&stream, read_timeout)?;
    if line.is_empty() {
        return Err(crate::Error::NoResponse);
    }
    // Check a status answer's protocol before decoding the rest: a newer
    // app's status may carry fields this command line cannot read.
    let response: serde_json::Value = serde_json::from_slice(&line)?;
    if response.get("status").and_then(serde_json::Value::as_str) == Some("status")
        && let Some(protocol) = response.get("protocol").and_then(serde_json::Value::as_u64)
        && protocol != u64::from(crate::protocol::PROTOCOL_VERSION)
    {
        return Err(crate::Error::Rejected {
            code: ErrorCode::Unsupported,
            message: format!(
                "Spaceport speaks control protocol {protocol}, but this command line speaks {}; update the older of the two",
                crate::protocol::PROTOCOL_VERSION
            ),
        });
    }
    Ok(serde_json::from_value(response)?)
}

#[cfg(any(test, feature = "test-support"))]
pub mod test_support;
#[cfg(test)]
mod tests;
#[cfg(any(test, feature = "test-support"))]
pub use test_support::address as test_address;
