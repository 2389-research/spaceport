// ABOUTME: Names the host and the provider process or program that hold one chat session.
// ABOUTME: Keeps them below the views, so a reviewed snapshot can name them as concrete values.
//! The chat-session facts that are not the place a session lives: the host the
//! chat talks to, the provider process or program holding its conversation, and
//! the provider session's own identity — its session id and stream epoch beside
//! that process.
//!
//! All are the window's own readings, defined here so the reviewed snapshot a
//! question confirmation holds ([`crate::briefing_confirmation::Confirmation`])
//! names them concretely. Nothing here reads a connection, a terminal or a
//! store, and no value inspects the provider's conversation.

use crate::discovery::Route;
use spaceport_chat_protocol::EndpointId;

/// Where a chat's program runs, as its identity row says.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Host {
    /// This machine, whether Herdr 1 or herdr-core owns the pane.
    Local,
    /// An SSH host's Herdr.
    Ssh(String),
}

impl Host {
    /// The host `route` reaches, as the window reads it from a chat's target.
    pub fn of(route: &Route) -> Self {
        match route {
            Route::Local => Self::Local,
            Route::Ssh(host) => Self::Ssh(host.clone()),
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
pub enum Incarnation {
    /// An observed CLI conversation, by the process that holds it.
    Observed {
        /// The process's id.
        pid: u32,
        /// The process's start time in clock ticks, so a reused pid is another
        /// process.
        started_ticks: u64,
    },
    /// A chat program, by the endpoint id its session started with.
    Program(EndpointId),
}

/// The one provider session a review was made in: the provider's own session
/// id, the stream epoch the caller read it at, and the process holding it then.
///
/// The confirmation holds this value, so a review names these three facts as
/// one reading. [`Confirmation::check`](crate::briefing_confirmation::Confirmation::check)
/// compares it with the session's own transcript id and cursor epoch and with
/// the provider process holding the conversation now: a program that started
/// again under a reused question id is another epoch, another process, or both,
/// and the review ends with it.
#[derive(Debug, Eq, PartialEq)]
pub struct ProviderIdentity {
    epoch: uuid::Uuid,
    incarnation: Incarnation,
    session_id: String,
}

impl ProviderIdentity {
    /// The identity of `session_id` in stream `epoch`, held by `incarnation`.
    ///
    /// `None` when `session_id` is empty or blank: an absent id proves only a
    /// terminal, so this value is never guessed from the place.
    pub fn new(
        session_id: impl Into<String>,
        epoch: uuid::Uuid,
        incarnation: Incarnation,
    ) -> Option<Self> {
        let session_id = session_id.into();
        (!session_id.trim().is_empty()).then_some(Self {
            epoch,
            incarnation,
            session_id,
        })
    }

    /// The stream epoch the session was read at.
    pub fn epoch(&self) -> uuid::Uuid {
        self.epoch
    }

    /// The provider process or program that holds the conversation.
    pub fn incarnation(&self) -> &Incarnation {
        &self.incarnation
    }

    /// The provider session's own id.
    pub fn session_id(&self) -> &str {
        &self.session_id
    }
}
