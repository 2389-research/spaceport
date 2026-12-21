//! Who a chat talks to: the agent, the host and folder its program runs in,
//! the model it reports, and which side owns its input. The chat header
//! states all of it before the first prompt, and the New Chat entry states
//! the host and folder before the chat exists.

use super::{ChatInput, Source, Target};
use crate::i18n::fl;
use crate::notifications::safe_text;
use spaceport_backend::TerminalId;
use spaceport_chat_core::briefing_delivery::ProviderIdentity;
pub(crate) use spaceport_chat_core::identity::{Host, Incarnation};
use spaceport_chat_protocol::{OptionCategory, Transcript};
use spaceport_client::session_key::SessionKey;

/// The host's name beside an agent's, as the identity row and the New Chat
/// entry show it.
pub(crate) fn host_label(host: &Host) -> String {
    match host {
        Host::Local => fl!("chat-identity-host-local"),
        Host::Ssh(host) => fl!("chat-identity-host-ssh", host = safe_text(host, 80)),
    }
}

/// The provider process or program holding the chat whose target `source` was
/// read from.
pub(crate) fn incarnation(source: &Source) -> Incarnation {
    match source {
        Source::Observed(binding) => Incarnation::Observed {
            pid: binding.pid,
            started_ticks: binding.started_ticks,
        },
        Source::Program(endpoint) => Incarnation::Program(endpoint.clone()),
    }
}

/// The stable session identity a reviewed answer names: the host, the terminal
/// place in that host's daemon, and the provider conversation it read.
pub(crate) type Session = SessionKey<Host, TerminalId, String>;

/// The provider session, stream epoch and process a reviewed answer names.
pub(crate) type Provider = ProviderIdentity;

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
            host = host_label(host),
            folder = safe_text(folder, 120)
        ),
        None => fl!("chat-entry-line", agent = agent, host = host_label(host)),
    }
}

/// A New Chat menu row's dimmed text: where the chat will run and who will
/// type in it.
pub(crate) fn entry_detail(host: &Host, folder: Option<&str>) -> String {
    match folder {
        Some(folder) => fl!(
            "chat-entry-detail-folder",
            host = host_label(host),
            folder = safe_text(folder, 120)
        ),
        None => fl!("chat-entry-detail", host = host_label(host)),
    }
}
