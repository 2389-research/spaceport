// ABOUTME: Selects the bounded facts one Briefing summary may rest on.
// ABOUTME: Offers none unless the whole interval is the same session's, kept and observed.
//! The evidence one Briefing summary may rest on, chosen from the facts this
//! client kept, and only while they are still the same conversation's.
//!
//! A summary of "Since last checked" is optional. It may describe what was
//! observed and may never invent a change, hide one, outrank a request or stand
//! in for the factual Briefing, so what it rests on is chosen here once,
//! deterministically and without a model: [`Kept::select`] answers with the
//! facts themselves — what the source said, when this client read it, and the
//! provenance that supports it — or with the reason it offers none, and then
//! the caller shows the factual Briefing it already has.
//!
//! # Which interval
//!
//! The interval is the stretch of one session's record that the person has not
//! marked reviewed ([`Review::since`]). It is what "Since last checked" means,
//! so the evidence never re-tells a fact the person read and never implies the
//! review moved: nothing here marks anything read, and an explicit mark is the
//! only thing that advances that marker.
//!
//! # Whose record it is
//!
//! One [`Kept`] record is made for one session key, in one connection
//! generation, and holds every fact recorded through it. Facts enter only
//! through [`Kept::record`], and a selection reads that same record against that
//! same key: the key is never asserted beside the record, so the facts offered
//! are always the ones the key's own readings kept, and the two readings
//! compared are one recording and one fresh reading rather than two claims.
//!
//! A reading enters only as that same session: the observation's identity is
//! the typed key the record was made with, read in the generation that made it,
//! and its source names the daemon boot the key's place names. Another host,
//! another pane, another daemon boot, another conversation, another connection
//! generation, and a session no reading identified are all refused before the
//! record changes, so a foreign session's facts are never kept here and never
//! offered as this one's. A fact whose source names another daemon boot is
//! refused for the same reason: a record never adopts a restart, and the caller
//! drops it and makes one for the boot the fresh reading names.
//!
//! The review marker is kept beside the record by the caller that shows it, and
//! a marker another record issued is refused rather than read as progress
//! ([`Unavailable::Replaced`]), so a review is never measured against a record
//! it did not come from.
//!
//! # What permits it
//!
//! Reading the interval is permitted only while the key the record was made with,
//! read in the generation that made it, still answers to the reading made now in
//! `read_now` as [`Match::Conversation`]: the same host, the same place, and the
//! same identified conversation. Another connection generation, another host or
//! place, and a place whose conversation is no longer proven are refused. The
//! boot the record kept is compared with the one the reading names as well,
//! because the pane identities and the revisions it kept belong to one daemon:
//! no fact from another boot is admitted on the way in, and a selection never
//! joins two boots even so. Each refusal is the [`Refusal`] a search
//! over the same record is answered with, so a client words and localizes one
//! refused interval once.
//!
//! # What bounds it
//!
//! A selection is bounded twice, by [`MAX_EVIDENCE`] facts and by
//! [`MAX_EVIDENCE_BYTES`] of its own bytes, which count the facts it offers and
//! nothing else. A selection holds no wording and no boot id, so its bytes
//! follow from its count; both ceilings are checked and neither is ever
//! exceeded. An interval past either answers [`Unavailable::OverLimit`] instead
//! of a shorter selection: a summary resting on part of an interval would read
//! as the whole of it, and the factual Briefing already lists every change. A
//! caller may size a request from them.
//!
//! # What it never holds
//!
//! No terminal cells, no wording a person or an agent typed, no path, no title,
//! no request, no action and no daemon boot id. An [`Item`] is a [`Reading`] — a
//! status, the last time the source reported one, or the fact that it stopped
//! listing the session — with numeric provenance beside it, so nothing a summary
//! could quote privately is reachable from here by construction. The boot a
//! record was read under is compared on the way in and then dropped, so a daemon
//! that names itself in a path or a control sequence reaches no summary, no
//! request and no client's wording. Nothing in this module reads text, a clock,
//! a daemon, a store or a file, and nothing is generated, sent, focused,
//! attached to, persisted or marked reviewed.
//!
//! # An interval it does not cover is not a shorter one
//!
//! A record that kept nothing, a record that dropped facts to stay inside its
//! ceilings, a record that replaced the one the review was measured against, and
//! a stretch read without a fresh answer are all answered as no evidence at all
//! ([`Unavailable`]), never as a selection with the gap missing from it. What
//! was dropped, replaced or unobserved is stated by the factual Briefing, which
//! is built from the same record and knows every reason this interval is short.

