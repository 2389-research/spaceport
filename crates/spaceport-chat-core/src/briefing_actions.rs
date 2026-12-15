//! Which actions a Briefing detail may offer for the session it shows, from
//! what the provider itself reports and from the turn a person reviewed.
//!
//! Four intents stay separate here because they reach the agent differently: a
//! message starts a turn, a queue holds a prompt behind the turn that runs, a
//! steer adds the person's direction to that turn, and a stop ends it. A client
//! that reads one as another has already done what the person did not choose: a
//! steer that quietly waits for the next turn, a message that silently queues
//! behind the running one, or a stop nobody asked for. So the answer is one
//! [`Offer`] per action: a steer the provider lacks leaves the queue and the
//! message exactly as they were.
//!
//! # What decides an offer
//!
//! A read-only attachment supports no commands, even when the provider does.
//! A stale review still takes precedence. The remaining checks are:
//!
//! - The provider's own capability report ([`Capabilities`]). A provider that
//!   does not say it steers is never offered a steer, whatever its session is
//!   doing. This module reads no status, no agent name and no protocol version
//!   to fill that report: a running turn is not evidence that a provider
//!   steers, and an idle one is not evidence that it queues.
//! - The conversation on screen, against the one the person reviewed
//!   ([`Reviewed`]): a nonempty session id, stream epoch and connection generation.
//!   Another session, epoch or connection is a conversation this client has not
//!   reviewed, so every action is [`Offer::Stale`] until the person looks
//!   again.
//! - The turn that runs now, against the turn the detail showed. A message
//!   needs no running turn, because it starts one. A queue, steer or stop was
//!   composed for the turn on screen, so a different turn running is
//!   [`Offer::Changed`]: the direction is not carried to the turn that replaced
//!   it, the queued prompt does not wait behind it, and the stop does not end
//!   it.
//!
//! Every answer is a pure function of what the caller hands over. Nothing here
//! sends a command, focuses or reads a terminal, fetches a transcript or holds a
//! clock; the caller keeps the liveness of its own connection, and dispatches
//! what a person confirms over the path it already has.

use spaceport_chat_protocol::{Transcript, Turn};
use spaceport_client::session_key::ConnectionGeneration;
use uuid::Uuid;

/// What a chat program reports it can do, one field per action.
///
/// The caller fills this from the provider's own capability report.
/// [`Capabilities::default`] supports nothing, which is what a program that
/// reports nothing gets: no button is offered on a guess.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Capabilities {
    /// Accepts a new instruction, which starts a turn.
    pub message: bool,
    /// Holds a prompt behind the turn that runs.
    pub queue: bool,
    /// Adds the person's direction to the turn that runs.
    pub steer: bool,
    /// Ends the turn that runs.
    pub stop: bool,
}

/// The conversation a person reviewed, and the turn its detail showed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Reviewed {
    /// The epoch of the stream the detail was read from, as `Cursor::epoch`
    /// names it. The program starts a new one when it starts or reloads its
    /// session, so no review reaches across one.
    pub epoch: Uuid,
    /// The connection on which the review was made.
    pub generation: ConnectionGeneration,
    /// The provider's session id, as the transcript's `session` names it.
    pub session: Option<String>,
    /// The turn the detail showed. A queue, steer or stop was composed for this
    /// turn, and not for whichever turn runs by the time it is confirmed.
    pub turn: Option<Turn>,
}

/// What this client reads now for the one session a detail is showing.
#[derive(Clone, Copy, Debug)]
pub struct Current<'a> {
    /// What the provider reports it can do.
    pub capabilities: Capabilities,
    /// The epoch the transcript was read in.
    pub epoch: Uuid,
    /// The connection that supplied this transcript and its capabilities.
    pub generation: ConnectionGeneration,
    /// The transcript on screen, whose own `session` and `turn` are the facts
    /// this answers from.
    pub transcript: &'a Transcript,
}

/// Whether one action may be offered now, and when it may not, why.
///
/// A variant that is not [`Offer::Open`] disables that one action. The others
/// keep their own answers, so a provider that cannot steer still offers what it
/// can do.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Offer {
    /// Offer it. Delivery still requires a separate, live target check.
    Open,
    /// The conversation or its stream is not the one reviewed, so nothing here
    /// reaches the session on screen.
    Stale,
    /// The provider does not report this action, so no turn makes it possible.
    Unsupported,
    /// A turn runs, so a new instruction cannot start one now. A queue is the
    /// action that waits behind it, and neither is drawn as the other.
    TurnRunning,
    /// Nothing runs, so there is no turn to add direction to, queue behind or
    /// stop.
    NoTurn,
    /// Another turn runs than the one the person reviewed.
    Changed,
}

/// One offer per action, so a caller disables only what cannot run.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Actions {
    pub message: Offer,
    pub queue: Offer,
    pub steer: Offer,
    pub stop: Offer,
}

impl Actions {
    /// The offers for `reviewed`, read against what this client holds now.
    ///
    /// Precedence is the order the gates are asked in: a conversation this
    /// client has not reviewed offers nothing, then a provider that does not
    /// report an action never offers it, and only then does the running turn
    /// decide between starting one and acting on the one on screen.
    pub fn of(reviewed: &Reviewed, current: Current<'_>) -> Self {
        let transcript = current.transcript;
        let session = transcript
            .session
            .as_ref()
            .map(|session| session.id.as_str());
        let stale = current.generation != reviewed.generation
            || current.epoch != reviewed.epoch
            || session.is_none_or(|id| id.trim().is_empty())
            || reviewed.session.as_deref() != session;
        let capabilities = if transcript.read_only {
            Capabilities::default()
        } else {
            current.capabilities
        };
        let decide = |needs: Needs, supported: bool| {
            offer(needs, stale, supported, reviewed.turn, transcript.turn)
        };
        Self {
            message: decide(Needs::Start, capabilities.message),
            queue: decide(Needs::Reviewed, capabilities.queue),
            steer: decide(Needs::Reviewed, capabilities.steer),
            stop: decide(Needs::Reviewed, capabilities.stop),
        }
    }
}

/// What an action needs from the turn it applies to.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Needs {
    /// No running turn: the action starts one.
    Start,
    /// The running turn the person reviewed.
    Reviewed,
}

/// One action's offer: the target's identity, the provider's report, and then
/// the turn, where `reviewed` is the turn the person saw and `turn` runs now.
fn offer(
    needs: Needs,
    stale: bool,
    supported: bool,
    reviewed: Option<Turn>,
    turn: Option<Turn>,
) -> Offer {
    if stale {
        return Offer::Stale;
    }
    if !supported {
        return Offer::Unsupported;
    }
    match (needs, turn) {
        (Needs::Start, None) => Offer::Open,
        (Needs::Start, Some(_)) => Offer::TurnRunning,
        (Needs::Reviewed, None) => Offer::NoTurn,
        (Needs::Reviewed, Some(turn)) if Some(turn) == reviewed => Offer::Open,
        (Needs::Reviewed, Some(_)) => Offer::Changed,
    }
}

#[cfg(test)]
mod tests;
