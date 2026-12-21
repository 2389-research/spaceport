// ABOUTME: Holds one source-supplied request as it was written, for the visit that answers it.
// ABOUTME: Keeps its wording, fields and choices whole until the confirmation checks an answer.
//! The original request one agent session waits on: the question the source
//! asked, its fields and its choices in the order the source gave them, and the
//! one fact that must stay beside it — the connection generation that read it.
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
//! # Identity and generation stay apart
//!
//! A request is identified by the question id the program assigned it
//! ([`BriefingRequest::id`]). The connection generation sits beside that
//! identity and never inside it, so a restart of the link closes a request
//! without renaming it, and a request read in another generation is answered in
//! neither.
//!
//! # Where an answer is checked
//!
//! This value keeps only what the source sent; it takes no answer itself.
//! [`crate::briefing_confirmation::Confirmation::check`] compares the review
//! snapshot with the live reading (epoch, generation, question, request
//! identity, action and payload); it does not validate answer fields or reject
//! unsupported field kinds. That form-validation boundary is
//! [`crate::briefing_delivery::Answers::answer`], which rejects unsupported
//! fields and validates the whole answer before handing it to the session: an
//! answer naming a field the request does not ask, leaving a required field
//! out, or offering a choice the field does not offer is never partly accepted,
//! and never narrowed into something that would fit.
//!
//! Nothing here sends an answer, holds a draft, decides which actions a view
//! offers, reads a clock, a terminal, a store or a connection, or writes copy.
//! The wording of a refusal and the delivery of an accepted answer belong to
//! their owners.

use spaceport_chat_protocol::{Question, QuestionId};

/// One source-supplied request, as it was written.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BriefingRequest {
    generation: u64,
    question: Question,
}

impl BriefingRequest {
    /// Holds `question`, read in connection generation `generation`.
    ///
    /// `None` when the question is larger than the transcript's own bounds
    /// ([`Question::fits`]): this program would not keep it whole, and part of a
    /// question is not the question a person was asked. A question holding a
    /// field of a kind this program cannot show is still held — its wording is
    /// what the person is shown — and `Answers::answer` refuses every answer to
    /// it as unsupported.
    pub fn new(question: Question, generation: u64) -> Option<Self> {
        question.fits().then_some(Self {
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
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests;
