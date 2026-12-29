#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::{cell::RefCell, collections::VecDeque, rc::Rc};

use crossbeam_channel::{Receiver, bounded};
use serde_json::{Value, json};
use spaceport_chat_core::link::WriteOutcome;
use spaceport_chat_core::session::Session as ClientSession;
use spaceport_chat_protocol::{ClientMessage, EntryKind, NoticeLevel, PermissionId};

use super::*;
use crate::rpc::{Inbound, Outbox};

mod activities;
mod attach;
mod attachments;
mod auto_accept;
mod bounds;
mod chunk_cost;
mod closing;
mod commands;
mod contract;
mod detach;
mod exited_prompt;
mod fault_matrix;
mod flow;
mod generations;
mod history;
mod linked_pictures;
mod lost_reply;
mod media;
mod pagination;
mod performance;
mod permissions;
mod prompt_titles;
mod questions;
mod queue_hold;
mod reconnect;
mod resets;
mod restart;
mod resume;
mod settings;
mod slash_commands;
mod trims;
mod unsent;
mod writer;

type Reports = Rc<RefCell<Vec<Activity>>>;
type Prompts = Rc<RefCell<Vec<String>>>;
/// The agents a session started again, oldest first: the session each was
/// asked to continue, and the way to reach it.
type Restarts = Rc<RefCell<VecDeque<(Option<String>, Receiver<Vec<u8>>)>>>;
type TestSession = Session<Box<dyn FnMut(Update)>>;

/// Messages a client may leave undelivered before the session drops it as
/// too far behind.
const UNDELIVERED: usize = 64;
struct Harness {
    /// What the session wrote to the agent's input; `None` once that pipe is
    /// gone.
    agent: Option<Receiver<Vec<u8>>>,
    /// The prompts passed on for Herdr.
    prompts: Prompts,
    reports: Reports,
    restarts: Restarts,
    session: TestSession,
}

fn config() -> Config {
    Config {
        agent: "Claude".to_owned(),
        cwd: PathBuf::from("/work"),
        exit_with_agent: false,
        history: None,
        load: None,
        login_hint: Some("run `claude` and use /login".to_owned()),
        pane: Some("p_1".to_owned()),
        require_load: false,
    }
}

fn harness_with(config: Config) -> Harness {
    let (sender, agent) = bounded(UNDELIVERED);
    let reports: Reports = Rc::default();
    let prompts: Prompts = Rc::default();
    let restarts: Restarts = Rc::default();
    let (sink, prompt_sink) = (Rc::clone(&reports), Rc::clone(&prompts));
    let again = Rc::clone(&restarts);
    let relaunch: Relaunch = Box::new(move |load| {
        let (sender, agent) = bounded(UNDELIVERED);
        again
            .borrow_mut()
            .push_back((load.map(str::to_owned), agent));
        Ok(Outbox(sender))
    });
    let session = Session::new(
        config,
        Outbox(sender),
        relaunch,
        Box::new(move |update| match update {
            Update::Activity(activity) => sink.borrow_mut().push(activity),
            Update::Prompt(prompt) => prompt_sink.borrow_mut().push(prompt),
        }) as Box<dyn FnMut(Update)>,
    );
    Harness {
        agent: Some(agent),
        prompts,
        reports,
        restarts,
        session,
    }
}

impl Harness {
    /// Every message the session wrote to the agent since the last call.
    fn sent(&self) -> Vec<Value> {
        let Some(agent) = &self.agent else {
            return Vec::new();
        };
        agent
            .try_iter()
            .map(|line| serde_json::from_slice(&line).unwrap())
            .collect()
    }

    /// The agent's input pipe is gone, as it is once the process exits: the
    /// session's next write finds nobody to take it.
    fn stop_reading(&mut self) {
        self.agent = None;
    }

    /// The agent's output could not be read, as a broken pipe leaves it.
    fn agent_read_failed(&mut self, message: &str) {
        self.input(Input::Agent(Inbound::Closed(Some(crate::Error::Io(
            std::io::Error::other(message.to_owned()),
        )))));
    }