use crate::{
    briefing_history::{History, Recorded},
    briefing_observation::{Observation, Reading},
    briefing_ranges::Refusal,
    briefing_review::Review,
    session_key::{ConnectionGeneration, Match, Place, SessionKey},
};
use std::mem::size_of;

/// How many facts one selection offers a summary.
///
/// A summary cites a handful of facts at most: enough to say what changed and
/// why, few enough to show beside the change they support.
pub const MAX_EVIDENCE: usize = 9;

/// The most bytes one selection owns: one fixed-size slot per offered fact.
///
/// A selection carries nothing else — no boot id, no name, no wording — so its
/// bytes follow from its count, and this ceiling and [`MAX_EVIDENCE`] bound the
/// same value twice, as one record is bounded twice. An interval past either
/// answers [`Unavailable::OverLimit`] instead of a shorter selection, and
/// neither ceiling is ever exceeded, so a caller may size a request from them.
pub const MAX_EVIDENCE_BYTES: usize = 512;

/// One kept fact a summary may rest on: what the source said at one reading,
/// when this client read it, and the provenance that supports it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Item {
    observed_at_ms: u64,
    reading: Reading,
    revision: u64,
    sequence: u64,
}

impl Item {
    /// When this client read the fact, by its own clock.
    pub fn observed_at_ms(&self) -> u64 {
        self.observed_at_ms
    }

    /// What the source said, verbatim. It is a status, the last time the source
    /// reported one, or the fact that the source stopped listing the session;
    /// it is never [`Reading::Offline`], because a reading without a fresh
    /// answer is not evidence and an interval holding one selects nothing.
    pub fn reading(&self) -> Reading {
        self.reading
    }

    /// The snapshot revision this fact was read from, which names a place
    /// inside the one daemon boot every offered fact was read under.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// The agent's own state-change sequence at that reading, inside that same
    /// boot. An absent reading carries no fresh sequence of its own, so only a
    /// reading the source listed the session in is compared by one.
    pub fn sequence(&self) -> u64 {
        self.sequence
    }
}

/// The facts one summary may rest on, oldest first.
///
/// Every fact was read under one daemon boot — a selection never joins two — and
/// its provenance is numeric: a revision and a state-change sequence name a
/// place inside that boot, and across two boots they mean nothing. The boot
/// itself is compared before a selection is made and is not part of this value,
/// so nothing here names the daemon a summary rests on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Evidence {
    items: Vec<Item>,
}

impl Evidence {
    /// The facts the summary may rest on, oldest first. They are what was
    /// observed, not a summary of it, and they end at the newest fact the record
    /// keeps, which may be older than the reading made now.
    pub fn items(&self) -> &[Item] {
        &self.items
    }
}

/// Why an interval offers no evidence a summary may rest on.
///
/// Every variant means the same thing to a caller — show the factual Briefing
/// instead — and each is kept apart because a client says something different
/// for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unavailable {
    /// The two readings no longer name one conversation, or the record was read
    /// under another daemon boot. The caller asks for a fresh choice instead of
    /// summarizing what a gone session or daemon kept.
    Refused(Refusal),
    /// The interval holds no fact at all: this client never kept one about the
    /// session, or the person has read every fact it keeps. A first visit and a
    /// quiet stretch are not the same answer, and the factual Briefing says
    /// which of them holds.
    NoFact,
    /// The review marker was measured against a record this one replaced, so
    /// none of the facts kept now was ever read against it.
    Replaced,
    /// Part of the interval since the last check was not kept: the record
    /// dropped facts to stay inside its ceilings, or the daemon started again
    /// and its earlier facts belong to a daemon that is gone.
    Lost,
    /// A fact in the interval read no fresh answer, so that stretch was not
    /// observed. The report such a fact carried is not evidence of a change.
    NoAnswer,
    /// The interval holds more facts than a summary may rest on.
    OverLimit,
}

