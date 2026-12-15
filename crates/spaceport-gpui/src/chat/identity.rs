//! Who a chat talks to: the agent, the host and folder its program runs in,
//! the model it reports, and which side owns its input. The chat header
//! states all of it before the first prompt, and the New Chat entry states
//! the host and folder before the chat exists.

use super::{ChatInput, Route, Target};
use crate::i18n::fl;
use crate::notifications::safe_text;
use spaceport_chat_protocol::{OptionCategory, Transcript};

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
