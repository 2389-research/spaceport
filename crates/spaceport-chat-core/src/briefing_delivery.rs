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
//! at all. [`ProviderIdentity`] holds them as one value, and the confirmation
//! holds the reviewed one as its provider identity: a [`Confirmation`]
//! that reaches [`Answers::answer`] therefore names the exact session the
//! person read, and cannot name two of its facts that disagree with each other.
//!
//! The adapter reads the session's own transcript id and cursor epoch and the
//! provider process read now, and hands them to [`Confirmation::check`] with
//! the rest of the target's reading, so the review and the moment are compared
//! in one place. No second reading of those facts is trusted, because there is
//! none: the caller never states them twice, once in the review and once in the
//! reading of the moment.
//!
//! # The session is checked, not assumed
//!
//! A question id is not a destination. Another session can wait on the same id,
//! the source can replace a question under the id the person reviewed, and a
//! program can start again in the same pane and ask the same words, so the
//! adapter reads every fact the `Session` itself can answer and hands it with
//! the target's reading to [`Confirmation::check`], which compares the whole
//! snapshot in one place and refuses when the review and that signature
//! disagree:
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
//! 4. The transcript still waits on the confirmed question and the target still
//!    carries it ([`Refusal::Withdrawn`]).
//! 5. The target's live request names the reviewed request's id
//!    ([`Refusal::Confirmation`]: [`ConfirmationRefusal::Replaced`]), and its
//!    question is the one the transcript waits on
//!    ([`ConfirmationRefusal::Edited`]).
//! 6. The connection generation and the request's own reading generation still
//!    agree, as do the reviewed host, place and conversation, provider
//!    identity, draft revision and action ([`Refusal::Confirmation`]).
//! 7. No earlier answer for that question is still in the session's hands
//!    ([`Refusal::Waiting`]): one question takes one answer at a time, so an
//!    acknowledgement can belong to at most one review.
//! 8. The question holds no field this program cannot show, and the confirmed
//!    answer fits it ([`Refusal::Answer`]). A form the person could not read, a
//!    field the request does not ask, a required field left out, or an option
//!    the field does not offer is refused whole, and never narrowed into
//!    something the session would take.
//! 9. The session takes a command now ([`Refusal::Session`]): a read-only
//!    transcript, a lost reading, or a full pending list refuses the answer as
//!    it refuses the composer's own write.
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
use crate::briefing_confirmation::{
    Confirmation, Current, Outcome, Refusal as ConfirmationRefusal,
};
use crate::briefing_request::BriefingRequest;
pub use crate::identity::ProviderIdentity;
use crate::identity::{Host, Incarnation};
use crate::session::{Delivery, Session};
use spaceport_backend::TerminalId;
use spaceport_chat_protocol::{Answer, AnswerError, ClientMessage, Command, CommandId, QuestionId};
use spaceport_client::session_key::{ConnectionGeneration, SessionKey};
use std::collections::VecDeque;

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
/// here. The review holds them ([`ProviderIdentity`]) and the adapter reads the
/// session's own transcript and cursor, so no reading of the moment can pass
/// for the one the person reviewed.
#[derive(Debug)]
pub struct Target<'a> {
    pub action: &'a Outcome,
    /// The caller's revision of the draft now: a count it advances on every
    /// edit it accepts, and never one it derives from the payload, which cannot
    /// see words put back as they were.
    pub edit_revision: u64,
    pub generation: ConnectionGeneration,
    pub incarnation: Incarnation,
    pub key: &'a SessionKey<Host, TerminalId, String>,
    pub payload: &'a Answer,
    pub request: Option<&'a BriefingRequest>,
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
    /// the command that carried each, the question it answered and the evidence
    /// that settled it.
    settled: VecDeque<Settled>,
}

/// One settled answer, with the command that carried it and the question it
/// answered.
#[derive(Debug)]
struct Settled {
    command: CommandId,
    delivery: Delivery,
    request: QuestionId,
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
    /// request, key, generation, process, draft revision, action and payload
    /// are compared once with the review by [`Confirmation::check`], beside the
    /// session's own stream epoch, transcript session id and waiting question
    /// ([`Refusal::Epoch`], [`Refusal::Identity`], [`Refusal::Withdrawn`], and
    /// [`Refusal::Confirmation`]). The gates are the [`Refusal`] variants, in
    /// the order the module documents, and [`Confirmation::check`] is the one
    /// comparison of the review with the live reading.
    pub fn answer(
        &mut self,
        session: &mut Session,
        confirmation: Confirmation,
        target: Target<'_>,
    ) -> Result<ClientMessage, Refusal> {
        if !session.live() {
            return Err(Refusal::Session(Box::new(SessionError::NotAttached)));
        }
        let cursor = session
            .since()
            .ok_or_else(|| Refusal::Session(Box::new(SessionError::NotAttached)))?;
        let request = confirmation.request().id();
        let question = session.transcript().question(request);
        let current = Current {
            action: target.action,
            edit_revision: target.edit_revision,
            epoch: cursor.epoch,
            generation: target.generation,
            incarnation: &target.incarnation,
            key: target.key,
            payload: target.payload,
            question,
            request: target.request,
            session_id: session
                .transcript()
                .session
                .as_ref()
                .map(|session| session.id.as_str()),
        };
        let confirmed = confirmation.check(current).map_err(|error| match error {
            ConfirmationRefusal::Epoch { live, reviewed } => Refusal::Epoch { live, reviewed },
            ConfirmationRefusal::Identity(matched) => Refusal::Identity(matched),
            ConfirmationRefusal::Withdrawn => Refusal::Withdrawn { request },
            other => Refusal::Confirmation(other),
        })?;
        let Some(question) = question else {
            return Err(Refusal::Withdrawn { request });
        };
        if let Some(id) = self.answering(request) {
            return Err(Refusal::Waiting { id });
        }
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
        self.settled.push_back(Settled {
            command: id,
            delivery,
            request: attempt.request,
        });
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
        std::mem::take(&mut self.settled)
            .into_iter()
            .map(|settled| (settled.request, settled.delivery))
            .collect()
    }

    /// Takes how the session concluded the one answer command `id` carried, or
    /// `None` when that command is not settled here.
    ///
    /// A command this window never handed over, and one whose outcome another
    /// caller already took, answer `None`. The outcome is removed from the
    /// record, so it is handed to one caller once and no second reader takes it
    /// for a later answer.
    pub fn take_settled_for(&mut self, id: CommandId) -> Option<(QuestionId, Delivery)> {
        let at = self
            .settled
            .iter()
            .position(|settled| settled.command == id)?;
        let settled = self.settled.remove(at)?;
        Some((settled.request, settled.delivery))
    }

    /// Whether the session still holds the write `id` carried in flight, so
    /// its outcome has not been concluded yet.
    pub fn in_flight(&self, id: CommandId) -> bool {
        self.in_flight.iter().any(|attempt| attempt.id == id)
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
