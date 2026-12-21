// ABOUTME: Wait out a lost Rex device's backoff below any window, and open it again when due.
// ABOUTME: Read the runtime's curve each tick; the caller supplies the clock, the wake signals and the opener.
//!
//! This is the executor side of the retry curve in [`crate::recovery`]: the
//! armed task for one device's next attempt reads its [`Schedule`] once per
//! [`TICK`], rechecks once on a wake or a network change, and calls the
//! caller's opener when the wait is due.
//!
//! Nothing here sleeps, reads a platform clock, opens a socket or holds a
//! window. The owner of the schedule reads it again on every tick
//! ([`step`]), so an attempt that began, a roster that verified, a dropped
//! device or a person's review ends the wait wherever it happened. A window
//! drives the loop on its own executor (`rex/recovery.rs` is its adapter) and
//! a synchronous owner drives it with [`supervise`]; both use the same
//! readings, and a test pastes scripted [`Reading`]s through a fake [`Clock`].

use crate::recovery::Schedule;
use std::time::{Duration, Instant};

/// How often a waiting supervisor reads the time and the schedule.
pub const TICK: Duration = Duration::from_millis(250);

/// The time and the wake signals one reading of a supervisor's device carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reading {
    /// The time the reading is taken at.
    pub at: Instant,
    /// The machine slept since the last reading.
    pub slept: bool,
    /// The network changed since the last reading.
    pub moved: bool,
}

impl Reading {
    /// A reading at `at` with nothing woken.
    pub const fn at(at: Instant) -> Self {
        Self {
            at,
            slept: false,
            moved: false,
        }
    }

    /// The same reading, after the machine slept.
    #[must_use]
    pub const fn slept(self) -> Self {
        Self {
            slept: true,
            ..self
        }
    }

    /// The same reading, after the network changed.
    #[must_use]
    pub const fn moved(self) -> Self {
        Self {
            moved: true,
            ..self
        }
    }
}

/// What one reading of a device's wait says to do next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// The wait is still running: read again after the next tick.
    Wait,
    /// The wait is over: the caller opens the device now.
    Open,
    /// Nothing is waiting on this device any more, or a person has to settle
    /// it: the task ends.
    Stop,
}

/// Whether the caller's opener took the device when the wait was due.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opened {
    /// The attempt ran, or the same rules that refuse a person's reconnect
    /// refused it: the supervisor is done.
    Taken,
    /// A busy picker or another device opening deferred the attempt: the
    /// supervisor keeps its place and reads again next tick.
    Deferred,
}

/// Why a supervisor's wait ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// Nothing was armed: no wait was running, a person has to settle the
    /// device, or a task already held the device.
    Idle,
    /// The wait ended and the opener took the device.
    Opened,
}

/// The clock a supervisor reads, and the wake signals with it, supplied by the
/// caller so this crate never sleeps and never asks the platform.
pub trait Clock {
    /// Waits for the next reading and returns it.
    fn wait(&mut self) -> Reading;
}

/// Arms the one supervisor task a device may have, taking the one armed flag
/// a schedule has: the device must have a wait running, no review a person
/// still owes it, and no other task holding it.
pub fn arm(schedule: &mut Schedule) -> bool {
    schedule.review().is_none() && schedule.waiting() && schedule.take_arm()
}

/// One reading of an armed wait: a wake or a network change rechecks the wait
/// once, and a due wait says to open the device. A device whose attempt began,
/// whose roster verified or that a person must settle has nothing to wait for
/// and says [`Step::Stop`].
///
/// A caller whose own loop awaits its tick elsewhere (the window's executor)
/// calls this directly; [`supervise`] is the same reading in a loop.
pub fn step(schedule: &mut Schedule, reading: Reading) -> Step {
    if schedule.review().is_some() || !schedule.waiting() {
        return Step::Stop;
    }
    if reading.slept || reading.moved {
        schedule.recheck(reading.at);
    }
    if schedule.due(reading.at) {
        Step::Open
    } else {
        Step::Wait
    }
}

/// Waits one device's schedule out with `clock` and calls `open` when it is
/// due: the loop a synchronous owner drives and a test drives with scripted
/// readings. A deferred opener keeps the supervisor's place and the next
/// reading tries again. Both exits — an opener that took the device, or a wait
/// that stopped being live — give the armed flag back, so a device lost again
/// arms a fresh task.
pub fn supervise<C: Clock + ?Sized>(
    schedule: &mut Schedule,
    clock: &mut C,
    open: &mut dyn FnMut() -> Opened,
) -> End {
    if !arm(schedule) {
        return End::Idle;
    }
    let end = loop {
        match step(schedule, clock.wait()) {
            Step::Wait => {}
            Step::Stop => break End::Idle,
            Step::Open => {
                if open() == Opened::Taken {
                    break End::Opened;
                }
            }
        }
    };
    schedule.disarm();
    end
}

#[cfg(test)]
mod tests;
