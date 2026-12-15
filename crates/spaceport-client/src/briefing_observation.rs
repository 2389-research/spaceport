// ABOUTME: Records one timestamped reading of one agent session for every client.
// ABOUTME: Keeps the daemon's status apart from a source-supplied structured request.
//! One timestamped reading of one agent session: what a source said about it,
//! when it was read, and what the reader retained since its last check.
//!
//! The desktop snapshot reader and the mobile projection answer the same
//! question, so they produce the same value and compare it directly: equal
//! observations mean both readers read the same report from the same daemon
//! revision, without either reading the other's terminal cells or moving focus.
//! The value is local and in memory; nothing here is sent, persisted or
//! shared between clients beyond the comparison.
//!
//! A status is not a request. [`AgentStatus::Blocked`] says the agent is
//! waiting for the person; it carries no question, no fields, no permission
//! and no reply route, and this value never invents one from it. A structured
//! request is present only when a source supplied one, and it is kept as the
//! caller's own type `R`: this module reads neither its wording nor its
//! actions, and whoever owns that type owns the only route that may answer it.
//!
//! What a reader supplies for each reading:
//!
//! - The session's identity, as the caller's own type (for example the
//!   session key a caller recorded). This module never inspects it, so a
//!   display name, a title or a focused-pane guess cannot enter here, and it
//!   validates nothing: a caller revalidates its key before it navigates or
//!   delivers anything.
//! - The [`Source`]: the daemon boot, the snapshot revision and the agent's
//!   own state-change sequence. They are provenance, not identity, and compare
//!   only inside one boot and one connection.
//! - The [`Reading`]: a report read now, an answering source that did not list
//!   the session, or no fresh answer with the last retained report. A missing
//!   session and an offline reader are different states and stay different.
//! - The observation time, and the [`Coverage`] the reader holds for the
//!   interval since its last check. Missing coverage is stated as a gap; it is
//!   never drawn as nothing having happened.
//!
//! Times are the caller's own clock: this module reads no clock, so a reader
//! or a test injects the time it observed. A report later than the reading
//! that carries it contradicts itself, so [`Observation::new`] refuses it
//! rather than reordering the two.
//!
//! What this value never holds: terminal cells, a change history, a review
//! marker, a client-authored activity ledger, a reported outcome, a progress
//! percentage or any action derived from a status. A percentage or outcome
//! reaches a client only from the source that reported it, and none of it is
//! computed here. Nothing in this module draws, focuses, attaches to or reads
//! a terminal.

use crate::protocol::AgentStatus;

/// The daemon reading a report came from.
///
/// Provenance only: the session's identity is the caller's own key, and none
/// of these three numbers survives a restart of the daemon boot or of the
/// connection that counted the revision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    boot_id: String,
    revision: u64,
    sequence: u64,
}

impl Source {
    /// The source of a reading from `boot_id` at snapshot `revision`, carrying
    /// the agent's state sequence `sequence`. `None` when the boot id is
    /// empty: an absent id names no daemon and is never guessed.
    pub fn new(boot_id: impl Into<String>, revision: u64, sequence: u64) -> Option<Self> {
        let boot_id = boot_id.into();
        (!boot_id.is_empty()).then_some(Self {
            boot_id,
            revision,
            sequence,
        })
    }

    pub fn boot_id(&self) -> &str {
        &self.boot_id
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn sequence(&self) -> u64 {
        self.sequence
    }
}

/// What a source reported about one agent session, and when it last did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Report {
    last_seen_ms: u64,
    status: AgentStatus,
}

impl Report {
    /// The report a source made at `last_seen_ms`: the status it gave, and
    /// nothing beyond it.
    pub fn new(status: AgentStatus, last_seen_ms: u64) -> Self {
        Self {
            last_seen_ms,
            status,
        }
    }

    /// The daemon's own status for the session, verbatim. It is the whole
    /// claim: no outcome, fraction or request is derived from it.
    pub fn status(self) -> AgentStatus {
        self.status
    }

