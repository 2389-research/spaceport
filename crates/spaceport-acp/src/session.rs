//! The conversation's single owner: it talks to the agent, keeps the
//! transcript, and fans every change out to the attached clients.
//!
//! Everything runs on one thread fed by one bounded input queue, so changes
//! have one order and a client's catch-up can never interleave with a change.

mod agent;
mod commands;
mod generation;
mod pictures;
mod question;
mod reset;
mod startup;
mod totals;

pub(crate) use totals::keep_from;

use std::{
    collections::{HashMap, VecDeque},
    path::PathBuf,
};

use acp::v1 as wire;
use crossbeam_channel::{Sender, TrySendError};
use spaceport_chat_protocol::{
    ByeReason, Change, Command, CommandId, Cursor, MAX_FRAME_SIZE, MAX_TOOL_TEXT, PermissionId,
    QUESTIONS, QuestionId, QueueHold, Queued, Rejection, ServerMessage, Status, Transcript,
    VERSION,
};
use uuid::Uuid;

use crate::{
    project::{self, Projector, bounds::MAX_LOCATIONS_TEXT},
    rpc,
};

/// Changes kept for clients that reconnect with a cursor.
const LOG: usize = 8192;
/// Bytes of logged changes kept, so a run of pictures cannot pin the log's
/// memory; a client older than the log gets a snapshot.
const LOG_BYTES: usize = 32 * 1024 * 1024;
/// Commands remembered so a resent one is not run twice.
const HANDLED: usize = 256;
/// The most entries a transcript keeps.
pub(crate) const MAX_ENTRIES: usize = 2000;
/// The most text a transcript keeps, so a snapshot always fits in one frame.
pub(crate) const MAX_TRANSCRIPT_TEXT: usize = 2 * 1024 * 1024;
/// The most image data a transcript keeps, apart from its text, so a
/// snapshot with both still fits in one frame.
pub(crate) const MAX_TRANSCRIPT_MEDIA: usize = 8 * 1024 * 1024;
/// Prompts waiting behind a turn, and their text in bytes: the queue is
/// copied into every change and snapshot, so it stays well inside a frame.
const MAX_QUEUED: usize = 32;
const MAX_QUEUED_TEXT: usize = 1024 * 1024;

// A snapshot carries the transcript, the prompts waiting behind the turn, and
// the one tool card the transcript keeps however big it is — its text and the
// files it names — so their budgets together stay inside one frame.
const _: () = assert!(
    MAX_TRANSCRIPT_TEXT
        + MAX_TOOL_TEXT
        + MAX_LOCATIONS_TEXT
        + MAX_TRANSCRIPT_MEDIA
        + MAX_QUEUED_TEXT
        < MAX_FRAME_SIZE,
    "a snapshot must fit in one frame"
);

/// The most characters of a prompt a warning about it shows.
const UNSENT_SHOWN: usize = 120;

/// A connection to the session: the in-pane view or an attached client.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) struct ConnId(pub u64);

#[derive(Debug)]
pub(crate) enum Input {
    Agent(rpc::Inbound),
    /// The agent process ended; carries its last standard error lines.
    AgentExited {
        code: Option<i32>,
        stderr: Vec<String>,
    },
    Attach(Attach),
    Command {
        command: Command,
        conn: ConnId,
        id: CommandId,
    },
    /// The session's own clock reached the moment [`Session::wake_at`] named:
    /// a startup request the agent never answered stops being waited for.
    Deadline {
        now_ms: u64,
    },
    Detach(ConnId),
    Shutdown,
    /// A command this version does not know, from a newer client: refused
    /// with an acknowledgement rather than by dropping the connection.
    Unsupported {
        conn: ConnId,
        id: CommandId,
    },
}

#[derive(Debug)]
pub(crate) struct Attach {
    pub conn: ConnId,
    /// The program's own view, which does not count as an attached client.
    pub local: bool,
    pub outbox: Sender<ServerMessage>,
    /// Whether this client shows structured questions and answers them. A
    /// client that cannot is never sent one, nor a snapshot holding one.
    pub questions: bool,
    pub since: Option<Cursor>,
}

