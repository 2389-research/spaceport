// ABOUTME: Hands one confirmed answer to the session that was read for it.
// ABOUTME: Checks the review against the live session immediately before the write.
//! The one handoff from the answer a person confirmed to the session that
//! carries it, and the correlation that says whether it arrived.
//!
//! [`Answers::answer`] takes the [`Confirmation`] a review cleared, by value,
//! together with a [`Target`] read in the moment of the write. One review hands
//! over one answer: neither a confirmation nor what it clears is [`Clone`], and
//! a refused handoff ends the review as surely as a cleared one.
//!
//! # One identity, held whole
//!
//! The provider session id, the stream epoch and the provider process are one
//! reading of one conversation, and a person reviews the three together or not
//! at all. [`ProviderIdentity`] holds them as one value, and the delivery asks
//! for it in the confirmation's provider-process position: a [`Confirmation`]
//! that reaches [`Answers::answer`] therefore names the exact session the
//! person read, and cannot name two of its facts that disagree with each other.
//!
//! The adapter compares that value with the session's own transcript id and
//! cursor epoch, and with the provider process read now, and then hands the same
//! value to [`Confirmation::check`]. No second reading of those facts is
//! trusted, because there is none: the caller never states them twice, once in
//! the review and once in the reading of the moment.
//!
//! # The session is checked, not assumed
//!
//! A question id is not a destination. Another session can wait on the same id,
//! the source can replace a question under the id the person reviewed, and a
//! program can start again in the same pane and ask the same words, so the
//! adapter reads every fact the `Session` itself can answer and refuses when the
//! review and that session disagree:
//!
//! 1. The session holds a current transcript and a cursor
//!    ([`Refusal::Session`]).
//! 2. The cursor's stream epoch is the one the review was made in
//!    ([`Refusal::Epoch`]): a program that started or reloaded its session ends
//!    every review of the old one.
//! 3. The transcript names a provider session, and it is the one the review
//!    names ([`Refusal::Identity`]). A transcript with no session proves only a
//!    terminal, and another id is another conversation whatever the caller's own
//!    reading of the place says.
//! 4. The request is dead at its deadline ([`Refusal::Confirmation`] naming
//!    [`ConfirmationRefusal::Expired`]). Expiry is asked before withdrawal and
//!    replacement, because a dead request takes nothing whatever else moved.
//! 5. The transcript still waits on the confirmed question
//!    ([`Refusal::Withdrawn`]).
//! 6. No earlier answer for that question is still in the session's hands
//!    ([`Refusal::Waiting`]): one question takes one answer at a time, so an
//!    acknowledgement can belong to at most one review.
//! 7. The target's live request is the transcript's own question, id and words
//!    whole ([`Refusal::Confirmation`]): a different id was replaced, and the
//!    same id read again with other words was edited.
//! 8. [`Confirmation::check`] compares the reviewed host, place, conversation,
//!    connection generation, provider identity, request and deadline, draft
//!    revision, action and payload with the reading this adapter assembles from
//!    the session and the target ([`Refusal::Confirmation`]).
//! 9. The question holds no field this program cannot show, and the confirmed
//!    answer fits it ([`Refusal::Answer`]). A form the person could not read, a
//!    field the request does not ask, a required field left out, or an option
//!    the field does not offer is refused whole, and never narrowed into
//!    something the session would take.
//! 10. The session takes a command now ([`Refusal::Session`]): a read-only
//!     transcript, a lost reading, or a full pending list refuses the answer as
//!     it refuses the composer's own write.
//!
//! The target is the caller's reading of the connection, host, place, process,
//! request and detail, and this module cannot see the host, store or provider
//! process behind it. What it can do is fail closed on the facts the `Session`
//! carries, so a target read from another session, stream or conversation is
//! refused before the answer leaves the adapter.
//!
//! # The correlation is the session's own
//!
//! The answer is [`Command::AnswerQuestion`], submitted through
//! [`Session::submit_once`], so it keeps the same [`CommandId`] correlation and
//! bounds a prompt has and is written on the one connection it was submitted
//! on. This module keeps the one fact the session does not: which question that
//! command answers. The message [`Session::submit_once`] hands back names the
//! command to correlate, and the session writes it once when it dispatches
//! ([`Session::resend`]): nothing here dispatches, and no second write follows.
//!
//! A conclusion the session reports ([`Session::take_concluded`]) is passed
//! back with [`Answers::settle`], which answers with the question that command
//! answered. Only a command this adapter handed over settles, and only while
//! it is that question's one answer. [`Delivery::NotSent`] is a question left
//! unanswered because no writer took the answer before its connection ended, and
//! [`Delivery::Uncertain`] one left unanswered because nothing proves whether
//! the program received it: a person reviews a new answer in either case, and
//! the connection that comes back writes neither. Each outcome is kept, with
//! the question it answers and none of the words the answer carried, oldest
//! first and bounded, until a surface takes it ([`Answers::take_settled`]) and
//! says what became of that answer once; past the bound the oldest goes. A
//! conclusion for a command that already settled — an acknowledgement that
//! arrived after the connection came back — settles nothing, so it never
//! clears the draft kept for a newer review, and no part of this module retries
//! it.
//!
//! # What it never does
//!
//! No permission is answered here: a permission is answered with one of its
//! option ids ([`Command::Answer`]), which is not an [`Answer`], and a person
//! answers it in the terminal the request came from. Nothing here reads a
//! clock, connection, terminal or store, sends a message, retries, replays or
//! schedules a command, or writes copy.

