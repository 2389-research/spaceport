// ABOUTME: Keep each Rex device's connection record in the runtime registry, one per saved target.
// ABOUTME: Route observer events and focus by target, even when native IDs overlap.
use super::Monitor;
use gpui::{App, Global};
use spaceport_rex_runtime::registry::Registry;

/// The fleet this run holds, as a GPUI global. The record in front is the
/// device the window shows, and every other record keeps its place behind it.
/// The newtype is what lets a global be a type this crate names: the runtime
/// owns the registry and may never depend on GPUI.
pub(crate) struct Fleet(Registry<Monitor>);

impl Global for Fleet {}

/// The fleet as this run holds it, if a window has opened one.
fn fleet(cx: &App) -> Option<&Registry<Monitor>> {
    cx.try_global::<Fleet>().map(|fleet| &fleet.0)
}

/// The fleet, installed on first use, so a run that opened a device always
/// finds the same one.
fn fleet_mut(cx: &mut App) -> &mut Registry<Monitor> {
    if !cx.has_global::<Fleet>() {
        cx.set_global(Fleet(Registry::default()));
    }
    &mut cx.global_mut::<Fleet>().0
}

impl Monitor {
    /// The one device a window shows in front, as the global holds nothing
    /// unless a device was registered.
    #[track_caller]
    pub(crate) fn current(cx: &App) -> &Self {
        Self::try_current(cx).unwrap_or_else(|| panic!("no Rex device is open"))
    }

    /// The one device a window shows in front, if this run holds one.
    pub(crate) fn try_current(cx: &App) -> Option<&Self> {
        fleet(cx)?.current()
    }

    /// The one device a window shows in front, to change the view it holds.
    #[track_caller]
    pub(crate) fn current_mut(cx: &mut App) -> &mut Self {
        if !cx.has_global::<Fleet>() {
            panic!("no Rex device is open");
        }
        cx.global_mut::<Fleet>()
            .0
            .current_mut()
            .unwrap_or_else(|| panic!("no Rex device is open"))
    }

    /// Whether this run holds any Rex device at all.
    pub(crate) fn present(cx: &App) -> bool {
        Self::try_current(cx).is_some()
    }

    /// Every device this run holds, ordered by saved target so a list that
    /// shows them does not jump when the device in front changes.
    pub(crate) fn all(cx: &App) -> Vec<&Self> {
        let mut monitors: Vec<&Self> = fleet(cx)
            .map(|fleet| fleet.all().iter().collect())
            .unwrap_or_default();
        monitors.sort_by_key(|m| m.device.as_deref());
        monitors
    }

    pub(crate) fn find<'a>(target: Option<&str>, cx: &'a App) -> Option<&'a Self> {
        fleet(cx)?.find(target)
    }

    pub(crate) fn find_mut<'a>(target: Option<&str>, cx: &'a mut App) -> Option<&'a mut Self> {
        if !cx.has_global::<Fleet>() {
            return None;
        }
        cx.global_mut::<Fleet>().0.find_mut(target)
    }

    /// Adds this view as its device's record: a device that already has one
    /// replaces it in place, and a new device joins behind the one a window
    /// already shows.
    pub(crate) fn register(self, cx: &mut App) {
        fleet_mut(cx).insert(self);
    }

    /// Takes the record for `target` out of the fleet, as an explicit
    /// disconnect does. The devices left keep their place; when the record
    /// that left was in front, the last one left stands in front.
    pub(crate) fn forget(target: Option<&str>, cx: &mut App) -> Option<Self> {
        if !cx.has_global::<Fleet>() {
            return None;
        }
        let fleet = cx.global_mut::<Fleet>();
        let removed = fleet.0.remove(target);
        if fleet.0.all().is_empty() {
            cx.remove_global::<Fleet>();
        }
        removed
    }

    /// Releases the placeholder that holds a shared window's Rex surface with
    /// no destination, so the fleet falls back to the device left behind it or
    /// holds nothing at all.
    pub(crate) fn release_placeholder(cx: &mut App) {
        Self::forget(None, cx);
    }

    #[cfg(any(target_os = "macos", target_os = "linux"))]
    /// Ends this run's devices when the last window closes or the app quits:
    /// every device a window opened, and the placeholder that held a surface
    /// for one, leave the fleet. A preview surface that never named a device
    /// stays, so the run keeps observing it.
    pub(crate) fn shutdown(cx: &mut App) {
        if !cx.has_global::<Fleet>() {
            return;
        }
        let fleet = cx.global_mut::<Fleet>();
        fleet
            .0
            .retain(|monitor| monitor.device.is_none() && !monitor.choosing_a_destination());
        if fleet.0.all().is_empty() {
            cx.remove_global::<Fleet>();
        }
    }

    /// Brings `target`'s device in front and says whether one stands for it.
    /// The device leaving the front parks the views it kept and shows Herdr
    /// until a window picks a Rex pane again; the placeholder that holds no
    /// destination leaves the fleet instead, so nothing looks for it again.
    pub(crate) fn foreground(target: Option<&str>, cx: &mut App) -> bool {
        let Some(current) = fleet(cx).and_then(Registry::current) else {
            return false;
        };
        if current.device.as_deref() == target {
            return true;
        }
        if fleet(cx).is_none_or(|fleet| fleet.find(target).is_none()) {
            return false;
        }
        let placeholder = current.choosing_a_destination();
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        if !placeholder {
            let previous = Self::current_mut(cx);
            previous.park_input();
            previous.view = super::View::Herdr;
        }
        let fleet = fleet_mut(cx);
        if placeholder {
            fleet.remove(None);
        }
        fleet.foreground(target)
    }
}
