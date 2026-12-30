// ABOUTME: Open the Rex devices a launch opted into, one at a time, at startup.
// ABOUTME: Use the verified connect path, and never take the surface or the keys from a user.
use super::{Devices, Keys, Monitor};
use crate::SpaceportWindow;
use gpui::{prelude::*, *};

impl Devices {
    /// Fills the launch's queue from the saved catalog: every device the user
    /// opted into, in the order the catalog holds them. A disabled device is
    /// opted in only in name: nothing a launch does opens it. Called once, as
    /// the catalog loads, so a device the user forgets during the launch is
    /// not queued again.
    pub(crate) fn queue_startup(&mut self) {
        self.startup = self
            .hosts
            .iter()
            .filter(|host| host.automatic_active())
            .map(|host| host.target.clone())
            .collect();
    }

    /// Offers the launch's queue the next device. The launch never claims a
    /// surface, so any open window may ask for the next device; a launch whose
    /// user is already connecting asked for that connection first, so either
    /// leaves the queue for the next event rather than racing it. Nothing is
    /// dropped: a device the launch cannot open now stays queued.
    pub(crate) fn start_next(cx: &mut App) {
        let queued = cx
            .try_global::<Self>()
            .is_some_and(|devices| !devices.startup.is_empty());
        if !queued || !crate::rex_feature::enabled(cx) {
            return;
        }
        // A window holding a device form open leaves the launch's queue for
        // the next window that can ask, so one form never stalls the launch.
        let windows: Vec<_> = cx
            .windows()
            .into_iter()
            .filter_map(|handle| handle.downcast::<SpaceportWindow>())
            .collect();
        for window in windows {
            let asked = window
                .update(cx, |view, window, cx| view.open_next_rex(window, cx))
                .unwrap_or(false);
            if asked {
                return;
            }
        }
    }
}

impl SpaceportWindow {
    /// Opens the next device the launch opted into, through the same verified
    /// connect a person's request uses. A device already on screen is passed
    /// over, and one that cannot be asked for now keeps its place for when
    /// the request ahead of it ends.
    pub(crate) fn open_next_rex(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        // A setting turned off, a window that has no device catalog and a
        // device form the user is filling in all leave the queue alone:
        // none of them is an answer about a device.
        if !self.rex_enabled
            || self.device_setup_unavailable().is_some()
            || self.menu.device_setup.is_some()
            || cx
                .try_global::<Devices>()
                .is_none_or(|devices| devices.pending.is_some())
        {
            return false;
        }
        loop {
            let Some(target) = cx.global_mut::<Devices>().startup.pop_front() else {
                return false;
            };
            // The user opened this device while the queue waited, so there is
            // nothing left of its launch to restore.
            if Monitor::find(Some(&target), cx).is_some() {
                continue;
            }
            let Some(host) = cx
                .try_global::<Devices>()
                .and_then(|devices| devices.hosts.iter().find(|host| host.target == target))
                .cloned()
            else {
                continue;
            };
            // A record the catalog changed after the queue was filled is not
            // something a launch opens: a readdress turned its automatic
            // connection off and left a question only the person can answer,
            // and a device they switched off, or switched off automatic for,
            // is not opted in either. Skipping it is not a refusal, so it does
            // not keep its place and hold the devices behind it.
            if host.unconfirmed
                || !host.automatic_active()
                || cx
                    .try_global::<Devices>()
                    .is_some_and(|devices| devices.is_detached(&host.target))
            {
                continue;
            }
            let address = host.target.clone();
            let label = host.label.clone();
            if !self.join_rex(address, label, Some(host), Keys::Startup, window, cx) {
                // The request ahead of it is not this device's to cancel.
                cx.global_mut::<Devices>().startup.push_front(target);
                return false;
            }
            return true;
        }
    }

    /// The attempt that just ended hands the queue the next device: each one
    /// opens on its own, so a device that failed never keeps another waiting.
    pub(crate) fn continue_rex_startup(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.open_next_rex(window, cx) {
            cx.notify();
        }
    }
}
