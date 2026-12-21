// ABOUTME: Decides which stretch of a session's retained history a search may read.
// ABOUTME: Names where the stretch stops short, and never joins two daemon boots.
//! Which part of one session's retained history a search may read, and where
//! the answer stops short of what was asked.
//!
//! Searching retained history is R2 of the Briefing design, and what it
//! searches is bounded and losable: a record keeps a fixed number of facts,
//! drops the oldest to stay inside its byte ceiling, and starts again when the
//! daemon boot changes. An answer that quietly held fewer facts would read as
//! "nothing matched", which is the one thing "Since last checked" refuses to
//! say. So a [`Range`] is answered by a [`Window`]: the stretch of the
//! caller's own kept facts that range may read, and at most one [`Cutoff`]
//! naming why the stretch begins later than the range did.
//!
//! Nothing here reads a clock, a terminal, a daemon or a store, matches
//! wording, or sends anything. The caller supplies the times it observed, so
//! the same retained facts answer the same way every time; whoever holds the
//! record runs the search over `start()..end()` of it. No terminal text enters
//! this model: a kept fact is when it was read and whether that reading had a
//! fresh answer.
//!
//! # Which session's record
//!
//! A record belongs to one session, and it may only be read for the session a
//! fresh reading still names. [`window`] takes the key the caller recorded, the
//! connection generation that read it, the reading it makes now, and answers
//! nothing unless
//! [`Match::Conversation`](crate::session_key::Match::Conversation) holds:
//!
//! - Another connection generation read the recording, so nothing recorded
//!   before that restart is known to be the same read
//!   ([`Refusal::Generation`]).
//! - The fresh reading names another host or another place
//!   ([`Refusal::Elsewhere`]).
//! - The two readings do not prove the same conversation
//!   ([`Refusal::Conversation`]). The same pane may run a replacement agent,
//!   and a conversation no reading identified proves nothing either, so a
//!   place alone never lends its earlier facts to whatever runs there now.
//!
//! A place that names a daemon boot is compared with the boot the retained
//! facts were read under. A record kept before the daemon started again holds
//! pane identities from a daemon that is gone, so it is refused
//! ([`Refusal::Boot`]) rather than joined to what the new boot kept. A place
//! that names no boot — a herdr-core terminal, or a conversation with no pane —
//! has nothing to compare, and nothing here guesses at one.
//!
//! # What a window covers
//!
//! A window is a half-open stretch of the caller's record, counted oldest
//! first, so a caller slices the facts it already holds instead of a copy of
//! them. It states its [`Cutoff`] when the range reached past the oldest fact
//! the record still keeps, and that reason is the record's own statement about
//! what came before that fact: nothing was ever observed there, facts were
//! dropped to stay within the ceilings, or the daemon boot started again.
//!
//! Eviction can split one observed time, because two facts may share one time
//! and the record counts neither the facts it dropped nor their times. A
//! [`Range::Since`] that begins exactly at the oldest kept fact's time may
//! therefore still ask for a fact the record no longer holds, so an evicted
//! record states [`Cutoff::Evicted`] there instead of claiming the whole
//! stretch was read. A record that began at its own first observation, or at a
//! daemon boot, begins exactly where it says, and states nothing at that time.
//!
//! An empty window is not by itself a quiet one. A caller that retains
//! nothing, and a range that begins after everything kept, are different
//! answers: the first states [`Cutoff::NoRecord`], because nothing was ever
//! read of the session, and the second states no cutoff, because that stretch
//! lies after the newest fact and no interval inside it was lost. Read
//! [`Window::cutoff`] before drawing either as a search that found nothing.
//!
//! A range can also cover a stretch this client read without a fresh answer,
//! where the source was absent or the reader was offline. Nothing was lost
//! there, and no cutoff applies, but the stretch was not observed either, so a
//! search over it is not complete: [`Window::has_no_answer`] says so.
//!
//! One window names one daemon boot. Two windows are never one interval when
//! their boots differ, and nothing here joins them: an earlier boot's facts and
//! this boot's facts are two answers, each with the boot it names.

