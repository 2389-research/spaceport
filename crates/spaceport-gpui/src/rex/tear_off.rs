// ABOUTME: Move one Rex workspace between two windows without detaching its session.
// ABOUTME: Hand the surface, the picked pane and the history offset across; never draw one pane twice.
//! A workspace belongs to the device, not to a window: what a window holds is a
//! place in that device's roster, and the device is observed once for every
//! window. Moving the workspace is therefore a handoff of the surface — the
//! window that gives it away draws the state named here until the workspace
//! comes back — and never a second view of one pane, never a request to Rex,
//! and never a restart of the observation. The offset the pane's history was
//! scrolled to rides along, because taking a surface releases the parked
//! streams that offset would otherwise come back with.

use super::Monitor;
use crate::{SpaceportWindow, i18n::fl, window_state::WindowState};
use gpui::{prelude::*, *};

/// A workspace one window gave to another, which ties the two windows: the
/// one that gave it away draws the moved state until one of them takes it
/// back, and the one that took it holds the keys.
pub(crate) struct Moved {
    /// The device whose roster the workspace belongs to, so a record whose
    /// device left the front still names it.
    pub(super) device: Option<spaceport_rex_runtime::device::DeviceKey>,
    /// The window that gave the workspace away.
    pub(super) from: WindowId,
    /// The workspace's own label, which the moved state names.
    pub(crate) label: String,
    /// The window that took it, until one does.
    pub(super) to: Option<WindowId>,
}

impl Monitor {
    /// The workspace this window gave to another window, which it draws the
    /// moved state for until the workspace comes back.
    pub(super) fn moved_from(&self, window: WindowId) -> Option<&Moved> {
        self.moved.iter().find(|moved| moved.from == window)
    }

    /// The workspace another window gave to `window`.
    pub(super) fn moved_to(&self, window: WindowId) -> Option<&Moved> {
        self.moved.iter().find(|moved| moved.to == Some(window))
    }

    /// The handoff a window that just opened is for: the one no window has
    /// taken yet.
    fn pending(&self, device: Option<&str>) -> Option<usize> {
        self.moved
            .iter()
            .position(|moved| moved.to.is_none() && moved.device.as_deref() == device)
    }

    /// Forgets what `window` gave away, which no window can hand back any
    /// more. A record `window` took stays: the window that gave it away still
    /// names the workspace it waits for.
    pub(super) fn forget_window(&mut self, window: WindowId) {
        self.moved.retain(|moved| moved.from != window);
    }

    /// Forgets what `window` gave away on every device this run holds.
    pub(super) fn forget_window_everywhere(window: WindowId, cx: &mut App) {
        let targets: Vec<Option<String>> = Self::all(cx)
            .into_iter()
            .map(|monitor| monitor.device.as_deref().map(str::to_owned))
            .collect();
        for target in targets {
            if let Some(monitor) = Self::find_mut(target.as_deref(), cx) {
                monitor.forget_window(window);
            }
        }
    }
}

/// The history offset the window holding the surface was scrolled to, which
/// the window taking it reopens at. Read before the surface is released: that
/// release drops the parked stream the offset would have come back with.
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn carry_history(cx: &mut Context<SpaceportWindow>) {
    let scroll = Monitor::try_current(cx).and_then(|monitor| monitor.recovery_scroll(cx));
    if let Some(scroll) = scroll {
        Monitor::current_mut(cx).restore_scroll = Some(scroll);
    }
}

/// Windows holds no Rex stream, so there is no history offset to carry.
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn carry_history(_cx: &mut Context<SpaceportWindow>) {}

/// Closes the window `id` from whichever window asked, which is how the
/// workspace coming back stops the window that held it.
fn close_window(id: WindowId, cx: &mut App) {
    let open = cx
        .windows()
        .into_iter()
        .filter_map(|window| window.downcast::<SpaceportWindow>())
        .find(|window| window.window_id() == id);
    if let Some(open) = open {
        let _ = open.update(cx, |_, window, _| window.remove_window());
    }
}

