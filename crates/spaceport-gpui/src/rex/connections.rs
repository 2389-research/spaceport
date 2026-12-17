// ABOUTME: Keep the current Rex monitor in GPUI and the others in the device catalog.
// ABOUTME: Route observer events and focus by SSH target, even when native IDs overlap.
use super::Monitor;
#[cfg(any(target_os = "macos", target_os = "linux"))]
use crate::menu::devices::RexDevices;
use gpui::App;

impl Monitor {
    pub(crate) fn all(cx: &App) -> Vec<&Self> {
        let current = cx.try_global::<Self>();
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        if let Some(devices) = cx.try_global::<RexDevices>() {
            let mut monitors: Vec<_> = current.into_iter().chain(&devices.background).collect();
            // Keep the list stable when the current monitor changes.
            monitors.sort_by_key(|m| m.device.as_deref());
            return monitors;
        }
        current.into_iter().collect()
    }

    pub(crate) fn find<'a>(target: Option<&str>, cx: &'a App) -> Option<&'a Self> {
        let current = cx.try_global::<Self>()?;
        if current.device.as_deref() == target {
            return Some(current);
        }
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        if let Some(devices) = cx.try_global::<RexDevices>() {
            return devices
                .background
                .iter()
                .find(|m| m.device.as_deref() == target);
        }
        None
    }

    pub(crate) fn find_mut<'a>(target: Option<&str>, cx: &'a mut App) -> Option<&'a mut Self> {
        if cx.try_global::<Self>()?.device.as_deref() == target {
            return Some(cx.global_mut::<Self>());
        }
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        if cx.has_global::<RexDevices>() {
            return cx
                .global_mut::<RexDevices>()
                .background
                .iter_mut()
                .find(|m| m.device.as_deref() == target);
        }
        None
    }

    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) fn register(self, cx: &mut App) {
        if !cx.has_global::<Self>() {
            cx.set_global(self);
        } else if let Some(stale) = Self::find_mut(self.device.as_deref(), cx) {
            *stale = self;
        } else {
            cx.global_mut::<RexDevices>().background.push(self);
        }
    }

    pub(super) fn foreground(target: Option<&str>, cx: &mut App) -> bool {
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        {
            foreground_with_background(target, cx)
        }
        #[cfg(not(any(target_os = "macos", target_os = "linux")))]
        {
            cx.try_global::<Self>()
                .is_some_and(|m| m.device.as_deref() == target)
        }
    }
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
fn foreground_with_background(target: Option<&str>, cx: &mut App) -> bool {
    if cx
        .try_global::<Monitor>()
        .is_some_and(|m| m.device.as_deref() == target)
    {
        return true;
    }
    if cx.try_global::<Monitor>().is_none() {
        return false;
    }
    if let Some(index) = cx.try_global::<RexDevices>().and_then(|devices| {
        devices
            .background
            .iter()
            .position(|m| m.device.as_deref() == target)
    }) {
        let next = cx.global_mut::<RexDevices>().background.remove(index);
        let mut previous = std::mem::replace(cx.global_mut::<Monitor>(), next);
        if !previous.choosing_a_destination() {
            previous.park_input();
            previous.view = super::View::Herdr;
            cx.global_mut::<RexDevices>().background.push(previous);
        }
        return true;
    }
    false
}