use crate::session_key::{ConnectionGeneration, Match, Place, SessionKey};

/// How much of one session's retained history a search asks to read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Range {
    /// The newest `facts` kept facts, or every kept fact when the record keeps
    /// fewer. A caller that wants everything asks for more than the record's
    /// own ceiling holds.
    Newest {
        /// How many of the newest kept facts to read. Zero asks for nothing,
        /// and is refused rather than answered as an empty search.
        facts: usize,
    },
    /// Every kept fact read at or after `from_ms`, through the newest kept
    /// fact.
    ///
    /// A record that evicted facts may still report [`Cutoff::Evicted`] when
    /// `from_ms` equals its oldest kept fact's time, because an evicted fact
    /// may have been read at that same time.
    Since {
        /// When the range begins, on the same clock as
        /// [`Kept::observed_at_ms`].
        from_ms: u64,
    },
}

/// One kept fact, as far as a range can see it: when the caller read it, and
/// whether that reading had a fresh answer.
///
/// The fact's own content stays in the record that owns it. A range decides
/// which facts a search reads and never reads their text, so nothing a person
/// or an agent typed passes through here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kept {
    answered: bool,
    observed_at_ms: u64,
}

impl Kept {
    /// The fact the caller read at `observed_at_ms`, which answered afresh only
    /// when `answered`. A reading without a fresh answer is still a kept fact —
    /// the interval is real — but what it retained is not evidence of a change.
    pub fn new(observed_at_ms: u64, answered: bool) -> Self {
        Self {
            answered,
            observed_at_ms,
        }
    }

    /// When the caller read this fact, by its own clock.
    pub fn observed_at_ms(self) -> u64 {
        self.observed_at_ms
    }

    /// Whether the reading had a fresh answer. A retained report, an absent
    /// session and an offline reader are the readings that have none.
    pub fn answered(self) -> bool {
        self.answered
    }
}

/// Where a record's oldest kept fact sits in what its caller ever read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// Observation began here: this client never read the session earlier.
    First,
    /// Facts older than the oldest kept one were dropped to stay inside the
    /// record's ceilings. A dropped fact may have shared the oldest kept
    /// fact's observed time, so a range that begins exactly there cannot be
    /// answered as complete.
    Evicted,
    /// The daemon boot started again, so the record begins at the first fact
    /// read under the new boot.
    Restarted,
}

/// One session's retained facts under one daemon boot, as its caller keeps
/// them: oldest first, one entry per kept fact.
///
/// The caller states this from the record it holds; nothing here reads that
/// record, so the model is the same for the desktop snapshot reader and for a
/// mobile projection.
#[derive(Debug)]
pub struct Retained {
    boot: Option<String>,
    facts: Vec<Kept>,
    origin: Origin,
}

impl Retained {
    /// The facts one caller holds for one session, read under `boot`.
    ///
    /// `None` when `boot` is an empty id, because an absent id names no daemon
    /// and is never guessed, or when the observed times are not oldest first,
    /// because a window over unordered facts would answer a [`Range::Since`]
    /// with the wrong stretch. Two facts may share one time; only going
    /// backwards is refused.
    pub fn new(boot: Option<&str>, origin: Origin, facts: Vec<Kept>) -> Option<Self> {
        let ordered = facts
            .windows(2)
            .all(|pair| pair[0].observed_at_ms <= pair[1].observed_at_ms);
        if boot.is_some_and(str::is_empty) || !ordered {
            return None;
        }
        let boot = boot.map(str::to_owned);
        Some(Self {
            boot,
            facts,
            origin,
        })
    }

    /// The window the newest `facts` kept facts fill, which must be at least
    /// one.
    fn newest(&self, facts: usize) -> Window {
        let kept = self.facts.len();
        if facts > kept {
            // The range reaches past the oldest fact this record still keeps,
            // so the record's own beginning is the range's.
            return self.covering(0, kept, Some(self.start_cutoff()));
        }
        // Asking for exactly what the record keeps is a whole interval: the
        // range's own start is the oldest kept fact, not before it.
        self.covering(kept - facts, kept, None)
    }

