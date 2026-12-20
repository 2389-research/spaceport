// ABOUTME: Holds the answer a person reviewed, with the session they reviewed it in.
// ABOUTME: Clears it against the draft they read, once, or names the fact that ended it.
//! The answer a person reviewed and the session they reviewed it in, held
//! between the form and the write.
//!
//! A form's action is a review, not a button: what the person confirmed may be
//! written only to the draft they were reading, only in the session they read it
//! in, and only as the words or choices they saw. [`Reviewed::record`] is that
//! judgement written down, and [`Reviewed::clear`] is the one gate a write asks
//! immediately before it carries the answer.
//!
//! # What is held, and where each fact comes from
//!
//! The draft's facts are the form's:
//!
//! - The action ([`Outcome`]) and the payload: the whole [`Answer`] the form
//!   would send. Both come from [`Card::answer`], which is the one place a
//!   draft's answer is assembled and checked against the request
//!   ([`Question::validate`](spaceport_chat_protocol::Question::validate)).
//!   Nothing here re-reads a field, fills a missing answer, or narrows a
//!   refused one into something that would fit.
//! - The review (a [`Review`]), which is the draft's own stamp: which draft it
//!   was, the conversation epoch it appeared in, the request whole, and how many
//!   edits that draft had accepted. The request travels whole, so a reworded one
//!   asked under the same id is another review rather than the same question.
//!
//! The session's facts are the caller's, handed once in the moment of the review
//! ([`Authority`]) and frozen here: the session key, the connection generation
//! it was read in, the provider identity the person was reading, and the
//! source's request with the deadline it carries. They are held as the core's
//! own [`Confirmation`], so the one value the write carries is the one the
//! person cleared.
//!
//! # One reading, and never a later one
//!
//! [`Reviewed::record`] takes the session facts by value and [`Reviewed::clear`]
//! hands back only what it froze. Nothing here has a setter, a second
//! constructor or a field that can be replaced, so a session, generation,
//! provider or deadline read after the person reviewed it cannot take the
//! reviewed one's place: a write that finds them changed is refused, not
//! re-authorized. The comparison with the moment of the write is the core's
//! ([`Confirmation::check`]), and the reading it compares against is the
//! caller's; this value is never that reading.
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
//! two whole, and so does [`Reviewed::record`]. A question holding a field this
//! window cannot show refuses every action, as the core delivery refuses it.
//! All three allowed actions are recorded, because all three are written to the
//! one draft the person was reading.
//!
//! Later is none of them. Leaving the form open writes nothing, records nothing
//! and spends no review, and the draft stays exactly as the person left it, so
//! they may review it again after the trip to the terminal. Only an action they
//! took is held here.
//!
//! # What ends a review
//!
//! [`Reviewed::clear`] answers with the frozen [`Confirmation`], or with
//! [`Refusal::Stale`]: the draft it names is no longer the draft in hand,
//! because it was edited and put back, because the request was replaced under
//! the same id with other words or other fields, because another epoch asked
//! it, or because this is a draft started again after the program resolved the
//! request. [`Review::names`] is the whole of that check, so the four facts
//! stay in one place, and an edit and the undo of it are two edits and not none.
//!
//! A refusal is whole and names one fact, so the window can say what changed
//! instead of guessing, and the person reviews a fresh draft rather than
//! retrying a value composed for something else.
//!
//! # Once, and never sent from here
//!
//! [`Reviewed::clear`] takes the review by value and hands back the
//! [`Confirmation`], and neither type is [`Clone`]: one review clears one write,
//! and a refused check ends the review as surely as an accepted one.
//!
//! Nothing here writes, queues, retries, replays or schedules anything. It reads
//! no clock, connection, terminal or store: the form's fields it reads itself
//! ([`Card::answer`]), and the session, provider and request it holds were read
//! by the caller in the same moment and are frozen here. The deadline a request
//! carries, the live session it will be written to, and the check that the
//! session still waits on this request belong to the core's own confirmation and
//! its handoff, which is what a write passes this confirmation on to. This value
//! binds the answer to the one draft in this window that produced it, and to the
//! one session the person reviewed it in.

use super::{Card, CardError, Outcome};
use gpui::App;
use spaceport_chat_core::{
    briefing_confirmation::Confirmation, briefing_delivery::ProviderIdentity,
    briefing_request::BriefingRequest,
};
use spaceport_chat_protocol::{Answer, Question};
use spaceport_client::session_key::{ConnectionGeneration, SessionKey};
use std::{cell::Cell, rc::Rc};