#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Flow {
    Continue,
    Exit,
}

/// What Herdr is told about the pane.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Activity {
    Idle,
    Working,
    Blocked,
}

/// Starts the agent again after it exited, continuing session `load`, and
/// gives the session a way to reach the new process.
pub(crate) type Relaunch = Box<dyn FnMut(Option<&str>) -> crate::Result<rpc::Outbox>>;

/// What the session passes on for Herdr.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Update {
    Activity(Activity),
    /// A prompt just sent to the agent, as the transcript shows it, which
    /// names the pane and its tab.
    Prompt(String),
}

pub(crate) struct Config {
    pub agent: String,
    pub cwd: PathBuf,
    /// Exit when the agent does, rather than leave its last words on screen.
    pub exit_with_agent: bool,
    /// The conversation so far, for a continued session whose agent does
    /// not replay it.
    pub history: Option<Transcript>,
    pub load: Option<String>,
    pub login_hint: Option<String>,
    pub pane: Option<String>,
    /// Fail rather than start a new session when the agent cannot continue
    /// `load`.
    pub require_load: bool,
}

#[derive(Debug)]
enum Pending {
    Initialize,
    NewSession,
    LoadSession,
    Prompt,
    SetMode(String),
    SetOption,
}

impl Pending {
    /// What the session waits for while this request is unanswered, for a
    /// request that starts the agent; `None` for one made once it runs.
    fn stage(&self) -> Option<&'static str> {
        match self {
            Self::Initialize => Some("the handshake"),
            Self::NewSession => Some("the new session"),
            Self::LoadSession => Some("the session it was asked to continue"),
            Self::Prompt | Self::SetMode(_) | Self::SetOption => None,
        }
    }

    /// Whether this request changes how the agent is set up for the session it
    /// is in, which an answer to it would apply to the session that replaced
    /// that one.
    fn sets(&self) -> bool {
        matches!(self, Self::SetMode(_) | Self::SetOption)
    }
}

struct Subscriber {
    conn: ConnId,
    local: bool,
    outbox: Sender<ServerMessage>,
    questions: bool,
}

struct Asked {
    options: Vec<String>,
    request: wire::RequestId,
}

/// A structured question the agent asked and no client has answered yet.
struct Asking {
    request: wire::RequestId,
}

/// Where the agent's ACP session stands. One value, so a turn cannot exist
/// without an open session and nothing outlives a closed one.
enum Phase {
    /// No ACP session yet: the handshake or `session/new` is under way.
    Opening,
    /// `session/load` was sent for this session and its reply is awaited.
    Loading(wire::SessionId),
    /// The session is open. `turn` is the running prompt's request id.
    Ready {
        session: wire::SessionId,
        turn: Option<i64>,
    },
    /// The agent failed or its process ended.
    Closed,
}

impl Phase {
    /// The session the agent's messages must name, open or still loading.
    fn session(&self) -> Option<&wire::SessionId> {
        match self {
            Self::Loading(session) | Self::Ready { session, .. } => Some(session),
            Self::Opening | Self::Closed => None,
        }
    }

    fn turn(&self) -> Option<i64> {
        match self {
            Self::Ready { turn, .. } => *turn,
            Self::Opening | Self::Loading(_) | Self::Closed => None,
        }
    }

    /// Whether a prompt can be sent now: the session is open with no turn.
    fn free(&self) -> bool {
        matches!(self, Self::Ready { turn: None, .. })
    }

    fn set_turn(&mut self, running: Option<i64>) {
        if let Self::Ready { turn, .. } = self {
            *turn = running;
        }
    }

    /// The agent continues in `session` from now, in the same phase.
    fn replaced(&mut self, session: wire::SessionId) {
        match self {
            Self::Loading(ours) | Self::Ready { session: ours, .. } => *ours = session,
            Self::Opening | Self::Closed => {}
        }
    }
}

