// ABOUTME: Searches the bounded copy a desktop retains of one conversation.
// ABOUTME: Runs off the UI thread, stops a superseded ask, and publishes only its own.
//! What a person's search of one conversation finds, read from the bounded copy
//! this client retains of that conversation's wording and run on a worker
//! thread.
//!
//! Searching retained history is R2 of the Briefing design. What a search reads
//! is a conversation this client already holds: the entries of a chat transcript
//! that carry wording, copied once into a [`RetainedConversation`] and bounded
//! there. No terminal cell, daemon message, file or path is read, and nothing is
//! attached to, focused, sent or answered.
//!
//! # Which stretch a search reads
//!
//! The copy keeps one passage per entry that carries wording, oldest first, with
//! one observed fact per passage. The stretch a search may read is therefore the
//! one `spaceport_client::briefing_ranges` answers for, computed from the record
//! the copy holds: the same ceilings, the same cutoffs and the same refusals an
//! unretained reading would meet. An empty answer states its [`Cutoff`], so a
//! stretch this client never read, or dropped to stay inside its ceilings, is
//! never drawn as a search that found nothing, and [`Answer::has_no_answer`]
//! says when part of it was read without a fresh program answer.
//!
//! # One search at a time
//!
//! [`Search::ask`] replaces whatever the search held. One worker serves a search,
//! started when the first ask has wording to read, and every ask leaves it the
//! newest ask only: the ask still waiting is replaced rather than queued, and a
//! scan a newer ask interrupted stops at its next passage. An ask this client
//! refuses leaves the worker no wording to read, so the ask still waiting is
//! dropped and never starts. So a person typing a longer term neither queues the
//! shorter terms they typed past nor starts a worker for each keypress. Only the
//! newest ask's answer is drawn ([`Search::poll`]), from the one slot an answer
//! waits in, and the UI thread never waits for a worker.
//!
//! # An answer belongs to one conversation and one connection
//!
//! The wording a search found belongs to the conversation and connection
//! [`Owner`] names, and it is published only while a live reading still proves
//! that same conversation ([`Owner::holds`], which is
//! [`Match::Conversation`]). A pane whose agent was replaced, a host that
//! changed, and a link that started again each drop what the search held instead
//! of showing another conversation's wording ([`Search::poll`]).
//!
//! # What a match is
//!
//! One hit per entry, at the first place its wording matches, so a person jumps
//! to an entry once. Both sides are compared in one lowered form — every
//! character's own lower-case form, not full case folding — so no locale decides
//! a match and the ordinary case differences never hide one. The distinctions
//! only case folding would remove stay as written: a final sigma is not `σ`, and
//! `ß` is not `ss`. The offsets a hit reports are bytes of the entry's own
//! wording and always fall on character boundaries. [`Hit::excerpt`] is the line
//! the match sits on, cut to a bounded width, and it is plain text the view draws
//! as it draws any wording.
//!
//! # Walking what a search found
//!
//! [`Walk`] keeps where a person is among the entries an answer found, so their
//! next and previous steps reach one hit each and their Escape returns to where
//! they were reading before they asked. A hit the retained copy no longer holds
//! is named rather than replaced by the nearest one ([`Step::Refresh`]).
//!
//! Nothing here reads a clock, a socket, a daemon or a store, executes an escape,
//! follows a path, or writes copy.

mod error;
mod matching;
mod navigation;
mod retained;

pub use error::Error as Refused;
pub use navigation::{Refresh, Step, Walk};
pub use retained::{MAX_PASSAGES, MAX_RETAINED_BYTES, RetainedConversation};

use matching::{excerpt, find, lower};
use retained::Passage;
use spaceport_chat_protocol::EntryId;
use spaceport_client::{
    briefing_ranges::{Cutoff, Range},
    session_key::{ConnectionGeneration, Match, SessionKey},
};
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
};

/// The most characters one term may hold.
///
/// It is counted in characters rather than bytes, so a term in another script is
/// not refused for its encoding, and a longer term is refused rather than cut:
/// a shortened term would find wording nobody asked for.
pub const MAX_TERM_CHARS: usize = 256;

/// The most matches one answer holds. The scan stops at the ceiling, and
/// [`Answer::is_clipped`] then says it read no further.
pub const MAX_HITS: usize = 64;

