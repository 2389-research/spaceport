// ABOUTME: Decide when a lost Rex device is tried again, and when only a person can settle it.
// ABOUTME: Cap and scatter the wait, force one recheck on waking, and never repeat an operation.
#[cfg(any(target_os = "macos", target_os = "linux"))]
use super::Monitor;
#[cfg(any(target_os = "macos", target_os = "linux"))]
use crate::menu::devices::RexDevices;
#[cfg(any(target_os = "macos", target_os = "linux"))]
use gpui::App;
#[cfg(any(target_os = "macos", target_os = "linux"))]
use spaceport_client::SleepClock;
use spaceport_control_protocol::protocol::rex::Failure;
#[cfg(any(target_os = "macos", target_os = "linux"))]
use spaceport_endpoint::NetworkChanges;
#[cfg(any(target_os = "macos", target_os = "linux"))]
use std::time::SystemTime;
use std::time::{Duration, Instant};

/// The longest gap between two attempts at one device. Waiting longer than this
/// would leave a device that came back unattended for minutes.
const MAX_RETRY_DELAY: Duration = Duration::from_secs(30);
/// How long the first retry waits, doubled for each attempt since a roster
/// last verified. An attempt costs a connection and its verification, so the
/// gap starts under a second and stays under the cap.
const BASE_RETRY_DELAY: Duration = Duration::from_millis(500);

/// Whether opening the same device again can work without a person.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Disposition {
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
fn disposition(failure: Failure) -> Disposition {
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
fn scattered(device: &str, base: Duration) -> Duration {
    spaceport_endpoint::period(device, base).min(MAX_RETRY_DELAY)
}

/// One device's place in the retry curve, and the one attempt it may still be
/// waiting on. A monitor holds its own, so an attempt that lands belongs to
/// the device it was for and no other can be held up by it.
#[derive(Debug, Default)]
pub(crate) struct Schedule {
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
    pub(crate) fn began(&mut self) {
        self.attempts = self.attempts.saturating_add(1);
        self.retry_at = None;
        self.review = None;
    }

    /// A verified roster arrived: a later loss starts the curve over, and the
    /// attempt this one was waiting on is not repeated.
    pub(crate) fn verified(&mut self) {
        self.attempts = 0;
        self.retry_at = None;
        self.review = None;
    }

    /// A channel ended: whether the app tries the device again by itself, and
    /// when it does.
    pub(crate) fn failed(&mut self, failure: Failure, device: &str, at: Instant) -> Disposition {
        let disposition = disposition(failure);
        if disposition.retries() {
            self.retry_at = Some(at + scattered(device, base_retry_delay(self.attempts)));
        } else {
            self.retry_at = None;
            self.review = Some(failure);
        }
        disposition
    }

    /// The machine slept, or its network came back: a wait earned while
    /// nothing could have answered is spent now, once. The curve keeps its
    /// place, so a device that is still gone backs off again rather than
    /// retrying on every wake.
    pub(crate) fn recheck(&mut self, at: Instant) {
        if self.retry_at.is_some() {
            self.retry_at = Some(at);
        }
    }

    /// Whether the next attempt is due at `at`.
    pub(crate) fn due(&self, at: Instant) -> bool {
        self.retry_at.is_some_and(|retry_at| retry_at <= at)
    }

    /// Whether an attempt is waiting on this device at all.
    pub(crate) fn waiting(&self) -> bool {
        self.retry_at.is_some()
    }

    /// The diagnosis that stopped retries, if one did.
    pub(crate) fn review(&self) -> Option<Failure> {
        self.review
    }

    /// Claims a supervisor task for this schedule, which only one may have.
    fn take_arm(&mut self) -> bool {
        if self.armed {
            return false;
        }
        self.armed = true;
        true
    }

    pub(super) fn disarm(&mut self) {
        self.armed = false;
    }
}

/// How often a waiting retry reads the clocks and the schedule.
#[cfg(any(target_os = "macos", target_os = "linux"))]
const TICK: Duration = Duration::from_millis(250);

/// Arms the one supervisor task for `device`'s next attempt. Called when a
/// connection ends, whether it carried a roster or failed to open; a device
/// with a task already waiting keeps the one it has.
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) fn arm(device: Option<String>, cx: &mut App) {
    // Only a saved device has an address to open again without its user.
    let saved = device.as_deref().is_some_and(|target| {
        RexDevices::saved(cx)
            .iter()
            .any(|host| host.target == target)
    });
    if !saved {
        return;
    }
    let Some(monitor) = Monitor::find_mut(device.as_deref(), cx) else {
        return;
    };
    if monitor.retry.review().is_some() || !monitor.retry.waiting() || !monitor.retry.take_arm() {
        return;
    }
    let timer = cx.background_executor().clone();
    let watched = device.clone();
    let task = cx.spawn(async move |cx| {
        let mut clock = SleepClock::now();
        let mut network = spaceport_endpoint::network_changes();
        loop {
            timer.timer(TICK).await;
            if !cx.update(|cx| step(watched.as_deref(), &mut clock, &mut network, cx)) {
                break;
            }
        }
        cx.update(|cx| {
            if let Some(monitor) = Monitor::find_mut(watched.as_deref(), cx) {
                monitor.retry.disarm();
            }
        });
    });
    if let Some(monitor) = Monitor::find_mut(device.as_deref(), cx) {
        monitor.tasks.push(task);
    }
}

