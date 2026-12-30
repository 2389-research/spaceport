// ABOUTME: MT-02's governor diagnostic: a bounded, opt-in record of rung changes and frame cost.
// ABOUTME: No I/O on the frame path and nothing in a release build unless a trace asks for it.

//! The rung the identity corner sheds to is decided by [`Governor`], and until
//! issue #1850 nothing said which rung a running window stood at: the native
//! MT-02 trace could read the process's cost but not the governor's own
//! decisions, so a frame budget could not be read beside the level it was shed
//! to.
//!
//! This is that record, and it is deliberately small: one bounded ring of the
//! level changes, each with the cost of the frame that moved the level and how
//! many frames at the rung before it ran, plus the heaviest of them. A window
//! that never moves off [`Level::Full`] records nothing at all, so a run that
//! shed nothing and a run that recorded nothing mean the same thing.
//!
//! Nothing here reads a clock, a pane, a title or a key: a change carries the
//! instant the window already timed the frame at, measured from the first frame
//! the trace saw. The record holds rung names, counts and durations, which is
//! all a trace row needs.
//!
//! The record is on only when the window was told to record it, and the window
//! is told by [`Trace::from_env`], which reads `HERDR_TEST_IDENTITY_TRACE` in an
//! `integration-test` build and answers an off record in every other build. A
//! release build therefore neither records nor logs, whatever the environment
//! says.
//!
//! A native trace reads the changes from the `spaceport::identity::governor`
//! log lines. A test reads the same changes in memory through
//! `SpaceportWindow::identity_transitions`, which is compiled in tests only:
//! the build that can record is the `integration-test` build, and that build has
//! no such method.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use super::degrade::{Level, Sample};

/// How many level changes one window keeps: the ring drops its oldest change
/// past this, so a window left open overnight records no more than a fresh one.
pub(crate) const LOG: usize = 64;

/// The environment variable that turns the diagnostic on in an
/// `integration-test` build. Any value turns it on; a native trace then reads
/// the `spaceport::identity::governor` log lines.
pub(crate) const TRACE_ENV: &str = "HERDR_TEST_IDENTITY_TRACE";

/// One level change the governor made, and what the frames at the rung before
/// it cost.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Transition {
    /// The rung the corner draws at from this frame on.
    pub(crate) level: Level,
    /// What the frame that moved the level cost beyond the wait the corner
    /// asked for.
    pub(crate) cost: Duration,
    /// How many frames the corner drew at the previous rung.
    pub(crate) frames: u32,
    /// The heaviest of those frames, so a run that shed on one stall and a run
    /// that shed on a steady overload read differently.
    pub(crate) worst: Duration,
    /// When the frame that moved the level was drawn, measured from the first
    /// frame this record saw.
    pub(crate) at: Duration,
}

/// The record a window keeps of the governor's level changes.
#[derive(Clone, Debug)]
pub(crate) struct Trace {
    /// How many frames the corner drew at the rung it stands at now.
    frames: u32,
    /// Whether the window records at all: a release build never does.
    on: bool,
    /// The instant the first frame this record saw was drawn at, or `None`
    /// before one has been seen.
    origin: Option<Instant>,
    /// The changes themselves, oldest first, bounded by [`LOG`].
    records: VecDeque<Transition>,
    /// The heaviest frame drawn at the rung the corner stands at now.
    worst: Duration,
}

impl Default for Trace {
    /// A record that keeps nothing and logs nothing, which is what every
    /// release build gets.
    fn default() -> Self {
        Self::new(false)
    }
}

impl Trace {
    /// A record that keeps [`LOG`] changes when `on` and nothing otherwise.
    pub(crate) fn new(on: bool) -> Self {
        Self {
            frames: 0,
            on,
            origin: None,
            records: VecDeque::new(),
            worst: Duration::ZERO,
        }
    }

    /// The record this build's environment asks for: on only in an
    /// `integration-test` build whose environment sets [`TRACE_ENV`].
    pub(crate) fn from_env() -> Self {
        let asked = std::env::var_os(TRACE_ENV).is_some();
        Self::new(cfg!(feature = "integration-test") && asked)
    }

    /// Whether this window records at all.
    #[cfg(test)]
    pub(crate) fn is_on(&self) -> bool {
        self.on
    }

    /// The level changes this window recorded, oldest first.
    #[cfg(test)]
    pub(crate) fn records(&self) -> impl Iterator<Item = &Transition> {
        self.records.iter()
    }

    /// One frame the governor timed, at the instant the window drew it. A frame
    /// at the rung the corner stood at counts toward the next change; a frame
    /// that moved the level closes the count and opens a new one.
    pub(crate) fn note(&mut self, sample: Sample, now: Instant) {
        if !self.on {
            return;
        }
        let origin = *self.origin.get_or_insert(now);
        if !sample.changed {
            self.frames = self.frames.saturating_add(1);
            self.worst = self.worst.max(sample.cost);
            return;
        }
        let change = Transition {
            at: now.saturating_duration_since(origin),
            cost: sample.cost,
            frames: self.frames,
            level: sample.level,
            worst: self.worst,
        };
        if self.records.len() == LOG {
            self.records.pop_front();
        }
        self.records.push_back(change);
        self.frames = 0;
        self.worst = Duration::ZERO;
        tracing::info!(
            target: "spaceport::identity::governor",
            rung = change.level.name(),
            cost_ms = change.cost.as_secs_f64() * 1000.,
            frames = change.frames,
            worst_ms = change.worst.as_secs_f64() * 1000.,
            at_ms = change.at.as_secs_f64() * 1000.,
            "identity governor rung"
        );
    }
}
