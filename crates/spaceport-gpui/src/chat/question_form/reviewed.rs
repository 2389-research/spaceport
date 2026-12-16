// ABOUTME: Holds the one answer a person reviewed, until the write that carries it.
// ABOUTME: Clears it against the draft they read, once, or names the fact that ended it.
//! The answer a person reviewed, held between the form and the write.
//!
//! A form's action is a review, not a button: what the person confirmed may be
//! written only to the draft they were reading, and only as the words or
//! choices they saw. [`Reviewed::record`] is that judgement written down, and
//! [`Reviewed::clear`] is the one gate a write asks immediately before it
//! carries the answer.
//!
//! # What is held, and where each fact comes from
//!
//! - The action ([`Outcome`]) and the payload: the whole [`Answer`] the form
//!   would send. Both come from [`Card::answer`], which is the one place a
//!   draft's answer is assembled and checked against the request
//!   ([`Question::validate`]). Nothing here re-reads a field, fills a missing
//!   answer, or narrows a refused one into something that would fit.
//! - The review (a [`Review`]), which is the draft's own stamp: which draft it
//!   was, the conversation epoch it appeared in, the request whole, and how
//!   many edits that draft had accepted. The request travels whole, so a
//!   reworded one asked under the same id is another review rather than the
//!   same question.
//!
//! The action is kept beside the answer rather than derived back out of it.
//! [`Outcome`] is the control the person pressed and [`Answer`] is the wire
//! value it sends; both are the same decision in two crates' own types, and
//! computing either from the other would be a second spelling of it.
//!
//! # The three actions, and the fourth
//!
//! A form offers Submit, Decline and Cancel. Submit carries the draft's fields,
//! and the shared model checks them. Decline and Cancel carry nothing of the
//! draft, so a person may take either on a form whose required field they never
//! filled in: [`Card::answer`] refuses a Submit for that field and takes these
//! two whole, and so does [`Reviewed::record`]. All three are recorded, because
//! all three are written to the one draft the person was reading.
//!
//! Later is none of them. Leaving the form open writes nothing, records nothing
//! and spends no review, and the draft stays exactly as the person left it, so
//! they may review it again after the trip to the terminal. Only an action they
//! took is held here.
//!
//! # What ends a review
//!
//! [`Reviewed::clear`] answers with the action, the answer and the request, or
//! with [`Refusal::Stale`]: the draft it names is no longer the draft in hand,
//! because it was edited and put back, because the request was replaced under
//! the same id with other words or other fields, because another epoch asked
//! it, or because this is a draft started again after the program resolved the
//! request. [`Review::names`] is the whole of that check, so the four facts
//! stay in one place, and an edit and the undo of it are two edits and not
//! none.
//!
//! A refusal is whole and names one fact, so the window can say what changed
//! instead of guessing, and the person reviews a fresh draft rather than
//! retrying a value composed for something else.
//!
//! # Once, and never sent from here
//!
//! [`Reviewed::clear`] takes the review by value and hands back a [`Cleared`],
//! and neither type is [`Clone`]: one review clears one write, and a refused
//! check ends the review as surely as an accepted one.
//!
//! Nothing here writes, queues, retries, replays or schedules anything, and it
//! reads nothing but the form's own fields, through [`Card::answer`]. It reads
//! no clock, connection, terminal or store: the deadline a request carries, the
//! live session it will be written to, and the check that the session still
//! waits on this request belong to the core's own confirmation and its handoff,
//! which is what a write passes this answer on to. This value binds the answer
//! to the one draft in this window that produced it, and says nothing about a
//! session.

use super::{Card, CardError, Outcome, Review};
use gpui::App;
use spaceport_chat_protocol::{Answer, Question};

/// Why a draft's action is not the answer a write may carry.
///
/// A refusal is a decision, not a fault: the caller says what is missing and
/// asks the person to act again rather than sending a substitute. Its words
/// belong to the caller, which localizes them; this module names only the case.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Refusal {
    /// The form's own answer was refused, so there is nothing to review: a
    /// required field left empty, a choice the field does not offer, or a
    /// question holding a field this program cannot show. The form says why
    /// beside the field.
    Answer(CardError),
    /// The draft issues no review at all: its conversation epoch is unknown, or
    /// its edit count has run out so no revision names it.
    Unreviewed,
    /// The draft is no longer the one the person read: another draft in its
    /// place, another conversation epoch, the request reworded or replaced
    /// under the same id, or an edit accepted since the review.
    Stale,
}

/// The one action and answer a person reviewed, with the draft they read.
pub(crate) struct Reviewed {
    action: Outcome,
    answer: Answer,
    review: Review,
}

impl Reviewed {
    /// Records what `card` would send for `action`, as the person reviewed it.
    ///
    /// The answer and its validation are the form's ([`Card::answer`]) and the
    /// stamp is the draft's ([`Card::review`]), so nothing is judged twice. A
    /// Submit on a draft the shared model refuses answers
    /// [`Refusal::Answer`], and a draft no review names answers
    /// [`Refusal::Unreviewed`]; neither holds anything.
    pub(crate) fn record(card: &Card, action: Outcome, cx: &App) -> Result<Self, Refusal> {
        let answer = card.answer(action, cx).map_err(Refusal::Answer)?;
        let review = card.review().ok_or(Refusal::Unreviewed)?;
        Ok(Self {
            action,
            answer,
            review,
        })
    }

    /// The action and answer to write, or the one fact that ended the review,
    /// asked against the draft this window holds now.
    ///
    /// `card` is the draft in hand in the moment of the write: a stored copy
    /// describes an older moment, which is the mistake a review exists to
    /// catch. This takes the review by value, so a refusal ends it as surely as
    /// an acceptance does.
    pub(crate) fn clear(self, card: &Card) -> Result<Cleared, Refusal> {
        if !self.review.names(card) {
            return Err(Refusal::Stale);
        }
        Ok(Cleared {
            action: self.action,
            answer: self.answer,
            question: self.review.question,
        })
    }
}

/// The action, answer and request a review cleared, for the write that carries
/// it.
///
/// Holding this is not sending it: nothing in this module writes anything.
pub(crate) struct Cleared {
    action: Outcome,
    answer: Answer,
    question: Question,
}

impl Cleared {
    /// The control the person pressed.
    pub(crate) fn action(&self) -> Outcome {
        self.action
    }

    /// The exact answer they confirmed, unmodified.
    pub(crate) fn answer(&self) -> &Answer {
        &self.answer
    }

    /// The request as they read it, whole: its words, its fields in their order
    /// and each field's choices in theirs.
    pub(crate) fn question(&self) -> &Question {
        &self.question
    }
}