    fn last_request(&self, method: &str) -> Value {
        self.sent()
            .into_iter()
            .rev()
            .find(|message| message["method"] == method)
            .unwrap_or_else(|| panic!("no {method} request"))
    }

    fn input(&mut self, input: Input) -> Flow {
        self.session.handle(input)
    }

    fn respond(&mut self, id: i64, result: Value) {
        self.input(Input::Agent(Inbound::Response {
            id: wire::RequestId::Number(id),
            result: Ok(result),
        }));
    }

    fn fail(&mut self, id: i64, error: wire::Error) {
        self.input(Input::Agent(Inbound::Response {
            id: wire::RequestId::Number(id),
            result: Err(error),
        }));
    }

    fn update(&mut self, update: Value) {
        self.input(Input::Agent(Inbound::Notification {
            method: "session/update".to_owned(),
            params: json!({"sessionId": "s1", "update": update}),
        }));
    }

    fn agent_says(&mut self, text: &str) {
        self.update(json!({"sessionUpdate": "agent_message_chunk",
            "content": {"type": "text", "text": text}}));
    }

    fn subscribe(
        &mut self,
        conn: u64,
        local: bool,
        since: Option<Cursor>,
    ) -> Receiver<ServerMessage> {
        self.subscribe_with(conn, local, since, false)
    }

    /// Attaches a client that declares whether it shows structured questions.
    fn subscribe_with(
        &mut self,
        conn: u64,
        local: bool,
        since: Option<Cursor>,
        questions: bool,
    ) -> Receiver<ServerMessage> {
        self.subscribe_bounded(conn, local, since, questions, UNDELIVERED)
    }

    /// Subscribes a client with room for `capacity` undelivered messages: a
    /// smaller room makes the session drop it as too far behind.
    fn subscribe_bounded(
        &mut self,
        conn: u64,
        local: bool,
        since: Option<Cursor>,
        questions: bool,
        capacity: usize,
    ) -> Receiver<ServerMessage> {
        let (outbox, receiver) = bounded(capacity);
        self.input(Input::Attach(Attach {
            conn: ConnId(conn),
            local,
            outbox,
            questions,
            since,
        }));
        receiver
    }

    fn command(&mut self, conn: u64, command: Command) -> CommandId {
        self.command_with(conn, CommandId::random(), command)
    }

    /// Sends `command` under `id`, as a client does when it resends one.
    fn command_with(&mut self, conn: u64, id: CommandId, command: Command) -> CommandId {
        self.input(Input::Command {
            command,
            conn: ConnId(conn),
            id,
        });
        id
    }

    /// Attaches a new client on `conn` with room for `capacity` undelivered
    /// messages, and applies its greeting as a link does before it shows
    /// anything.
    fn connect(&mut self, conn: u64, capacity: usize) -> Client {
        let mut client = Client {
            conn,
            inbox: None,
            session: ClientSession::default(),
        };
        client.reconnect_with(self, None, capacity);
        client
    }

    fn transcript(&self) -> &Transcript {
        self.session.transcript()
    }

    /// Moves the session onto the agent it started again, answering the
    /// session it asked to continue; `None` when it asked for no restart.
    fn again(&mut self) -> Option<Option<String>> {
        let (load, agent) = self.restarts.borrow_mut().pop_front()?;
        self.agent = Some(agent);
        Some(load)
    }

    fn notices(&self) -> Vec<(NoticeLevel, String)> {
        self.transcript()
            .entries
            .iter()
            .filter_map(|entry| match &entry.kind {
                EntryKind::Notice { level, text, .. } => Some((*level, text.clone())),
                _ => None,
            })
            .collect()
    }
}

