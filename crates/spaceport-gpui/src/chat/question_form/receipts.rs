// ABOUTME: Keeps what became of each answer a window handed to its chat session.
// ABOUTME: Binds every outcome to the draft it was reviewed from, never to its id alone.
//! What became of each structured answer this window handed to its chat
//! session, kept beside the draft that produced it.
//!
//! [`Answers`] holds the answers in flight and the outcomes that settled, by
//! the command the session correlated each with, and names the question each
//! answered. A question id is not a draft: the same id can be asked again in
//! the same conversation, in the same epoch and in the same words, and a person
//! may be filling in that newer request while an older answer settles. This
//! keeps the one fact a surface needs to tell those apart. At the moment a
//! reviewed answer is handed over, the draft's own [`Review`] travels with the
//! command that carries it, so the outcome stays bound to the draft the person
//! read rather than to a number that may name another one.
//!
//! # What a receipt is
//!
//! A [`Receipt`] is one answer that settled, with the command that carried it
//! and the review it was recorded from. Its [`Receipt::delivery`] is the core's
//! own [`Delivery`], said whole and unaltered: the program took the answer
//! ([`Delivery::Accepted`]), it never left ([`Delivery::NotSent`]), it may have
//! reached the program and nothing proves either way
//! ([`Delivery::Uncertain`]), or the program refused it
//! ([`Delivery::Refused`]). Nothing here turns one of those into another: an
//! answer that may have run is never reported as one that ran, one no writer
//! took is never reported as refused, and no receipt is followed by a write, a
//! retry or a replay.
//!
//! # The draft in hand is what a receipt is read against
//!
//! [`Receipt::names`] answers whether a receipt is about the draft a window
//! holds now: the same draft it was reviewed from ([`Review::names`]), not one
//! that replaced it under the same id, not one edited since, and not one
//! reworded or asked in another conversation epoch.
//! [`Receipt::clears`] is the one decision a form asks of a receipt — whether
//! the draft may be let go because the program took its answer — and it holds
//! only for the draft that answer was reviewed from, and only when the program
//! took it. A request asked again under a reused id is another draft, so an
//! older answer's receipt clears nothing of it; an answer that never left, one
//! the program refused and one that may have run all leave the draft with the
//! person to review again.
//!
//! # What it never does
//!
//! Nothing here reads a clock, a connection, a terminal or a store. It sends no
//! command and keeps no words or choices an answer carried: a receipt names the
//! command, the outcome and the draft, and nothing the person typed.
//! Settling is the core's ([`Answers::settle`]), so only an answer this window
//! handed over settles here, and only once.

use super::{Card, Review};
use spaceport_chat_core::briefing_delivery::Answers;
use spaceport_chat_core::session::Delivery;
use spaceport_chat_protocol::CommandId;
use std::collections::VecDeque;

/// How many settled answers a window keeps the outcome of. Past it the oldest
/// goes, so answering all evening cannot grow the record without a bound while
/// the last few outcomes stay readable.
pub(crate) const MAX_RECEIPTS: usize = 8;

/// One answer this window handed over, with the draft it was reviewed from.
#[derive(Debug)]
struct Sent {
    /// The command the session correlated the answer with.
    command: CommandId,
    /// The draft the answer was reviewed from, kept so the outcome can be read
    /// against the client's own draft once the session concludes it.
    review: Review,
}

/// What became of one answer this window handed over, bound to the draft it was
/// reviewed from.
#[derive(Debug)]
pub(crate) struct Receipt {
    /// The command the session correlated the answer with, read by tests that
    /// prove which command an outcome belongs to.
    #[cfg(test)]
    command: CommandId,
    /// What the session concluded of that command.
    delivery: Delivery,
    /// The draft the answer was reviewed from.
    review: Review,
}

impl Receipt {
    /// The command that carried the answer.
    #[cfg(test)]
    pub(crate) fn command(&self) -> CommandId {
        self.command
    }

    /// What became of the answer, as the session concluded it and without a
    /// reading of this module's own.
    pub(crate) fn delivery(&self) -> Delivery {
        self.delivery
    }

