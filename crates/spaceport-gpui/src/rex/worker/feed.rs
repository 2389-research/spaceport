// ABOUTME: Hand off the latest complete Rex roster even when the Mac pauses UI ticks.
// ABOUTME: Preserve every wire event in the observer and deliver terminal failures to the window.
use super::*;
use std::sync::{Arc, Mutex, TryLockError};

type Latest = Arc<Mutex<Option<Result<Observation>>>>;

pub(in crate::rex) struct Publisher {
    latest: Latest,
    signal: SyncSender<()>,
}

pub(in crate::rex) struct Feed {
    latest: Latest,
    signal: mpsc::Receiver<()>,
}

pub(in crate::rex) fn feed() -> (Publisher, Feed) {
    let latest = Latest::default();
    let (send, receive) = mpsc::sync_channel(1);
    (
        Publisher {
            latest: latest.clone(),
            signal: send,
        },
        Feed {
            latest,
            signal: receive,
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
}
