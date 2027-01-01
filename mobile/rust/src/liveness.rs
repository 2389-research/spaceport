// ABOUTME: Keeps a retained phone link honest at a foreground pace.
// ABOUTME: A probe that misses its deadline ends the link so the app reconnects.

use crate::reconnect::{self, CauseNote, LinkId, ReconnectCause};
use spaceport_client::SleepClock;
use std::{
    future::Future,
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant, SystemTime},
};
use tokio::{sync::Notify, time::timeout};

/// While the app can show the screen, prove the link on a short cadence.
pub(crate) const FOREGROUND_INTERVAL: Duration = Duration::from_secs(5);

/// An unattended app keeps SSH's quiet cadence, which is also russh's own timer.
pub(crate) const BACKGROUND_INTERVAL: Duration = Duration::from_secs(30);

/// One probe gets the same budget as every other Herdr barrier.
pub(crate) const PROBE_BUDGET: Duration = spaceport_activation::TIMEOUT;

/// A resume barrier on a link something already made suspect gets a shorter
/// budget than a routine one: it is the cheap answer, and a fresh handshake is
/// the one that follows when it runs out.
pub(crate) const SHORT_RESUME: Duration = Duration::from_millis(1_500);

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NotedCause {
    Global(CauseNote),
    #[cfg(test)]
    Local(CauseNote),
}

/// Shared with the app; the bridge worker watches this for proof.
pub(crate) struct Link {
    /// Distinguishes concurrent retained links in the reconnect timeline.
    id: LinkId,
    /// A phone opens a session from its foreground, and only there can it show a screen.
    foreground: AtomicBool,
    /// Whether this session is parked off-screen (e.g. on Home), keeping the
    /// quiet keepalive pace without marking the link suspect on return.
    parked: AtomicBool,
    /// Set once transport loss or a resume timeout retires this link, so its
    /// standing cause survives drop for the replacement attempt on this endpoint.
    lost: AtomicBool,
    changed: Notify,
    /// Why this link is suspect, until a probe of it answers. The note is the
    /// link's own, so a probe retires only the cause it was proving.
    noted: Mutex<Option<NotedCause>>,
    /// The two clocks as they read at the last presence change, which tell a
    /// return from a return after the phone slept.
    sleep: Mutex<SleepClock>,
}

impl Default for Link {
    fn default() -> Self {
        Self {
            id: LinkId::next(),
            foreground: AtomicBool::new(true),
            parked: AtomicBool::new(false),
            lost: AtomicBool::new(false),
            changed: Notify::new(),
            noted: Mutex::new(None),
            sleep: Mutex::new(SleepClock::now()),
        }
    }
}

impl Drop for Link {
    fn drop(&mut self) {
        if !self.lost.load(Ordering::Acquire) {
            if let Some(NotedCause::Global(note)) = lock(&self.noted).take() {
                reconnect::withdraw_cause(note);
            }
            reconnect::withdraw_link(self.id);
        }
    }
}

impl Link {
    pub(crate) fn id(&self) -> LinkId {
        self.id
    }

    pub(crate) fn presence(&self) -> AppPresence {
        if self.foreground.load(Ordering::Acquire) {
            AppPresence::Foreground
        } else {
            AppPresence::Background
        }
    }

    /// Keepalive cadence for this link: quiet whenever parked off-screen or in
    /// the OS background, fast only while actively showing a foreground screen.
    pub(crate) fn keepalive_interval(&self) -> Duration {
        if self.parked.load(Ordering::Acquire) {
            BACKGROUND_INTERVAL
        } else {
            self.presence().keepalive_interval()
        }
    }

    /// Records whether this session is parked off-screen (such as on Home).
    /// Leaving parked state while still in the foreground switches back to the
    /// foreground keepalive cadence without marking the link suspect.
    pub(crate) fn set_parked(&self, parked: bool) {
        let was = self.parked.swap(parked, Ordering::AcqRel);
        if !parked && was && self.foreground.load(Ordering::Acquire) {
            self.changed.notify_one();
        }
    }

    /// Records that this link ended from transport loss or a resume timeout, so
    /// its standing cause stays available for the replacement attempt on this endpoint.
    pub(crate) fn mark_lost(&self) {
        self.lost.store(true, Ordering::Release);
    }

    pub(crate) fn is_lost(&self) -> bool {
        self.lost.load(Ordering::Acquire)
    }

    /// Ends a link cleanly without expecting a replacement, retiring any
    /// standing cause and endpoint binding immediately.
    pub(crate) fn close(&self) {
        self.settled();
        reconnect::withdraw_link(self.id);
    }

    /// Records whether the app can show the screen, reading both clocks on
    /// every change. Replies why the link is suspect, when this change made it
    /// so: a sleep the clocks saw, whichever change noticed it, or else a
    /// return to the foreground, which also asks for proof at once.
    pub(crate) fn set_presence(&self, foreground: bool) -> Option<ReconnectCause> {
        self.presence_at(foreground, Instant::now(), SystemTime::now())
    }

    /// The same change with both clocks supplied, so a test can sleep it.
    pub(crate) fn presence_at(
        &self,
        foreground: bool,
        instant: Instant,
        wall: SystemTime,
    ) -> Option<ReconnectCause> {
        // Every change reads the clocks, so a sleep is measured from the last
        // time the app said where it was.
        let slept = lock(&self.sleep).woke(instant, wall);
        let was = self.foreground.swap(foreground, Ordering::AcqRel);
        let returned = foreground && !was;
        if returned {
            self.changed.notify_one();
        }
        if slept {
            return Some(ReconnectCause::Slept);
        }
        returned.then_some(ReconnectCause::AppResume)
    }

    /// How long a resume barrier asked for now may wait. A link something has
    /// already made suspect is the one the app is racing a fresh handshake
    /// against, so it gets [`SHORT_RESUME`]; a routine resume gets the budget
    /// every other Herdr barrier has.
    pub(crate) fn resume_budget(&self) -> Duration {
        if lock(&self.noted).is_some() {
            SHORT_RESUME
        } else {
            spaceport_activation::TIMEOUT
        }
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
            *noted = Some(NotedCause::Global(reconnect::note_cause_for(
                self.id, cause,
            )));
        }
    }

    /// The link answered, so the cause named for it is spent.
    pub(crate) fn settled(&self) {
        let mut noted = lock(&self.noted);
        if let Some(NotedCause::Global(note)) = *noted {
            *noted = None;
            reconnect::withdraw_cause(note);
        }
    }

    #[cfg(test)]
    pub(crate) fn suspect_on(
        &self,
        timeline: &mut reconnect::ReconnectTimeline,
        cause: ReconnectCause,
    ) {
        let mut noted = lock(&self.noted);
        if noted.is_none() {
            *noted = Some(NotedCause::Local(timeline.note_cause_for(self.id, cause)));
        }
    }

    #[cfg(test)]
    pub(crate) fn settled_on(&self, timeline: &mut reconnect::ReconnectTimeline) {
        let mut noted = lock(&self.noted);
        if let Some(NotedCause::Local(note)) = *noted {
            *noted = None;
            timeline.withdraw_cause(note);
        }
    }

    /// Resolves when the next probe is due, or at once after a foreground
    /// return or a path change. A notification that arrives with nobody
    /// waiting is kept, so an event cannot be lost before the next probe.
    pub(crate) async fn proof_due(&self) {
        let interval = self.keepalive_interval();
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
