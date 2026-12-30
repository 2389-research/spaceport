// ABOUTME: Settle a Rex connect's answer against the saved catalog and re-read presets.
//! What a connect's answer becomes once the catalog has had its say, and the
//! preset re-read that follows a device remembered or a catalog changed.

use super::*;

/// Why a settled attempt may not open its device, or `None` when it may. A
/// record that moved or was forgotten while the connection ran authorizes
/// nothing, so its answer must not put the retired address back into the
/// catalog or open it; and a device the person detached while the attempt ran
/// is reopened only by the person's own Connect, never by an attempt the app
/// started by itself.
pub(super) fn refusal(
    devices: &Devices,
    host: &Host,
    saved: bool,
    person: bool,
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
    if !person && devices.is_detached(&host.target) {
        return Some(Refusal::new(
            Failure::Unreachable,
            fl!("add-device-rex-detached"),
        ));
    }
    None
}

/// What a connect's answer becomes once the catalog has had its say: a new
/// device is remembered and opens; a saved one opens only while the record it
/// was dialed from is still the catalog's, or when the person asked for it
/// themselves. `person` is whether a person's own Connect asked for it.
pub(super) fn settle(
    devices: &mut Devices,
    result: Result<Ready, Refusal>,
    saved: bool,
    person: bool,
) -> Result<Ready, Refusal> {
    match result {
        Ok(ready) => match refusal(devices, &ready.host, saved, person) {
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
    person: bool,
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
        let settled = settle(devices, result, saved_device, person);
        devices.note_link(&settled);
        settled
    };
    if settled.is_ok() {
        cx.update_global::<Devices, _>(|devices, cx| devices.refresh_presets(cx));
    }
    Some(settled)
}
