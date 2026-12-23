// ABOUTME: Wait out a lost Rex device's backoff on the window's executor, and open it again.
// ABOUTME: The window's adapter over the runtime's supervisor: the clock, the wake signals and the opener.
#[cfg(any(target_os = "macos", target_os = "linux"))]
use super::Monitor;
#[cfg(any(target_os = "macos", target_os = "linux"))]
use crate::menu::devices::RexDevices;
#[cfg(any(target_os = "macos", target_os = "linux"))]
use gpui::App;
#[cfg(any(target_os = "macos", target_os = "linux"))]
use spaceport_client::SleepClock;
#[cfg(any(target_os = "macos", target_os = "linux"))]
use spaceport_endpoint::NetworkChanges;
#[cfg(any(target_os = "macos", target_os = "linux"))]
use spaceport_rex_runtime::supervisor::{self, Reading, Step};
#[cfg(any(target_os = "macos", target_os = "linux"))]
use std::time::Instant;
#[cfg(any(target_os = "macos", target_os = "linux"))]
use std::time::SystemTime;

/// Arms the one supervisor task for `device`'s next attempt. Called when a
/// connection ends, whether it carried a roster or failed to open; a device
/// with a task already waiting keeps the one it has.
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) fn arm(device: Option<String>, cx: &mut App) {
    // Only a saved device that is not switched off has an address to open
    // again without its user.
    let saved = device.as_deref().is_some_and(|target| {
        RexDevices::saved(cx)
            .iter()
            .any(|host| host.target == target && host.enabled)
    });
    if !saved {
        return;
    }
    let Some(monitor) = Monitor::find_mut(device.as_deref(), cx) else {
        return;
    };
    if !supervisor::arm(monitor.session.schedule_mut()) {
        return;
    }
    let timer = cx.background_executor().clone();
    let watched = device.clone();
    let task = cx.spawn(async move |cx| {
        let mut clock = SleepClock::now();
        let mut network = spaceport_endpoint::network_changes();
        loop {
            timer.timer(supervisor::TICK).await;
            if !cx.update(|cx| step(watched.as_deref(), &mut clock, &mut network, cx)) {
                break;
            }
        }
        cx.update(|cx| {
            if let Some(monitor) = Monitor::find_mut(watched.as_deref(), cx) {
                monitor.session.schedule_mut().disarm();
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
    // The runtime's supervisor decides whether to keep waiting or to open the
    // device: this loop only supplies the clock reading and the opener. Nothing
    // waiting means the attempt this task was armed for began or a verified
    // roster ended the epoch; a newer loss sets its own wait, which this task
    // goes on to keep rather than leaving the device untried.
    let reading = Reading {
        at: now,
        slept,
        moved,
    };
    match supervisor::step(monitor.session.schedule_mut(), reading) {
        Step::Wait => true,
        Step::Stop => false,
        Step::Open => reconnect(device, cx),
    }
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
    // A device the panel switched off is never opened without its user, and
    // one no longer saved has nothing to open.
    if !RexDevices::saved(cx)
        .iter()
        .any(|host| host.target == target && host.enabled)
    {
        return false;
    }
    let windows: Vec<_> = cx
        .windows()
        .into_iter()
        .filter_map(|handle| handle.downcast::<crate::SpaceportWindow>())
        .collect();
    if windows.is_empty() {
        return false;
    }
    // The window holding this device's surface takes the retry; while no
    // window holds it, the first window may claim it. A busy picker or another
    // device opening defers this attempt: no window took it, so the supervisor
    // keeps its place.
    let opened = windows.iter().any(|handle| {
        handle
            .update(cx, |view, window, cx| view.recover_rex(target, window, cx))
            .unwrap_or(false)
    });
    !opened
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
impl Monitor {
    /// A failed SSH login can close the pipe without telling us why.
    /// Keep the actual diagnosis, but require a person to retry it.
    pub(crate) fn require_review(&mut self) {
        self.resume_input = false;
        let failure = self.session.failure();
        self.session.schedule_mut().require_review(failure);
    }

    /// Whether `fresh` still reports the instance, tab and pane this device
    /// verified with `identity`, which is what lets a reopened device keep the
    /// terminal and keyboard the last one had.
    pub(super) fn same_pane(
        &self,
        fresh: &super::Observation,
        identity: &spaceport_rex_client::control::Pin,
    ) -> bool {
        let Some(drawn) = self.shown() else {
            return false;
        };
        let (tab, key) = (drawn.tab, drawn.key);
        self.session.pin() == Some(identity)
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

/// The wait before `attempt`'s next try of a channel that repeats its own
/// request, scattered by `jitter` so two devices that lost one network do not
/// repeat together. The curve is the runtime's, so no window invents one.
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(super) use spaceport_rex_runtime::recovery::delay;

#[cfg(all(test, any(target_os = "macos", target_os = "linux")))]
mod tests;
