// ABOUTME: Open a saved Rex device again and preserve the user's focus.
// ABOUTME: Keep the keys where the user put them and never replay an operation after a loss.
use super::{Devices, Monitor, Refusal};
use crate::{SpaceportWindow, i18n::fl, rex::restore::Resume, window::Flash};
use gpui::{prelude::*, *};

/// What a verified reconnect lands on: the pane the window showed before it,
/// the pane the request started from, the layout the last quit saved, and who
/// asked for the connection.
pub(crate) struct Landing {
    /// Who asked for this connection, which decides what the keys do when it
    /// lands.
    pub(crate) keys: Keys,
    /// The address the connected record moved to, when it was readdressed.
    /// A manual Connect while the device is not in front has no old monitor, so
    /// the saved layout that followed the device still lands here (on every
    /// such Connect, not only the first).
    pub(crate) moved_to: Option<String>,
    pub(crate) resumed: Resume,
    pub(crate) restore: Option<super::Key>,
    pub(crate) shown: Option<super::Key>,
    /// The device this connect verified. The landing claims and selects on
    /// this device's monitor, never on whichever device a second window put
    /// in front while the connect ran.
    pub(crate) target: String,
}

/// Who asked for a connection, and so who it may take the keyboard from.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Keys {
    /// A person asked, from a pane or from the picker: the pane the request
    /// started from takes the keys back once it is verified again.
    Person,
    /// Automatic recovery leaves the keyboard alone unless the same verified
    /// pane still holds it.
    Nobody,
    /// The launch opened a device the user opted into. The pane the last quit
    /// saved becomes the device's selection, and neither the surface nor the
    /// keys move.
    Startup,
}

impl SpaceportWindow {
    pub(crate) fn reconnect_rex(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(target) = Monitor::try_current(cx)
            .and_then(Monitor::stale_device)
            .map(str::to_owned)
        else {
            return;
        };
        self.rex_saved(&target, Keys::Person, window, cx);
    }