/// What closing the session does with the prompts it accepted and has not
/// sent.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Unsent {
    /// Kept for the agent that starts again, which sends them once its
    /// session opens.
    Keep,
    /// Dropped, each named in a warning: a client that sent one dropped its
    /// own copy when the command was acknowledged.
    Drop,
}

pub(crate) struct Session<R: FnMut(Update)> {
    /// What the agent takes in a prompt besides text, from its handshake.
    accepts: crate::files::Accepts,
    activity: Option<Activity>,
    asked: HashMap<PermissionId, Asked>,
    config: Config,
    epoch: Uuid,
    /// The first change the session makes in the generation it holds now: a
    /// client's cursor from before it was reconciled against a conversation
    /// this chat replaced, so it is given a snapshot rather than the changes
    /// that came after it.
    generation_floor: u64,
    handled: VecDeque<(CommandId, Option<Rejection>)>,
    log: VecDeque<(u64, Change)>,
    /// What the logged changes weigh, by [`change_size`].
    log_bytes: usize,
    next_permission: u64,
    next_question: u64,
    next_request: i64,
    outbox: rpc::Outbox,
    pending: HashMap<i64, Pending>,
    phase: Phase,
    pictures: pictures::Pictures,
    projector: Projector,
    questions: HashMap<QuestionId, Asking>,
    relaunch: Relaunch,
    report: R,
    /// The pictures the request in flight carries, by the name the
    /// transcript shows, so the agent can name the ones it left out.
    sent_pictures: Vec<String>,
    seq: u64,
    /// The startup request the agent has not answered, and the moment the
    /// session stops waiting for it; `None` once it runs.
    startup: Option<startup::Startup>,
    subscribers: Vec<Subscriber>,
    /// What `transcript` holds, kept as it changes.
    totals: totals::Totals,
    transcript: Transcript,
}

impl<R: FnMut(Update)> Session<R> {
    pub(crate) fn new(
        mut config: Config,
        outbox: rpc::Outbox,
        relaunch: Relaunch,
        report: R,
    ) -> Self {
        let mut transcript = Transcript::new(config.agent.clone());
        if let Some(history) = config.history.take() {
            transcript.entries = history.entries;
            transcript.truncated = history.truncated;
            transcript.usage = history.usage;
        }
        let projector = transcript
            .entries
            .last()
            .map_or_else(Projector::default, |entry| Projector::after(entry.id));
        Self {
            accepts: crate::files::Accepts::default(),
            activity: None,
            asked: HashMap::new(),
            config,
            epoch: Uuid::new_v4(),
            generation_floor: 0,
            handled: VecDeque::new(),
            log: VecDeque::new(),
            log_bytes: 0,
            next_permission: 0,
            next_question: 0,
            next_request: 0,
            outbox,
            pending: HashMap::new(),
            phase: Phase::Opening,
            pictures: pictures::Pictures::default(),
            projector,
            questions: HashMap::new(),
            relaunch,
            report,
            sent_pictures: Vec::new(),
            seq: 0,
            startup: None,
            subscribers: Vec::new(),
            totals: totals::Totals::of(&transcript.entries),
            transcript,
        }
    }

    #[cfg(test)]
    pub(crate) fn transcript(&self) -> &Transcript {
        &self.transcript
    }

    /// Says something about the session in its transcript.
    pub(crate) fn notice(&mut self, level: spaceport_chat_protocol::NoticeLevel, text: String) {
        let notice = self.projector.notice(level, text);
        self.emit(notice);
    }

    /// Opens the ACP connection.
    pub(crate) fn start(&mut self) {
        let request = wire::InitializeRequest::new(acp::ProtocolVersion::V1).client_info(
            wire::Implementation::new("herdr-acp", env!("CARGO_PKG_VERSION")),
        );
        self.request("initialize", &request, Pending::Initialize);
        self.report_activity();
    }

    /// Whether a prompt can start the agent again once it exited. A chat that
    /// ends with its agent has nothing left to start.
    fn restarts(&self) -> bool {
        !self.config.exit_with_agent
    }