/// The conversation one search answers for: the session key, and the connection
/// generation that key was read in.
///
/// The generation sits beside the key rather than inside it, as it does in
/// [`SessionKey`], so a link that started again cannot pass an older reading off
/// as its own.
#[derive(Clone, Debug)]
pub struct Owner<H, T, C> {
    key: SessionKey<H, T, C>,
    read_in: ConnectionGeneration,
}

impl<H, T, C> Owner<H, T, C> {
    /// The conversation `key` names, read in `read_in`.
    pub fn new(key: SessionKey<H, T, C>, read_in: ConnectionGeneration) -> Self {
        Self { key, read_in }
    }
}

impl<H, T, C> Owner<H, T, C>
where
    H: PartialEq,
    T: PartialEq,
    C: PartialEq,
{
    /// Whether `live` still names the same conversation, read in the same
    /// connection generation.
    ///
    /// Only [`Match::Conversation`] passes. [`Match::Terminal`] says a reading
    /// found the same place without proof of the same conversation — a
    /// replacement agent started in the same pane — and the wording one
    /// conversation shows is never another's, so a place alone carries nothing.
    pub fn holds(&self, live: &Self) -> bool {
        self.key.revalidate(self.read_in, &live.key, live.read_in) == Match::Conversation
    }
}

/// One entry that matched: where in its wording, and the line the match was
/// written on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    /// One past the last byte of the match, and always the end of a character.
    end: usize,
    /// The entry the wording was found in.
    entry: EntryId,
    excerpt: String,
    /// The first byte of the match, and always the start of a character.
    start: usize,
}

impl Hit {
    /// Where the match ends in the entry's wording, in bytes.
    pub fn end(&self) -> usize {
        self.end
    }

    /// The entry to jump to.
    pub fn entry(&self) -> EntryId {
        self.entry
    }

    /// The line the match sits on, cut to a bounded width.
    pub fn excerpt(&self) -> &str {
        &self.excerpt
    }

    /// Where the match begins in the entry's wording, in bytes.
    pub fn start(&self) -> usize {
        self.start
    }
}

/// What one search found, and what of the stretch it was asked for it could not
/// read.
///
/// An empty answer is not by itself a quiet stretch: read [`Self::cutoff`] and
/// [`Self::has_no_answer`] before drawing it as a search that found nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    clipped: bool,
    cutoff: Option<Cutoff>,
    hits: Vec<Hit>,
    no_answer: bool,
}

impl Answer {
    /// Why the stretch begins later than the range asked for, or `None` when the
    /// whole range was covered.
    pub fn cutoff(&self) -> Option<Cutoff> {
        self.cutoff
    }

    /// Whether a passage of the stretch was read without a fresh answer from the
    /// program, so the stretch was not observed whole.
    pub fn has_no_answer(&self) -> bool {
        self.no_answer
    }

    /// The entries that matched, oldest first.
    pub fn hits(&self) -> &[Hit] {
        &self.hits
    }

    /// Whether the stretch held no match at all. Read [`Self::cutoff`] first.
    pub fn is_empty(&self) -> bool {
        self.hits.is_empty()
    }

    /// Whether the scan stopped at [`MAX_HITS`] before it read every passage, so
    /// the stretch may hold more matches than this answer lists.
    pub fn is_clipped(&self) -> bool {
        self.clipped
    }
}

/// What one search holds now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    /// Nothing is held: nothing was asked, a refused ask left nothing to draw,
    /// or the conversation it answered for is no longer the one asking.
    Idle,
    /// A worker is reading the stretch the ask named.
    Searching,
    /// The ask is answered.
    Found(Answer),
    /// The ask has no answer at all, because no worker could take it, or the
    /// worker that took it stopped before it answered. This is not a search that
    /// found nothing.
    Stopped,
}

/// The search one window runs over one conversation, one ask at a time.
#[derive(Debug)]
pub struct Search<H, T, C> {
    /// The number of the newest ask. A job and its answer both carry it, so an
    /// answer to an ask a later one replaced is never drawn as the newest ask's.
    newest: u64,
    /// The conversation and connection [`Self::state`] answers for.
    stamp: Option<Owner<H, T, C>>,
    state: State,
    /// The worker reading this search's asks, once the first ask starts one.
    worker: Option<Worker>,
}

