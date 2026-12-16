// ABOUTME: Holds one question's form in the stage it stands in: editing, or the one reviewed answer it may write.
// ABOUTME: Lets that review go on an edit, a replacement or a deadline, and writes it once with the stamp it was read from.
//! The stage one question's form stands in, between the draft a person edits
//! and the one write its answer reaches.
//!
//! A form is edited, then reviewed, then written, and each of those is a
//! decision the person makes. A window that let one stand for another would
//! send what nobody read: a review taken of a draft they have since changed, or
//! a second write of an answer already on its way. So one draft holds one stage
//! at a time.
//!
//! # The two stages
//!
//! A [`Stage::editing`] form holds its draft alone. Nothing is held, so there
//! is nothing to invalidate, nothing to hand over and no receipt to keep.
//!
//! A reviewed form holds its draft and the one [`Reviewed`] answer a person
//! recorded of it. The review carries its own stamp — the
//! [`Review`](super::Review) naming that draft, the request whole, the
//! conversation epoch it appeared in and the count of edits it had accepted — so
//! this value keeps one review and not a copy of what it was read from.
//!
//! A second activation while a review is held reviews nothing
//! ([`Refusal::AlreadyReviewed`]): the review the person took first stands until
//! it is handed over, invalidated, or released back to editing. Replacing it
//! would let a later reading of the draft pass for the words they read.
//!
//! # What ends a held review
//!
//! [`Stage::invalidate`] lets the review go when it no longer names the draft in
//! hand — an accepted edit or the undo of one, a request the source replaced
//! under the same id, another conversation epoch, or a draft started again after
//! the program resolved the request — or when the request's deadline is at or
//! past `now_ms`. It writes nothing, records nothing, and answers whether it let
//! go of a review.
//!
//! [`Stage::edit`] is the person's own leave. The review is released and the
//! draft stays exactly as they left it, editable and unreviewed, so they may
//! review it again after the trip to the terminal.
//!
//! # One handoff, from a reading the caller supplies
//!
//! [`Stage::handoff`] takes the held review out of the stage and hands it to the
//! one typed path there is ([`handoff::answer`], and beneath it the core's
//! [`Answers::answer`]). The moment of the write is the caller's [`Live`], read
//! from the sources that own each fact; nothing here reads the moment or copies
//! a reviewed fact into it. The review is spent whether the handoff is accepted
//! or refused, so a second activation cannot write the same answer twice, and a
//! refused one writes nothing at all.
//!
//! The receipt is kept from what came back: the command the session correlated
//! ([`Receipts::handed`]), with the review's own stamp, and only after a
//! successful handoff. A refusal records none, because no command was named.
//!
//! # What it never does
//!
//! Nothing here reads a clock, a connection, a terminal or a store: the time is
//! the caller's, and the session is the one it is handed. Nothing is queued,
//! retried, replayed or scheduled from here, and no answer or field of one is
//! kept.

use super::handoff::{self, Live};
use super::receipts::Receipts;
use super::reviewed::{Authority, Refusal as ReviewRefusal, Reviewed};
use super::{Card, Outcome};
use gpui::App;
use spaceport_chat_core::briefing_delivery::Answers;
use spaceport_chat_core::session::Session;
use spaceport_chat_protocol::ClientMessage;

/// What a form holds: its draft alone, or its draft and the one review of it.
enum State<H, T, C, I> {
    Editing,
    Reviewed(Box<Reviewed<H, T, C, I>>),
}

/// The stage one question's form stands in, holding at most one review.
///
/// `H`, `T`, `C` and `I` are the reviewed session's own types, as
/// [`Reviewed`] names them; nothing here inspects them.
pub(crate) struct Stage<H, T, C, I> {
    state: State<H, T, C, I>,
}

impl<H, T, C, I> Default for Stage<H, T, C, I> {
    fn default() -> Self {
        Self::editing()
    }
}

impl<H, T, C, I> Stage<H, T, C, I> {
    /// A form a person is editing, holding no review.
    pub(crate) fn editing() -> Self {
        Self {
            state: State::Editing,
        }
    }

    /// The one review this stage holds, while it holds one.
    pub(crate) fn held(&self) -> Option<&Reviewed<H, T, C, I>> {
        match &self.state {
            State::Editing => None,
            State::Reviewed(reviewed) => Some(reviewed),
        }
    }