    /// Whether this receipt is about the draft `card` holds now: the draft the
    /// answer was reviewed from ([`Review::names`]), not one that replaced it
    /// under the same id, not one edited since the review, and not one asked in
    /// another conversation epoch.
    pub(crate) fn names(&self, card: &Card) -> bool {
        self.review.names(card)
    }

    /// Whether this receipt lets go of the draft `card` holds now: the program
    /// took the answer this draft was reviewed from, and `card` is that draft.
    ///
    /// An answer no writer took, one the program refused and one that may have
    /// run each keep the draft, because each leaves the person something to
    /// review again, and a newer draft asked under the same id was never the
    /// one answered.
    #[cfg(test)]
    pub(crate) fn clears(&self, card: &Card) -> bool {
        self.delivery == Delivery::Accepted && self.names(card)
    }
}

/// The answers one window handed to one chat session, and what became of the
/// ones that settled.
///
/// The record belongs to that session: a command id means nothing to another
/// connection, so a chat that comes back to the window starts with none.
#[derive(Debug, Default)]
pub(crate) struct Receipts {
    /// One command per answer handed over, oldest first. A question appears at
    /// most once, because [`Answers`] refuses a second answer to one.
    in_flight: Vec<Sent>,
    /// What became of the answers that settled, oldest first. Each outcome
    /// stays readable beside the draft it belongs to until the bound drops the
    /// oldest.
    settled: VecDeque<Receipt>,
}

impl Receipts {
    /// Remembers that `command` carries the answer `review` was recorded from,
    /// as the window hands it to its session.
    ///
    /// The review is the draft's own stamp ([`super::reviewed::Reviewed::stamp`]),
    /// not a new reading of the draft: it names the words and choices the
    /// person confirmed and the count of edits that draft had accepted, so what
    /// the session later concludes is read against what they reviewed.
    pub(crate) fn handed(&mut self, command: CommandId, review: Review) {
        self.in_flight.push(Sent { command, review });
    }

    /// Applies the conclusions the session reported, handing each to the core's
    /// [`Answers`] and keeping what became of the answers this window handed
    /// over.
    ///
    /// `concluded` is one [`Session::take_concluded`](spaceport_chat_core::session::Session::take_concluded)
    /// drain, taken after every poll the window applies. The core settles only
    /// the answers this window handed over and only once, so a conclusion for
    /// another surface's command, and an acknowledgement that arrived after its
    /// answer settled, keep nothing here. A settled answer frees its question
    /// for a fresh review only in [`Answers`]; no draft is dropped or edited by
    /// this module, and nothing it keeps is sent again.
    /// Returns every unclaimed conclusion in order for the ordinary prompt outbox.
    #[must_use]
    pub(crate) fn apply(
        &mut self,
        answers: &mut Answers,
        concluded: Vec<(CommandId, Delivery)>,
    ) -> Vec<(CommandId, Delivery)> {
        let mut rest = Vec::new();
        for (command, delivery) in concluded {
            let Some((_question, delivery)) = answers.settle(command, delivery) else {
                rest.push((command, delivery));
                continue;
            };
            let Some(at) = self
                .in_flight
                .iter()
                .position(|sent| sent.command == command)
            else {
                continue;
            };
            let sent = self.in_flight.remove(at);
            if self.settled.len() >= MAX_RECEIPTS {
                self.settled.pop_front();
            }
            self.settled.push_back(Receipt {
                #[cfg(test)]
                command,
                delivery,
                review: sent.review,
            });
        }
        rest
    }

    /// The newest outcome for the draft `card` holds now, or `None` while
    /// nothing settled for that draft.
    ///
    /// The same draft is answered again only after its earlier answer settled,
    /// so the newest receipt is the one that stands for it. A receipt for
    /// another draft is never reported, whatever question id it names: a
    /// request asked again under a reused id is another draft, and a draft
    /// edited past its review is not the one the person read.
    pub(crate) fn receipt(&self, card: &Card) -> Option<&Receipt> {
        self.settled
            .iter()
            .rev()
            .find(|receipt| receipt.names(card))
    }

    /// How many outcomes this holds, so a test can read the bound.
    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.settled.len()
    }
}
