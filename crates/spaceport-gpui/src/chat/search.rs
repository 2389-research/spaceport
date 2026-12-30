// ABOUTME: The chat view's retained search: state, keys, jump, and refresh.
// ABOUTME: Never searches a pane, an unnamed conversation, or a stale hit.
//! Searching the conversation on screen, hosted in the chat view.
//!
//! The search reads the bounded retained copy of the conversation
//! ([`RetainedConversation`]) this client already holds, through
//! `spaceport_chat_core::briefing_search` ([`Search`], [`Walk`], [`Step`]). A
//! worker scans it off the UI thread, so opening, typing, stepping and closing
//! the bar never waits on a scan, and the next tick draws the answer it found.
//!
//! The conversation a search answers for is the one the chat names: the
//! provider session its transcript reports, the place that session lives, and
//! the connection generation that read it ([`Owner`]). A pane, a title or a
//! focus never stands in for a conversation, so a chat whose transcript names
//! none says so instead of searching anything.
//!
//! A walk begins at the entry the list had at its top when the bar opened and
//! step moves one hit at a time, toward the newest entry for Next and toward
//! the oldest for Previous. Each step reads the copy at hand, which is the
//! transcript's wording now: an entry the program dropped or rewrote refuses
//! the step with a Refresh notice rather than showing a stale hit or jumping
//! to a neighbour. Refresh is explicit, rebuilds the copy and asks the same
//! term again; it never steps, substitutes a hit or scrolls on its own.
//!
//! Escape restores the reading position captured when the bar opened and
//! closes it, before the reader's own Escape clears a selection or stops the
//! turn. While the field holds the keyboard, printable keys belong to the
//! field alone and never reach the composer or the terminal.

use super::{
    Surface,
    chats::ChatPane,
    identity::{Host, Session as ConversationKey},
};
use crate::{i18n::fl, notifications::safe_text, search_input::SearchInput};
use gpui::*;
use spaceport_backend::TerminalId;
use spaceport_chat_core::briefing_pending::Pending;
use spaceport_chat_core::briefing_search::{
    Answer, Hit, MAX_HITS, MAX_TERM_CHARS, Owner, Refresh, Refused, RetainedConversation,
    Search as RetainedSearch, State as SearchState, Step as SearchStep, Walk,
};
use spaceport_chat_protocol::{EntryId, Transcript};
use spaceport_client::{
    briefing_ranges::{Cutoff, Origin, Range, Refusal},
    session_key::{ConnectionGeneration, Location},
};

mod window;

/// The conversation and connection one chat search answers for.
type Conversation = Owner<Host, TerminalId, String>;
/// The bounded copy of one conversation's wording a search reads.
type Copy = RetainedConversation<Host, TerminalId, String>;
/// The walk among the entries one answer found.
type Walking = Walk<Host, TerminalId, String>;

/// Which way a Next or Previous step walks the hits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ChatStep {
    /// Toward the newest entry.
    Next,
    /// Toward the oldest entry.
    Previous,
}

/// The search bar's field and the subscription that redraws on an edit.
struct Field {
    input: Entity<SearchInput>,
    _changed: Subscription,
}

/// One chat's search, as the view holds it.
#[derive(Default)]
pub(crate) struct ChatSearch {
    /// Where the list was reading when the bar opened, for Escape to restore.
    anchor: Option<ListOffset>,
    /// The newest answer drawn, beside the walk's own copy of it.
    answer: Option<Answer>,
    /// The read stamp (attached, snapshots, entry revisions) the copy was read from.
    copy_stamp: (bool, u64, Vec<(EntryId, u64)>),
    /// The field while the bar is open.
    field: Option<Field>,
    /// Whether the bar is open over the conversation.
    open: bool,
    /// The conversation and connection the copy was retained for.
    owner: Option<Conversation>,
    /// The entry the list had at its top when the bar opened, which the walk
    /// begins from and Escape returns to.
    reading: Option<EntryId>,
    /// Why the newest ask or its range was refused.
    refusal: Option<Refused>,
    /// Why the bar offers an explicit Refresh, while it does.
    refresh: Option<Refresh>,
    /// The copy of the conversation's wording at hand.
    retained: Option<Copy>,
    /// The search over the copy, one ask at a time.
    search: RetainedSearch<Host, TerminalId, String>,
    /// The hit the list was last moved to, marked on its entry's row.
    shown: Option<Hit>,
    /// The term the newest ask was made for.
    term: String,
    /// The walk among the hits of the answer in hand.
    walk: Option<Walking>,
    /// The conversation and connection the walk found its hits in.
    walk_owner: Option<Conversation>,
}

