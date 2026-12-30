//! Walking the entries one search found, from the place the person was reading.
//!
//! A search answers what it found ([`Answer`]); this decides which of those
//! entries the person is at, what their next and previous steps reach, and what
//! their Escape returns to. It reads the answer a search already made and the
//! copy it was made from ([`RetainedConversation`]), and nothing else: no
//! terminal cell, daemon message, file or path is read, and nothing is attached
//! to, focused, sent or answered.
//!
//! # Where a walk begins, and where it stops
//!
//! A walk belongs to one search of one conversation. It begins at the place the
//! person was reading, named by the entry the list had at its top, and keeps
//! that place for as long as the search is open: asking a new term replaces what
//! the search found but never where they started, so Escape returns to where
//! they were rather than to a hit they walked past. How far into that entry the
//! list had scrolled stays with the caller, which clamps it to the entry's own
//! height and drops it with the entry.
//!
//! Until the person steps, a walk has no place. The first step lands on the hit
//! nearest the place they were reading, in the direction asked — and on the
//! nearest hit the other way when that direction holds none, so the first step
//! always lands somewhere. After that a step moves one hit in the direction
//! asked and stops at that end rather than starting again, so the place shown
//! never repeats a hit the person did not ask for again.
//!
//! # A place is an entry, not a position among the hits
//!
//! Entries are named by [`EntryId`], which the program assigns in increasing
//! order, so the hits of one answer are ordered by the same numbers. A walk
//! keeps the entry the person is at rather than its index: an answer that lists
//! the same entries in another order, or that adds older ones, leaves them at
//! the same entry. An answer that no longer finds that entry leaves the walk
//! with no place at all rather than moving them to the nearest hit.
//!
//! # A hit the copy no longer holds is refused, never replaced
//!
//! The copy a search reads is bounded and losable: the program truncates older
//! entries, and the copy drops wording to stay inside its own ceilings, so an
//! entry the answer found when the search ran may be gone by the time the
//! person steps. Each step therefore reads the one hit it lands on against the
//! copy at hand, and answers [`Step::Refresh`] with the reason when that hit
//! cannot be shown. A walk never substitutes the nearest hit it can still show,
//! and never skips over such a hit for one further on, because the entries
//! listed would then be some other set than the one the search found. A
//! conversation the live reading no longer proves refuses every step the same
//! way ([`Refresh::Conversation`]), and so does a copy the live reading no
//! longer proves: the wording one conversation shows is never another's, so a
//! hit is never shown out of a copy retained for another conversation or read
//! in another connection generation, even where that copy's entries happen to
//! carry the same ids and wording at the same offsets. Both are proved at every
//! place and every step, and neither is proved once at the start and trusted
//! after, because a reading, a generation and the copy at hand are all read
//! again while the search is open.
//!
//! What the copy can tell is that the offsets a hit names still fall inside the
//! wording it keeps for that entry, on character boundaries, and what line the
//! hit would draw from it: the excerpt the hit carries is read again from the
//! wording at hand, so an entry rewritten to text of the same length, which
//! still holds those offsets, is refused rather than shown with the line the
//! search read.
//!
//! Nothing here reads a clock, a socket, a daemon or a store, executes an
//! escape, follows a path, or writes copy.

use super::matching::excerpt;
use super::{Answer, Hit, Owner, RetainedConversation};
use spaceport_chat_protocol::EntryId;

/// What one step of a walk shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// The hit the person is at, which the copy at hand still holds.
    Show(Hit),
    /// The step would leave the answer's hits: the walk already stands at the
    /// end it walks toward. Nothing moved.
    End,
    /// There is nothing to show, because no step has been taken yet or the
    /// answer found no hit at all. Read [`Walk::answer`] before drawing this as
    /// a search that found nothing.
    Nothing,
    /// The hit cannot be shown from what is retained now, so the person asks
    /// their search again. Rather than a step, this names what changed; the
    /// place the walk was at is left where it was.
    Refresh(Refresh),
}

