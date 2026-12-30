// ABOUTME: MT-02's degradation order: drop the trail, then cadence, then motion, then the material.
// ABOUTME: A value over the gaps between the handoff's own frames: it paints nothing and keeps the text.

//! What the corner sheds when its own frames take too long, in the order MT-02
//! states — the trail behind the moving edge, then the cadence it asks for, then
//! the decorative motion itself, and last the session's material for the
//! theme's own opaque surface. Every step is one step: a heavy frame sheds a
//! rung only after [`HEAVY`] of them in a row, and a light one reclaims a rung
//! after [`LIGHT`], so a single stall or one quiet moment never flaps the badge.
//!
//! What never changes with the level is the identity itself: the plate stays the
//! size the ladder measured, the list stays fitted and drawn, and the pointer's
//! press keeps landing on it ([`Level`] names only decoration). The window
//! paints the same placement at every level, so text and input are the same at
//! the last rung as at the first.
//!
//! The load is the gap between the handoff's own frames, which is the only cost
//! the corner can see without a profiler: a frame that took 40 ms is a frame
//! that could not hold 30 a second. Nothing here reads a clock — the window
//! hands over the instant of each frame — so a test drives a forced heavy load
//! without sleeping.

use std::time::{Duration, Instant};

/// How many samples trail the moving edge at [`Level::Full`]: four, one every
/// [`handoff::TRAIL_STEP`](super::handoff::TRAIL_STEP).
pub(crate) const TRAIL: usize = 4;

/// The soonest the corner asks for its next frame at [`Level::Full`] and
/// [`Level::NoTrail`]: sixty a second.
pub(crate) const FRAMES: Duration = Duration::from_micros(16_667);

/// The soonest it asks for one once the cadence is reduced: twenty a second,
/// which is MT-02's preferred rate for pixels and linework.
pub(crate) const SLOW_FRAMES: Duration = Duration::from_millis(50);

/// The frame gap past which a 30-a-second picture is not being delivered, so the
/// trail behind the edge goes first.
pub(super) const TRAIL_GAP: Duration = Duration::from_millis(34);
/// The gap past which the cadence drops to [`SLOW_FRAMES`].
pub(super) const CADENCE_GAP: Duration = Duration::from_millis(50);

/// The gap past which the decorative motion freezes: the plate snaps between
/// sizes instead of travelling (MT-01's times no longer apply).
pub(super) const FREEZE_GAP: Duration = Duration::from_millis(100);

/// The gap past which the plate takes the theme's own opaque surface instead of
/// the session's material (VS-06's substitute).
pub(super) const MATERIAL_GAP: Duration = Duration::from_millis(250);

/// The soonest a plate's own art asks for its next frame: twenty a second.
/// PRD §21 caps continuous decorative motion at thirty a second and prefers
/// twelve to twenty for pixels and linework, which Orrery's rings, trail and
/// satellite are.
pub(crate) const SPIN_FRAMES: Duration = Duration::from_millis(50);

/// How many heavy frames in a row shed one rung.
pub(super) const HEAVY: u32 = 3;

/// How many light frames in a row reclaim one.
pub(super) const LIGHT: u32 = 30;

/// What the corner still draws, in the order MT-02 sheds it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Level {
    /// Everything: the trail, sixty frames a second, the travel, the material.
    #[default]
    Full,
    /// The trail is gone; the edge moves alone.
    NoTrail,
    /// The travel keeps the reduced cadence instead of the full one.
    SlowCadence,
    /// Decoration is frozen: a density change snaps, and the copy swaps with it.
    Frozen,
    /// The plate gives up the session's wash for the theme's own surface.
    Opaque,
}

impl Level {
    /// The rung's own name, as the MT-02 diagnostic writes it (issue #1850).
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::NoTrail => "no-trail",
            Self::SlowCadence => "slow-cadence",
            Self::Frozen => "frozen",
            Self::Opaque => "opaque",
        }
    }

    /// How many samples trail the moving edge at this level.
    pub(crate) fn trail(self) -> usize {
        match self {
            Self::Full => TRAIL,
            Self::NoTrail | Self::SlowCadence | Self::Frozen | Self::Opaque => 0,
        }
    }

    /// The soonest the corner asks for its next frame while the handoff moves.
    pub(crate) fn interval(self) -> Duration {
        match self {
            Self::Full | Self::NoTrail => FRAMES,
            Self::SlowCadence | Self::Frozen | Self::Opaque => SLOW_FRAMES,
        }
    }

    /// Whether a density change travels at all at this level.
    pub(crate) fn animates(self) -> bool {
        match self {
            Self::Full | Self::NoTrail | Self::SlowCadence => true,
            Self::Frozen | Self::Opaque => false,
        }
    }

    /// Whether the plate takes the theme's own opaque surface rather than the
    /// session's material.
    pub(crate) fn opaque(self) -> bool {
        self == Self::Opaque
    }

    /// The frame gap at which this level is the answer.
    fn gap(self) -> Option<Duration> {
        match self {
            Self::Full => None,
            Self::NoTrail => Some(TRAIL_GAP),
            Self::SlowCadence => Some(CADENCE_GAP),
            Self::Frozen => Some(FREEZE_GAP),
            Self::Opaque => Some(MATERIAL_GAP),
        }
    }

    /// The next rung shed, if there is one.
    fn shed(self) -> Option<Self> {
        match self {
            Self::Full => Some(Self::NoTrail),
            Self::NoTrail => Some(Self::SlowCadence),
            Self::SlowCadence => Some(Self::Frozen),
            Self::Frozen => Some(Self::Opaque),
            Self::Opaque => None,
        }
    }

    /// The rung before this one, if there is one.
    fn reclaim(self) -> Option<Self> {
        match self {
            Self::Full => None,
            Self::NoTrail => Some(Self::Full),
            Self::SlowCadence => Some(Self::NoTrail),
            Self::Frozen => Some(Self::SlowCadence),
            Self::Opaque => Some(Self::Frozen),
        }
    }
}

