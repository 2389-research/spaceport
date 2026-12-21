//! Why a confirmed action is not written.

use spaceport_client::session_key::Match;

/// Why a confirmation may not be written. Each variant is one whole refusal:
/// none of them clears part of a review.
///
/// The variants are a decision rather than a fault, so the caller says what
/// changed and asks the person to review again.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    // keep-sorted start
    /// The detail offers another action now than the one that was confirmed.
    #[error("the detail offers a different action now than the one you confirmed")]
    Action,
    /// The draft changed since the person read it: the caller advanced its
    /// revision — an edit, the undo of one, a request it replaced — or the
    /// request's words, fields or choices are not the ones read.
    #[error("the draft or its request changed since you reviewed it")]
    Edited,
    /// The transcript's stream epoch is not the one the review was made in: the
    /// program started or reloaded its session after the person read it.
    #[error("the program started its session again since you reviewed it")]
    Epoch {
        /// The stream epoch the session reads now.
        live: uuid::Uuid,
        /// The stream epoch the review was made in.
        reviewed: uuid::Uuid,
    },
    /// Another connection generation reads now, so nothing recorded before the
    /// restart is known to be the same session.
    #[error("the connection to the session restarted since you reviewed it")]
    Generation,
    /// The transcript does not prove the conversation the review names: it
    /// names none ([`Match::Terminal`]), or another ([`Match::Stale`]).
    #[error("you are no longer looking at the conversation you reviewed")]
    Identity(Match),
    /// Another provider process holds the session now.
    #[error("a different agent now holds the session you reviewed")]
    Incarnation,
    /// The payload is not the one the person confirmed.
    #[error("the detail no longer holds what you confirmed")]
    Payload,
    /// Another request stands where this one did.
    #[error("another request took the place of the one you reviewed")]
    Replaced,
    /// The fresh reading is not the reviewed conversation: another host or
    /// place is [`Match::Stale`] and the same terminal without the conversation
    /// is [`Match::Terminal`]. [`Match::Conversation`] never reaches here.
    #[error("you are no longer looking at the session you reviewed")]
    Session(Match),
    /// The source no longer carries the request: it was answered elsewhere or
    /// taken back.
    #[error("the request you reviewed was withdrawn")]
    Withdrawn,
    // keep-sorted end
}