/// Why a hit the answer found can no longer be shown.
///
/// Each variant is a decision for the caller to state, not a fault: the person
/// asks their search again, and no answer about other wording is substituted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refresh {
    /// The live reading no longer proves the conversation and connection the
    /// hits were found in. Another host, another place, a replacement agent, a
    /// daemon that started again and another connection generation all read
    /// this way.
    Conversation,
    /// The copy no longer keeps the entry, so the wording the hit was found in
    /// is gone: the program truncated it, or the copy dropped it to stay inside
    /// its ceilings.
    Evicted(EntryId),
    /// The wording the copy keeps for the entry changed under the hit, so the
    /// offsets the hit names no longer fall inside what that entry says.
    Rewritten(EntryId),
}

/// Which way a step walks the entries an answer found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Toward {
    /// Toward the newest entry.
    Newer,
    /// Toward the oldest entry.
    Older,
}

/// The place a person is at among the entries one search found, kept for as
/// long as that search is open.
#[derive(Debug)]
pub struct Walk<H, T, C> {
    /// What the newest ask found, with what of the stretch it could not read.
    answer: Answer,
    /// The entry the person is at, while they are at one. It always names a hit
    /// of the answer in hand.
    at: Option<EntryId>,
    /// The conversation and connection the hits were found in, re-proved
    /// against the live reading at every step.
    found_in: Owner<H, T, C>,
    /// The entry the person was reading when the walk began.
    reading: EntryId,
}

impl<H, T, C> Walk<H, T, C> {
    /// Starts walking the entries `answer` found, from the place `reading`
    /// names in the list the person was drawing. A newer answer arrives through
    /// [`Self::replaced`].
    pub fn start(found_in: Owner<H, T, C>, reading: EntryId, answer: Answer) -> Self {
        Self {
            answer,
            at: None,
            found_in,
            reading,
        }
    }

    /// What this walk's search found, with what of the stretch it could not
    /// read.
    ///
    /// An answer that found no hit is not by itself a quiet conversation: read
    /// [`Answer::cutoff`], [`Answer::has_no_answer`] and [`Answer::is_clipped`]
    /// before drawing it as a search that found nothing.
    pub fn answer(&self) -> &Answer {
        &self.answer
    }

    /// The entry the person was reading when the walk began, which their Escape
    /// returns to.
    ///
    /// It is kept for the whole search, so asking a new term never replaces it
    /// with a hit the person walked to.
    pub fn reading(&self) -> EntryId {
        self.reading
    }

    /// Takes the answer a newer ask found, keeping where the person was reading
    /// and, where it can, the place they were at.
    ///
    /// The answer is one this walk's own search made: the walk proves the
    /// conversation it was found in against the live reading, not the answer it
    /// is handed.
    ///
    /// The place is named by entry, so an answer listing its hits in another
    /// order keeps the person at the same entry. An answer that no longer finds
    /// that entry leaves the walk with no place rather than the nearest one:
    /// nothing moves until the person asks for a hit again.
    pub fn replaced(&mut self, answer: Answer) {
        self.at = self
            .at
            .filter(|entry| answer.hits().iter().any(|hit| hit.entry() == *entry));
        self.answer = answer;
    }
}