    /// The window every kept fact read at or after `from_ms` fills.
    fn since(&self, from_ms: u64) -> Window {
        let kept = self.facts.len();
        let Some(start) = self
            .facts
            .iter()
            .position(|fact| fact.observed_at_ms() >= from_ms)
        else {
            // Every kept fact was read before the range begins, so the range
            // lies after everything retained and nothing inside it was lost.
            return self.covering(kept, kept, None);
        };
        // The range only reaches past the oldest kept fact when the window
        // starts at it; the record then says what lies before that fact.
        let cutoff = (start == 0 && self.reaches_past_oldest(from_ms)).then(|| self.start_cutoff());
        self.covering(start, kept, cutoff)
    }

    /// Whether a range beginning at `from_ms` reaches facts this record no
    /// longer keeps, given that the window over it starts at the oldest one.
    ///
    /// An observed time can be split by eviction: the oldest kept fact and a
    /// dropped fact may both have been read at that time, and the record keeps
    /// neither a count of what left nor the times it left. So a range that
    /// begins exactly at the oldest kept time is answered conservatively as
    /// reaching past it. A record beginning at its own first observation kept
    /// everything from that time on, and a restart begins at a boot boundary
    /// rather than inside one time, so neither claims a loss at equality.
    fn reaches_past_oldest(&self, from_ms: u64) -> bool {
        self.facts.first().is_some_and(|oldest| {
            let kept_at = oldest.observed_at_ms();
            kept_at > from_ms || (kept_at == from_ms && matches!(self.origin, Origin::Evicted))
        })
    }

    /// The window `start..end` of this record, with what it cannot cover.
    fn covering(&self, start: usize, end: usize, cutoff: Option<Cutoff>) -> Window {
        let no_answer = self
            .facts
            .get(start..end)
            .is_some_and(|kept| kept.iter().any(|fact| !fact.answered()));
        let boot = self.boot.clone();
        Window {
            boot,
            cutoff,
            end,
            no_answer,
            start,
        }
    }

    /// Why a range that reaches this record's oldest kept fact begins there.
    fn start_cutoff(&self) -> Cutoff {
        match self.origin {
            Origin::First => Cutoff::Unobserved,
            Origin::Evicted => Cutoff::Evicted,
            Origin::Restarted => Cutoff::Restarted,
        }
    }
}

/// Why a window begins later than the range asked for.
///
/// Every variant is a reason a client says out loud, and none of them is
/// "nothing matched". The client words and localizes them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cutoff {
    /// Nothing is retained for the session: this client never kept a fact about
    /// it, or lost what it had. A first visit is not a search that found
    /// nothing.
    NoRecord,
    /// The range begins before this client started reading the session, so
    /// nothing was observed there.
    Unobserved,
    /// The record dropped the older facts to stay inside its ceilings.
    Evicted,
    /// The daemon boot started again. The earlier boot's facts belong to a
    /// daemon that is gone, and that interval is never joined to what this boot
    /// kept.
    Restarted,
}

/// Why one session's retained history cannot be read at all against a fresh
/// reading.
///
/// A refusal is a decision, not a fault: the caller asks for a fresh choice
/// instead of searching another session's facts. Its text belongs to
/// `spaceport-chat-core`, whose search refusal words it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Another connection generation read one of the two keys, so nothing
    /// recorded before that restart is known to be the same read.
    Generation,
    /// The fresh reading names another host or another place.
    Elsewhere,
    /// The two readings do not prove the same conversation, so the retained
    /// facts are not this conversation's to search.
    Conversation,
    /// The retained facts were read under another daemon boot than the one the
    /// fresh reading names.
    Boot,
    /// The range asks for no fact at all.
    EmptyRange,
}