/// What one observed frame cost and where it left the governor: the whole of
/// what MT-02's diagnostic records of a frame (issue #1850).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Sample {
    /// What the frame cost beyond the wait the corner asked for.
    pub(crate) cost: Duration,
    /// The level the corner draws at after this frame.
    pub(crate) level: Level,
    /// Whether this frame moved the level.
    pub(crate) changed: bool,
}

/// The level the corner draws at, and the frames it counts toward the next one.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Governor {
    /// How many frames in a row have been heavy.
    heavy: u32,
    /// The instant of the last frame it timed, while one is in flight.
    last: Option<Instant>,
    /// The level the corner draws at.
    level: Level,
    /// How many frames in a row have been light.
    light: u32,
}

impl Governor {
    /// The level the corner draws at.
    pub(crate) fn level(self) -> Level {
        self.level
    }

    /// One frame of the handoff, at the instant it was drawn and after `asked`,
    /// the wait the corner had scheduled for it: the time the frame took
    /// beyond that wait is the load this frame saw. A wait the corner chose
    /// itself — the reduced cadence's own interval, or a spinning plate's
    /// [`SPIN_FRAMES`] — is never read as load, and a reduced cadence can
    /// reclaim its rung again.
    ///
    /// The first frame of a travel has no frame before it in that travel, so it
    /// times nothing, and two frames at one instant are one frame's work; both
    /// answer `None`. Every other frame answers what it cost and where it left
    /// the level, which is what [its diagnostic](super::trace) records.
    pub(crate) fn observe(&mut self, now: Instant, asked: Duration) -> Option<Sample> {
        let last = self.last.replace(now)?;
        let gap = now.saturating_duration_since(last);
        // Two frames at one instant are one frame's work: the motion clock can
        // stand still between them, so the gap says nothing about the load.
        if gap.is_zero() {
            return None;
        }
        let before = self.level;
        let cost = gap.saturating_sub(asked);
        if let Some(next) = self.level.shed().filter(|next| cost >= budget(*next)) {
            self.light = 0;
            self.heavy = self.heavy.saturating_add(1);
            if self.heavy >= HEAVY {
                self.level = next;
                self.heavy = 0;
            }
        } else if self.level != Level::Full && cost < budget(self.level) {
            self.heavy = 0;
            self.light = self.light.saturating_add(1);
            if self.light >= LIGHT
                && let Some(previous) = self.level.reclaim()
            {
                self.level = previous;
                self.light = 0;
            }
        } else {
            // Between two rungs: neither heavy enough to shed the next nor light
            // enough to reclaim this one, so the counts start over.
            self.heavy = 0;
            self.light = 0;
        }
        Some(Sample {
            cost,
            level: self.level,
            changed: self.level != before,
        })
    }

    /// The handoff ended: the next one times its own frames from its own first
    /// frame, so a gap the corner spent not drawing is never read as a heavy
    /// one. The level stands, and so do the frames counted toward the next rung:
    /// one heavy travel that was cut short is still half the evidence a second
    /// one completes.
    pub(crate) fn settle(&mut self) {
        self.last = None;
    }

    /// Poses the level the corner draws at, without timing frames: what a test
    /// that must observe one rung of the order reads.
    #[cfg(test)]
    pub(crate) fn pose(&mut self, level: Level) {
        *self = Self {
            level,
            ..Self::default()
        };
    }
}

/// The gap at which `level` becomes the answer. [`Level::Full`] has none, so a
/// caller asking for one is asking about a rung that is shed.
pub(crate) fn threshold(level: Level) -> Duration {
    level.gap().unwrap_or(Duration::MAX)
}

/// What one of `level`'s frames may cost beyond the wait the corner asked for:
/// the gap [`threshold`] names for it, less the full cadence's own wait
/// [`FRAMES`]. A frame's load is what it took, not the time it waited for.
pub(crate) fn budget(level: Level) -> Duration {
    threshold(level).saturating_sub(FRAMES)
}
