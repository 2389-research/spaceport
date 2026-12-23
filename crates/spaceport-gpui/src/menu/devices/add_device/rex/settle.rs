// ABOUTME: Settle a Rex connect's answer against the saved catalog and re-read presets.
//! What a connect's answer becomes once the catalog has had its say, and the
//! preset re-read that follows a device remembered or a catalog changed.

use super::*;

/// What a connect's answer becomes once the catalog has had its say: a new
/// device is remembered and opens; a saved one opens only while the record it
/// was dialed from is still the catalog's. A record that moved or was
/// forgotten while the connection ran authorizes nothing, so its answer must
/// not put the retired address back into the catalog or open it.
pub(super) fn settle(
    devices: &mut Devices,
    result: Result<Ready, Refusal>,
    saved: bool,
) -> Result<Ready, Refusal> {
    match result {
        Ok(ready) if !saved || still_saved(devices, &ready.host) => {
            devices.remember(ready.host.clone());
            Ok(ready)
        }
        Ok(_) => Err(Refusal::new(
            Failure::ChangedIdentity,
            fl!("add-device-rex-saved-changed"),
        )),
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
        settle(devices, result, saved_device)
    };
    if settled.is_ok() {
        cx.update_global::<Devices, _>(|devices, cx| devices.refresh_presets(cx));
    }
    Some(settled)
}