/// One draft's count of the edits it accepted, which a review of it records so
/// that the write after the review carries what the person read.
///
/// The count is typed rather than a bare number because its last value is not a
/// revision any later edit could change: an edit accepted past it leaves
/// [`Spent`](Self::Spent), which names no revision at all, so a review taken
/// before that edit cannot be mistaken for a draft a person is still editing.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Edits {
    /// The draft accepted this many edits.
    Counted(u64),
    /// The count ran out, so no review can name this draft.
    Spent,
}

impl Edits {
    /// The revision a review of the draft records, or `None` when the count
    /// ran out and the draft cannot be reviewed.
    pub(crate) fn revision(self) -> Option<u64> {
        match self {
            Self::Counted(count) => Some(count),
            Self::Spent => None,
        }
    }

    /// This count with one more edit accepted. A spent count stays spent, so a
    /// later edit never hands back a revision a review has already named.
    fn edited(self) -> Self {
        match self {
            Self::Counted(count) => count.checked_add(1).map_or(Self::Spent, Self::Counted),
            Self::Spent => Self::Spent,
        }
    }
}

/// Counts one edit the draft `edits` belongs to accepted.
pub(crate) fn count_edit(edits: &Cell<Edits>) {
    edits.set(edits.get().edited());
}

/// A local record of the draft at review time. Only [`Card::review`] creates it.
#[derive(Clone, Debug)]
pub(crate) struct Review {
    /// Each card owns a distinct edit counter. Keeping the allocation alive
    /// prevents a later card from reusing its address.
    pub(super) card: Rc<Cell<Edits>>,
    /// The conversation epoch that draft appeared in, which is always known: a
    /// draft in an unknown epoch issues no review.
    pub(super) epoch: uuid::Uuid,
    /// The request whole, so a replacement asked under the same id is another
    /// review.
    pub(super) question: Question,
    /// The count of edits the draft had accepted when it was read.
    pub(super) revision: u64,
}

impl Review {
    /// Whether this review still names `card`: the draft that issued it, still
    /// in its known epoch, asking the same request whole, at the same count of
    /// edits. A draft edited and put back, replaced by a reworded request, or
    /// started again under the same id answers `false`, even when its words and
    /// its count are the ones the review recorded.
    pub(crate) fn names(&self, card: &Card) -> bool {
        Rc::ptr_eq(&card.edits, &self.card)
            && card.question == self.question
            && card.epoch == Some(self.epoch)
            && card.edit_revision() == Some(self.revision)
    }
}

/// A review as the core holds it: the action and answer the person took, with
/// the session facts they took it in, frozen when they reviewed.
pub(crate) type Held<H, T, C, I> = Confirmation<H, T, C, ProviderIdentity<I>, Outcome, Answer>;

/// The session facts a review rests on, read in the moment of the review.
///
/// `H`, `T` and `C` are the session key's own types and `I` is the caller's
/// provider-process identity; nothing here inspects them. Every field is read
/// from the source that owns it, and [`Reviewed::record`] takes the whole value
/// by value, so the review holds one reading and no later one reaches it.
pub(crate) struct Authority<H, T, C, I> {
    /// The connection generation the session and the request were read in.
    pub(crate) generation: ConnectionGeneration,
    /// The session the person was reading, revalidated when they reviewed.
    pub(crate) key: SessionKey<H, T, C>,
    /// The provider session, stream epoch and process the person reviewed.
    pub(crate) provider: ProviderIdentity<I>,
    /// The request the source carried, whole, with the deadline it named.
    pub(crate) request: BriefingRequest,
}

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
    /// The session facts name another request than the draft in hand reads, so
    /// a review of them would rest on a question this person never saw.
    Request,
    /// The session facts are not one reading: the request was read in another
    /// connection generation than the one named, so no review stands in it.
    Generation,
    /// The draft is no longer the one the person read: another draft in its
    /// place, another conversation epoch, the request reworded or replaced
    /// under the same id, or an edit accepted since the review.
    Stale,
    /// The draft issues no review at all: its conversation epoch is unknown, or
    /// its edit count has run out so no revision names it.
    Unreviewed,
}

/// The one action and answer a person reviewed, with the session they reviewed
/// it in and the draft they read.
pub(crate) struct Reviewed<H, T, C, I> {
    confirmation: Held<H, T, C, I>,
    review: Review,
}