/// One session's kept facts and the reading they belong to.
///
/// The record, the key it was read for and the connection generation that read
/// it are one value, so a selection is answered for the key the record was made
/// with and never for a key asserted beside it: facts one session kept are not
/// offered as another's, however fresh the review beside them is. A caller makes
/// one of these for the key it revalidated and drops it when a fresh reading
/// names another session, another place or another boot.
///
/// A record is not `Clone`, and must not become one: a copy would carry the
/// positions of the original over a stream that then diverges from it, so one
/// review marker would name a place in either.
///
/// A fact is admitted only for this same session, read in this same generation,
/// and only under the daemon boot the key's place names, so every fact it holds
/// is one session's reading in one connection and one boot.
#[derive(Debug)]
pub struct Kept<H, T, C> {
    generation: ConnectionGeneration,
    history: History,
    key: SessionKey<H, T, C>,
}

impl<H, T, C> Kept<H, T, C> {
    /// Starts the record of the session `key` names, as `generation` read it.
    ///
    /// The record begins empty and belongs to this key and generation from here
    /// on, so a reading this client records after the connection restarted is
    /// not one the key was read in, and [`Self::select`] refuses it instead of
    /// joining facts from two connections.
    pub fn new(key: SessionKey<H, T, C>, generation: ConnectionGeneration) -> Self {
        Self {
            generation,
            history: History::new(),
            key,
        }
    }

    /// The record itself, for the caller that shows its facts and marks where
    /// the person stopped reading.
    pub fn history(&self) -> &History {
        &self.history
    }
}

