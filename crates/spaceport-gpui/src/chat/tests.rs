// ABOUTME: Exercises chat attachment, agent discovery and session transitions.
// ABOUTME: Shares isolated protocol fixtures across focused chat regression modules.
use super::*;
use spaceport_chat_protocol::{
    ByeReason, Change, ClientMessage, Cursor, Entry, EntryId, EntryKind, ServerMessage, Status,
    Transcript, VERSION, read_frame, write_frame,
};
use spaceport_client::private_endpoint::{Closer, Connection, Listener, Reader, Writer};
use std::{
    io,
    io::{Read, Write},
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

mod activity;
mod attachment_delivery;
mod attachments;
mod chats;
mod code;
mod composer;
mod controls;
pub(crate) mod core_panes;
#[cfg(unix)]
mod core_spawn_identity;
mod delivery_ui;
mod discovery;
mod disguised_links;
mod document_text;
mod draft_store;
mod embeds;
mod en_xa;
mod ended_focus;
mod entry;
mod feature;
mod file_links;
mod focus_landing;
mod glide;
mod history;
mod ia;
mod identity;
mod imessage;
mod jump;
mod layouts;
mod link;
mod menus;
mod notices;
mod observed_status;
mod observer_program;
mod opencode;
mod outgoing;
pub(crate) mod overlay;
mod pasted;
mod pinned;
mod question_forms;
mod questions;
mod queue_copy;
mod queue_hold;
mod rail_close;
mod reading;
mod recall;
mod relocale;
mod running;
mod search;
mod selection;
mod source;
#[cfg(unix)]
mod spaceport_discovery;
mod start;
mod start_branding;
mod stop;
mod subagents;
mod terminal_input;
mod timeline;
mod tool_detail;
mod tool_glance;
mod tool_indent;
mod tool_liveness;
mod typography;
mod uploads;
mod user_messages;
mod viewer;
mod visual;
mod widget_metric;
mod widget_toggle;
mod widgets;
mod width;
mod working;
mod zoom;

/// How long a test waits on a worker or a socket before failing.
const WAIT: Duration = Duration::from_secs(5);

fn epoch(n: u128) -> uuid::Uuid {
    uuid::Uuid::from_u128(n)
}

fn cursor(n: u128, seq: u64) -> Cursor {
    Cursor {
        epoch: epoch(n),
        seq,
    }
}

fn welcome() -> ServerMessage {
    ServerMessage::Welcome {
        agent: "Claude".into(),
        pane: Some("p1".into()),
        questions: None,
        version: VERSION,
    }
}

fn agent(id: u64, text: &str) -> Entry {
    Entry {
        id: EntryId(id),
        kind: EntryKind::Agent { text: text.into() },
    }
}

fn snapshot(at: Cursor, entries: Vec<Entry>) -> ServerMessage {
    let mut transcript = Transcript::new("Claude");
    transcript.entries = entries;
    transcript.status = Status::Idle;
    ServerMessage::Snapshot {
        cursor: at,
        transcript: Box::new(transcript),
    }
}

fn change(change: Change, at: Cursor) -> ServerMessage {
    ServerMessage::Change { change, cursor: at }
}

fn append(id: u64, text: &str) -> Change {
    Change::Append {
        id: EntryId(id),
        text: text.into(),
    }
}

/// Polls until `done` holds, at most [`WAIT`].
pub(crate) fn wait_until(mut done: impl FnMut() -> bool) {
    let deadline = Instant::now() + WAIT;
    while !done() {
        assert!(Instant::now() < deadline, "timed out");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// An address nothing listens at, unique to the test.
fn address(name: &str) -> (Option<tempfile::TempDir>, PathBuf) {
    #[cfg(unix)]
    {
        // macOS's default temporary directory can exceed sockaddr_un's bound.
        let dir = tempfile::tempdir_in("/tmp").unwrap();
        let path = dir.path().join(format!("{name}.sock"));
        (Some(dir), path)
    }
    #[cfg(windows)]
    {
        let unique = uuid::Uuid::new_v4().simple();
        (
            None,
            PathBuf::from(format!(r"\\.\pipe\herdr-gui-test-{name}-{unique}")),
        )
    }
}

/// A stand-in for `herdr-acp`: a private endpoint whose connections a thread
/// accepts, since a pipe listener cannot be polled.
pub(crate) struct Program {
    _dir: Option<tempfile::TempDir>,
    accepted: mpsc::Receiver<Connection>,
    /// The accepting thread, until [`Program::stop`].
    listening: Option<std::thread::JoinHandle<()>>,
    path: PathBuf,
    stopping: Arc<AtomicBool>,
}

impl Program {
    fn new() -> Self {
        let (dir, path) = address("chat");
        let listener = Listener::bind(&path).unwrap();
        let (sender, accepted) = mpsc::channel();
        let stopping = Arc::new(AtomicBool::new(false));
        let stop = Arc::clone(&stopping);
        // Blocks in `accept` until the test process ends or `stop` wakes it.
        let listening = std::thread::spawn(move || {
            while let Ok(connection) = listener.accept() {
                if stop.load(Ordering::Acquire) || sender.send(connection).is_err() {
                    return;
                }
            }
        });
        Self {
            _dir: dir,
            accepted,
            listening: Some(listening),
            path,
            stopping,
        }
    }

    /// Stops listening, as a program that went away does: on Windows its
    /// pipe is gone, on Unix nothing answers at its socket.
    fn stop(&mut self) {
        self.stopping.store(true, Ordering::Release);
        // Wakes the blocked `accept`.
        let _ = Connection::connect(&self.path, WAIT);
        if let Some(listening) = self.listening.take() {
            listening.join().unwrap();
        }
    }

    /// Accepts the next client and reads its greeting.
    fn accept(&self) -> (Peer, ClientMessage) {
        let connection = self
            .accepted
            .recv_timeout(WAIT)
            .expect("no client connected");
        greeted(connection)
    }

    /// Accepts a client that has already connected, without waiting.
    fn try_accept(&self) -> Option<(Peer, ClientMessage)> {
        self.accepted.try_recv().ok().map(greeted)
    }
}

/// Reads the greeting of a client that just connected.
fn greeted(connection: Connection) -> (Peer, ClientMessage) {
    let (mut reader, writer, closer) = connection.split().unwrap();
    reader.set_timeout(Some(WAIT)).unwrap();
    let mut peer = Peer {
        _closer: closer,
        reader,
        writer,
    };
    let hello = read(&mut peer).expect("a greeting");
    (peer, hello)
}

/// The program's end of one connection.
pub(crate) struct Peer {
    _closer: Closer,
    reader: Reader,
    writer: Writer,
}

impl Read for Peer {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.reader.read(buf)
    }
}

impl Write for Peer {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.writer.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.writer.flush()
    }
}

fn read(stream: &mut Peer) -> Option<ClientMessage> {
    read_frame(stream).unwrap()
}

pub(crate) fn send(stream: &mut Peer, message: &ServerMessage) {
    write_frame(stream, message).unwrap();
}

fn hello(since: Option<Cursor>) -> ClientMessage {
    ClientMessage::Hello {
        client: spaceport_chat_protocol::ClientKind::Gui,
        questions: true,
        revision: spaceport_chat_protocol::REVISION,
        since,
        version: VERSION,
    }
}

mod presentation_lifecycle;
