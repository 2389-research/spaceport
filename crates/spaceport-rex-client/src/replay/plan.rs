// ABOUTME: Choose where and how a replay breaks one recorded exchange.
// ABOUTME: Draw the choice from a fixed seed so a reported failure reproduces.

use super::error::{Error, Result};
use super::fixture::{Direction, Fixture};

/// One injected failure, attached to one named checkpoint.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Fault {
    /// The stream stays open and silent from the checkpoint on.
    HalfOpen,
    /// The receipt the client waits for arrives one turn late, and stays unread.
    LateReceipt,
    /// The client's write is accepted, then lost before the server reads it.
    LossAfterWrite,
    /// The transport refuses the client's write, so it never reaches the stream.
    LossBeforeWrite,
    /// This server frame and the next one arrive in the other order.
    Reorder,
    /// The connection ends at the checkpoint; a client must not reconnect.
    Restart,
    /// Only the first bytes of the frame reach the client before the stream ends.
    Truncate { bytes: usize },
}

impl Fault {
    /// Every fault a seeded plan can draw.
    pub const ALL: [Self; 7] = [
        Self::HalfOpen,
        Self::LateReceipt,
        Self::LossAfterWrite,
        Self::LossBeforeWrite,
        Self::Reorder,
        Self::Restart,
        Self::Truncate { bytes: 8 },
    ];

    /// The #1053 scenario that proves this fault, by the id it holds in
    /// `docs/spaceport/evidence/rex-failure-scenarios.json`: the index test in
    /// `tests::scenarios` fails when a fault names no scenario, or one whose
    /// proof is missing or ignored, so a new fault cannot land without a case.
    pub(crate) fn scenario(self) -> &'static str {
        match self {
            Self::HalfOpen => "control-half-open",
            Self::LateReceipt => "control-late-receipt",
            Self::LossAfterWrite => "write-lost-after-send",
            Self::LossBeforeWrite => "write-lost-before-send",
            Self::Reorder => "control-reordered-reply",
            Self::Restart => "fixture-restart",
            Self::Truncate { .. } => "control-truncated-frame",
        }
    }

    /// The side of the exchange this fault is defined on.
    pub(crate) fn direction(self) -> Direction {
        match self {
            // Losing a write is only observable on the client's side.
            Self::LossAfterWrite | Self::LossBeforeWrite => Direction::Out,
            _ => Direction::In,
        }
    }
}

/// Which frames a replay breaks, and where.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Plan {
    /// Replay the capture as recorded.
    Clean,
    /// Break the exchange at one checkpoint. The seed is recorded for the report.
    Inject {
        checkpoint: String,
        fault: Fault,
        seed: u64,
    },
}

/// A resolved plan: the frame index a fault fires at, and the fault itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Injection {
    pub(crate) fault: Fault,
    pub(crate) frame: usize,
}

impl Plan {
    /// Inject one fault at one known checkpoint. A minimized regression names both.
    pub fn at(checkpoint: &str, fault: Fault) -> Self {
        Self::Inject {
            checkpoint: checkpoint.to_owned(),
            fault,
            seed: 0,
        }
    }

    /// Draw a checkpoint and a fault from a fixed seed.
    pub fn seeded(fixture: &Fixture, seed: u64) -> Result<Self> {
        let mut draws = seed;
        let fault = Fault::ALL[pick(&mut draws, Fault::ALL.len())];
        let candidates: Vec<&str> = fixture
            .frames
            .iter()
            .filter(|frame| frame.at.is_some() && frame.direction == fault.direction())
            .filter_map(|frame| frame.at.as_deref())
            .filter(|name| Self::at(name, fault).injection(fixture).is_ok())
            .collect();
        if candidates.is_empty() {
            return Err(Error::Fault(fault));
        }
        Ok(Self::Inject {
            checkpoint: candidates[pick(&mut draws, candidates.len())].to_owned(),
            fault,
            seed,
        })
    }

    /// The seed this plan was drawn from, or none for a named plan.
    pub fn seed(&self) -> Option<u64> {
        match self {
            Self::Clean => None,
            Self::Inject { seed, .. } => Some(*seed),
        }
    }

    /// Resolve the frame the fault fires at, rejecting a plan the capture cannot carry.
    pub(crate) fn injection(&self, fixture: &Fixture) -> Result<Option<Injection>> {
        let Self::Inject {
            checkpoint, fault, ..
        } = self
        else {
            return Ok(None);
        };
        let frame = fixture
            .checkpoint(checkpoint)
            .ok_or_else(|| Error::Unknown(checkpoint.clone()))?;
        if fixture.frames[frame].direction != fault.direction() {
            return Err(Error::Inapplicable(*fault));
        }
        // A frame cannot move past the end of the exchange.
        let reordered = fixture.frames[frame + 1..]
            .iter()
            .any(|later| later.direction == Direction::In);
        if *fault == Fault::Reorder && !reordered {
            return Err(Error::Fault(*fault));
        }
        Ok(Some(Injection {
            fault: *fault,
            frame,
        }))
    }
}

// SplitMix64: a full-period draw whose output depends only on the seed.
fn draw(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut mixed = *state;
    mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    mixed ^ (mixed >> 31)
}

fn pick(state: &mut u64, len: usize) -> usize {
    (draw(state) % len as u64) as usize
}