/// The live conversation a chat's search answers for: the provider session its
/// transcript names, where that session lives, and the connection generation
/// that read it. `None` while the transcript names no conversation, so a pane,
/// a title or a focus never stands in for one.
fn live_owner(chat: &ChatPane, boot: Option<&str>) -> Option<Conversation> {
    let generation = chat.generation();
    let session = Pending::read(generation, chat.session.transcript())
        .session()?
        .to_owned();
    let host = Host::of(&chat.target.route);
    let location = match &chat.target.surface {
        Surface::Herdr => {
            let boot = boot.filter(|boot| !boot.is_empty())?;
            Location::herdr(host, boot, &chat.target.pane_id)?
        }
        Surface::Core(terminal) => Location::core(host, terminal.clone()),
    };
    let key = ConversationKey::new(location, Some(session))?;
    Some(Owner::new(key, ConnectionGeneration::new(generation)))
}

/// The daemon boot a retained copy of `chat` is read under: the boot its Herdr
/// pane belongs to, and none for a herdr-core terminal, which keeps its place
/// without one.
fn copy_boot<'a>(chat: &ChatPane, snapshot: Option<&'a str>) -> Option<&'a str> {
    match &chat.target.surface {
        Surface::Herdr => snapshot.filter(|boot| !boot.is_empty()),
        Surface::Core(_) => None,
    }
}

/// Why a search stopped short of the whole conversation, in plain words.
fn cutoff_text(cutoff: Cutoff) -> String {
    match cutoff {
        Cutoff::NoRecord => fl!("chat-search-cutoff-no-record"),
        Cutoff::Unobserved => fl!("chat-search-cutoff-unobserved"),
        Cutoff::Evicted => fl!("chat-search-cutoff-evicted"),
        Cutoff::Restarted => fl!("chat-search-cutoff-restarted"),
    }
}

/// Why the bar offers an explicit Refresh, in plain words.
fn refresh_text(reason: Refresh) -> String {
    match reason {
        Refresh::Conversation => fl!("chat-search-refresh-conversation"),
        Refresh::Evicted(_) => fl!("chat-search-refresh-evicted"),
        Refresh::Rewritten(_) => fl!("chat-search-refresh-rewritten"),
    }
}

/// Why an ask was refused, in plain words. Every reason the shared ranges
/// module raises has its own sentence, including the two this view cannot
/// reach today (see `chat/tests/search/notices.rs`'s
/// `every_refusal_reason_keeps_its_own_sentence`).
pub(super) fn refusal_text(refused: &Refused) -> String {
    match refused {
        Refused::EmptyTerm => fl!("chat-search-term-empty"),
        Refused::LongTerm { chars } => fl!(
            "chat-search-term-long",
            chars = *chars,
            limit = MAX_TERM_CHARS
        ),
        // The ranges module raises this one (`briefing_ranges.rs`) but this
        // view cannot: a copy is only retained under the boot the reading names
        // at that moment, so a boot that moved draws the place-moved sentence
        // first. Kept distinct so the reader is never told the wrong thing.
        Refused::Range(Refusal::Boot) => fl!("chat-search-range-boot"),
        Refused::Range(Refusal::Conversation) => fl!("chat-search-range-conversation"),
        Refused::Range(Refusal::Elsewhere) => fl!("chat-search-range-elsewhere"),
        // Also raised by the ranges module for a `Newest { facts: 0 }` range,
        // which this view never asks for: an empty copy answers with
        // `Cutoff::NoRecord` instead (PR #1813 pinned the empty-answer path).
        Refused::Range(Refusal::EmptyRange) => fl!("chat-search-range-empty"),
        Refused::Range(Refusal::Generation) => fl!("chat-search-range-generation"),
    }
}

