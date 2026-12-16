// ABOUTME: Keeps a retained phone link honest at a foreground pace.
// ABOUTME: A probe that misses its deadline ends the link so the app reconnects.

use crate::reconnect::{self, CauseNote, ReconnectCause};
use std::{
    future::Future,
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};
use tokio::{sync::Notify, time::timeout};

/// While the app can show the screen, prove the link on a short cadence.
pub(crate) const FOREGROUND_INTERVAL: Duration = Duration::from_secs(5);

/// An unattended app keeps SSH's quiet cadence, which is also russh's own timer.
pub(crate) const BACKGROUND_INTERVAL: Duration = Duration::from_secs(30);

/// One probe gets the same budget as every other Herdr barrier.
pub(crate) const PROBE_BUDGET: Duration = spaceport_activation::TIMEOUT;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AppPresence {
    Background,
    Foreground,
}

impl AppPresence {
    pub(crate) const fn keepalive_interval(self) -> Duration {
        match self {
            Self::Background => BACKGROUND_INTERVAL,
            Self::Foreground => FOREGROUND_INTERVAL,
        }
    }
}

/// What one probe learned about the path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Proof {
    /// The peer replied inside the budget.
    Answered,
    /// The probe could not be sent; the session is already gone.
    Refused,
    /// Nothing came back before the budget ran out.
    TimedOut,
    /// The caller stopped waiting, as a closing bridge does.
    Cancelled,
}

/// Shared with the app; the bridge worker watches this for proof.
pub(crate) struct Link {
    /// A phone opens a session from its foreground, and only there can it show a screen.
    foreground: AtomicBool,
    changed: Notify,
    /// Why this link is suspect, until a probe of it answers. The note is the
    /// link's own, so a probe retires only the cause it was proving.
    noted: Mutex<Option<CauseNote>>,
}

impl Default for Link {
    fn default() -> Self {
        Self {
            foreground: AtomicBool::new(true),
            changed: Notify::new(),
            noted: Mutex::new(None),
        }
    }
}

impl Link {
    pub(crate) fn presence(&self) -> AppPresence {
        if self.foreground.load(Ordering::Acquire) {
            AppPresence::Foreground
        } else {
            AppPresence::Background
        }
    }

    /// Returning to the foreground asks for proof at once, not after an interval.
    /// Replies whether this was such a return, which names the link's cause.
    pub(crate) fn set_presence(&self, foreground: bool) -> bool {
        let was = self.foreground.swap(foreground, Ordering::AcqRel);
        let returned = foreground && !was;
        if returned {
            self.changed.notify_one();
        }
        returned
    }

    /// A new network path makes the retained one suspect, so prove it now.
    pub(crate) fn path_changed(&self) {
        self.changed.notify_one();
    }

    /// Names why the attempt that replaces this link started. One cause stands
    /// per link: a probe cannot relabel the event that made the link suspect.
    pub(crate) fn suspect(&self, cause: ReconnectCause) {
        let mut noted = lock(&self.noted);
        if noted.is_none() {
            *noted = Some(reconnect::note_cause(cause));
        }
    }

    /// The link answered, so the cause named for it is spent.
    pub(crate) fn settled(&self) {
        if let Some(note) = lock(&self.noted).take() {
            reconnect::withdraw_cause(note);
        }
    }

    /// Resolves when the next probe is due, or at once after a foreground
    /// return or a path change. A notification that arrives with nobody
    /// waiting is kept, so an event cannot be lost before the next probe.
    pub(crate) async fn proof_due(&self) {
        let interval = self.presence().keepalive_interval();
        tokio::select! {
            biased;
            _ = self.changed.notified() => {}
            _ = tokio::time::sleep(interval) => {}
        }
    }
}

/// Bounds one probe by [`PROBE_BUDGET`]. The answer is injected so tests can
/// drive both the reply and the deadline without the wall clock.
pub(crate) async fn prove<A, C>(answer: A, cancelled: C) -> Proof
where
    A: Future<Output = bool>,
    C: Future<Output = ()>,
{
    tokio::select! {
        biased;
        _ = cancelled => Proof::Cancelled,
        answered = timeout(PROBE_BUDGET, answer) => match answered {
            Ok(true) => Proof::Answered,
            Ok(false) => Proof::Refused,
            Err(_) => Proof::TimedOut,
        },
    }
}

/// What the bridge hands the app to share.
pub(crate) type SharedLink = Arc<Link>;

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