    /// Starts the agent that exited again, continuing its session, so the
    /// prompt that asked for it waits until it is ready. Only a prompt starts
    /// it: nothing here runs on its own, and what the earlier process left
    /// unfinished is a generation this chat no longer holds.
    fn restart(&mut self) -> Result<(), Rejection> {
        let load = self.config.load.clone();
        let outbox = match (self.relaunch)(load.as_deref()) {
            Ok(outbox) => outbox,
            Err(error) => {
                self.fail(&error.to_string());
                return Err(Rejection::AgentUnavailable);
            }
        };
        self.outbox = outbox;
        self.phase = Phase::Opening;
        self.next_generation();
        self.notice(
            spaceport_chat_protocol::NoticeLevel::Info,
            format!("Starting {} again.", self.config.agent),
        );
        self.status(Status::Starting);
        self.start();
        if self.closed() {
            return Err(Rejection::AgentUnavailable);
        }
        Ok(())
    }

    pub(crate) fn handle(&mut self, input: Input) -> Flow {
        match input {
            Input::Agent(inbound) => self.agent(inbound),
            Input::AgentExited { code, stderr } => {
                self.exited(code, &stderr);
                if self.config.exit_with_agent {
                    self.bye(ByeReason::Exiting);
                    return Flow::Exit;
                }
            }
            Input::Attach(attach) => self.attach(attach),
            Input::Command { command, conn, id } => self.command(conn, id, command),
            Input::Deadline { now_ms } => self.deadline(now_ms),
            Input::Detach(conn) => self.detach(conn),
            Input::Unsupported { conn, id } => {
                self.ack(conn, id, Some(Rejection::Unsupported));
            }
            Input::Shutdown => {
                self.bye(ByeReason::Exiting);
                return Flow::Exit;
            }
        }
        Flow::Continue
    }

    fn cursor(&self) -> Cursor {
        Cursor {
            epoch: self.epoch,
            seq: self.seq,
        }
    }

    /// Applies a change and sends it to every client.
    fn emit(&mut self, change: Change) {
        let change = self.pictures_before(change);
        let totals = self.totals.after(&self.transcript, &change);
        if self.transcript.apply(&change).is_err() {
            // The session only emits changes made from its own transcript, so
            // one that does not fit is a bug; dropping it keeps every client
            // consistent with the transcript.
            return;
        }
        self.totals = totals;
        self.seq += 1;
        let size = change_size(&change);
        while self.log.len() == LOG || (self.log_bytes + size > LOG_BYTES && !self.log.is_empty()) {
            if let Some((_, old)) = self.log.pop_front() {
                self.log_bytes -= change_size(&old);
            }
        }
        self.log_bytes += size;
        self.log.push_back((self.seq, change.clone()));
        let cursor = self.cursor();
        // What a client that shows no question reads instead of one.
        let unasked = is_question(&change).then(|| Change::Status {
            status: self.transcript.status.clone(),
        });
        let before = self.remote_clients();
        // A client that cannot keep up is dropped; its connection closes and
        // it reconnects with its cursor.
        self.subscribers.retain(|subscriber| {
            let change = match &unasked {
                Some(unasked) if !subscriber.questions => unasked.clone(),
                _ => change.clone(),
            };
            match subscriber
                .outbox
                .try_send(ServerMessage::Change { change, cursor })
            {
                Ok(()) => true,
                Err(TrySendError::Full(_) | TrySendError::Disconnected(_)) => false,
            }
        });
        if matches!(
            change,
            Change::Push { .. } | Change::Append { .. } | Change::Replace { .. }
        ) {
            self.bound();
        }
        if self.remote_clients() != before {
            self.emit(Change::Clients {
                count: self.remote_clients(),
            });
        }
        self.report_activity();
        self.pictures_after(&change);
    }

    fn emit_all(&mut self, changes: impl IntoIterator<Item = Change>) {
        for change in changes {
            self.emit(change);
        }
    }