    /// When the source last reported the session with this status.
    pub fn last_seen_ms(self) -> u64 {
        self.last_seen_ms
    }
}

/// How the reading stands: a fresh report, an answering source without the
/// session, or no fresh answer at all.
///
/// The variants are deliberately distinct. An [`Absent`](Self::Absent) session
/// was asked for and not listed, so no supported terminal is known for it. An
/// [`Offline`](Self::Offline) reader never got to ask, so it keeps the last
/// retained report and its time, which a caller must present as retained
/// rather than current.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reading {
    /// The source listed the session in the snapshot this observation read.
    Reported(Report),
    /// The source answered and did not list the session. `last_seen_ms` is the
    /// last time it did, or `None` when it never did.
    Absent { last_seen_ms: Option<u64> },
    /// No fresh answer was read; this is the last retained report, with no
    /// claim that it still holds.
    Offline(Report),
}

impl Reading {
    /// The last time the source reported the session, or `None` when it never
    /// did. A retained report was still a report; it is just not a fresh one.
    pub fn last_seen_ms(self) -> Option<u64> {
        match self {
            Self::Reported(report) | Self::Offline(report) => Some(report.last_seen_ms()),
            Self::Absent { last_seen_ms } => last_seen_ms,
        }
    }
}

/// Whether the reader held anything for the interval since its last check.
///
/// The retained events themselves belong to the history that owns them; this
/// value records only that the interval is covered, so a reader can say which
/// of "you have changes" and "there is a gap" is true. The marker that
/// interval starts from belongs to the client keeping it: this value never
/// carries one, so a marker can never travel inside a comparison.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Coverage {
    /// At least one change was retained for the interval, so its absence from
    /// a summary is not evidence that nothing happened.
    Retained,
    /// Nothing was retained: the gap itself is what a caller states.
    None,
}

/// One timestamped reading of one agent session.
///
/// `I` is the caller's own identity for the session and `R` the caller's own
/// identity for a structured request the source supplied. Neither is
/// inspected, so a caller keeps the facts it verified: a `SessionKey`, another
/// client's projection key, or whatever its store names the conversation by.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observation<I, R> {
    coverage: Coverage,
    observed_at_ms: u64,
    reading: Reading,
    request: Option<R>,
    session: I,
    source: Source,
}

impl<I, R> Observation<I, R> {
    /// The reading taken at `observed_at_ms`. `None` when any report in
    /// `reading` is later than that time: the caller reads both times from one
    /// clock, and a contradiction is refused rather than reordered. The
    /// caller decides what a refusal means; it must not substitute a guessed
    /// time.
    pub fn new(
        session: I,
        source: Source,
        reading: Reading,
        observed_at_ms: u64,
        coverage: Coverage,
        request: Option<R>,
    ) -> Option<Self> {
        if reading
            .last_seen_ms()
            .is_some_and(|last_seen_ms| last_seen_ms > observed_at_ms)
        {
            return None;
        }
        Some(Self {
            coverage,
            observed_at_ms,
            reading,
            request,
            session,
            source,
        })
    }

    pub fn session(&self) -> &I {
        &self.session
    }

    pub fn source(&self) -> &Source {
        &self.source
    }

    pub fn reading(&self) -> &Reading {
        &self.reading
    }

    /// When this observation was read, by the caller's clock.
    pub fn observed_at_ms(&self) -> u64 {
        self.observed_at_ms
    }

    pub fn last_seen_ms(&self) -> Option<u64> {
        self.reading.last_seen_ms()
    }

    pub fn coverage(&self) -> Coverage {
        self.coverage
    }

    /// The structured request the source supplied, or `None`. `None` is the
    /// answer for every status on its own: waiting for the person never
    /// becomes a question here.
    pub fn request(&self) -> Option<&R> {
        self.request.as_ref()
    }
}