    /// Records what `card` would send for `action`, and the session facts
    /// `authority` read in the same moment, as the one review this form holds.
    ///
    /// The answer and its validation are the form's and the stamp is the
    /// draft's, so nothing is judged twice. A submit the shared model refuses
    /// answers [`Refusal::Review`], session facts naming another request, draft
    /// epoch or connection likewise, and a review already held answers
    /// [`Refusal::AlreadyReviewed`]; none of them holds anything or replaces
    /// what is held.
    pub(crate) fn review(
        &mut self,
        card: &Card,
        action: Outcome,
        authority: Authority<H, T, C, I>,
        cx: &App,
    ) -> Result<(), Refusal> {
        if matches!(self.state, State::Reviewed(_)) {
            return Err(Refusal::AlreadyReviewed);
        }
        let reviewed = Reviewed::record(card, action, authority, cx).map_err(Refusal::Review)?;
        self.state = State::Reviewed(Box::new(reviewed));
        Ok(())
    }

    /// Lets the held review go when it is no longer the one this draft may
    /// write, and answers whether it let go of one.
    ///
    /// `card` is the draft in hand and `now_ms` the caller's time. A review
    /// that still names the draft, whose request is not yet dead at `now_ms`,
    /// stays held; one the draft has moved past, or whose deadline is at or
    /// past the time, is released and the form is editable again. Nothing is
    /// written or recorded either way.
    pub(crate) fn invalidate(&mut self, card: &Card, now_ms: u64) -> bool {
        let ended = match &self.state {
            State::Editing => false,
            State::Reviewed(reviewed) => !reviewed.names(card) || reviewed.expired(now_ms),
        };
        if !ended {
            return false;
        }
        self.state = State::Editing;
        true
    }

    /// Returns to editing the draft, letting go of the held review, and answers
    /// whether there was one to let go.
    ///
    /// This is the person leaving the review themselves: the draft is untouched
    /// and may be reviewed again, and nothing is written.
    pub(crate) fn edit(&mut self) -> bool {
        let held = matches!(self.state, State::Reviewed(_));
        self.state = State::Editing;
        held
    }

    /// Hands the held review to `session` as `live` reads the moment, writes
    /// down the command that carries it in `receipts`, and answers with the
    /// message that sends it.
    ///
    /// The review is taken out of the stage before the handoff, so it is spent
    /// on a refusal as much as on an acceptance: a stage with no review answers
    /// [`Refusal::Nothing`] rather than writing an answer composed for an
    /// earlier moment. `card` and `live` are read in the moment of the write by
    /// the caller, and [`handoff::answer`] is the one path an answer takes; the
    /// gates it asks are neither repeated nor skipped here.
    pub(crate) fn handoff(
        &mut self,
        answers: &mut Answers,
        session: &mut Session,
        card: &Card,
        live: Live<'_, H, T, C, I>,
        now_ms: u64,
        receipts: &mut Receipts,
    ) -> Result<ClientMessage, Refusal>
    where
        C: PartialEq,
        H: PartialEq,
        I: PartialEq,
        T: PartialEq,
    {
        let State::Reviewed(reviewed) = std::mem::replace(&mut self.state, State::Editing) else {
            return Err(Refusal::Nothing);
        };
        let stamp = reviewed.stamp();
        let message = handoff::answer(answers, session, *reviewed, card, live, now_ms)
            .map_err(Refusal::Handoff)?;
        // A receipt names the command the session correlated the answer with,
        // so it is kept from the message that came back and never guessed. The
        // session names one command for every answer it recorded, and an
        // answer it did not record reached no session at all.
        if let ClientMessage::Command { id, .. } = &message {
            receipts.handed(*id, stamp);
        }
        Ok(message)
    }
}

/// Why a stage did not do what it was asked.
///
/// A refusal is a decision rather than a fault: the person reviews the draft in
/// hand again, or acts on the form they left, rather than retrying a value
/// composed for another moment.
#[derive(Debug)]
pub(crate) enum Refusal {
    /// The stage already holds a review, so this activation reviewed nothing.
    /// The held review is the one the person took first.
    AlreadyReviewed,
    /// The reviewed answer did not reach the session; the core's own refusal
    /// names the one fact that ended it.
    Handoff(handoff::Refusal),
    /// The stage holds no review to hand over: none was recorded, or the one it
    /// held was already handed over, invalidated or released.
    Nothing,
    /// No review was recorded: the form's own answer was refused, its draft
    /// issues none, or the session facts name another request, epoch or
    /// connection.
    Review(ReviewRefusal),
}