impl<H, T, C> Walk<H, T, C>
where
    H: PartialEq,
    T: PartialEq,
    C: PartialEq,
{
    /// The place this walk shows now, while the live reading and the copy at
    /// hand still prove it.
    ///
    /// Read-only, so a view calls it each frame it draws rather than waiting for
    /// the person to step: a copy read again while the search is open can drop
    /// the entry the person is at, and that refusal is drawn as it happens.
    pub fn place(&self, live: &Owner<H, T, C>, retained: &RetainedConversation<H, T, C>) -> Step {
        if !self.proven(live, retained) {
            return Step::Refresh(Refresh::Conversation);
        }
        let Some(at) = self.position() else {
            return Step::Nothing;
        };
        let Some(hit) = self.answer.hits().get(at) else {
            return Step::Nothing;
        };
        show(hit, retained)
    }

    /// Moves one hit after the place now, toward the newest entry.
    ///
    /// A step the answer has no hit for answers [`Step::End`], which leaves the
    /// place where it was.
    pub fn next(
        &mut self,
        live: &Owner<H, T, C>,
        retained: &RetainedConversation<H, T, C>,
    ) -> Step {
        self.step(Toward::Newer, live, retained)
    }

    /// Moves one hit before the place now, toward the oldest entry.
    pub fn previous(
        &mut self,
        live: &Owner<H, T, C>,
        retained: &RetainedConversation<H, T, C>,
    ) -> Step {
        self.step(Toward::Older, live, retained)
    }

    /// One step in the direction `toward`.
    fn step(
        &mut self,
        toward: Toward,
        live: &Owner<H, T, C>,
        retained: &RetainedConversation<H, T, C>,
    ) -> Step {
        if !self.proven(live, retained) {
            return Step::Refresh(Refresh::Conversation);
        }
        if self.answer.is_empty() {
            return Step::Nothing;
        }
        let Some(at) = self.lands_on(toward) else {
            return Step::End;
        };
        let Some(hit) = self.answer.hits().get(at) else {
            return Step::Nothing;
        };
        let step = show(hit, retained);
        if let Step::Show(hit) = &step {
            // The place moves only to a hit the copy at hand can show, so a
            // refused step leaves the person where they were.
            self.at = Some(hit.entry());
        }
        step
    }

    /// Whether the live reading still proves both the conversation this walk
    /// found its hits in and the copy a place or step reads a hit from.
    ///
    /// The two proofs are separate: a walk is only as good as the conversation
    /// it answers for, and a hit is only showable out of wording retained for
    /// that same conversation in that same connection generation.
    fn proven(&self, live: &Owner<H, T, C>, retained: &RetainedConversation<H, T, C>) -> bool {
        self.found_in.holds(live) && retained.owner().holds(live)
    }

    /// Where the person is among the hits now, while they are at one.
    fn position(&self) -> Option<usize> {
        let at = self.at?;
        self.answer.hits().iter().position(|hit| hit.entry() == at)
    }

    /// The hit a step lands on, toward `toward`, or `None` when the walk
    /// already stands at that end.
    ///
    /// The hit landed on is the immediate neighbour of the place now, never a
    /// further one, so a step cannot walk around a hit the copy cannot show.
    fn lands_on(&self, toward: Toward) -> Option<usize> {
        let hits = self.answer.hits();
        match self.position() {
            Some(at) => match toward {
                Toward::Newer => (at + 1 < hits.len()).then_some(at + 1),
                Toward::Older => at.checked_sub(1),
            },
            // No step has been taken yet, so the walk starts at the hit nearest
            // the place the person was reading, in the direction asked — and at
            // the nearest hit the other way when that direction holds none, so
            // a first step always lands somewhere.
            None => Some(match toward {
                Toward::Newer => self
                    .first_at_or_after()
                    .unwrap_or(hits.len().saturating_sub(1)),
                Toward::Older => self.last_before().unwrap_or(0),
            }),
        }
    }

    /// The first hit in the entry the person was reading, or after it.
    fn first_at_or_after(&self) -> Option<usize> {
        self.answer
            .hits()
            .iter()
            .position(|hit| hit.entry() >= self.reading)
    }

    /// The last hit before the entry the person was reading.
    fn last_before(&self) -> Option<usize> {
        self.answer
            .hits()
            .iter()
            .rposition(|hit| hit.entry() < self.reading)
    }
}

/// The step that shows `hit`, while the copy at hand still keeps the wording it
/// names and the line the hit would draw from it.
fn show<H, T, C>(hit: &Hit, retained: &RetainedConversation<H, T, C>) -> Step {
    let Some(wording) = retained.wording(hit.entry()) else {
        return Step::Refresh(Refresh::Evicted(hit.entry()));
    };
    if wording.get(hit.start()..hit.end()).is_none() {
        return Step::Refresh(Refresh::Rewritten(hit.entry()));
    }
    // The offsets alone do not tell wording rewritten since the search from the
    // wording it read: an entry rewritten to text of the same length still
    // holds them. The line the hit draws is read again from the wording at hand,
    // as the scan read it, so a line that changed refuses the hit instead of
    // showing wording the person never searched.
    if excerpt(wording, hit.start()) != hit.excerpt() {
        return Step::Refresh(Refresh::Rewritten(hit.entry()));
    }
    Step::Show(hit.clone())
}
