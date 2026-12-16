//! Told from the two clocks when the machine slept, so a link that lived
//! through the sleep is proved at once instead of waiting out a retransmit.
//!
//! Sleep is told from the two clocks: the monotonic clock behind `Instant`
//! stops while macOS and Linux are suspended, and the wall clock does not. A
//! wall clock set forward looks the same, and costs only one extra ping.
//! Whether Windows' monotonic clock stops in sleep is unproven; SSH endpoints,
//! the links this matters for, are not supported there.
//!
//! No platform API is involved, so a phone, a desktop window and an endpoint
//! host all measure a sleep the same way, and a test injects both readings.

use std::time::{Duration, Instant, SystemTime};

/// How far the wall clock must run ahead of the monotonic one to count as a
/// sleep. Long enough that scheduling jitter and small clock slews never do.
const SLEEP_GAP: Duration = Duration::from_secs(5);

/// The last reading of both clocks, asked whether the machine slept since.
pub struct SleepClock {
    instant: Instant,
    wall: SystemTime,
}

impl SleepClock {
    /// Starts from a pair of readings, so a test can begin at any moment.
    pub fn new(instant: Instant, wall: SystemTime) -> Self {
        Self { instant, wall }
    }

    /// Starts from both clocks as they read now.
    pub fn now() -> Self {
        Self::new(Instant::now(), SystemTime::now())
    }

    /// Whether the machine slept since the last reading, and takes these two as
    /// the ones the next reading is measured from: a wake is measured from the
    /// wake, not from the sleep before it. A wall clock set backwards is no
    /// sleep.
    pub fn woke(&mut self, instant: Instant, wall: SystemTime) -> bool {
        let awake = instant.saturating_duration_since(self.instant);
        let passed = wall.duration_since(self.wall).unwrap_or_default();
        self.instant = instant;
        self.wall = wall;
        passed.saturating_sub(awake) >= SLEEP_GAP
    }
}
