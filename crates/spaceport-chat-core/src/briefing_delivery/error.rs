//! Why one confirmed answer did not reach the session.

use crate::briefing_confirmation::Error as ConfirmationRefusal;
use spaceport_chat_protocol::{AnswerError, CommandId, QuestionId};
use spaceport_client::session_key::Match;

/// Why one confirmed answer did not reach the session. Each variant is whole:
/// none of them hands part of an answer over, and each ends the review that
/// produced the value.
///
/// The variants are a decision rather than a fault, so the caller says what
/// moved and asks the person to review again. No variant words a request, a
/// command or a stream to the person: those are the source's own ids and the
/// session's correlation, kept for the caller and never put in a message.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    // keep-sorted start
    /// The answer is not whole for the form the session waits on, or the form
    /// holds a field this program cannot show and no answer of any kind goes
    /// out. The question's own validation is kept as the source.
    #[error("the answer does not match the requested fields")]
    Answer(#[source] AnswerError),
    /// The review no longer matches the session: another reading of the
    /// connection, host, place, conversation or provider process, a request
    /// that was withdrawn, replaced or edited, a deadline that passed or moved,
    /// a draft revision that moved, or an action or payload the detail no
    /// longer holds. The confirmation names which fact ended the review, and
    /// stays the source so the person reads that one fact.
    #[error("{0}")]
    Confirmation(#[source] ConfirmationRefusal),
    /// The transcript's stream epoch is not the one the review was made in: the
    /// program started or reloaded its session after the person read it.
    #[error("the program started its session again since you reviewed it")]
    Epoch {
        /// The stream epoch the session reads now.
        live: uuid::Uuid,
        /// The stream epoch the review was made in.
        reviewed: uuid::Uuid,
    },
    /// The transcript does not prove the conversation the review names: it
    /// names none ([`Match::Terminal`]), or another ([`Match::Stale`]). What
    /// the caller read about the place settles nothing here.
    #[error("you are no longer looking at the conversation you reviewed")]
    Identity(Match),
    /// The session cannot take the answer now: no current transcript or
    /// cursor, a read-only transcript, or a full pending list, as it refuses
    /// the composer's own write. That failure is kept as the source, so a
    /// caller can tell which one it was.
    #[error("{0}")]
    Session(#[source] Box<crate::Error>),
    /// The session handed back a message with no command to correlate. Nothing
    /// is recorded, so nothing could settle that answer; `Session::submit_once`
    /// hands back the command it recorded, so this guards the adapter's own
    /// assumption rather than a state a caller can reach.
    #[error("the session did not name the command that carries the answer")]
    Uncorrelated,
    /// An earlier answer for that question is still in the session's hands, so
    /// this one would race its acknowledgement.
    #[error("an earlier answer to this question is still on its way")]
    Waiting {
        /// The command the session still holds for that question.
        id: CommandId,
    },
    /// The session no longer waits on that question: the source answered it
    /// elsewhere, took it back, or replaced it.
    #[error("the request you reviewed was withdrawn")]
    Withdrawn {
        /// The question the review answered.
        request: QuestionId,
    },
    // keep-sorted end
}
