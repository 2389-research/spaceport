// ABOUTME: Measure a short time in which Rex still remembers something, by two clocks.
// ABOUTME: Close it when either clock says so, because one stops while the machine sleeps.
use std::time::{Duration, Instant, SystemTime};

/// A time that began at one moment and lasts `lasts`. The clock behind
/// `Instant` stops while the machine sleeps, and Rex goes on counting.
#[derive(Clone, Copy, Debug)]
pub struct Window {
    pub(super) began: Instant,
    lasts: Duration,
    pub(super) wall: SystemTime,
}

impl Window {
    pub(super) fn open(lasts: Duration) -> Self {
        Self {
            began: Instant::now(),
            lasts,
            wall: SystemTime::now(),
        }
    }

    /// What is left now, by whichever clock leaves less.
    pub fn left(&self) -> Duration {
        self.left_at(Instant::now(), SystemTime::now())
    }

    /// A wall clock set back proves nothing about the time that passed, so
    /// nothing is left.
    pub(super) fn left_at(&self, now: Instant, wall: SystemTime) -> Duration {
        let Ok(passed) = wall.duration_since(self.wall) else {
            return Duration::ZERO;
        };
        let passed = passed.max(now.saturating_duration_since(self.began));
        self.lasts.saturating_sub(passed)
    }
}
