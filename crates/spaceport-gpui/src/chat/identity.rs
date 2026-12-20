//! Who a chat talks to: the agent, the host and folder its program runs in,
//! the model it reports, and which side owns its input. The chat header
//! states all of it before the first prompt, and the New Chat entry states
//! the host and folder before the chat exists.

use super::{ChatInput, Route, Source, Target};
use crate::i18n::fl;
use crate::notifications::safe_text;
use spaceport_backend::TerminalId;
use spaceport_chat_core::briefing_delivery::ProviderIdentity;
use spaceport_chat_protocol::{EndpointId, OptionCategory, Transcript};
use spaceport_client::session_key::SessionKey;

/// Where a chat's program runs, as its identity row says.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Host {
    /// This machine, whether Herdr 1 or herdr-core owns the pane.
    Local,
    /// An SSH host's Herdr.
    Ssh(String),
}

impl Host {
    pub(crate) fn of(route: &Route) -> Self {
        match route {
            Route::Local => Self::Local,
            Route::Ssh(host) => Self::Ssh(host.clone()),
        }
    }

    /// The host's name beside the agent's.
    pub(crate) fn label(&self) -> String {
        match self {
            Self::Local => fl!("chat-identity-host-local"),
            Self::Ssh(host) => fl!("chat-identity-host-ssh", host = safe_text(host, 80)),
        }
    }
}

/// The provider process or program holding a chat's conversation, as the
/// window reads it from the target it attached to.
///
/// An observed CLI conversation is held by the process the probe matched: its
/// pid and `/proc` start time, so a reused pid is another process. A chat
/// program is reached at the endpoint id a program session starts with, which
/// a new program session changes. The window has no process id for a program
/// it did not start itself, so the endpoint is the one identity it honestly
/// has there.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Incarnation {
    /// An observed CLI conversation, by the process that holds it.
    Observed { pid: u32, started_ticks: u64 },
    /// A chat program, by the endpoint id its session started with.
    Program(EndpointId),
}

impl Incarnation {
    pub(crate) fn of(source: &Source) -> Self {
        match source {
            Source::Observed(binding) => Self::Observed {
                pid: binding.pid,
                started_ticks: binding.started_ticks,
            },
            Source::Program(endpoint) => Self::Program(endpoint.clone()),
        }
    }
}

/// The stable session identity a reviewed answer names: the host, the terminal
/// place in that host's daemon, and the provider conversation it read.
pub(crate) type Session = SessionKey<Host, TerminalId, String>;

/// The provider session, stream epoch and process a reviewed answer names.
pub(crate) type Provider = ProviderIdentity<Incarnation>;

/// What the header states about one chat before its first prompt.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Identity {
    /// The agent's display name, as its program reports it.
    pub(crate) agent: String,
    /// The folder the session reported, when it reported one.
    pub(crate) folder: Option<String>,
    pub(crate) host: Host,
    /// What takes this chat's typing.
    pub(crate) input: ChatInput,
    /// The model the session reports, when it reports one.
    pub(crate) model: Option<String>,
}

impl Identity {
    pub(crate) fn of(target: &Target, transcript: &Transcript, input: ChatInput) -> Self {
        Self {
            agent: transcript.agent.clone(),
            folder: transcript
                .session
                .as_ref()
                .and_then(|session| session.cwd.clone()),
            host: Host::of(&target.route),
            input,
            model: transcript
                .option(OptionCategory::Model)
                .map(|option| option.current_name()),
        }
    }

    /// What the identity row says about this chat's input.
    pub(crate) fn input_label(&self) -> String {
        match self.input {
            ChatInput::Composer => fl!("chat-identity-input-owned"),
            ChatInput::ReadOnly => fl!("chat-identity-input-read-only"),
            ChatInput::Terminal => fl!("chat-identity-input-terminal"),
        }
    }
}

/// A New Chat button's tooltip: the agent, where the chat will run, and who
/// will type in it.
pub(crate) fn entry_line(agent: &str, host: &Host, folder: Option<&str>) -> String {
    let agent = safe_text(agent, 40);
    match folder {
        Some(folder) => fl!(
            "chat-entry-line-folder",
            agent = agent,
            host = host.label(),
            folder = safe_text(folder, 120)
        ),
        None => fl!("chat-entry-line", agent = agent, host = host.label()),
    }
}

/// A New Chat menu row's dimmed text: where the chat will run and who will
/// type in it.
pub(crate) fn entry_detail(host: &Host, folder: Option<&str>) -> String {
    match folder {
        Some(folder) => fl!(
            "chat-entry-detail-folder",
            host = host.label(),
            folder = safe_text(folder, 120)
        ),
        None => fl!("chat-entry-detail", host = host.label()),
    }
}
