// ABOUTME: Hand off the latest complete Rex roster even when the Mac pauses UI ticks.
// ABOUTME: Preserve every wire event in the observer and deliver terminal failures to the window.
use super::*;
use std::sync::{
    Arc, Mutex, TryLockError,
    atomic::{AtomicUsize, Ordering},
};

type Latest = Arc<Mutex<Option<Result<Observation>>>>;
/// Complete rosters the publisher replaced before the window took one.
type Superseded = Arc<AtomicUsize>;

pub(in crate::rex) struct Publisher {
    latest: Latest,
    signal: SyncSender<()>,
    superseded: Superseded,
}

pub(in crate::rex) struct Feed {
    latest: Latest,
    signal: mpsc::Receiver<()>,
    superseded: Superseded,
}

pub(in crate::rex) fn feed() -> (Publisher, Feed) {
    let latest = Latest::default();
    let superseded = Superseded::default();
    let (send, receive) = mpsc::sync_channel(crate::rex::budget::QUEUED_ROSTERS);
    (
        Publisher {
            latest: latest.clone(),
            signal: send,
            superseded: superseded.clone(),
        },
        Feed {
            latest,
            signal: receive,
            superseded,
        },
    )
}

impl Publisher {
    pub(in crate::rex) fn publish(&self, result: Result<Observation>) -> Result<()> {
        // Only complete projections supersede one another. Errors end the publisher.
        let old = self
            .latest
            .lock()
            .map_err(|_| Error::Disconnected)?
            .replace(result);
        // A roster the window never took is coalesced, not lost: this device
        // held more complete rosters than the window had room to take.
        if matches!(old, Some(Ok(_))) {
            self.superseded.fetch_add(1, Ordering::Relaxed);
        }
        drop(old);
        match self.signal.try_send(()) {
            Ok(()) | Err(mpsc::TrySendError::Full(())) => Ok(()),
            Err(mpsc::TrySendError::Disconnected(())) => Err(Error::Disconnected),
        }
    }
}

impl Feed {
    pub(super) fn initial(&self) -> Result<Observation> {
        self.signal
            .recv_timeout(Duration::from_secs(30))
            .map_err(|_| Error::Disconnected)?;
        self.latest
            .lock()
            .map_err(|_| Error::Disconnected)?
            .take()
            .ok_or(Error::Disconnected)?
    }

    pub(in crate::rex) fn latest(&self) -> Option<Result<Observation>> {
        let mut slot = match self.latest.try_lock() {
            Ok(slot) => slot,
            Err(TryLockError::WouldBlock) => return None,
            Err(TryLockError::Poisoned(_)) => return Some(Err(Error::Disconnected)),
        };
        let disconnected = matches!(self.signal.try_recv(), Err(TryRecvError::Disconnected));
        slot.take()
            .or_else(|| disconnected.then_some(Err(Error::Disconnected)))
    }

    /// How many complete rosters the publisher replaced since the last take,
    /// which is the depth this device was behind by, and resets it. Coalescing
    /// is the window taking the newest roster rather than a growing backlog.
    pub(in crate::rex) fn superseded(&self) -> usize {
        self.superseded.swap(0, Ordering::Relaxed)
    }
}