/// A session whose agent answered the handshake and opened session `s1`
/// with two modes.
fn ready() -> Harness {
    let mut harness = harness_with(config());
    harness.session.start();
    let initialize = harness.last_request("initialize");
    assert_eq!(initialize["params"]["protocolVersion"], 1);
    harness.respond(
        initialize["id"].as_i64().unwrap(),
        json!({"protocolVersion": 1, "agentCapabilities": {}}),
    );
    let new = harness.last_request("session/new");
    assert_eq!(new["params"]["cwd"], "/work");
    harness.respond(
        new["id"].as_i64().unwrap(),
        json!({"sessionId": "s1", "modes": {"currentModeId": "default", "availableModes": [
            {"id": "default", "name": "Default"}, {"id": "plan", "name": "Plan"}]}}),
    );
    harness
}

/// Sends a prompt from `conn` and returns the `session/prompt` request id.
fn prompt(harness: &mut Harness, conn: u64, text: &str) -> i64 {
    harness.command(
        conn,
        Command::Prompt {
            text: text.to_owned(),
            attachments: Vec::new(),
        },
    );
    harness.last_request("session/prompt")["id"]
        .as_i64()
        .unwrap()
}

fn ask_permission(harness: &mut Harness, request: i64) -> PermissionId {
    harness.input(Input::Agent(Inbound::Request {
        id: wire::RequestId::Number(request),
        method: "session/request_permission".to_owned(),
        params: json!({"sessionId": "s1",
            "toolCall": {"toolCallId": "call-1", "title": "Run cargo test", "kind": "execute"},
            "options": [
                {"optionId": "allow", "name": "Allow", "kind": "allow_once"},
                {"optionId": "deny", "name": "Deny", "kind": "reject_once"}]}),
    }));
    harness.transcript().permissions.last().unwrap().id
}

fn drain(receiver: &Receiver<ServerMessage>) -> Vec<ServerMessage> {
    receiver.try_iter().collect()
}

/// A GUI client's half of one conversation, wired to a harness without a
/// socket: its session, its connection, and what that connection has not
/// delivered.
struct Client {
    conn: u64,
    /// `None` while no connection carries the client.
    inbox: Option<Receiver<ServerMessage>>,
    session: ClientSession,
}

impl Client {
    /// Applies what the connection delivered since the last call, as the
    /// GUI's link does between frames, and answers with what it applied.
    fn pump(&mut self) -> Vec<ServerMessage> {
        let Some(inbox) = &self.inbox else {
            return Vec::new();
        };
        let delivered = drain(inbox);
        for message in &delivered {
            self.session.receive(message.clone()).unwrap();
        }
        delivered
    }

    /// The commands the client's session wants on the wire now: a new one,
    /// or one whose frame never reached a writer.
    fn outbox(&mut self) -> Vec<ClientMessage> {
        self.session.resend()
    }

    /// Queues `command` as the composer does, and returns the message its
    /// session wants written for it.
    fn send(&mut self, command: Command) -> ClientMessage {
        self.session.submit(command).unwrap();
        let mut queued = self.outbox();
        assert_eq!(queued.len(), 1, "the test queues one command at a time");
        queued.remove(0)
    }

    /// Hands `message` to the host on this connection and reports the write
    /// complete, as the link's writer does once its frame is written.
    fn write(&mut self, host: &mut Harness, message: ClientMessage) {
        let ClientMessage::Command { command, id } = message else {
            panic!("only commands follow the greeting");
        };
        host.command_with(self.conn, id, command);
        self.session.delivered(WriteOutcome::Written(id));
    }

    /// The connection ended: whatever it had not delivered is gone.
    fn lost(&mut self, host: &mut Harness) {
        host.input(Input::Detach(ConnId(self.conn)));
        self.session.lost(&spaceport_chat_core::Error::Closed);
        self.inbox = None;
    }

    /// Attaches again on the same connection, resuming after the client's
    /// own cursor, and applies the greeting.
    fn reconnect(&mut self, host: &mut Harness, capacity: usize) {
        let since = self.session.since();
        self.reconnect_with(host, since, capacity);
    }

    fn reconnect_with(&mut self, host: &mut Harness, since: Option<Cursor>, capacity: usize) {
        self.session.begin();
        self.inbox = Some(host.subscribe_bounded(self.conn, false, since, false, capacity));
        self.pump();
    }
}