impl<H, T, C> Kept<H, T, C>
where
    H: PartialEq,
    T: PartialEq,
    C: PartialEq,
{
    /// Records `observation`, read in `read_in`, and answers what that did to
    /// the record.
    ///
    /// This is the one way a fact enters, and it admits the observation only as
    /// this record's own session: the typed key it names is the key this record
    /// was made with, revalidated against the generation that made it and the
    /// one the reading was taken in, and its source names the daemon boot that
    /// key's place names. Another host, another pane, another daemon boot,
    /// another conversation, another connection generation, a session no
    /// reading identified, and a source naming another boot than the identity's
    /// place are all refused as [`Recorded::Refused`] before anything changes:
    /// no fact, no boot and no lost interval is written. A fact admitted here
    /// joins the record that already carries its session key, so none is ever
    /// offered under a key asserted beside it.
    pub fn record<R>(
        &mut self,
        observation: &Observation<SessionKey<H, T, C>, R>,
        read_in: ConnectionGeneration,
    ) -> Recorded {
        if !self.admits(observation, read_in) {
            return Recorded::Refused;
        }
        self.history.record(observation)
    }

    /// Whether `observation`, read in `read_in`, is a reading of this record's
    /// own session, under the daemon boot its place names.
    ///
    /// The key owns whether the two identities are one session, and the
    /// generations say whether they are the same reading: a reading from
    /// another host, pane or daemon boot, one taken in another connection
    /// generation, and one whose conversation is another or unidentified, is
    /// not [`Match::Conversation`] and is kept out. The source names the boot
    /// the reading came from, so it must be the boot this record already holds
    /// and the boot the key's place names: a record never adopts a restart, and
    /// an identity that contradicts its own provenance names no fact.
    fn admits<R>(
        &self,
        observation: &Observation<SessionKey<H, T, C>, R>,
        read_in: ConnectionGeneration,
    ) -> bool {
        if self
            .key
            .revalidate(self.generation, observation.session(), read_in)
            != Match::Conversation
        {
            return false;
        }
        let source_boot = observation.source().boot_id();
        if self
            .history
            .boot_id()
            .is_some_and(|kept| kept != source_boot)
        {
            return false;
        }
        match observation.session().location().place() {
            Some(Place::Herdr { boot, .. }) => boot.as_str() == source_boot,
            // Neither a herdr-core terminal nor a conversation with no place
            // names a daemon boot, so the source's boot is the only one there
            // is and nothing here guesses at another.
            Some(Place::Core(_)) | None => true,
        }
    }

    /// The facts one summary of this session may rest on, or why it has none.
    ///
    /// `live` is what the session reads as now, in `read_now`, and `review` is
    /// the marker kept beside this record, so the interval offered is the stretch
    /// the person has not read.
    ///
    /// Nothing is generated, sent, focused or marked read: a caller renders the
    /// evidence beside the change it supports, and answers [`Unavailable`] by
    /// showing the factual Briefing.
    pub fn select(
        &self,
        live: &SessionKey<H, T, C>,
        read_now: ConnectionGeneration,
        review: &Review,
    ) -> Result<Evidence, Unavailable> {
        self.permit(live, read_now)?;
        let unread = review.since(&self.history);
        if unread.replaced() {
            return Err(Unavailable::Replaced);
        }
        if unread.gap() {
            return Err(Unavailable::Lost);
        }
        let mut items = Vec::new();
        let mut no_answer = false;
        for event in unread.events() {
            let reading = event.reading();
            if matches!(reading, Reading::Offline(_)) {
                no_answer = true;
                continue;
            }
            items.push(Item {
                observed_at_ms: event.observed_at_ms(),
                reading,
                revision: event.revision(),
                sequence: event.sequence(),
            });
        }
        if no_answer {
            return Err(Unavailable::NoAnswer);
        }
        if items.is_empty() {
            return Err(Unavailable::NoFact);
        }
        let bytes = items.len() * size_of::<Item>();
        if items.len() > MAX_EVIDENCE || bytes > MAX_EVIDENCE_BYTES {
            return Err(Unavailable::OverLimit);
        }
        Ok(Evidence { items })
    }

    /// Whether this record may answer for the session `live` reads as now in
    /// `read_now`, or the refusal that says why not.
    ///
    /// The key this record was made with names the session; the record's daemon
    /// boot is the other half of that, because a record kept under another boot
    /// holds pane identities and revisions from a daemon that is gone.
    fn permit(
        &self,
        live: &SessionKey<H, T, C>,
        read_now: ConnectionGeneration,
    ) -> Result<(), Unavailable> {
        // The key owns whether the two readings are one session; the comparisons
        // beside it only name which part moved, so a caller can say what changed
        // instead of guessing.
        match self.key.revalidate(self.generation, live, read_now) {
            Match::Conversation => {}
            // The same place with no proof the conversation is the same: the
            // retained facts are not this conversation's to summarize.
            Match::Terminal => return Err(Unavailable::Refused(Refusal::Conversation)),
            Match::Stale => {
                let refusal = if self.generation != read_now {
                    Refusal::Generation
                } else if self.key.location() != live.location() {
                    Refusal::Elsewhere
                } else {
                    Refusal::Conversation
                };
                return Err(Unavailable::Refused(refusal));
            }
        }
        // A place that names a daemon boot is compared with the boot the record
        // was read under. A herdr-core terminal and a conversation with no pane
        // name none, and nothing here guesses at one.
        if let (Some(Place::Herdr { boot, .. }), Some(recorded_boot)) =
            (live.location().place(), self.history.boot_id())
            && boot != recorded_boot
        {
            return Err(Unavailable::Refused(Refusal::Boot));
        }
        Ok(())
    }
}