    /// Drops the oldest entries once the transcript holds too many or too much.
    fn bound(&mut self) {
        // Runs on every chunk that streams, so a chat within its bounds is
        // told from its totals, however long it is.
        if self.totals.fit(&self.transcript.entries) {
            return;
        }
        let drop = self.totals.keep_from(&self.transcript.entries);
        if drop > 0 {
            let before = self.transcript.entries[drop].id;
            self.projector
                .trimmed(&self.transcript.entries[..drop], before);
            self.emit(Change::Truncate { before });
        }
    }

    /// How many attached clients show structured questions and answer them.
    fn answering_clients(&self) -> usize {
        self.subscribers
            .iter()
            .filter(|subscriber| subscriber.questions)
            .count()
    }

    fn remote_clients(&self) -> u32 {
        let count = self.subscribers.iter().filter(|s| !s.local).count();
        u32::try_from(count).unwrap_or(u32::MAX)
    }

    fn report_activity(&mut self) {
        let activity = if self.transcript.is_blocked() {
            Activity::Blocked
        } else if matches!(self.transcript.status, Status::Working) {
            Activity::Working
        } else {
            Activity::Idle
        };
        if self.activity != Some(activity) {
            self.activity = Some(activity);
            (self.report)(Update::Activity(activity));
        }
    }

    fn status(&mut self, status: Status) {
        if self.transcript.status != status {
            self.emit(Change::Status { status });
        }
    }

    fn queue_changed(&mut self, queued: Vec<Queued>) {
        let hold = self.transcript.hold;
        self.emit(Change::Queue { hold, queued });
    }

    /// Holds the queue for `hold`, or lets it flow again, telling every
    /// client why the prompts behind a turn wait.
    fn hold_queue(&mut self, hold: Option<QueueHold>) {
        if self.transcript.hold != hold {
            self.emit(Change::Queue {
                hold,
                queued: self.transcript.queued.clone(),
            });
        }
    }

    fn attach(&mut self, attach: Attach) {
        let Attach {
            conn,
            local,
            outbox,
            questions,
            since,
        } = attach;
        let welcome = ServerMessage::Welcome {
            agent: self.config.agent.clone(),
            pane: self.config.pane.clone(),
            questions: questions.then_some(QUESTIONS),
            version: VERSION,
        };
        if outbox.try_send(welcome).is_err() {
            return;
        }
        let first = self.log.front().map_or(self.seq + 1, |(seq, _)| *seq);
        // What a client that shows no question reads instead of one.
        let unasked = (!questions).then(|| Change::Status {
            status: self.transcript.status.clone(),
        });
        let catch_up = since.filter(|since| {
            since.epoch == self.epoch
                && since.seq <= self.seq
                && since.seq + 1 >= first
                // A position from before the generation this chat holds was
                // reconciled against a conversation the chat has replaced:
                // it is answered with what the chat holds now.
                && since.seq >= self.generation_floor
        });
        let sent = match catch_up {
            Some(since) => {
                self.log
                    .iter()
                    .filter(|(seq, _)| *seq > since.seq)
                    .all(|(seq, change)| {
                        let change = match &unasked {
                            Some(unasked) if is_question(change) => unasked.clone(),
                            _ => change.clone(),
                        };
                        let message = ServerMessage::Change {
                            change,
                            cursor: Cursor {
                                epoch: self.epoch,
                                seq: *seq,
                            },
                        };
                        outbox.try_send(message).is_ok()
                    })
            }
            None => {
                let mut transcript = self.transcript.clone();
                if !questions {
                    // A client that does not show questions is not shown the
                    // ones waiting, in a snapshot either.
                    transcript.questions.clear();
                }
                outbox
                    .try_send(ServerMessage::Snapshot {
                        cursor: self.cursor(),
                        transcript: Box::new(transcript),
                    })
                    .is_ok()
            }
        };
        if !sent {
            return;
        }
        self.subscribers.push(Subscriber {
            conn,
            local,
            outbox,
            questions,
        });
        if !local {
            self.emit(Change::Clients {
                count: self.remote_clients(),
            });
        }
    }

    fn detach(&mut self, conn: ConnId) {
        let before = self.remote_clients();
        self.subscribers
            .retain(|subscriber| subscriber.conn != conn);
        if self.remote_clients() != before {
            self.emit(Change::Clients {
                count: self.remote_clients(),
            });
        }
    }