/// One reading of a waiting schedule: whether its task keeps waiting. A device
/// the user disconnected, a window that closed or a quit drops the monitor, and
/// the retry with it.
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn step(
    device: Option<&str>,
    clock: &mut SleepClock,
    network: &mut NetworkChanges,
    cx: &mut App,
) -> bool {
    // A setting turned off for the next launch ends the retries of this one.
    if !crate::rex_feature::enabled(cx) {
        return false;
    }
    let now = Instant::now();
    let slept = clock.woke(now, SystemTime::now());
    let changes = spaceport_endpoint::network_changes();
    let moved = changes != *network;
    *network = changes;
    let Some(monitor) = Monitor::find_mut(device, cx) else {
        return false;
    };
    // Nothing is waiting: the attempt this task was armed for began, or a
    // verified roster ended the epoch. A newer loss sets its own wait, which
    // this task goes on to keep rather than leaving the device untried.
    if !monitor.retry.waiting() {
        return false;
    }
    if slept || moved {
        monitor.retry.recheck(now);
    }
    if !monitor.retry.due(now) {
        return true;
    }
    reconnect(device, cx)
}

/// Opens one device without a gesture behind it. The attempt is refused by the
/// same rules a person's reconnect follows, so the two can never run at once,
/// and a window that closed is a quit in progress rather than somewhere to
/// retry.
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn reconnect(device: Option<&str>, cx: &mut App) -> bool {
    let Some(target) = device else {
        return false;
    };
    if !RexDevices::saved(cx)
        .iter()
        .any(|host| host.target == target)
    {
        return false;
    }
    cx.windows()
        .into_iter()
        .find_map(|handle| handle.downcast::<crate::SpaceportWindow>())
        .is_some_and(|handle| {
            // A busy picker or another device opening defers this attempt.
            // A successful start hands responsibility to the opening task.
            handle
                .update(cx, |view, window, cx| !view.recover_rex(target, window, cx))
                .unwrap_or(false)
        })
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
impl Monitor {
    /// A failed SSH login can close the pipe without telling us why.
    /// Keep the actual diagnosis, but require a person to retry it.
    pub(crate) fn require_review(&mut self) {
        self.resume_input = false;
        self.retry.retry_at = None;
        self.retry.review = self.failure;
    }

    pub(super) fn same_pane(
        &self,
        fresh: &super::Observation,
        identity: &spaceport_rex_client::control::Pin,
    ) -> bool {
        let Some(tab) = self.space().and_then(|space| space.tab()) else {
            return false;
        };
        let key = tab.key();
        self.pin.as_deref() == Some(identity)
            && tab.id.is_some()
            && fresh.spaces.iter().any(|space| {
                space.id == key.0
                    && space.tabs.iter().any(|next| {
                        next.id == tab.id
                            && next
                                .panes
                                .iter()
                                .any(|pane| pane.supported && &pane.key == key)
                    })
            })
    }
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(super) fn lost(target: Option<&str>, error: spaceport_rex_client::Error, cx: &mut App) {
    let Some(old) = Monitor::find(target, cx) else {
        return;
    };
    let eligible = error.retryable_transport() && old.can_resume_input(cx);
    let owner = old.input.focus(cx);
    let scroll = old.recovery_scroll(cx);
    // Only the window that held the active terminal may resume its keyboard.
    let resume = owner.is_some_and(|owner| {
        cx.windows()
            .into_iter()
            .filter_map(|w| w.downcast::<crate::SpaceportWindow>())
            .any(|handle| {
                handle
                    .update(cx, |view, window, cx| {
                        if view.menu.page.is_some() || !owner.is_focused(window) {
                            return false;
                        }
                        window.focus(&view.focus, cx);
                        true
                    })
                    .unwrap_or(false)
            })
    });
    if let Some(monitor) = Monitor::find_mut(target, cx) {
        monitor.restore_scroll = scroll;
        monitor.resume_input = eligible && resume;
        monitor.fail(super::doctor::failure(&error));
    }
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(super) fn delay(attempt: u64, jitter: u64) -> Duration {
    let base = base_retry_delay(attempt.min(8) as u32);
    let quarter = base / 4;
    (base - quarter + Duration::from_millis(jitter % (base.as_millis() as u64 / 2)))
        .min(MAX_RETRY_DELAY)
}

#[cfg(test)]
pub(crate) mod tests;