impl<H, T, C> Default for Search<H, T, C> {
    fn default() -> Self {
        Self {
            newest: 0,
            stamp: None,
            state: State::Idle,
            worker: None,
        }
    }
}

impl<H, T, C> Search<H, T, C> {
    /// The answer this search holds, while the ask is answered.
    pub fn answer(&self) -> Option<&Answer> {
        match &self.state {
            State::Found(answer) => Some(answer),
            State::Idle | State::Searching | State::Stopped => None,
        }
    }

    /// Whether a worker is reading the ask shown.
    pub fn is_searching(&self) -> bool {
        matches!(self.state, State::Searching)
    }

    /// Leaves this search saying its ask stopped without an answer, which no
    /// fixture can force: a worker that never took the ask is not a thread this
    /// code can fail to start on purpose.
    #[cfg(feature = "test-support")]
    pub fn stop_for_test(&mut self) {
        self.state = State::Stopped;
    }

    /// What this search holds now.
    pub fn state(&self) -> &State {
        &self.state
    }

    /// Hands `job` to this search's worker, starting one when none runs, and
    /// says whether a worker has it.
    fn hand(&mut self, job: Job) -> bool {
        if self
            .worker
            .as_ref()
            .is_some_and(|worker| worker.thread.is_finished())
        {
            // A worker that stopped cannot be handed an ask, so this search
            // reads on a new one.
            self.worker = None;
        }
        if self.worker.is_none() {
            self.worker = start();
        }
        let handed = match self.worker.as_ref() {
            Some(worker) => {
                let handed = worker.shared.leave(job);
                if handed {
                    // At most one wake waits: a wake already queued reads the
                    // newest ask when the worker takes it.
                    let _ = worker.wakes.try_send(());
                }
                handed
            }
            None => false,
        };
        if !handed {
            // A worker whose slot takes no ask reads nothing, so this search
            // drops it rather than waiting on an answer no scan can write.
            self.worker = None;
        }
        handed
    }
}

impl<H, T, C> Search<H, T, C>
where
    H: Clone + PartialEq,
    T: Clone + PartialEq,
    C: Clone + PartialEq,
{
    /// Asks `retained` for `term` over the stretch `range` names, replacing
    /// whatever this search held.
    ///
    /// `live` is the reading the caller makes now: the copy must still prove the
    /// conversation it was retained for in the generation `live` names, or the
    /// ranges module refuses the ask. A term that names no wording, or one past
    /// [`MAX_TERM_CHARS`], is refused before the copy is read, because no stretch
    /// of a record makes such a term find wording. A refused ask stops the scan
    /// running, drops the ask no scan took yet, and leaves nothing to draw,
    /// because an answer about another term is never shown as this one's.
    ///
    /// The worker is left the newest ask only, so a person typing a longer term
    /// never queues the shorter terms they typed past, and the answer of an ask
    /// a later one replaced is never drawn.
    pub fn ask(
        &mut self,
        live: &Owner<H, T, C>,
        retained: &RetainedConversation<H, T, C>,
        range: Range,
        term: &str,
    ) -> Result<(), Refused> {
        // Whatever this held answers a question before this one, a scan still
        // running for it stops at its next passage, and the ask the worker has
        // not taken waits nowhere.
        self.newest = self.newest.wrapping_add(1);
        self.stamp = None;
        self.state = State::Idle;
        if let Some(worker) = self.worker.as_ref() {
            worker.shared.stop();
        }
        let chars = term.chars().count();
        if chars == 0 {
            return Err(Refused::EmptyTerm);
        }
        if chars > MAX_TERM_CHARS {
            return Err(Refused::LongTerm { chars });
        }
        let window = retained.window(live, range).map_err(Refused::Range)?;
        let (cutoff, no_answer) = (window.cutoff(), window.has_no_answer());
        self.stamp = Some(retained.owner().clone());
        if window.is_empty() {
            // The range covered no passage: the coverage alone is the answer,
            // and no worker starts for a stretch with nothing in it.
            self.state = State::Found(Answer {
                clipped: false,
                cutoff,
                hits: Vec::new(),
                no_answer,
            });
            return Ok(());
        }
        let job = Job {
            ask: self.newest,
            cutoff,
            from: window.start(),
            needle: lower(term),
            no_answer,
            passages: retained.passages(),
            to: window.end(),
        };
        let handed = self.hand(job);
        // No worker could start for this ask or take it, so the ask has no
        // answer rather than an empty one.
        self.state = if handed {
            State::Searching
        } else {
            State::Stopped
        };
        Ok(())
    }
}

