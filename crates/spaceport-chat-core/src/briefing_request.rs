// ABOUTME: Holds one source-supplied request as it was written, for the visit that answers it.
// ABOUTME: Refuses an answer from another connection, past the deadline, or about another form.
//! The original request one agent session waits on: the question the source
//! asked, its fields and its choices in the order the source gave them, and the
//! two facts that must stay beside it — the connection generation that read it
//! and the deadline it carries.
//!
//! # What is kept, never rewritten
//!
//! The [`Question`] travels whole and unmodified, so [`BriefingRequest::question`]
//! hands back exactly what the source sent: the wording, the field order, the
//! option order and the limits of each field are the source's own. Nothing here
//! renames a field, reorders a choice, fills a missing answer, merges two
//! fields or trims an option list. A question larger than the transcript's own
//! bounds ([`Question::fits`]) is refused at [`BriefingRequest::new`] instead of
//! being drawn as a smaller form, because a person may not answer a form the
//! source did not ask.
//!
//! # Identity, generation and deadline stay apart
//!
//! A request is identified by the question id the program assigned it
//! ([`BriefingRequest::id`]). The connection generation sits beside that
//! identity and never inside it, so a restart of the link closes a request
//! without renaming it, and a request read in another generation is answered in
//! neither. The deadline is separate again: [`BriefingRequest::expires_at_ms`]
//! is `None` for a request with none, which never expires on the clock.
//!
//! # What may be submitted
//!
//! [`BriefingRequest::check`] is the one gate. It refuses an answer read in
//! another generation, an answer to a request that is dead at its deadline
//! (`now >= expires_at_ms`, so the deadline itself is already past), an answer
//! to a request holding a field this program cannot show, and an answer that
//! does not fit every field the request asks. A refusal is whole: an answer
//! naming a field the request does not ask, leaving a required field out, or
//! offering a choice the field does not offer is never partly accepted, and
//! never narrowed into something that would fit.
//!
//! Nothing here sends an answer, holds a draft, decides which actions a view
//! offers, reads a clock, a terminal, a store or a connection, or writes copy.
//! The time is the caller's ([`BriefingRequest::expired`],
//! [`BriefingRequest::check`]); the wording of a refusal and the delivery of an
//! accepted answer belong to their owners.

use spaceport_chat_protocol::{Answer, AnswerError, Question, QuestionId};

/// One source-supplied request, as it was written.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BriefingRequest {
    expires_at_ms: Option<u64>,
    generation: u64,
    question: Question,
}

impl BriefingRequest {
    /// Holds `question`, read in connection generation `generation`, with the
    /// deadline the source gave it or `None` for a request with no deadline.
    ///
    /// `None` when the question is larger than the transcript's own bounds
    /// ([`Question::fits`]): this program would not keep it whole, and part of a
    /// question is not the question a person was asked. A question holding a
    /// field of a kind this program cannot show is still held — its wording is
    /// what the person is shown — and [`Self::check`] is where the answer is
    /// refused.
    pub fn new(question: Question, generation: u64, expires_at_ms: Option<u64>) -> Option<Self> {
        question.fits().then_some(Self {
            expires_at_ms,
            generation,
            question,
        })
    }

    /// The identity the program assigned this request, which is what an answer
    /// correlates with.
    pub fn id(&self) -> QuestionId {
        self.question.id
    }

    /// The question the source asked, verbatim: its message, its fields in
    /// their order, and each field's choices in their order.
    pub fn question(&self) -> &Question {
        &self.question
    }

    /// The connection generation that read this request. A reading from
    /// another generation is another link, so it cannot answer this one.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// The deadline the source gave this request, or `None` when it gave none.
    pub fn expires_at_ms(&self) -> Option<u64> {
        self.expires_at_ms
    }

    /// Whether this request is dead at `now_ms`. A request dies at its deadline
    /// rather than after it, so `now_ms >= expires_at_ms` is dead; one with no
    /// deadline never is.
    pub fn expired(&self, now_ms: u64) -> bool {
        self.passed_deadline(now_ms).is_some()
    }

    /// Whether `answer` may be submitted for this request as this caller holds
    /// it, or the one reason it may not.
    ///
    /// `generation` is the connection the caller reads in now. A request from
    /// another generation and a request past its deadline are refused before
    /// its wording is read, and a question holding a field this program cannot
    /// show is refused before any answer to it is judged: the person could not
    /// have seen the whole form, so no part of it is submitted.
    pub fn check(&self, generation: u64, now_ms: u64, answer: &Answer) -> Result<(), Refusal> {
        if generation != self.generation {
            return Err(Refusal::Generation {
                now: generation,
                read: self.generation,
            });
        }
        if let Some(expires_at_ms) = self.passed_deadline(now_ms) {
            return Err(Refusal::Expired { expires_at_ms });
        }
        if let Some(field) = self.question.unsupported() {
            return Err(Refusal::Unsupported {
                field: field.id.clone(),
            });
        }
        self.question.validate(answer).map_err(Refusal::Answer)
    }

    /// The deadline `now_ms` is at or past, while this request has one.
    fn passed_deadline(&self, now_ms: u64) -> Option<u64> {
        self.expires_at_ms
            .filter(|expires_at_ms| now_ms >= *expires_at_ms)
    }
}

/// Why a request takes no answer from this caller. Each variant is one whole
/// refusal: none of them accepts part of an answer.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Refusal {
    /// The caller reads in another connection generation: `read` is the
    /// generation the request was held in, `now` the one asking.
    Generation { read: u64, now: u64 },
    /// The request is dead at its deadline, so no answer of any kind goes out.
    Expired { expires_at_ms: u64 },
    /// The request holds a field of a kind this program cannot show, so no
    /// part of the form may be submitted.
    Unsupported { field: String },
    /// The answer does not fit the fields the request asks.
    Answer(AnswerError),
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests;
