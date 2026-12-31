// ABOUTME: Settle a Rex connect's answer against the saved catalog and re-read presets.
//! What a connect's answer becomes once the catalog has had its say, and the
//! preset re-read that follows a device remembered or a catalog changed.

use super::*;

// Closing the form cancels its request. A reconnect belongs to the main window.
pub(super) enum Pending {
    Add(Weak<()>),
    Reconnect(Arc<()>),
}

impl Pending {
    pub(super) fn matches(&self, ticket: &Weak<()>) -> bool {
        match self {
            Self::Add(id) => Weak::ptr_eq(id, ticket),
            Self::Reconnect(id) => Weak::ptr_eq(&Arc::downgrade(id), ticket),
        }
    }
}

/// Whether the attempt a person is starting may reopen a device the person
/// ended: only a person's own Connect, and only when the device was already
/// detached when the request began, so a detach that arrives while the attempt
/// runs still wins.
pub(super) fn reopens(devices: &Devices, keys: Keys, target: &str) -> bool {
    keys == Keys::Person && devices.is_detached(target)
}

/// Why a settled attempt may not open its device, or `None` when it may. A
/// record that moved or was forgotten while the connection ran authorizes
/// nothing, so its answer must not put the retired address back into the
/// catalog or open it; and a device detached while the attempt ran is reopened
/// only by a person's own Connect that began after the detach, never by an
/// attempt that started before it or by one the app made by itself.
pub(super) fn refusal(
    devices: &Devices,
    host: &Host,
    saved: bool,
    reopens: bool,
) -> Option<Refusal> {
    if !saved {
        return None;
    }
    if !still_saved(devices, host) {
        return Some(Refusal::new(
            Failure::ChangedIdentity,
            fl!("add-device-rex-saved-changed"),
        ));
    }
    if !reopens && devices.is_detached(&host.target) {
        return Some(Refusal::new(
            Failure::Unreachable,
            fl!("add-device-rex-detached"),
        ));
    }
    None
}

/// What a connect's answer becomes once the catalog has had its say: a new
/// device is remembered and opens; a saved one opens only while the record it
/// was dialed from is still the catalog's, or when a person's Connect began
/// after the device was detached. `reopens` says whether this attempt is that
/// answer.
pub(super) fn settle(
    devices: &mut Devices,
    result: Result<Ready, Refusal>,
    saved: bool,
    reopens: bool,
) -> Result<Ready, Refusal> {
    match result {
        Ok(ready) => match refusal(devices, &ready.host, saved, reopens) {
            None => {
                devices.remember(ready.host.clone());
                Ok(ready)
            }
            Some(refusal) => Err(refusal),
        },
        Err(refusal) => Err(refusal),
    }
}

/// Settles one connect's answer against the devices the panel holds, and when
/// it remembered a device reads the presets again, since a preset preview
/// resolves against the saved catalog. `None` when a newer attempt replaced
/// this one.
pub(super) fn settle_outcome(
    cx: &mut App,
    ticket: &Weak<()>,
    result: Result<Ready, Refusal>,
    saved_device: bool,
    reopens: bool,
) -> Option<Result<Ready, Refusal>> {
    let settled = {
        let devices = cx.global_mut::<Devices>();
        if !devices
            .pending
            .as_ref()
            .is_some_and(|pending| pending.matches(ticket))
        {
            return None;
        }
        devices.pending = None;
        let settled = settle(devices, result, saved_device, reopens);
        devices.note_link(&settled);
        settled
    };
    if settled.is_ok() {
        cx.update_global::<Devices, _>(|devices, cx| devices.refresh_presets(cx));
    }
    Some(settled)
}
