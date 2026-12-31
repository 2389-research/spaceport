// ABOUTME: Connect or detach one saved Rex device for a local caller.
// ABOUTME: Answer what the app requested and observed; never take the keys or change what is saved.
use super::*;
use std::sync::{Arc, Mutex};

/// Where a parked connect request reads what its attempt became.
pub(crate) type LinkSlot = Arc<Mutex<Option<LinkAnswer>>>;

/// What a connect attempt a local caller asked for became, written by the
/// connect's own settlement so the parked request answers with what happened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum LinkAnswer {
    /// The device verified and its roster was installed.
    Connected,
    /// The attempt ended without opening the device: its class and its words.
    Failed { failure: Failure, message: String },
}

impl Devices {
    /// Whether a person, or a caller asking to detach, ended this device's
    /// connection in this app run: automation leaves it closed.
    pub(crate) fn is_detached(&self, target: &str) -> bool {
        self.detached.contains(target)
    }

    /// Records that this device was detached: automation leaves it closed for
    /// the rest of this app run, while its saved record and automatic
    /// preference stay as they were.
    pub(crate) fn mark_detached(cx: &mut App, target: &str) {
        if cx.try_global::<Self>().is_none() {
            return;
        }
        cx.global_mut::<Self>().detached.insert(target.to_owned());
    }

    /// Clears the veto when a person opens the device again: the same verified
    /// device is once more one automation may return to.
    pub(super) fn clear_detached(&mut self, target: &str) {
        self.detached.remove(target);
    }

    /// Records the slot a parked connect request waits on before the connect
    /// starts. Only one connect runs at a time, so this replaces any slot a
    /// finished request left behind.
    pub(crate) fn begin_link(cx: &mut App, answer: LinkSlot) {
        if cx.try_global::<Self>().is_none() {
            return;
        }
        cx.global_mut::<Self>().link = Some(answer);
    }

    /// Whether a parked connect request is still waiting on this app.
    pub(crate) fn link_pending(cx: &App) -> bool {
        cx.try_global::<Self>()
            .is_some_and(|devices| devices.link.is_some())
    }

    /// Drops the slot a connect request waited on, so a late settlement writes
    /// into nothing and a later connect is not mistaken for that request's.
    pub(crate) fn end_link(cx: &mut App, answer: &LinkSlot) {
        let Some(devices) = cx.try_global::<Self>() else {
            return;
        };
        let stale = devices
            .link
            .as_ref()
            .is_some_and(|link| Arc::ptr_eq(link, answer));
        if stale {
            cx.global_mut::<Self>().link = None;
        }
    }

    /// Records what one connect attempt became in the slot a parked request
    /// reads, when one is waiting on this app, and drops the slot: a settled
    /// attempt has no wait left to share.
    pub(super) fn note_link(&mut self, settled: &Result<Ready, Refusal>) {
        let Some(link) = self.link.take() else {
            return;
        };
        let answer = match settled {
            Ok(_) => LinkAnswer::Connected,
            Err(refusal) => LinkAnswer::Failed {
                failure: refusal.failure,
                message: refusal.message.clone(),
            },
        };
        if let Ok(mut slot) = link.lock() {
            *slot = Some(answer);
        }
    }
}

/// Test seams: the connect attempt is dropped unrun in tests, so a test drives
/// the slot the parked request reads itself.
#[cfg(test)]
impl Devices {
    /// Stores the answer a connect attempt would have written.
    pub(crate) fn answer_link(cx: &mut App, answer: LinkAnswer) -> bool {
        let Some(link) = cx
            .try_global::<Self>()
            .and_then(|devices| devices.link.as_ref())
        else {
            return false;
        };
        match link.lock() {
            Ok(mut slot) => {
                *slot = Some(answer);
                true
            }
            Err(_) => false,
        }
    }

    /// Installs a fresh slot, without a connect behind it, for a test that
    /// drives the parked wait itself.
    pub(crate) fn open_link(cx: &mut App) -> LinkSlot {
        let slot: LinkSlot = Arc::new(Mutex::new(None));
        Self::begin_link(cx, slot.clone());
        slot
    }

    /// Whether this app run holds a veto for `target`.
    pub(crate) fn detached(cx: &App, target: &str) -> bool {
        cx.try_global::<Self>()
            .is_some_and(|devices| devices.is_detached(target))
    }
}

impl SpaceportWindow {
    /// Opens one saved device for a local caller: the same funnel a person's
    /// Connect uses, without a gesture behind it, so it never takes the keys.
    /// Returns whether the attempt started.
    pub(crate) fn link_rex_connect(
        &mut self,
        target: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        // A window with a page open is busy, and an attempt already in flight
        // is not this request's: refuse before the funnel can write its own
        // busy words into the panel for another attempt's device.
        let busy = cx
            .try_global::<Devices>()
            .is_none_or(|devices| devices.pending.is_some());
        if busy || self.menu.page.is_some() {
            return false;
        }
        let Some(host) = cx
            .try_global::<Devices>()
            .and_then(|devices| devices.hosts.iter().find(|h| h.target == target))
            .cloned()
        else {
            return false;
        };
        self.join_rex(
            host.target.clone(),
            host.label.clone(),
            Some(host),
            Keys::Nobody,
            window,
            cx,
        )
    }

    /// Ends one saved device's local connection for a local caller: the same
    /// disconnect a person's row runs, with the remote terminal and the saved
    /// record left alone.
    pub(crate) fn link_rex_detach(&mut self, target: &str, cx: &mut Context<Self>) {
        self.disconnect_rex(target, cx);
    }
}