impl<H, T, C> Search<H, T, C>
where
    H: PartialEq,
    T: PartialEq,
    C: PartialEq,
{
    /// Reads what the worker answered, and says whether anything a view draws
    /// changed.
    ///
    /// Non-blocking, so a view calls it each frame. The one answer the worker
    /// handed back is read, and only the newest ask's is drawn, so an answer to
    /// an ask a later one replaced is dropped rather than published. An answer
    /// computed for another conversation or another connection is dropped too:
    /// only the conversation `live` names, read in the generation it names, may
    /// see the wording a search found.
    pub fn poll(&mut self, live: &Owner<H, T, C>) -> bool {
        let mut changed = false;
        if self.stamp.as_ref().is_some_and(|stamp| !stamp.holds(live)) {
            // The reading no longer proves this search's conversation, so
            // nothing it holds may be drawn, and the worker reading it is done
            // with.
            self.worker = None;
            self.stamp = None;
            changed = self.state != State::Idle;
            self.state = State::Idle;
        }
        let (mut answered, mut ended) = (None, false);
        if let Some(worker) = self.worker.as_ref() {
            // One slot, so the answer read is the newest the worker handed back
            // and any earlier answer it replaced waits nowhere.
            answered = worker.shared.take_answer();
            // A worker that ended wrote every answer it had before it ended, so
            // the slot read above holds its last one, or nothing at all.
            ended = worker.thread.is_finished();
        }
        let answered_newest =
            matches!(&answered, Some(Answered { ask, .. }) if *ask == self.newest);
        match answered {
            Some(Answered { answer, .. }) if answered_newest => {
                self.state = State::Found(answer);
                changed = true;
            }
            // Nothing is answered yet, so the worker stays the one reading, and
            // an answer to an ask a later one replaced is never drawn.
            _ => {}
        }
        if ended && !answered_newest {
            // The worker ended without answering this ask, so this ask has no
            // answer at all.
            self.worker = None;
            if matches!(self.state, State::Searching) {
                self.state = State::Stopped;
                changed = true;
            }
        }
        changed
    }
}

/// What a search and its worker share: the newest ask waiting to be read, the
/// newest answer no poll took yet, and the flag that stops a scan a newer ask
/// replaced.
#[derive(Debug)]
struct Shared {
    /// The newest answer no poll took yet. One slot, so an answer a later ask
    /// replaced waits nowhere.
    answered: Mutex<Option<Answered>>,
    /// Set while the scan running was replaced, so it stops at its next passage.
    interrupt: AtomicBool,
    /// The newest ask no scan has taken yet. One slot, so the terms a person
    /// typed past wait nowhere.
    next: Mutex<Option<Job>>,
}

impl Shared {
    /// Leaves `job` as the newest ask and stops the scan running at its next
    /// passage, and says whether the worker has it. Both happen with the slot
    /// held, so a worker that has not taken `job` yet clears the flag after this
    /// store, and one reading the ask this replaces stops instead.
    ///
    /// A slot a panicked thread poisoned takes no ask, so this says `false`: no
    /// scan will read `job`, and a caller never reports it as handed over.
    fn leave(&self, job: Job) -> bool {
        let Ok(mut slot) = self.next.lock() else {
            return false;
        };
        *slot = Some(job);
        self.interrupt.store(true, Ordering::Release);
        true
    }

    /// Stops the scan running at its next passage and drops the ask no scan
    /// took, for an ask that leaves the worker no wording to read.
    ///
    /// The slot is cleared with the flag set, under the lock a scan takes its
    /// ask under, so an ask this cancels is never started: a scan either took it
    /// first and stops at its next passage, or finds nothing to take.
    fn stop(&self) {
        if let Ok(mut slot) = self.next.lock() {
            *slot = None;
            self.interrupt.store(true, Ordering::Release);
        }
    }

    /// Takes the newest answer the worker handed back, or `None` when none
    /// waits.
    fn take_answer(&self) -> Option<Answered> {
        self.answered.lock().ok()?.take()
    }
}