    fn bye(&mut self, reason: ByeReason) {
        for subscriber in self.subscribers.drain(..) {
            let _ = subscriber.outbox.try_send(ServerMessage::Bye { reason });
        }
    }

    fn ack(&mut self, conn: ConnId, id: CommandId, rejected: Option<Rejection>) {
        if self.handled.len() == HANDLED {
            self.handled.pop_front();
        }
        self.handled.push_back((id, rejected));
        self.send_to(conn, ServerMessage::Ack { id, rejected });
    }

    fn send_to(&mut self, conn: ConnId, message: ServerMessage) {
        if let Some(subscriber) = self.subscribers.iter().find(|s| s.conn == conn)
            && subscriber.outbox.try_send(message).is_err()
        {
            self.detach(conn);
        }
    }

    fn request(&mut self, method: &str, params: &impl serde::Serialize, pending: Pending) -> bool {
        self.next_request += 1;
        let id = self.next_request;
        match self.outbox.request(id, method, params) {
            Ok(()) => {
                self.await_startup(id, &pending);
                self.pending.insert(id, pending);
                true
            }
            Err(error) => {
                self.fail(&error.to_string());
                false
            }
        }
    }

    /// Whether the agent is gone for good: it failed or its process ended.
    fn closed(&self) -> bool {
        matches!(self.phase, Phase::Closed)
    }

    /// Ends everything that needed the agent: the turn, its open questions,
    /// running activities, and requests still awaiting a reply. A reply that
    /// arrives later finds nothing to resume. `unsent` says what becomes of
    /// the prompts it accepted and has not sent.
    fn close(&mut self, unsent: Unsent) {
        self.asked.clear();
        let open: Vec<PermissionId> = self.transcript.permissions.iter().map(|p| p.id).collect();
        for id in open {
            self.emit(Change::PermissionResolved { id });
        }
        let waiting: Vec<QuestionId> = self.transcript.questions.iter().map(|q| q.id).collect();
        self.questions.clear();
        for id in waiting {
            self.emit(Change::QuestionResolved { id });
        }
        self.pending.clear();
        self.phase = Phase::Closed;
        self.startup = None;
        if self.transcript.turn.is_some() {
            self.emit(Change::Turn { turn: None });
        }
        match unsent {
            Unsent::Keep => {}
            Unsent::Drop => self.drop_queue(),
        }
        // A closed session holds nothing for anyone; prompts sent to the
        // agent that starts again flow once it is open.
        self.hold_queue(None);
        let gone = project::kill_all(&self.transcript, now_ms());
        self.emit_all(gone);
    }

    /// The session cannot continue: say why, and stop taking prompts.
    fn fail(&mut self, message: &str) {
        if self.closed() {
            return;
        }
        self.close(Unsent::Drop);
        let notice = self
            .projector
            .notice(spaceport_chat_protocol::NoticeLevel::Error, message);
        self.emit(notice);
        self.status(Status::Failed {
            message: message.to_owned(),
        });
    }

    fn clear_queue(&mut self) {
        if !self.transcript.queued.is_empty() {
            self.queue_changed(Vec::new());
        }
    }

    /// Drops the prompts the session will not send, naming each in a warning
    /// so words the user no longer holds anywhere are not lost in silence.
    fn drop_queue(&mut self) {
        if self.transcript.queued.is_empty() {
            return;
        }
        for prompt in self.transcript.queued.clone() {
            let notice = self.projector.notice(
                spaceport_chat_protocol::NoticeLevel::Warning,
                format!("This prompt was not sent: {}", unsent_prompt(&prompt)),
            );
            self.emit(notice);
        }
        self.queue_changed(Vec::new());
    }
}