impl ChatSearch {
    /// Whether the bar is open over this chat.
    pub(crate) fn is_open(&self) -> bool {
        self.open
    }

    /// The field's entity while the bar is open, which the view draws.
    pub(crate) fn input(&self) -> Option<&Entity<SearchInput>> {
        self.field.as_ref().map(|field| &field.input)
    }

    /// Whether the field holds the keyboard.
    pub(crate) fn focused(&self, window: &Window, cx: &App) -> bool {
        self.input()
            .is_some_and(|input| input.read(cx).focus.is_focused(window))
    }

    /// Whether the bar offers its explicit Refresh control.
    pub(crate) fn refresh_offered(&self) -> bool {
        self.refresh.is_some()
    }

    /// The entry whose row the shown hit marks.
    pub(crate) fn shown_entry(&self) -> Option<EntryId> {
        self.shown.as_ref().map(Hit::entry)
    }

    /// The term the newest ask was made for.
    #[cfg(test)]
    pub(crate) fn term(&self) -> &str {
        &self.term
    }

    /// Why the bar offers an explicit Refresh, while it does.
    #[cfg(test)]
    pub(crate) fn refresh_reason(&self) -> Option<Refresh> {
        self.refresh
    }

    /// The newest answer's hits, which the walk holds while one exists.
    #[cfg(test)]
    pub(crate) fn hit_count(&self) -> usize {
        self.answer.as_ref().map_or(0, |answer| answer.hits().len())
    }

    /// Whether a worker is still reading the newest ask.
    #[cfg(test)]
    pub(crate) fn is_searching(&self) -> bool {
        self.search.is_searching()
    }

    /// Leaves the search saying its ask stopped without an answer, so the bar's
    /// Stopped wording can be drawn in a test: no fixture can force a worker
    /// not to take the ask.
    #[cfg(test)]
    pub(crate) fn stop_for_test(&mut self) {
        self.search.stop_for_test();
    }

    /// Whether the newest ask has an answer or a refusal to draw.
    #[cfg(test)]
    pub(crate) fn answered(&self) -> bool {
        self.answer.is_some() || self.refusal.is_some()
    }

    /// The count beside the field: which hit of how many the list shows, or
    /// how many the answer found while none is shown.
    pub(crate) fn count(&self) -> Option<String> {
        let answer = self.answer.as_ref()?;
        if answer.is_empty() {
            return None;
        }
        let total = answer.hits().len();
        let current = self.shown.as_ref().and_then(|shown| {
            answer
                .hits()
                .iter()
                .position(|hit| hit.entry() == shown.entry())
                .map(|index| index + 1)
        });
        Some(match current {
            Some(current) => fl!("chat-search-match", current = current, total = total),
            None => fl!("chat-search-found", total = total),
        })
    }

    /// The line the shown hit sits on, as plain text.
    pub(crate) fn excerpt(&self) -> Option<String> {
        self.shown.as_ref().map(|hit| safe_text(hit.excerpt(), 200))
    }