impl<H, T, C, I> Reviewed<H, T, C, I> {
    /// Records what `card` would send for `action`, and the session it would
    /// send it to, as the person reviewed both.
    ///
    /// The answer and its validation are the form's ([`Card::answer`]) and the
    /// stamp is the draft's ([`Card::review`]), so nothing is judged twice.
    /// `authority` is the caller's one reading of the session, the provider and
    /// the source's request in the same moment; it is taken by value, so what
    /// this holds is what the person reviewed.
    ///
    /// A Submit on a draft the shared model refuses answers
    /// [`Refusal::Answer`], a draft no review names answers
    /// [`Refusal::Unreviewed`], and session facts naming another request than
    /// the draft reads answer [`Refusal::Request`]; none of them holds anything.
    pub(crate) fn record(
        card: &Card,
        action: Outcome,
        authority: Authority<H, T, C, I>,
        cx: &App,
    ) -> Result<Self, Refusal> {
        let answer = card.answer(action, cx).map_err(Refusal::Answer)?;
        let review = card.review().ok_or(Refusal::Unreviewed)?;
        let Authority {
            generation,
            key,
            provider,
            request,
        } = authority;
        if provider.epoch() != review.epoch {
            return Err(Refusal::Stale);
        }
        if request.question() != card.question() {
            return Err(Refusal::Request);
        }
        let confirmation = Confirmation::new(
            key,
            generation,
            provider,
            request,
            action,
            answer,
            review.revision,
        )
        .ok_or(Refusal::Generation)?;
        Ok(Self {
            confirmation,
            review,
        })
    }

    /// The action the person took, as the form's own control.
    ///
    /// It is kept beside the answer rather than derived back out of it, so a
    /// surface that names what a confirmation writes reads the control the
    /// person pressed and not a second spelling of it.
    pub(crate) fn action(&self) -> Outcome {
        *self.confirmation.action()
    }

    /// The exact words or choices the person confirmed, as the form assembled
    /// them and the shared model accepted them.
    ///
    /// This is the payload the write carries, so a surface that draws what will
    /// be sent reads it here rather than re-reading a draft's fields.
    pub(crate) fn payload(&self) -> &Answer {
        self.confirmation.payload()
    }

    /// The request the person reviewed, whole and as the source asked it.
    ///
    /// The review holds the request it was read from, so a request the source
    /// has since reworded or replaced is not what this answers.
    pub(crate) fn question(&self) -> &Question {
        self.confirmation.request().question()
    }

    /// The draft this review names, as the window hands the answer over, so
    /// what the session later concludes stays bound to the draft the person
    /// read rather than to a question id that may name another one.
    ///
    /// The value is the same stamp [`Self::clear`] checks the draft against, so
    /// keeping it keeps the draft's own identity alive ([`Review`] holds its
    /// edit counter) and a later draft is never mistaken for it.
    pub(crate) fn stamp(&self) -> Review {
        self.review.clone()
    }

    /// Whether the request this review names is dead at `now_ms`, so no answer
    /// of it can go out. The deadline is the one the request carried when the
    /// person reviewed it, and a request with none never expires on the clock.
    pub(crate) fn expired(&self, now_ms: u64) -> bool {
        self.confirmation.expired(now_ms)
    }

    /// Whether this review still names `card`: the draft it was read from, in
    /// the epoch it appeared in, asking the request whole, at the count of
    /// edits that draft had accepted.
    ///
    /// [`Self::clear`] asks the same question in the moment of the write; this
    /// asks it earlier, so a caller holding a review can let go of one the
    /// person has already moved past instead of waiting for the write.
    pub(crate) fn names(&self, card: &Card) -> bool {
        self.review.names(card)
    }

    /// The frozen confirmation to write, or the one fact that ended the review,
    /// asked against the draft this window holds now.
    ///
    /// `card` is the draft in hand in the moment of the write: a stored copy
    /// describes an older moment, which is the mistake a review exists to
    /// catch. This takes the review by value, so a refusal ends it as surely as
    /// an acceptance does, and what it hands back are the facts the person
    /// reviewed rather than a reading of now.
    pub(crate) fn clear(self, card: &Card) -> Result<Held<H, T, C, I>, Refusal> {
        if !self.review.names(card) {
            return Err(Refusal::Stale);
        }
        Ok(self.confirmation)
    }
}