mod error;
pub use error::Error;
/// A refused handoff, under the name this module's tests and a caller
/// wrapping it in its own refusal use; [`Error`] is the one definition.
pub use error::Error as Refusal;

// The crate's own failures, which a refused handoff keeps as its source.
use crate::Error as SessionError;
use crate::briefing_confirmation::{Confirmation, Current, Refusal as ConfirmationRefusal};
use crate::briefing_request::BriefingRequest;
use crate::session::{Delivery, Session};
use spaceport_chat_protocol::{
    Answer, AnswerError, ClientMessage, Command, CommandId, Cursor, QuestionId,
};
use spaceport_client::session_key::{ConnectionGeneration, Match, SessionKey};
use std::collections::VecDeque;

/// The one provider session a review was made in: the provider's own session
/// id, the stream epoch the caller read it at, and the process holding it then.
///
/// This is the value the delivery asks for in the confirmation's
/// provider-process position, so a [`Confirmation`] it accepts names these three
/// facts as one reading. The adapter compares it whole with the session's own
/// transcript id and cursor epoch and with the provider process holding the
/// conversation now: a program that started again under a reused question id is
/// another epoch, another process, or both, and the review ends with it.
#[derive(Debug, Eq, PartialEq)]
pub struct ProviderIdentity<I> {
    epoch: uuid::Uuid,
    incarnation: I,
    session_id: String,
}

impl<I> ProviderIdentity<I> {
    /// The identity of `session_id` in stream `epoch`, held by `incarnation`.
    ///
    /// `None` when `session_id` is empty or blank: an absent id proves only a
    /// terminal, so this value is never guessed from the place.
    pub fn new(session_id: impl Into<String>, epoch: uuid::Uuid, incarnation: I) -> Option<Self> {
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

    /// The provider session's own id.
    pub fn session_id(&self) -> &str {
        &self.session_id
    }
}

/// The caller's fresh reading of the one session it is about to write to.
///
/// Every field belongs to the moment of the write. `key` and `generation` name
/// the host, place and conversation the review was made in; `request` is the
/// source's request as it stands now; `action`, `payload` and `edit_revision`
/// are what the detail offers now and how many edits the caller accepted to the
/// draft; and `incarnation` is the provider process holding the conversation
/// now.
///
/// The provider session id and the stream epoch are deliberately not read from
/// here. The review holds them ([`ProviderIdentity`]) and the adapter compares
/// them with the `Session`'s own transcript and cursor, so no reading of the
/// moment can pass for the one the person reviewed.
#[derive(Debug)]
pub struct Target<'a, H, T, C, I, A> {
    pub action: &'a A,
    /// The caller's revision of the draft now: a count it advances on every
    /// edit it accepts, and never one it derives from the payload, which cannot
    /// see words put back as they were.
    pub edit_revision: u64,
    pub generation: ConnectionGeneration,
    pub incarnation: I,
    pub key: &'a SessionKey<H, T, C>,
    pub payload: &'a Answer,
    pub request: Option<&'a BriefingRequest>,
}