    /// Opens a device the app lost, without a gesture behind it. The device
    /// must still be saved, and the attempt is refused by the same rules a
    /// person's reconnect follows, so the two can never run at once. The
    /// retry lands in a window holding the device's surface, or in any window
    /// while none draws it; it never claims a surface in another window.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) fn recover_rex(
        &mut self,
        target: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        // A device the person ended stays closed: automation never undoes a
        // manual disconnect, whatever the loss that came after it.
        let detached = cx
            .try_global::<Devices>()
            .is_some_and(|devices| devices.is_detached(target));
        let busy = detached
            || cx
                .try_global::<Devices>()
                .is_none_or(|devices| devices.pending.is_some());
        let held_elsewhere = Monitor::find(Some(target), cx)
            .is_some_and(|monitor| monitor.drawn_by_any() && !monitor.holds(self.window_id));
        if !self.rex_enabled || self.device_setup_unavailable().is_some() || busy || held_elsewhere
        {
            return false;
        }
        self.rex_saved(target, Keys::Nobody, window, cx)
    }

    /// Opens one saved device again, from the record the catalog holds.
    fn rex_saved(
        &mut self,
        target: &str,
        keys: Keys,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(saved) = cx
            .try_global::<Devices>()
            .and_then(|devices| devices.hosts.iter().find(|h| h.target == target))
            .cloned()
        else {
            return false;
        };
        self.join_rex(
            saved.target.clone(),
            saved.label.clone(),
            Some(saved),
            keys,
            window,
            cx,
        )
    }

    /// Ends a verified reconnect: the picker that asked for it closes before
    /// the pane it came from claims the keys, so the dismissal's focus return
    /// cannot land on top of the restored terminal. A page the user opened
    /// while the request was pending keeps the keys it was given, and the
    /// pane only comes back on screen. An attempt the app made by itself lands
    /// the same quiet way, and never closes a page it did not open.
    pub(crate) fn finish_rex_reconnect(
        &mut self,
        landing: Landing,
        add: bool,
        visible: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Landing {
            keys,
            moved_to,
            resumed,
            restore,
            shown,
            target,
        } = landing;
        let person = keys == Keys::Person;
        if person && cx.try_global::<Devices>().is_some() {
            // A person's own Connect is the one answer that lets automation
            // return to this device again.
            cx.global_mut::<Devices>().clear_detached(&target);
        }
        if add {
            // A device this add saved finishes the proposal that asked for it,
            // recorded before dismissing the dialog reads as a cancellation.
            cx.global_mut::<Devices>()
                .settle_saved(self.window_id, &target);
        }
        if person && (add || self.menu.page == Some(super::super::Page::Devices)) {
            self.dismiss_menu(window, cx);
        }
        // A manual Connect to a readdressed device that is not in front (the
        // first Connect at the new address, or any later one while the device
        // sits behind) has no old monitor: bring it in front and land the saved
        // layout that moved with the device on screen, read-only, without
        // taking the keys from what the user is on.
        if !visible
            && person
            && !add
            && let Some(moved) = moved_to.as_deref()
        {
            if matches!(&resumed, Resume::Open { .. }) {
                Monitor::foreground(Some(moved), cx);
            }
            self.resume_rex_layout(Some(&target), resumed, cx);
            return;
        }
        if !visible {
            return;
        }
        if person && self.menu.page.is_none() {
            // Only the pane the request started from takes the keys back.
            self.restore_rex_pane(Some(&target), shown.as_ref(), restore == shown, window, cx);
            // A launch that had no pane of its own opens the one the last quit
            // saved, and says so when that pane cannot come back.
            if shown.is_none() && !add {
                self.resume_rex_layout(Some(&target), resumed, cx);
            }
        } else {
            self.show_rex_pane(Some(&target), shown.as_ref(), cx);
        }
    }

    /// Lands a device the launch connected by itself. The pane the last quit
    /// saved becomes that device's own selection, and neither the surface nor
    /// the keys move: the user opens the device the way they open any other.
    /// A pane the device no longer has is named as gone, and one whose ID now
    /// belongs to another terminal is not opened in its place.
    pub(crate) fn resume_rex_startup(
        &mut self,
        target: &str,
        resumed: Resume,
        cx: &mut Context<Self>,
    ) {
        match resumed {
            Resume::Open { key, scroll } => {
                let Some(monitor) = Monitor::find_mut(Some(target), cx) else {
                    return;
                };
                if scroll > 0 {
                    monitor.hold_restore_scroll(&key, scroll);
                }
                monitor.preselect(&key);
            }
            Resume::None => {}
            Resume::Missing => self.show_flash(Flash::hint(fl!("sidebar-rex-restore-missing")), cx),
            Resume::Replaced => {
                self.show_flash(Flash::warning(fl!("sidebar-rex-restore-replaced")), cx)
            }
        }
    }

    /// Says why one device did not open. The picker keeps the words for its
    /// own row; a device the launch opened by itself is also named in a
    /// notice, because nothing has the picker open at startup.
    pub(super) fn refuse_rex(
        &mut self,
        destination: &str,
        label: &str,
        keys: Keys,
        refusal: Refusal,
        cx: &mut Context<Self>,
    ) {
        if let Some(monitor) = Monitor::find_mut(Some(destination), cx) {
            monitor.reconnect_error = Some(refusal.message.clone());
            monitor.fail(refusal.failure);
            if refusal.review {
                monitor.require_review();
            }
        }
        cx.global_mut::<Devices>().error = Some(refusal.message);
        if keys == Keys::Startup {
            self.show_flash(
                Flash::warning(fl!("add-device-rex-startup-failed", device = label)),
                cx,
            );
        }
        // A loss the app may settle by itself keeps the device on its own
        // retry curve.
        crate::rex::recovery::arm(Some(destination.to_owned()), cx);
    }

    /// Puts the pane the last quit saved back on screen, read-only: a restore
    /// never attaches an input stream or replays a key, so typing starts when
    /// the user opens the pane. A pane the device no longer has is named as
    /// gone, and one whose ID now belongs to another terminal is not opened in
    /// its place.
    fn resume_rex_layout(&mut self, target: Option<&str>, resumed: Resume, cx: &mut Context<Self>) {
        match resumed {
            Resume::Open { key, scroll } => {
                if scroll > 0
                    && let Some(monitor) = Monitor::find_mut(target, cx)
                {
                    monitor.hold_restore_scroll(&key, scroll);
                }
                self.show_rex_pane(target, Some(&key), cx);
            }
            Resume::None => {}
            Resume::Missing => self.show_flash(Flash::hint(fl!("sidebar-rex-restore-missing")), cx),
            Resume::Replaced => {
                self.show_flash(Flash::warning(fl!("sidebar-rex-restore-replaced")), cx)
            }
        }
    }
}
