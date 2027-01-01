// ABOUTME: Hand one connection's rosters to the window on a bounded, stamped queue.
// ABOUTME: Let the newest complete roster replace one the window has not taken.
//!
//! A device publishes what its observer decoded, and the window takes the
//! newest it finds. One slot per connection means a flood costs one roster
//! rather than a growing backlog, and coalescing is not loss: the complete
//! roster that stands is the newest one. Every handoff is stamped with the
//! [`Epoch`] of the connection that fills it, so the window can tell whether a
//! delivery belongs to the connection a device holds now or to one it has left.
//!
//! A connection is opened as one unit with [`open`]: the runtime mints the
//! generation, and the same call hands back the publishing half its streams
//! fill and the half the window takes. The window never mints a generation of
//! its own.
//!
//! A connection delivers a roster or the one report that ended it, and nothing
//! in between: a partial frame is never published, so the last complete roster
//! stands rather than a mixture.

use crate::{Error, Result, device::DeviceKey, epoch::Epoch};
use std::{
    sync::{
        Arc, Mutex, TryLockError,
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc::{self, SyncSender, TryRecvError},
    },
    time::Duration,
};

/// Complete rosters a device may queue for the window: one slot the newest
/// replaces. A flood costs one roster per device, never a growing backlog.
pub(crate) const QUEUED_ROSTERS: usize = 1;

/// How long the window waits for a connection's first roster before the
/// attempt counts as lost, which is the deadline a verified device is saved
/// under.
const FIRST_ROSTER_WAIT: Duration = Duration::from_secs(30);

type Latest<T, E> = Arc<Mutex<Option<Delivered<T, E>>>>;
/// Complete rosters the publisher replaced before the window took one.
type Superseded = Arc<AtomicUsize>;
/// Whether a window shows the device this connection feeds.
type Shown = Arc<AtomicBool>;

/// What one connection hands the window: a roster the connection stands behind,
/// or the report that ended it. `E` is the caller's own diagnosis type, so the
/// runtime never learns what a transport failure is called.
pub enum Delivered<T, E> {
    /// A complete roster, which replaces one the window has not taken.
    Roster(T),
    /// The end of this connection's epoch, which the window diagnoses.
    Ended(E),
}

/// One connection's publishing half. Dropping it ends the connection.
pub struct Publisher<T, E> {
    latest: Latest<T, E>,
    shown: Shown,
    signal: SyncSender<()>,
    superseded: Superseded,
}

/// The window's half of one connection's handoff.
pub struct Feed<T, E> {
    epoch: Epoch,
    latest: Latest<T, E>,
    shown: Shown,
    signal: mpsc::Receiver<()>,
    superseded: Superseded,
}

/// The one handoff for connection `epoch`. A device holds one per connection
/// and takes from it until the device is opened again.
fn handoff<T, E>(epoch: Epoch) -> (Publisher<T, E>, Feed<T, E>) {
    let latest = Latest::<T, E>::default();
    let shown = Arc::new(AtomicBool::new(true));
    let superseded = Superseded::default();
    let (signal, receive) = mpsc::sync_channel(QUEUED_ROSTERS);
    (
        Publisher {
            latest: latest.clone(),
            shown: shown.clone(),
            signal,
            superseded: superseded.clone(),
        },
        Feed {
            epoch,
            latest,
            shown,
            signal: receive,
            superseded,
        },
    )
}

/// Open one connection to `device` as a unit: the generation the runtime mints
/// for it, the publishing half its streams fill, and the half the window takes.
/// The window compares the returned [`Epoch`] with the one a delivery carries
/// and never mints one of its own, so a result from a connection the device has
/// left cannot land.
///
/// The caller holds the epoch it was handed: a delivery is taken only while the
/// device's epoch still carries it, and a delivery from a connection the device
/// has left is dropped.
pub fn open<T, E>(device: DeviceKey) -> (Epoch, Publisher<T, E>, Feed<T, E>) {
    let epoch = Epoch::begin(device);
    let (publisher, feed) = handoff(epoch.clone());
    (epoch, publisher, feed)
}

impl<T, E> Publisher<T, E> {
    /// Whether a window currently shows the device this connection feeds. The
    /// window's half sets it through [`Feed::show`]; a connection starts shown.
    pub fn shown(&self) -> bool {
        self.shown.load(Ordering::Relaxed)
    }

    /// Publish the newest delivery. A handoff whose window stopped taking is
    /// closed, which is not a failure the connection can repair.
    pub fn publish(&self, delivery: Delivered<T, E>) -> Result<()> {
        let roster = matches!(&delivery, Delivered::Roster(_));
        let old = self
            .latest
            .lock()
            .map_err(|_| Error::Closed)?
            .replace(delivery);
        // A roster the window never took is coalesced, not lost: this device
        // held more complete rosters than the window had room to take. Only
        // rosters supersede one another, so an end is never counted as depth.
        let superseded = roster && matches!(old, Some(Delivered::Roster(_)));
        drop(old);
        if superseded {
            self.superseded.fetch_add(1, Ordering::Relaxed);
        }
        match self.signal.try_send(()) {
            Ok(()) | Err(mpsc::TrySendError::Full(())) => Ok(()),
            Err(mpsc::TrySendError::Disconnected(())) => Err(Error::Closed),
        }
    }
}

impl<T, E> Feed<T, E> {
    /// Tell the publishing half whether a window currently shows this device.
    /// A hidden device still applies events at once; it reconciles silently
    /// less often.
    pub fn show(&self, shown: bool) {
        self.shown.store(shown, Ordering::Relaxed);
    }

    /// Wait for this connection's first delivery, so a verified device reports
    /// a settled scan before the window is told it is live. `None` is a handoff
    /// that ended without delivering: the attempt did not verify anything.
    pub fn first(&self) -> Option<Delivered<T, E>> {
        self.signal.recv_timeout(FIRST_ROSTER_WAIT).ok()?;
        self.latest.lock().ok()?.take()
    }

    /// The newest delivery the window has not taken yet.
    pub fn latest(&self) -> Option<Delivered<T, E>> {
        match self.latest.try_lock() {
            Ok(mut slot) => slot.take(),
            Err(TryLockError::WouldBlock | TryLockError::Poisoned(_)) => None,
        }
    }

    /// Whether the connection that fills this handoff is over: a publisher
    /// that reported its own failure and then dropped is over too, so a window
    /// that has taken everything published so far asks this next. A queued
    /// wake is drained first, because only an empty and disconnected channel is
    /// the end of the connection.
    pub fn closed(&self) -> bool {
        loop {
            match self.signal.try_recv() {
                Ok(()) => continue,
                Err(TryRecvError::Empty) => return false,
                Err(TryRecvError::Disconnected) => return true,
            }
        }
    }

    /// How many complete rosters the publisher replaced since the last take,
    /// which is the depth this device was behind by, and resets it.
    pub fn superseded(&self) -> usize {
        self.superseded.swap(0, Ordering::Relaxed)
    }

    /// Whether this handoff belongs to a connection the device has left.
    /// `current` is the epoch the device holds now, or none when it holds no
    /// connection: either way a delivery taken from a stale handoff is dropped,
    /// and the epoch it came from is over.
    pub fn stale(&self, current: Option<&Epoch>) -> bool {
        current.is_none_or(|current| !current.carries(&self.epoch))
    }
}

#[cfg(test)]
mod tests;