/// The session's own reading of the provider identity, compared with the one the
/// review holds, or the one fact that ends the review.
///
/// `cursor` is the position the session resumes from, so `epoch` is the stream
/// the transcript on screen was read in.
fn provider_identity<I>(
    session: &Session,
    cursor: Cursor,
    reviewed: &ProviderIdentity<I>,
    incarnation: I,
) -> Result<ProviderIdentity<I>, Refusal> {
    if cursor.epoch != reviewed.epoch() {
        return Err(Refusal::Epoch {
            live: cursor.epoch,
            reviewed: reviewed.epoch(),
        });
    }
    let live_session = session
        .transcript()
        .session
        .as_ref()
        .map(|session| session.id.as_str())
        .filter(|id| !id.trim().is_empty())
        .ok_or(Refusal::Identity(Match::Terminal))?;
    if live_session != reviewed.session_id() {
        return Err(Refusal::Identity(Match::Stale));
    }
    let session_id = live_session.to_owned();
    Ok(ProviderIdentity {
        epoch: cursor.epoch,
        incarnation,
        session_id,
    })
}

/// How many settled answers a window keeps the outcome of. Past it the oldest
/// goes, so answering all evening cannot grow the record without a bound while
/// the last few outcomes stay readable.
const MAX_SETTLED: usize = 8;

/// The answers one window has handed to its chat session, by the command the
/// session correlated each with, and what became of the ones that settled.
#[derive(Debug, Default)]
pub struct Answers {
    /// One command per answer in flight, oldest first. A question appears at
    /// most once.
    in_flight: Vec<Attempt>,
    /// What the session concluded of the answers that settled, oldest first:
    /// the question each answered and the evidence that settled it.
    settled: VecDeque<(QuestionId, Delivery)>,
}

/// One answer the session holds, and the question it answers.
#[derive(Debug)]
struct Attempt {
    id: CommandId,
    request: QuestionId,
}