impl SpaceportWindow {
    /// The workspace this window gave to another window, whose name it draws
    /// in place of the terminal.
    pub(crate) fn rex_moved<'a>(&self, cx: &'a App) -> Option<&'a Moved> {
        #[cfg(any(target_os = "macos", target_os = "linux", test))]
        return Monitor::try_current(cx)?.moved_from(self.window_id);
        #[cfg(not(any(target_os = "macos", target_os = "linux", test)))]
        None
    }

    /// Whether the workspace this window draws came from another window.
    #[cfg(any(target_os = "macos", target_os = "linux", test))]
    pub(crate) fn rex_moved_here(&self, cx: &App) -> bool {
        Monitor::try_current(cx).is_some_and(|monitor| monitor.moved_to(self.window_id).is_some())
    }

    /// Moves the workspace this window draws into a window of its own. This
    /// window lets go of the device's surface before the new window claims it,
    /// so the two never draw one pane, and the offset the pane's history was
    /// scrolled to goes with it.
    pub(crate) fn move_rex_workspace_to_new_window(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.rex_visible(cx) {
            return;
        }
        // The separate desktop-preview terminal keeps its own stream, so that
        // window has no roster surface to hand over.
        #[cfg(all(target_os = "macos", feature = "rex-terminal-preview"))]
        if self.rex_terminal.is_some() {
            return;
        }
        // A window opened for a Core group holds no Herdr endpoint of its own,
        // so there is no connection to open beside it and the workspace stays
        // where it is.
        let Some(target) = self.legacy_new_window_target() else {
            return;
        };
        let surface = self.window_id;
        let handed = Monitor::try_current(cx).and_then(|monitor| {
            let drawn = monitor.drawn(surface)?;
            Some((monitor.device.clone(), drawn.space.label.clone()))
        });
        let Some((device, label)) = handed else {
            return;
        };
        carry_history(cx);
        let monitor = Monitor::current_mut(cx);
        monitor.moved.push(Moved {
            device,
            from: surface,
            label,
            to: None,
        });
        // The record stands before the surface goes, so the window that opens
        // for it finds the workspace it is to draw.
        monitor.release_window(surface);
        cx.notify();
        let placement = Some(WindowState::beside(window.bounds(), window, cx));
        #[cfg(test)]
        let _ = (placement, target);
        #[cfg(not(test))]
        {
            let from = cx.entity().downgrade();
            let failed = move |cx: &mut App| {
                // A window that could not open leaves the workspace here,
                // rather than in a state naming a window that is not there.
                let _ = from.update_in(cx, |this, window, cx| {
                    this.bring_rex_workspace_back(window, cx)
                });
            };
            crate::app::open_additional_window_then(
                target,
                placement,
                move |view, window, cx| {
                    if !view.arrive_moved_rex(window, cx) {
                        window.remove_window();
                    }
                },
                failed,
                cx,
            );
        }
    }

    /// Takes the workspace the window that just opened is for. The window that
    /// gave it away holds no surface, so this claim is the only view of the
    /// pane, and the place it draws is the one that window held.
    pub(crate) fn arrive_moved_rex(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let surface = self.window_id;
        let Some(monitor) = Monitor::try_current(cx) else {
            return false;
        };
        let device = monitor.device.clone();
        let Some(index) = monitor.pending(device.as_deref()) else {
            return false;
        };
        Monitor::current_mut(cx).moved[index].to = Some(surface);
        self.hold_moved_rex(window, cx);
        true
    }

    /// Takes the workspace back from the window this one gave it to, and
    /// closes that window: this one draws the workspace again on the pane and
    /// at the history offset it was left on.
    pub(crate) fn bring_rex_workspace_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let surface = self.window_id;
        let Some(index) = Monitor::try_current(cx)
            .and_then(|monitor| monitor.moved.iter().position(|moved| moved.from == surface))
        else {
            return;
        };
        carry_history(cx);
        let monitor = Monitor::current_mut(cx);
        let to = match monitor.moved.get(index) {
            Some(moved) => moved.to,
            None => return,
        };
        monitor.moved.remove(index);
        if let Some(to) = to {
            monitor.release_window(to);
        }
        self.hold_moved_rex(window, cx);
        if let Some(to) = to {
            // Closing a window from inside this one's update re-enters it: the
            // windows that keep the open window's tab and workspace records
            // answer a close in the update that raised it.
            cx.defer(move |cx| close_window(to, cx));
        }
    }

    /// Gives the workspace this window drew back to the window it came from,
    /// and closes this one, as its tab menu's row does.
    pub(crate) fn return_rex_workspace(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let surface = self.window_id;
        let Some(index) = Monitor::try_current(cx).and_then(|monitor| {
            monitor
                .moved
                .iter()
                .position(|moved| moved.to == Some(surface))
        }) else {
            return;
        };
        carry_history(cx);
        let monitor = Monitor::current_mut(cx);
        let Some(moved) = monitor.moved.get(index) else {
            return;
        };
        let from = moved.from;
        monitor.moved.remove(index);
        // This window lets go before the other claims, so the pane is never
        // drawn in both at once.
        monitor.release_window(surface);
        let open = cx
            .windows()
            .into_iter()
            .filter_map(|window| window.downcast::<SpaceportWindow>())
            .find(|open| open.window_id() == from);
        if let Some(open) = open {
            let _ = open.update(cx, |view, window, cx| view.hold_moved_rex(window, cx));
        }
        window.remove_window();
    }

    /// Hands the workspace back when the window holding it closed, so closing
    /// the torn window returns it as closing a torn native tab does.
    pub(crate) fn reclaim_moved_rex(
        &mut self,
        closed: WindowId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let surface = self.window_id;
        let Some(index) = Monitor::try_current(cx).and_then(|monitor| {
            monitor
                .moved
                .iter()
                .position(|moved| moved.from == surface && moved.to == Some(closed))
        }) else {
            return;
        };
        carry_history(cx);
        let monitor = Monitor::current_mut(cx);
        monitor.moved.remove(index);
        monitor.release_window(closed);
        // A window that already draws another workspace of the device keeps
        // it: the handed-back workspace is a row of the sidebar there, not a
        // claim on the surface this window holds.
        if monitor.shows(surface) {
            cx.notify();
            return;
        }
        self.hold_moved_rex(window, cx);
    }

    /// Draws the workspace the device's own place holds, which is where the
    /// handoff left it, and gives this window its keys.
    fn hold_moved_rex(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let surface = self.window_id;
        Monitor::current_mut(cx).show_rex(surface);
        let key = Monitor::try_current(cx)
            .and_then(|monitor| monitor.held(surface))
            .map(|drawn| drawn.key.clone());
        match key {
            Some(key) => {
                self.select_rex_pane(&key, window, cx);
            }
            None => self.focus_rex(window, cx),
        }
        cx.notify();
    }

    /// Hands the workspace back when the window holding it closed, so closing
    /// the torn window returns it as closing a torn native tab does. A window
    /// that was given nothing is only forgotten: updating this one then would
    /// re-enter an update it may already be in, as closing from its own
    /// command does.
    pub(crate) fn give_back_moved_rex(surface: WindowId, cx: &mut Context<Self>) -> Subscription {
        let this = cx.entity().downgrade();
        cx.on_window_closed(move |cx, closed| {
            Monitor::forget_window_everywhere(closed, cx);
            let came_back = Monitor::all(cx).iter().any(|monitor| {
                monitor
                    .moved
                    .iter()
                    .any(|moved| moved.from == surface && moved.to == Some(closed))
            });
            if came_back {
                // A window that went away mid-update fails its own: the
                // workspace is a sidebar row there, and opening it claims it.
                let _ = this.update_in(cx, |this, window, cx| {
                    this.reclaim_moved_rex(closed, window, cx);
                });
            }
        })
    }

    /// The state the window that gave its device's surface away shows in place
    /// of the terminal: which workspace left, and how to bring it back.
    pub(crate) fn rex_moved_body(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(moved) = self.rex_moved(cx) else {
            return div().into_any_element();
        };
        let heading = fl!("sidebar-rex-moved");
        let body = fl!("sidebar-rex-moved-body", workspace = moved.label.clone());
        let button = fl!("sidebar-rex-moved-back");
        crate::config::pad(div(), self.config.terminal_padding)
            .id("rex-moved")
            .debug_selector(|| "rex-moved".into())
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .items_center()
            .justify_center()
            .gap(px(8.))
            .bg(self.fill().base(self.theme.background))
            .text_color(rgb(self.theme.muted))
            .child(
                div()
                    .debug_selector(|| "rex-moved-heading".into())
                    .child(heading),
            )
            .child(
                div()
                    .debug_selector(|| "rex-moved-text".into())
                    .max_w(px(420.))
                    .text_center()
                    .text_color(rgb(self.theme.foreground))
                    .child(body),
            )
            .child(
                div()
                    .id("rex-moved-back")
                    .debug_selector(|| "rex-moved-back".into())
                    // Reachable by Tab: the one control in this state takes
                    // the keyboard as well as the pointer.
                    .role(Role::Button)
                    .aria_label(button.clone())
                    .tab_index(0)
                    .mt(px(4.))
                    .px(px(10.))
                    .py(px(5.))
                    .rounded(px(crate::config::corners::CONTROL))
                    .border_1()
                    .border_color(rgb(self.theme.active))
                    .text_color(rgb(self.theme.foreground))
                    .cursor_pointer()
                    .hover(|style| style.bg(rgb(self.theme.active)))
                    .child(button)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.bring_rex_workspace_back(window, cx);
                    })),
            )
            .into_any_element()
    }
}
