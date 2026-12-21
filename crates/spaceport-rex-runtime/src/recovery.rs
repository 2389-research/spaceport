// ABOUTME: Decide when a lost Rex device is tried again, and when only a person can settle it.
// ABOUTME: Cap and scatter the wait, force one recheck on waking, and never repeat an operation.
//!
//! This is the retry curve of `docs/spaceport/docs/11-rex-runtime-interfaces.md`
//! §8: an unchanged device is opened again on a capped, per-device staggered
//! wait, while a changed identity, a refusal or another api revision stops and
//! waits for a person. Nothing here waits, sleeps or opens a socket: the caller
//! reads [`Schedule::due`] with the clock it has.

use crate::device::DeviceKey;
use spaceport_control_protocol::protocol::rex::Failure;
use std::time::{Duration, Instant};

/// The longest gap between two attempts at one device. Waiting longer than this
/// would leave a device that came back unattended for minutes. The cycle tests
/// read this constant rather than repeating its value.
pub(crate) const MAX_RETRY_DELAY: Duration = Duration::from_secs(30);
/// How long the first retry waits, doubled for each attempt since a roster
/// last verified. An attempt costs a connection and its verification, so the
/// gap starts under a second and stays under the cap.
const BASE_RETRY_DELAY: Duration = Duration::from_millis(500);

/// Whether opening the same device again can work without a person.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Disposition {
    /// Nothing about the device's identity, its answer to this client or the
    /// version it speaks is in question, so the app tries again by itself.
    Retry,
    /// The device is not the one saved for it, refused this client, or speaks
    /// another version. Trying again would change nothing, and changing trust
    /// or a transport is the user's decision, so the app keeps the last
    /// verified state and offers the connect it always has.
    Review,
}

impl Disposition {
    fn retries(self) -> bool {
        self == Self::Retry
    }
}

/// The one diagnosis that stops a device, matched on its variants rather than
/// on any words about it.
pub(crate) fn disposition(failure: Failure) -> Disposition {
    match failure {
        Failure::ChangedIdentity | Failure::AuthorizationDenied | Failure::IncompatibleApi => {
            Disposition::Review
        }
        Failure::Unreachable | Failure::StaleRoster | Failure::TerminalOnly => Disposition::Retry,
    }
}

/// The delay before the next attempt, before it is scattered across devices:
/// half a second before the first, doubling for each attempt since a roster
/// verified, to the cap.
fn base_retry_delay(attempts: u32) -> Duration {
    let doubled = BASE_RETRY_DELAY.saturating_mul(1u32 << attempts.min(8));
    doubled.min(MAX_RETRY_DELAY)
}

/// `base` made a little longer or shorter for one device, by up to a quarter
/// and the same on every call, so devices that lost the network together do
/// not all try again on the same frame. A share that would pass
/// [`MAX_RETRY_DELAY`] waits the cap instead, so the bound holds for every
/// device.
fn scattered(device: &DeviceKey, base: Duration) -> Duration {
    spaceport_endpoint::period(device, base).min(MAX_RETRY_DELAY)
}

/// The wait before `attempt`'s next try of a channel that repeats its own
/// request, scattered across devices by `jitter` rather than by name so the
/// same two devices do not repeat together. A share that would pass
/// [`MAX_RETRY_DELAY`] waits the cap instead.
pub fn delay(attempt: u64, jitter: u64) -> Duration {
    let base = base_retry_delay(attempt.min(8) as u32);
    let quarter = base / 4;
    (base - quarter + Duration::from_millis(jitter % (base.as_millis() as u64 / 2)))
        .min(MAX_RETRY_DELAY)
}

/// One device's place in the retry curve, and the one attempt it may still be
/// waiting on. A device holds its own, so an attempt that lands belongs to the
/// device it was for and no other can be held up by it.
#[derive(Debug, Default)]
pub struct Schedule {
    /// Attempts made since a roster last verified, which is what the wait
    /// between them grows on.
    attempts: u32,
    /// Whether a supervisor task is already waiting on this schedule.
    armed: bool,
    /// The diagnosis that stopped retries until a person opens the device
    /// again.
    review: Option<Failure>,
    retry_at: Option<Instant>,
}

impl Schedule {
    /// The device's channel is opening: the curve moves on, and any wait it had
    /// is the attempt's own.
    pub fn began(&mut self) {
        self.attempts = self.attempts.saturating_add(1);
        self.retry_at = None;
        self.review = None;
    }

    /// A verified roster arrived: a later loss starts the curve over, and the
    /// attempt this one was waiting on is not repeated.
    pub fn verified(&mut self) {
        self.attempts = 0;
        self.retry_at = None;
        self.review = None;
    }

    /// A channel ended: whether the app tries the device again by itself, and
    /// when it does.
    pub fn failed(&mut self, failure: Failure, device: &DeviceKey, at: Instant) -> Disposition {
        let disposition = disposition(failure);
        if disposition.retries() {
            self.retry_at = Some(at + scattered(device, base_retry_delay(self.attempts)));
        } else {
            // No wait outlives a question only a person can settle.
            self.retry_at = None;
            self.review = Some(failure);
        }
        disposition
    }

    /// Stop retrying this device whatever its diagnosis says: the wait an
    /// attempt may have had is dropped, and `review` stands until a person
    /// opens the device again. A channel that ends without telling us why
    /// keeps the diagnosis it already reported.
    pub fn require_review(&mut self, review: Option<Failure>) {
        self.retry_at = None;
        self.review = review;
    }

    /// The machine slept, or its network came back: a wait earned while
    /// nothing could have answered is spent now, once. The curve keeps its
    /// place, so a device that is still gone backs off again rather than
    /// retrying on every wake.
    pub fn recheck(&mut self, at: Instant) {
        if self.retry_at.is_some() {
            self.retry_at = Some(at);
        }
    }

    /// Whether the next attempt is due at `at`.
    pub fn due(&self, at: Instant) -> bool {
        self.retry_at.is_some_and(|retry_at| retry_at <= at)
    }

    /// Whether an attempt is waiting on this device at all.
    pub fn waiting(&self) -> bool {
        self.retry_at.is_some()
    }

    /// The diagnosis that stopped retries, if one did.
    pub fn review(&self) -> Option<Failure> {
        self.review
    }

    /// Claims a supervisor task for this schedule, which only one may have.
    pub fn take_arm(&mut self) -> bool {
        if self.armed {
            return false;
        }
        self.armed = true;
        true
    }

    /// Gives the supervisor task back, so a later loss on this device can arm
    /// one again.
    pub fn disarm(&mut self) {
        self.armed = false;
    }
}

#[cfg(test)]
mod tests;