/// The words of a prompt that was not sent, on one line and cut short, or the
/// files it carried, so a warning about it says which prompt it was. The first
/// line that survives trimming and dropping control characters names it, so a
/// line of escapes alone does not hide the words below it.
fn unsent_prompt(prompt: &Queued) -> String {
    let words = prompt.text.lines().find_map(|line| {
        let words: String = line.trim().chars().filter(|ch| !ch.is_control()).collect();
        (!words.is_empty()).then_some(words)
    });
    if let Some(words) = words {
        if words.chars().count() <= UNSENT_SHOWN {
            return words;
        }
        let kept: String = words.chars().take(UNSENT_SHOWN).collect();
        return format!("{kept}…");
    }
    match prompt.attachments.len() {
        0 => "no words".to_owned(),
        1 => "a file it carried".to_owned(),
        files => format!("{files} files it carried"),
    }
}

/// Whether `change` concerns a structured question, which only a client that
/// shows one is sent.
fn is_question(change: &Change) -> bool {
    matches!(
        change,
        Change::QuestionAsked { .. } | Change::QuestionResolved { .. }
    )
}

/// A way to start the agent again that never does, for a test whose agent
/// stays running.
#[cfg(test)]
pub(crate) fn no_relaunch() -> Relaunch {
    Box::new(|_| Err(crate::Error::AgentEnded))
}

/// The wall clock in milliseconds since the Unix epoch, which clients on the
/// same machine count a running turn from.
pub(crate) fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| {
            u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX)
        })
}

/// Roughly how many bytes an entry adds to a snapshot.
pub(crate) fn entry_size(entry: &spaceport_chat_protocol::Entry) -> usize {
    use spaceport_chat_protocol::EntryKind;
    match &entry.kind {
        EntryKind::Notice {
            answers,
            details,
            text,
            ..
        } => {
            text.len()
                + details.as_ref().map_or(0, String::len)
                + answers
                    .iter()
                    .map(|answer| answer.question.len() + answer.answer.len())
                    .sum::<usize>()
        }
        EntryKind::Tool(tool) => {
            tool.title.len()
                + tool.locations.iter().map(String::len).sum::<usize>()
                + tool
                    .content
                    .iter()
                    .map(|content| content_size(content).0)
                    .sum::<usize>()
                + tool.detail.as_deref().map_or(0, detail_size)
        }
        EntryKind::Turn(_) => 32,
        kind => kind.text().map_or(0, str::len),
    }
}

/// The bytes a tool call's structured detail adds to a snapshot.
fn detail_size(detail: &spaceport_chat_protocol::ToolDetail) -> usize {
    detail.command.as_ref().map_or(0, String::len)
        + detail.name.as_ref().map_or(0, String::len)
        + detail
            .input
            .as_ref()
            .map_or(0, |payload| payload.text.len())
        + detail
            .output
            .as_ref()
            .map_or(0, |payload| payload.text.len())
}

/// The bytes of text and of image data one item of tool content adds to a
/// snapshot.
pub(crate) fn content_size(content: &spaceport_chat_protocol::ToolContent) -> (usize, usize) {
    use spaceport_chat_protocol::ToolContent;
    match content {
        ToolContent::Text { text } => (text.len(), 0),
        ToolContent::Diff { new, old, path } => (
            new.len() + old.as_ref().map_or(0, String::len) + path.len(),
            0,
        ),
        ToolContent::Terminal { id } => (id.len(), 0),
        ToolContent::Image { image } => (0, image.data.len()),
    }
}

/// The image data an entry adds to a snapshot, counted apart from its text.
fn entry_media(entry: &spaceport_chat_protocol::Entry) -> usize {
    use spaceport_chat_protocol::EntryKind;
    match &entry.kind {
        EntryKind::Image { image, .. } => image.data.len(),
        EntryKind::Tool(tool) => tool
            .content
            .iter()
            .map(|content| content_size(content).1)
            .sum(),
        _ => 0,
    }
}

/// Roughly how many bytes a logged change holds.
fn change_size(change: &Change) -> usize {
    match change {
        Change::Push { entry } | Change::Replace { entry } => {
            entry_size(entry) + entry_media(entry)
        }
        Change::Append { text, .. } => text.len(),
        _ => 64,
    }
}

#[cfg(test)]
mod tests;
