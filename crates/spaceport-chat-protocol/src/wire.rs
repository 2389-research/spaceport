//! Messages between the chat program and an attached client.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    Answer, Attachment, Change, MAX_ATTACHMENTS, OptionValue, PermissionId, QuestionId, Transcript,
};

/// The attach protocol version; a client and program must agree exactly.
pub const VERSION: u32 = 1;

/// Additions to [`VERSION`] a client declares it reads in its greeting:
/// 1 is `Change::Activity`. A program sends a client of an earlier revision
/// only what that client can decode.
pub const REVISION: u32 = 1;

/// The structured-question spec revision this program implements: ACP v1
/// form elicitation (`elicitation/create`), as published by
/// `agent-client-protocol-schema` 1.24.0, narrowed to the shared model in
/// [`crate::Question`]. A client and program trade it in their greeting, and
/// a program never asks a client that did not declare it.
pub const QUESTIONS: u32 = 1;

/// The longest prompt a client may send, in bytes.
pub const MAX_PROMPT_SIZE: usize = 256 * 1024;

/// A position in one run's change stream.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
pub struct Cursor {
    /// Changes whenever the program starts or reloads its session.
    pub epoch: Uuid,
    /// The number of changes applied since the epoch began.
    pub seq: u64,
}

impl Cursor {
    /// The start of a new epoch: a history no earlier cursor belongs to, so
    /// every client replaces what it holds rather than merging into it.
    pub fn new_epoch() -> Self {
        Self {
            epoch: Uuid::new_v4(),
            seq: 0,
        }
    }
}

/// A client's identity for one command, kept across reconnects so a resend is
/// recognised.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CommandId(pub Uuid);

impl CommandId {
    pub fn random() -> Self {
        Self(Uuid::new_v4())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClientKind {
    /// Sheprd.
    Gui,
    /// A command-line client, such as a script.
    Cli,
    #[serde(other)]
    Other,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "type")]
pub enum ClientMessage {
    /// The first message on a connection.
    Hello {
        client: ClientKind,
        /// Whether this client shows structured questions and answers them.
        /// Absent from a client that cannot, which is then never asked one.
        #[serde(default)]
        questions: bool,
        /// The [`REVISION`] this client reads; 0 from clients that predate
        /// revisions.
        #[serde(default)]
        revision: u32,
        /// The last cursor this client applied, to resume without a snapshot.
        #[serde(default)]
        since: Option<Cursor>,
        version: u32,
    },
    Command {
        command: Command,
        id: CommandId,
    },
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "command")]
pub enum Command {
    /// Sends a prompt now, or queues it behind the running turn.
    Prompt {
        text: String,
        /// Files sent with it, at most [`MAX_ATTACHMENTS`].
        #[serde(default)]
        attachments: Vec<Attachment>,
    },
    /// Ends the running turn, declines its pending permission requests, and
    /// drops queued prompts.
    Cancel,
    /// Stops the running turn and holds the prompts behind it until
    /// [`Command::ResumeQueue`]: unlike `Cancel`, nothing queued is dropped
    /// and no prompt is sent meanwhile. Declines the requests the turn left
    /// open, as `Cancel` does.
    Stop,
    /// Answers one permission request, with one of its options.
    Answer {
        option: String,
        permission: PermissionId,
    },
    /// Answers one structured question: submitted, declined, or cancelled.
    AnswerQuestion {
        answer: Answer,
        question: QuestionId,
    },
    SetMode {
        id: String,
    },
    /// Changes a setting, such as the model or the thinking level.
    SetOption {
        id: String,
        value: OptionValue,
    },
    /// Withdraws a queued prompt before it is sent.
    Unqueue {
        id: CommandId,
    },
    /// Drops every queued prompt.
    ClearQueue,
    /// Sends the oldest held prompt once the agent is free: the queue flows
    /// again. Does nothing when nothing is held.
    ResumeQueue,
    /// Answers permission requests with their allow option from now on,
    /// including those waiting, or goes back to asking.
    SetAutoAccept {
        on: bool,
    },
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "type")]
pub enum ServerMessage {
    /// The first message on a connection.
    Welcome {
        agent: String,
        /// The Herdr pane the program runs in, when it runs in one.
        #[serde(default)]
        pane: Option<String>,
        /// The [`QUESTIONS`] revision the program offers this client, which is
        /// absent when the program asks it nothing: it says nothing, or it
        /// cannot show questions.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        questions: Option<u32>,
        version: u32,
    },
    /// The whole transcript as of `cursor`; replaces whatever the client had.
    Snapshot {
        cursor: Cursor,
        transcript: Box<Transcript>,
    },
    /// One change, which brings the client to `cursor`.
    Change { change: Change, cursor: Cursor },
    /// The outcome of one command.
    Ack {
        id: CommandId,
        #[serde(default)]
        rejected: Option<Rejection>,
    },
    /// The program closes the connection after this message.
    Bye { reason: ByeReason },
}

/// Why a command did nothing.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, thiserror::Error)]
#[serde(rename_all = "snake_case")]
pub enum Rejection {
    #[error("the prompt is empty")]
    EmptyPrompt,
    #[error("the prompt is longer than the program accepts")]
    PromptTooLong,
    #[error("the agent cannot take prompts")]
    NotReady,
    #[error("no turn is running")]
    NotWorking,
    #[error("that permission request was already answered")]
    UnknownPermission,
    #[error("that is not one of the request's options")]
    UnknownOption,
    #[error("that answer does not fit the question")]
    InvalidAnswer,
    #[error("the agent has no such mode")]
    UnknownMode,
    #[error("the agent has no such setting, or it does not take that value")]
    UnknownSetting,
    #[error("that prompt is no longer queued")]
    UnknownQueued,
    #[error("that question was already answered or withdrawn")]
    UnknownQuestion,
    #[error("this window does not show questions")]
    NoQuestions,
    #[error("the program could not deliver the command to the agent")]
    AgentUnavailable,
    #[error("a prompt takes at most {MAX_ATTACHMENTS} files")]
    TooManyAttachments,
    #[error("too many prompts are waiting; wait for the turn to end")]
    QueueFull,
    #[error("an attached file does not exist or cannot be read")]
    UnknownFile,
    /// A command this program's version does not know, from a newer client.
    #[error("this chat program is older than this app; start a new chat to use that")]
    Unsupported,
    #[serde(other)]
    #[error("the program refused the command")]
    Other,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "reason")]
pub enum ByeReason {
    /// The client speaks another protocol version.
    Version { supported: u32 },
    /// The program is exiting.
    Exiting,
    /// The first message was not `Hello`.
    Handshake,
}