/// One ask handed to a search's worker: the stretch of the copy it reads, the
/// term, and what the range says about that copy.
#[derive(Debug)]
struct Job {
    /// The number of the ask this reads, which its answer carries.
    ask: u64,
    /// Why the stretch begins later than the range asked for, or `None` when the
    /// whole range was covered.
    cutoff: Option<Cutoff>,
    /// The first passage of the copy this reads.
    from: usize,
    /// The term, already lowered.
    needle: String,
    /// Whether a passage of the stretch was read without a fresh program answer.
    no_answer: bool,
    /// The copy's wording, shared with the worker instead of copied for it.
    passages: Arc<[Passage]>,
    /// One past the last passage of the copy this reads.
    to: usize,
}

/// One answer the worker handed back, and the ask it answers.
#[derive(Debug)]
struct Answered {
    /// What the ask found.
    answer: Answer,
    /// The number of the ask this answers.
    ask: u64,
}

/// The one worker a search reads its asks on.
#[derive(Debug)]
struct Worker {
    /// The newest ask, the newest answer, and the flag that stops a replaced
    /// scan, shared with the worker.
    shared: Arc<Shared>,
    /// The thread reading the newest ask, so a search can tell a worker that
    /// stopped from one still reading. Never joined.
    thread: thread::JoinHandle<()>,
    /// Wakes the worker for an ask, and closes when the search is done with it.
    wakes: mpsc::SyncSender<()>,
}

impl Drop for Worker {
    fn drop(&mut self) {
        // The search is done with this worker: the ask no scan took is dropped,
        // its scan stops at its next passage, and the wake channel closing ends
        // its thread. Nothing waits for it, because the UI thread never joins a
        // worker.
        self.shared.stop();
    }
}

/// Starts the one worker a search reads its asks on, or `None` when the thread
/// it needs could not be started.
fn start() -> Option<Worker> {
    let shared = Arc::new(Shared {
        answered: Mutex::new(None),
        interrupt: AtomicBool::new(false),
        next: Mutex::new(None),
    });
    // One wake waits at a time: a wake already queued reads the newest ask when
    // the worker takes it.
    let (wakes, waking) = mpsc::sync_channel(1);
    let reading = Arc::clone(&shared);
    let thread = thread::Builder::new()
        .name("briefing-search".into())
        .spawn(move || work(&reading, &waking))
        .ok()?;
    Some(Worker {
        shared,
        thread,
        wakes,
    })
}

/// Reads the newest ask this search hands over, one at a time, until the search
/// is done with the worker.
fn work(shared: &Shared, waking: &mpsc::Receiver<()>) {
    while waking.recv().is_ok() {
        while let Some(job) = take(shared) {
            let answer = scan(&job, shared);
            // One answer waits, so an answer no poll took is replaced rather
            // than kept, and a search that is gone takes none.
            if let Ok(mut slot) = shared.answered.lock() {
                *slot = Some(Answered {
                    answer,
                    ask: job.ask,
                });
            }
        }
    }
}

/// The newest ask waiting for the worker, or `None` when none waits.
fn take(shared: &Shared) -> Option<Job> {
    let mut slot = shared.next.lock().ok()?;
    let job = slot.take()?;
    // The ask taken is the one to read, so the flag a replaced scan set is
    // cleared before this scan starts. An ask a canceled search dropped leaves
    // the flag set, because nothing was taken to read.
    shared.interrupt.store(false, Ordering::Release);
    Some(job)
}

/// One scan of the stretch `job` names.
fn scan(job: &Job, shared: &Shared) -> Answer {
    let mut hits = Vec::new();
    let mut clipped = false;
    // The window counts this record's own facts, which the copy keeps one per
    // passage.
    for passage in job.passages.get(job.from..job.to).unwrap_or_default() {
        if shared.interrupt.load(Ordering::Acquire) {
            break;
        }
        if hits.len() >= MAX_HITS {
            // The ceiling is reached: the rest of the stretch stays unread, and
            // the answer says so.
            clipped = true;
            break;
        }
        if let Some((start, end)) = find(&passage.text, &job.needle) {
            hits.push(Hit {
                end,
                entry: passage.entry,
                excerpt: excerpt(&passage.text, start),
                start,
            });
        }
    }
    Answer {
        clipped,
        cutoff: job.cutoff,
        hits,
        no_answer: job.no_answer,
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests;