    /// What the bar says under its controls: why it offers a Refresh, why an
    /// ask was refused, or what the answer could not read. A stretch this
    /// client never read, or read without an answer, is never drawn as a
    /// search that found nothing.
    pub(crate) fn notice(&self) -> Option<String> {
        if self.owner.is_none() || self.retained.is_none() {
            return Some(fl!("chat-search-no-conversation"));
        }
        if let Some(refused) = &self.refusal {
            return Some(refusal_text(refused));
        }
        if let Some(reason) = self.refresh {
            return Some(refresh_text(reason));
        }
        if self.term.is_empty() {
            return Some(fl!("chat-search-term-empty"));
        }
        if self.search.is_searching() {
            return None;
        }
        if matches!(self.search.state(), SearchState::Stopped) {
            return Some(fl!("chat-search-stopped"));
        }
        let Some(answer) = &self.answer else {
            return None;
        };
        let mut reasons = Vec::new();
        if let Some(cutoff) = answer.cutoff() {
            reasons.push(cutoff_text(cutoff));
        }
        if answer.has_no_answer() {
            reasons.push(fl!("chat-search-no-answer"));
        }
        if answer.is_clipped() {
            reasons.push(fl!("chat-search-clipped", count = MAX_HITS));
        }
        if reasons.is_empty() {
            // Unreachable from this view today: a copy is read with
            // `Origin::First` or `Evicted`, so an answer that found nothing
            // carries a cutoff and is answered in the loop above. Kept for the
            // day a copy is retained over a whole conversation (#1812).
            return answer.is_empty().then(|| fl!("chat-search-no-match"));
        }
        Some(reasons.join(" "))
    }

    /// Opens the bar on `field`, anchored at the reading position `anchor` and
    /// the entry `reading` the list had at its top, over the copy `retained`
    /// of the conversation `owner`.
    fn begin(
        &mut self,
        field: Field,
        anchor: ListOffset,
        reading: Option<EntryId>,
        owner: Option<Conversation>,
        retained: Option<Copy>,
        stamp: (bool, u64, Vec<(EntryId, u64)>),
    ) {
        self.anchor = Some(anchor);
        self.answer = None;
        self.copy_stamp = stamp;
        self.field = Some(field);
        self.open = true;
        self.owner = owner;
        self.reading = reading;
        self.refusal = None;
        self.refresh = None;
        self.retained = retained;
        self.search = RetainedSearch::default();
        self.shown = None;
        self.term.clear();
        self.walk = None;
        self.walk_owner = None;
    }

    /// Asks for `term` over the copy at hand, replacing the answer in hand.
    /// The reading anchor and the walk begin stay where they were, so a second
    /// ask never moves Escape's destination.
    fn ask(&mut self, term: String, live: Option<&Conversation>) {
        self.term = term;
        // Drop the previous term's answer and walk so no step or count is
        // drawn for it while this ask scans or stops. Anchors and copy stay.
        self.drop_answer();
        self.refresh = None;
        self.refusal = None;
        if self.owner.is_none() {
            // Nothing names the conversation this search answers for, so the
            // search is dropped as well as its answer: an answer it still held
            // would come back on the next tick as this term's.
            self.search = RetainedSearch::default();
            return;
        }
        let Some(live) = live else {
            self.search = RetainedSearch::default();
            self.refresh = Some(Refresh::Conversation);
            return;
        };
        let Some(copy) = &self.retained else {
            return;
        };
        let asked = self
            .search
            .ask(live, copy, Range::Newest { facts: usize::MAX }, &self.term);
        if let Err(refused) = asked {
            self.drop_answer();
            self.note_refusal(refused);
        }
    }

    /// Records a refused ask and offers a Refresh when the copy itself could
    /// not be read for the live reading.
    fn note_refusal(&mut self, refused: Refused) {
        let unreadable = matches!(refused, Refused::Range(_));
        self.refusal = Some(refused);
        if unreadable {
            self.refresh = Some(Refresh::Conversation);
        }
    }

    /// Drops the answer and its walk, keeping the reading anchors.
    fn drop_answer(&mut self) {
        self.answer = None;
        self.shown = None;
        self.walk = None;
        self.walk_owner = None;
    }

    /// Polls the worker and the reading, without waiting on either.
    fn tick(&mut self, live: Option<&Conversation>) -> bool {
        if !self.open {
            return false;
        }
        let mut changed = false;
        match live {
            Some(live) => changed |= self.search.poll(live),
            // Nothing names the conversation this search answers for, so the
            // search is dropped with its answer: one a previous ask found would
            // otherwise read back as this tick's, and the count beside the
            // field would claim hits nothing proves.
            None => changed |= self.forget_search(),
        }
        if matches!(self.search.state(), SearchState::Idle)
            && !self.term.is_empty()
            && self.refusal.is_none()
            && self.owner.is_some()
            && self.refresh != Some(Refresh::Conversation)
        {
            // The search no longer answers for the conversation this chat
            // shows, so a Refresh is offered rather than an old answer.
            self.refresh = Some(Refresh::Conversation);
            changed = true;
        }
        changed |= self.absorb(live);
        changed
    }

