// ABOUTME: Bound what the Rex devices hold together and share the pools fairly.
// ABOUTME: Reserve the foreground device's room and name a device whose intake lags.
//! One noisy Rex device must not take the room another device needs. Each
//! device owns its observer thread, its screen channel and their bounded
//! queues, so a host that floods output or stalls costs that device alone.
//! What every device shares is the pool below, charged per device and together:
//!
//! | Pool | Per device | Together | Reserved |
//! | --- | --- | --- | --- |
//! | Rosters queued for the window | [`QUEUED_ROSTERS`] | one per device | none |
//! | Parked streams, kept for the next tab | [`PARKED_PER_DEVICE`] | [`PARKED_STREAMS`] | the rest of the pool |
//! | Attachments alive at once | two | [`INPUT_WORKERS`] | two, finishing a detach |
//!
//! A queued roster is already bounded by `MAX_ROSTER_BYTES` where the observer
//! publishes it, and one stream's command queue and emulator history by
//! `core_terminals` and `spaceport-rex-client`. This module owns only what
//! several devices share, so no number here is declared twice.
//!
//! Coalescing is not loss: the newest complete roster replaces an older one the
//! window has not taken, and a gap in the event stream is never filled from the
//! roster the app holds. A gap ends that observation epoch, so the last
//! complete roster stands as stale rather than as live cells.

use super::Monitor;

/// Complete rosters a device may queue for the window: one slot the newest
/// replaces, and one wake the window has not taken. A flood costs one roster
/// per device, never a growing backlog.
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) const QUEUED_ROSTERS: usize = 1;

/// Streams kept alive after their tab is left, across every device. A parked
/// stream reattaches on the next key, and its attachment and emulator are the
/// memory a device can leave behind.
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) const PARKED_STREAMS: usize = 4;

/// Streams one device may keep parked. Two devices at this budget cannot fill
/// the pool, so a device that parked many tabs still leaves another device its
/// room.
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) const PARKED_PER_DEVICE: usize = 2;

/// Attachments that may exist at once: the parked pool, the stream the window
/// types into, and two that finish detaching off the UI thread after the pool
/// charged them.
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) const INPUT_WORKERS: usize = PARKED_STREAMS + 2;

/// Complete rosters the window may skip between two takes before a device
/// reports itself overloaded. A take happens once per wake, so this is about
/// one roster per 10 ms of a device's output: faster than that is an intake
/// that is behind, whatever its transport is doing.
pub(crate) const SUPERSEDED_ROSTERS: usize = 8;

/// Screen exports that may go unanswered before the samples stop counting as
/// live. The screens pump asks again every 100 ms, so this is three seconds:
/// long enough for the ordinary export of a large screen, short enough that
/// a peer which stops answering stops showing its last frame as live cells.
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) const SCREEN_STALL_TICKS: u32 = 30;

/// Which device gives up one parked stream, among devices holding `parked`
/// streams each. The largest holder gives first, so a device that parked many
/// tabs never keeps a quiet peer from taking a keystroke, and the last of equal
/// holders is charged, so two peers take turns as their counts change.
/// `sparing` is the device the user is opening: it is charged only when it
/// holds the pool alone.
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) fn evict(parked: &[usize], sparing: Option<usize>) -> Option<usize> {
    let largest = |skip: Option<usize>| {
        parked
            .iter()
            .enumerate()
            .filter(|(index, held)| **held > 0 && Some(*index) != skip)
            .max_by_key(|(index, held)| (**held, *index))
            .map(|(index, _)| index)
    };
    largest(sparing).or_else(|| largest(None))
}

impl Monitor {
    /// Whether the window has fallen past its budget of complete rosters
    /// behind this device. The newest complete roster still stands, so this
    /// names an intake that is behind and never a cell that is stale.
    pub(crate) fn overloaded(&self) -> bool {
        self.coalesced > SUPERSEDED_ROSTERS
    }
}

#[cfg(test)]
mod tests;
