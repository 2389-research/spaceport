// ABOUTME: Replay one capture through the real control client and name the divergence.
// ABOUTME: Never wait on a clock: every step is either ready or the capture is spent.

use super::error::Result;
use super::fixture::{Fixture, Snapshot};
use super::peer::{Clock, Journal, Mismatch, ReplayStream};
use super::plan::Plan;

/// What one replay showed, from the client's own publications and the peer's journal.
#[derive(Debug)]
pub struct Report {
    pub handshakes: usize,
    /// The first place the replay stopped agreeing with its capture.
    pub outcome: Outcome,
    pub plan: Plan,
    /// Every publication the client made, in order; none for a refreshing frame.
    pub published: Vec<Option<Snapshot>>,
    /// Receipts the capture still held when the exchange ended.
    pub receipts: usize,
    /// Whether the transport refused a write the capture expected.
    pub refused: bool,
    /// Client frames that matched the capture. Any other frame is a mismatch, so a
    /// duplicate write or a replayed request surfaces as [`Outcome::Write`].
    pub writes: usize,
}

impl Report {
    pub fn converged(&self) -> bool {
        matches!(self.outcome, Outcome::Converged)
    }
}

#[derive(Debug)]
pub enum Outcome {
    /// The client published the roster the capture recorded.
    Converged,
    /// The control epoch ended with this error.
    Ended(crate::Error),
    /// A published roster disagreed with the capture's own snapshot.
    Roster {
        actual: Snapshot,
        expected: Snapshot,
    },
    /// The client wrote a frame the capture does not hold, or wrote out of order.
    Write(Mismatch),
}

/// Replay one capture, stopping at the client's first complete publication.
pub fn replay(fixture: &Fixture, plan: &Plan) -> Result<Report> {
    // A capture that carries a credential or key material is never replayed.
    super::sanitize::check(fixture)?;
    // The replay's clock starts where the capture does and moves only by the
    // time its frames name, so the control connection reads no process clock.
    let clock = Clock::new();
    let (stream, journal) = ReplayStream::connect(fixture, plan, clock.clone())?;
    let target = serde_json::to_vec(&fixture.target)?;
    let mut published = Vec::new();
    let ended = crate::control::observe_with_clock(
        stream,
        &target,
        || crate::control::Visibility::Shown,
        clock.reader(),
        |observed| {
            let settle = matches!(observed, crate::control::Observed::Settled(_));
            match observed {
                crate::control::Observed::Refreshing => published.push(None),
                crate::control::Observed::Settled(roster) => {
                    published.push(Some(Snapshot::of(roster)));
                }
            }
            Ok(!settle)
        },
    );
    let journal = journal.borrow();
    Ok(Report {
        handshakes: journal.handshakes,
        outcome: outcome(fixture, &published, ended, &journal),
        plan: plan.clone(),
        published,
        receipts: journal.receipts,
        refused: journal.refused,
        writes: journal.writes,
    })
}

fn outcome(
    fixture: &Fixture,
    published: &[Option<Snapshot>],
    ended: crate::Result<()>,
    journal: &Journal,
) -> Outcome {
    // A write the capture does not hold is the first divergence, even though the
    // peer closed the stream in answer to it.
    if let Some(mismatch) = journal.mismatch {
        return Outcome::Write(mismatch);
    }
    match published.last().and_then(Option::as_ref) {
        Some(actual) if *actual == fixture.expected => Outcome::Converged,
        Some(actual) => Outcome::Roster {
            actual: actual.clone(),
            expected: fixture.expected.clone(),
        },
        None => match ended {
            Err(error) => Outcome::Ended(error),
            // The client stopped without publishing: the capture is incomplete.
            Ok(()) => Outcome::Ended(crate::Error::Truncated),
        },
    }
}