    /// Drops the search and the answer it found, so nothing it held is read
    /// back as an answer for a conversation the live reading no longer proves.
    /// Says whether it held anything to drop.
    fn forget_search(&mut self) -> bool {
        let held = self.search.answer().is_some() || self.answer.is_some();
        self.search = RetainedSearch::default();
        self.drop_answer();
        held
    }

    /// Takes the newest answer the search holds and re-reads where the walk
    /// stands.
    fn absorb(&mut self, live: Option<&Conversation>) -> bool {
        let mut changed = false;
        if let Some(answer) = self.search.answer()
            && self.answer.as_ref() != Some(answer)
        {
            let answer = answer.clone();
            self.answer = Some(answer.clone());
            self.refusal = None;
            self.refresh = None;
            self.start_or_replace_walk(answer);
            self.shown = None;
            changed = true;
        }
        let shown = self.shown.clone();
        let refresh = self.refresh;
        self.place(live);
        changed || shown != self.shown || refresh != self.refresh
    }

    /// Kicks off the walk on the first answer and keeps its place across a
    /// later one, in the conversation the copy was retained for.
    fn start_or_replace_walk(&mut self, answer: Answer) {
        let Some(owner) = self.owner.clone() else {
            self.walk = None;
            self.walk_owner = None;
            return;
        };
        // A bar opened on a conversation whose list held nothing has no entry
        // the person was reading, so the walk begins at the newest hit the
        // answer found: the reply that arrived while the bar was open.
        let Some(reading) = self
            .reading
            .or_else(|| answer.hits().last().map(Hit::entry))
        else {
            self.walk = None;
            self.walk_owner = None;
            return;
        };
        let same = self.walk.is_some()
            && self
                .walk_owner
                .as_ref()
                .is_some_and(|found_in| found_in.holds(&owner));
        match &mut self.walk {
            Some(walk) if same => walk.replaced(answer),
            _ => {
                self.walk = Some(Walk::start(owner.clone(), reading, answer));
                self.walk_owner = Some(owner);
            }
        }
    }

    /// Reads where the walk stands against the live reading and the copy at
    /// hand, drawing the refusal a stale hit gives as it happens.
    fn place(&mut self, live: Option<&Conversation>) {
        let Some(walk) = &self.walk else {
            self.shown = None;
            return;
        };
        let step = match (live, &self.retained) {
            (Some(live), Some(copy)) => walk.place(live, copy),
            _ => SearchStep::Refresh(Refresh::Conversation),
        };
        match step {
            SearchStep::Show(hit) => self.shown = Some(hit),
            SearchStep::Nothing => self.shown = None,
            SearchStep::Refresh(reason) => {
                self.refresh = Some(reason);
                self.shown = None;
            }
            SearchStep::End => {}
        }
    }

    /// Re-reads the copy at hand from `transcript` under the same Owner and
    /// boot, so a step checks its hit against the wording the conversation has
    /// now. Rebuilt only when `stamp` shows the transcript moved since the last
    /// read, so a step with nothing new to see copies nothing.
    fn reread(
        &mut self,
        stamp: (bool, u64, Vec<(EntryId, u64)>),
        transcript: &Transcript,
        attached: bool,
        now_ms: u64,
    ) {
        if stamp == self.copy_stamp {
            return;
        }
        self.copy_stamp = stamp;
        let Some(copy) = &self.retained else {
            return;
        };
        let owner = copy.owner().clone();
        let boot = copy.boot().map(str::to_owned);
        if let Some(copy) = RetainedConversation::read(
            owner,
            boot.as_deref(),
            Origin::First,
            transcript,
            now_ms,
            attached,
        ) {
            self.retained = Some(copy);
        }
    }