impl Answers {
    /// Hands `confirmation` to `session` as the [`Target`] reads it now, and
    /// returns the message that sends it.
    ///
    /// `target` must be read from `session` in the moment of this call: its
    /// request is compared with the question the transcript still waits on, and
    /// its key, generation, process, draft revision, action and payload with
    /// the review. The provider session id and stream epoch come from the
    /// session itself and are compared with the [`ProviderIdentity`] the
    /// confirmation holds. The gates are the [`Refusal`] variants, in the order
    /// the module documents, and [`Confirmation::check`] runs after every read
    /// and immediately before the answer is submitted.
    pub fn answer<H, T, C, I, A>(
        &mut self,
        session: &mut Session,
        confirmation: Confirmation<H, T, C, ProviderIdentity<I>, A, Answer>,
        target: Target<'_, H, T, C, I, A>,
        now_ms: u64,
    ) -> Result<ClientMessage, Refusal>
    where
        A: PartialEq,
        C: PartialEq,
        H: PartialEq,
        I: PartialEq,
        T: PartialEq,
    {
        if !session.live() {
            return Err(Refusal::Session(Box::new(SessionError::NotAttached)));
        }
        let cursor = session
            .since()
            .ok_or_else(|| Refusal::Session(Box::new(SessionError::NotAttached)))?;
        let reviewed = confirmation.incarnation();
        let live = provider_identity(session, cursor, reviewed, target.incarnation)?;
        let request = confirmation.request().id();
        // Asked before withdrawal and replacement, as the confirmation asks it:
        // a dead request takes nothing whatever else moved.
        if let Some(expires_at_ms) = confirmation
            .request()
            .expires_at_ms()
            .filter(|expires_at_ms| now_ms >= *expires_at_ms)
        {
            return Err(Refusal::Confirmation(ConfirmationRefusal::Expired {
                expires_at_ms,
            }));
        }
        let question = session
            .transcript()
            .question(request)
            .ok_or(Refusal::Withdrawn { request })?;
        if let Some(id) = self.answering(request) {
            return Err(Refusal::Waiting { id });
        }
        let Some(live_request) = target.request else {
            return Err(Refusal::Withdrawn { request });
        };
        if live_request.id() != request {
            return Err(Refusal::Confirmation(ConfirmationRefusal::Replaced));
        }
        if live_request.question() != question {
            return Err(Refusal::Confirmation(ConfirmationRefusal::Edited));
        }
        let current = Current {
            action: target.action,
            edit_revision: target.edit_revision,
            generation: target.generation,
            incarnation: &live,
            key: target.key,
            payload: target.payload,
            request: Some(live_request),
        };
        let confirmed = confirmation
            .check(current, now_ms)
            .map_err(Refusal::Confirmation)?;
        if let Some(field) = question.unsupported() {
            return Err(Refusal::Answer(AnswerError::Unsupported {
                field: field.id.clone(),
            }));
        }
        question
            .validate(confirmed.payload())
            .map_err(Refusal::Answer)?;
        let message = session
            .submit_once(Command::AnswerQuestion {
                answer: confirmed.payload().clone(),
                question: request,
            })
            .map_err(|error| Refusal::Session(Box::new(error)))?;
        let ClientMessage::Command { id, .. } = &message else {
            return Err(Refusal::Uncorrelated);
        };
        self.in_flight.push(Attempt { id: *id, request });
        Ok(message)
    }

    /// Settles the answer the session reported for command `id`, and answers
    /// with the question it answered.
    ///
    /// `delivery` is one conclusion from [`Session::take_concluded`]. `None` for
    /// a command this window never handed over — another surface's command, or
    /// a conclusion that arrived after its own answer settled — so a stale
    /// acknowledgement settles nothing and clears no newer draft. A command the
    /// session wrote once settles at most once: [`Delivery::NotSent`] when no
    /// writer took it, [`Delivery::Uncertain`] when one may have. The outcome
    /// stays beside its question until [`Self::take_settled`] hands it on.
    pub fn settle(&mut self, id: CommandId, delivery: Delivery) -> Option<(QuestionId, Delivery)> {
        let at = self.in_flight.iter().position(|attempt| attempt.id == id)?;
        let attempt = self.in_flight.remove(at);
        let settled = (attempt.request, delivery);
        if self.settled.len() >= MAX_SETTLED {
            self.settled.pop_front();
        }
        self.settled.push_back(settled);
        Some(settled)
    }

    /// Takes how the session concluded each answer that settled since this was
    /// last asked, oldest first, so a surface can tell an answer no writer took
    /// ([`Delivery::NotSent`]) from one that may have run
    /// ([`Delivery::Uncertain`]), and either from one the program took or
    /// refused, and say it once. Nothing taken here is sent again or replayed,
    /// the record keeps no words the answer carried, and no draft is touched.
    /// A question ID can recur across reviews. Keep each receipt in order;
    /// never use the ID alone to update a current form or combine outcomes.
    pub fn take_settled(&mut self) -> Vec<(QuestionId, Delivery)> {
        std::mem::take(&mut self.settled).into()
    }

    /// The command this window is answering `request` with, while the session
    /// still holds it, so a detail can keep its form disabled until that
    /// answer settles.
    pub fn answering(&self, request: QuestionId) -> Option<CommandId> {
        self.in_flight
            .iter()
            .find(|attempt| attempt.request == request)
            .map(|attempt| attempt.id)
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests;