/// The stretch of one session's kept facts that a range may read, and what the
/// answer cannot cover.
///
/// One window names one daemon boot, so two windows whose boots differ are
/// never joined into one interval.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Window {
    boot: Option<String>,
    cutoff: Option<Cutoff>,
    end: usize,
    no_answer: bool,
    start: usize,
}

impl Window {
    /// A window over nothing: its caller holds no record for the session.
    fn unretained() -> Self {
        Self {
            boot: None,
            cutoff: Some(Cutoff::NoRecord),
            end: 0,
            no_answer: false,
            start: 0,
        }
    }

    /// The daemon boot the covered facts were read from, or `None` when nothing
    /// was retained.
    pub fn boot(&self) -> Option<&str> {
        self.boot.as_deref()
    }

    /// The oldest kept fact this range may read, counted in the caller's own
    /// record, oldest first.
    pub fn start(&self) -> usize {
        self.start
    }

    /// One past the newest kept fact this range may read.
    pub fn end(&self) -> usize {
        self.end
    }

    /// Whether the range covers no fact. Read [`Self::cutoff`] before drawing an
    /// empty window as a search that found nothing.
    pub fn is_empty(&self) -> bool {
        self.start == self.end
    }

    /// Why the window covers less of the range than the range asked for, or
    /// `None` when the range's whole interval is covered. An evicted record can
    /// state this while starting exactly where the range does, because a fact
    /// read at that same time was dropped.
    pub fn cutoff(&self) -> Option<Cutoff> {
        self.cutoff
    }

    /// Whether a fact this window covers read no fresh answer, so a stretch of
    /// the range was not observed and a search over it is not complete.
    pub fn has_no_answer(&self) -> bool {
        self.no_answer
    }
}

/// The stretch of one session's retained history that `range` may read.
///
/// `recorded` is the key the caller kept, read in `read_in`; `live` is what
/// that session reads as now, in `read_now`; `retained` is the record the
/// caller holds for the session, or `None` when it holds none. Nothing is
/// searched, focused, attached to or sent: whoever calls this runs the search
/// over `start()..end()` of the facts it already keeps.
pub fn window<H, T, C>(
    recorded: &SessionKey<H, T, C>,
    read_in: ConnectionGeneration,
    live: &SessionKey<H, T, C>,
    read_now: ConnectionGeneration,
    retained: Option<&Retained>,
    range: Range,
) -> Result<Window, Refusal>
where
    H: PartialEq,
    T: PartialEq,
    C: PartialEq,
{
    // The key owns whether the two readings name one session; the comparisons
    // beside it only name which part moved, so a caller can say what changed
    // instead of guessing.
    match recorded.revalidate(read_in, live, read_now) {
        Match::Conversation => {}
        Match::Terminal => return Err(Refusal::Conversation),
        Match::Stale => {
            let refusal = if read_in != read_now {
                Refusal::Generation
            } else if recorded.location() != live.location() {
                Refusal::Elsewhere
            } else {
                Refusal::Conversation
            };
            return Err(refusal);
        }
    }
    if matches!(range, Range::Newest { facts: 0 }) {
        return Err(Refusal::EmptyRange);
    }
    let Some(retained) = retained else {
        return Ok(Window::unretained());
    };
    if let (Some(live_boot), Some(kept_boot)) = (boot_of(live), retained.boot.as_deref())
        && live_boot != kept_boot
    {
        return Err(Refusal::Boot);
    }
    if retained.facts.is_empty() {
        return Ok(retained.covering(0, 0, Some(Cutoff::NoRecord)));
    }
    match range {
        Range::Newest { facts } => Ok(retained.newest(facts)),
        Range::Since { from_ms } => Ok(retained.since(from_ms)),
    }
}

/// The daemon boot the place a fresh reading names belongs to, when it names
/// one.
fn boot_of<H, T, C>(live: &SessionKey<H, T, C>) -> Option<&str> {
    let Some(Place::Herdr { boot, .. }) = live.location().place() else {
        return None;
    };
    Some(boot)
}
