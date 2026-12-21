// ABOUTME: Bound what the Rex devices hold together and share the pools fairly.
// ABOUTME: Reserve the foreground device's room and charge the largest holder first.
//! One noisy Rex device must not take the room another device needs. Each
//! device owns its observer thread, its screen channel and their bounded
//! queues, so a host that floods output or stalls costs that device alone.
//! What every device shares is the stream pool below, charged per device and
//! together:
//!
//! | Pool | Per device | Together | Reserved |
//! | --- | --- | --- | --- |
//! | Parked streams, kept for the next tab | [`PARKED_PER_DEVICE`] | [`PARKED_STREAMS`] | [`FOREGROUND_RESERVED`] for the device the user opens |
//! | Attachments alive at once | two | [`INPUT_WORKERS`] | [`FOREGROUND_ATTACHMENTS`]: the typing stream and one finishing a detach |
//!
//! A queued roster is the runtime's: one slot per device, bounded by
//! `MAX_ROSTER_BYTES` where the observer publishes it and coalesced by
//! `spaceport_rex_runtime::subscription` and counted by `spaceport_rex_runtime::session`. One stream's command queue and emulator
//! history are `core_terminals`' and `spaceport-rex-client`'s. This module owns
//! only the pools several devices share, so no number here is declared twice.
//!
//! Coalescing is not loss: the newest complete roster replaces an older one the
//! window has not taken, and a gap in the event stream is never filled from the
//! roster the app holds. A gap ends that observation epoch, so the last
//! complete roster stands as stale rather than as live cells.

/// Streams kept alive after their tab is left, across every device. A parked
/// stream reattaches on the next key, and its attachment and emulator are the
/// memory a device can leave behind.
pub const PARKED_STREAMS: usize = 4;

/// Streams one device may keep parked. Two devices at this budget cannot fill
/// the pool, so a device that parked many tabs still leaves another device its
/// room.
pub const PARKED_PER_DEVICE: usize = 2;

/// Attachments that exist beside the parked pool and belong to the foreground
/// window's input: the stream the window types into, and one that finishes
/// detaching off the UI thread after the pool charged it. Reserved so a full
/// parked pool never blocks a keystroke.
pub const FOREGROUND_ATTACHMENTS: usize = 2;

/// Attachments that may exist at once: the parked pool and the
/// [`FOREGROUND_ATTACHMENTS`] reserved for the foreground window's input.
pub const INPUT_WORKERS: usize = PARKED_STREAMS + FOREGROUND_ATTACHMENTS;

/// Parked streams the pool keeps for the foreground device: the device the
/// user is opening is charged only when it holds the pool alone, so when the
/// pool is full every other device's stream is charged before it and its own
/// room is never taken. One device at [`PARKED_PER_DEVICE`] plus this
/// reservation is the whole pool, which is what makes the room always
/// available to the device the user opens.
pub const FOREGROUND_RESERVED: usize = PARKED_STREAMS - PARKED_PER_DEVICE;

/// Screen exports that may go unanswered before the samples stop counting as
/// live. The screens pump asks again every 100 ms, so this is three seconds:
/// long enough for the ordinary export of a large screen, short enough that
/// a peer which stops answering stops showing its last frame as live cells.
pub const SCREEN_STALL_TICKS: u32 = 30;

/// Which device gives up one parked stream, among devices holding `parked`
/// streams each. The largest holder gives first, so a device that parked many
/// tabs never keeps a quiet peer from taking a keystroke, and the last of equal
/// holders is charged, so two peers take turns as their counts change.
/// `sparing` is the device the user is opening: it is charged only when it
/// holds the pool alone.
pub fn evict(parked: &[usize], sparing: Option<usize>) -> Option<usize> {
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

#[cfg(test)]
mod tests;