    /// Steps the walk one hit toward `toward`, checking the hit against the
    /// copy at hand. Returns the entry to jump to, or `None` when the list must
    /// not move: the end of the hits, nothing to walk, or a hit that now needs
    /// a Refresh.
    fn step(
        &mut self,
        toward: ChatStep,
        live: Option<&Conversation>,
        stamp: (bool, u64, Vec<(EntryId, u64)>),
        transcript: &Transcript,
        attached: bool,
        now_ms: u64,
    ) -> Option<EntryId> {
        self.reread(stamp, transcript, attached, now_ms);
        let (Some(live), Some(copy), Some(walk)) = (live, &self.retained, self.walk.as_mut())
        else {
            if self.walk.is_some() {
                self.refresh = Some(Refresh::Conversation);
                self.shown = None;
            }
            return None;
        };
        let step = match toward {
            ChatStep::Next => walk.next(live, copy),
            ChatStep::Previous => walk.previous(live, copy),
        };
        match step {
            SearchStep::Show(hit) => {
                let entry = hit.entry();
                self.shown = Some(hit);
                self.refresh = None;
                Some(entry)
            }
            SearchStep::End | SearchStep::Nothing => None,
            SearchStep::Refresh(reason) => {
                self.refresh = Some(reason);
                self.shown = None;
                None
            }
        }
    }

    /// Refuses a hit the transcript no longer holds by the entry it named.
    fn refuse_step(&mut self, reason: Refresh) {
        self.refresh = Some(reason);
        self.shown = None;
    }

    /// Rebuilds the copy from the transcript at hand and asks `term` again,
    /// never stepping, substituting a hit or scrolling. A changed conversation
    /// also rebuilds the Owner and the walk from the same reading anchor.
    fn refresh(
        &mut self,
        live: Option<&Conversation>,
        boot: Option<&str>,
        stamp: (bool, u64, Vec<(EntryId, u64)>),
        transcript: &Transcript,
        attached: bool,
        now_ms: u64,
    ) -> bool {
        let reason = self.refresh;
        if self.term.is_empty() {
            return false;
        }
        let Some(live) = live else {
            return false;
        };
        let kept = self.owner.clone().filter(|owner| owner.holds(live));
        let owner = match reason {
            Some(Refresh::Conversation) => live.clone(),
            _ => kept.unwrap_or_else(|| live.clone()),
        };
        let Some(copy) = RetainedConversation::read(
            owner.clone(),
            boot,
            Origin::First,
            transcript,
            now_ms,
            attached,
        ) else {
            return false;
        };
        self.retained = Some(copy);
        self.copy_stamp = stamp;
        self.owner = Some(owner);
        self.drop_answer();
        self.refresh = None;
        self.refusal = None;
        self.ask_same_term(live)
    }

    /// Asks the term already in the field over the copy just read.
    fn ask_same_term(&mut self, live: &Conversation) -> bool {
        let term = self.term.clone();
        let Some(copy) = &self.retained else {
            return false;
        };
        match self
            .search
            .ask(live, copy, Range::Newest { facts: usize::MAX }, &term)
        {
            Ok(()) => true,
            Err(refused) => {
                self.drop_answer();
                self.note_refusal(refused);
                false
            }
        }
    }

    /// Closes the bar and drops the search, stopping its worker without
    /// waiting on it.
    fn close(&mut self) {
        self.anchor = None;
        self.answer = None;
        self.field = None;
        self.open = false;
        self.owner = None;
        self.reading = None;
        self.refusal = None;
        self.refresh = None;
        self.retained = None;
        self.search = RetainedSearch::default();
        self.shown = None;
        self.term.clear();
        self.walk = None;
        self.walk_owner = None;
    }

    /// The saved reading position Escape restores.
    fn anchor(&self) -> Option<ListOffset> {
        self.anchor
    }

    /// The entry the list had at its top when the bar opened.
    fn reading(&self) -> Option<EntryId> {
        self.reading
    }
}
