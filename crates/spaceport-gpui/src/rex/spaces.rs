// ABOUTME: Use Rex session, window and block IDs as workspace, tab and pane identities.
// ABOUTME: Keep what the server reported here; each window's own place lives in `selection`.
use super::*;
#[cfg(any(target_os = "macos", target_os = "linux", test))]
use crate::controls::Command;
use crate::{SpaceportWindow, notifications::safe_text};
use gpui::{Context, Window};
#[cfg(any(target_os = "macos", target_os = "linux", test))]
use spaceport_panes::{Direction, Rect};
use spaceport_rex_client::Session;

/// One workspace as the server reported it. It holds no selection of its own:
/// which tab and pane a window shows is that window's place in the roster.
pub(crate) struct Space {
    /// The tab the server had active here, which is the tab a window shows
    /// until it picks one.
    active: usize,
    pub(crate) id: Arc<str>,
    pub(crate) label: String,
    pub(crate) revision: u64,
    pub(crate) tabs: Vec<Tab>,
}

pub(crate) struct Tab {
    /// The pane the server focused here, which is the pane a window shows
    /// until it picks one.
    focused: usize,
    pub(crate) id: Option<Arc<str>>,
    index: usize,
    pub(crate) label: String,
    pub(crate) panes: Vec<Pane>,
}

pub(crate) struct Pane {
    pub(crate) key: Key,
    layer: usize,
    pub(crate) rect: [f32; 4],
    pub(crate) supported: bool,
}

impl Tab {
    /// The pane the server focused in this tab.
    pub(crate) fn key(&self) -> &Key {
        &self.current().key
    }
    pub(crate) fn current(&self) -> &Pane {
        &self.panes[self.focused]
    }
    pub(crate) fn holds(&self, key: &Key) -> bool {
        self.panes.iter().any(|pane| &pane.key == key)
    }
    /// The pane `forward` places on from `from`: the next one in this tab,
    /// wrapping at either end as Herdr's next and previous pane do.
    #[cfg(any(target_os = "macos", target_os = "linux", test))]
    fn cycle(&self, from: &Key, forward: bool) -> Option<&Key> {
        let last = self.panes.len().checked_sub(1)?;
        let start = self.panes.iter().position(|pane| &pane.key == from)?;
        let next = match forward {
            true if start == last => 0,
            true => start + 1,
            false if start == 0 => last,
            false => start - 1,
        };
        self.panes.get(next).map(|pane| &pane.key)
    }
    /// The pane beside `from` toward `direction`: of those touching that edge,
    /// the one sharing most of it. Rex places the panes, so this reads its
    /// rectangles rather than a layout this window keeps.
    #[cfg(any(target_os = "macos", target_os = "linux", test))]
    fn beside(&self, from: &Key, direction: Direction) -> Option<&Key> {
        let origin = rect(self.panes.iter().find(|pane| &pane.key == from)?);
        self.panes
            .iter()
            .filter(|pane| &pane.key != from)
            .filter_map(|pane| {
                origin
                    .reach(&rect(pane), direction)
                    .map(|shared| (pane, shared))
            })
            // Ties go to the first in layout order: the top or left one.
            .fold(None, |best: Option<(&Pane, f32)>, candidate| match best {
                Some(best) if best.1 >= candidate.1 => Some(best),
                _ => Some(candidate),
            })
            .map(|(pane, _)| &pane.key)
    }
}

/// One pane's part of the unit square, as Rex reported it.
#[cfg(any(target_os = "macos", target_os = "linux", test))]
fn rect(pane: &Pane) -> Rect {
    let [x, y, width, height] = pane.rect;
    Rect {
        x,
        y,
        width,
        height,
    }
}

impl Space {
    pub(super) fn prepare(session: &Session, id: Arc<str>, label: String, rows: &[Row]) -> Self {
        let mut tabs: Vec<Tab> = Vec::new();
        let mut active = None;
        for (index, (block, row)) in session.blocks.iter().zip(rows).enumerate() {
            let p = block.placement.as_ref();
            let window = block.window_id.as_deref();
            let tab = if let Some(existing) = tabs
                .iter_mut()
                .find(|t| window.is_some() && t.id.as_deref() == window)
            {
                existing
            } else {
                let title = p
                    .map(|p| p.window_label.as_str())
                    .filter(|s| !s.is_empty())
                    .unwrap_or(&block.label);
                tabs.push(Tab {
                    focused: 0,
                    id: window.map(Into::into),
                    index: p.map_or(index, |p| p.window_index),
                    label: safe_text(title, 128),
                    panes: Vec::new(),
                });
                let last = tabs.len() - 1;
                &mut tabs[last]
            };
            if p.is_some_and(|p| p.active_window) {
                active = Some(tab.index);
            }
            if p.is_some_and(|p| p.focused) {
                tab.focused = tab.panes.len();
            }
            tab.panes.push(Pane {
                key: row.key.clone(),
                layer: p.map_or(0, |p| p.layer_index),
                rect: p.map_or([0., 0., 1., 1.], |p| p.rect),
                supported: row.state.is_some() && !row.detached,
            });
        }
        for tab in &mut tabs {
            let key = tab.key().clone();
            tab.panes.sort_by_key(|pane| pane.layer);
            tab.focused = tab
                .panes
                .iter()
                .position(|p| p.key == key)
                .unwrap_or_default();
        }
        tabs.sort_by_key(|tab| (tab.id.is_none(), tab.index));
        let active = tabs
            .iter()
            .position(|tab| Some(tab.index) == active)
            .unwrap_or_default();
        Self {
            active,
            id,
            label,
            revision: session.revision,
            tabs,
        }
    }

    /// The tab the server had active here.
    pub(crate) fn tab(&self) -> Option<&Tab> {
        self.tabs.get(self.active)
    }
    /// The pane a focus step selects from `from`. A direction takes the pane
    /// beside it; next and previous pane go around the tab. Nothing else is a
    /// step, and a tab holding one pane has nowhere to go.
    #[cfg(any(target_os = "macos", target_os = "linux", test))]
    fn stepped(&self, from: &Key, command: Command) -> Option<&Key> {
        let tab = self.tabs.iter().find(|tab| tab.holds(from))?;
        match command {
            Command::NextPane => tab.cycle(from, true),
            Command::PreviousPane => tab.cycle(from, false),
            Command::FocusLeft => tab.beside(from, Direction::Left),
            Command::FocusRight => tab.beside(from, Direction::Right),
            Command::FocusUp => tab.beside(from, Direction::Up),
            Command::FocusDown => tab.beside(from, Direction::Down),
            _ => None,
        }
    }
}

impl Monitor {
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) fn stale_device(&self) -> Option<&str> {
        self.device
            .as_deref()
            .filter(|_| self.session.health() == Health::Stale)
    }
    pub(crate) fn contains(&self, key: &Key) -> bool {
        self.observation
            .as_ref()
            .is_some_and(|o| o.rows.iter().any(|row| &row.key == key))
    }
    /// Gives `surface` this device's view and its place in the roster, as a
    /// window that takes a workspace from another window does.
    pub(super) fn show_rex(&mut self, surface: gpui::WindowId) {
        if matches!(self.view, View::Herdr | View::Choosing) {
            self.view = View::Rex;
        }
        self.take_surface(surface);
    }

    /// Points this device at the pane a previous quit saved without claiming a
    /// window or a keystroke. The device opens where it left when the user
    /// asks for it, and the surface they are on keeps the keys until then.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) fn preselect(&mut self, key: &Key) -> bool {
        let Some(tab) = self.tab_of(key) else {
            return false;
        };
        self.own.start_at(Some(key.0.clone()));
        self.own.show(key, tab.as_ref());
        true
    }

    /// The pane this device points at, whether or not a window shows it: what
    /// a launch restores without giving the device a surface.
    #[cfg(all(test, any(target_os = "macos", target_os = "linux")))]
    pub(crate) fn selected_pane(&self) -> Option<&Key> {
        Some(self.shown()?.key)
    }

    pub(super) fn select(&mut self, key: &Key, surface: gpui::WindowId) -> bool {
        if self.session.health() != Health::Live {
            return false;
        }
        self.select_known(key, surface)
    }

    fn select_known(&mut self, key: &Key, surface: gpui::WindowId) -> bool {
        if !self.pick(surface, key) {
            return false;
        }
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        self.park_input();
        self.show_rex(surface);
        true
    }
}

impl SpaceportWindow {
    /// The workspace this window shows, and nothing in a window that is not
    /// the one drawing the device's surface.
    pub(crate) fn rex_space_id<'a>(&'a self, cx: &'a App) -> Option<&'a str> {
        if !self.rex_visible(cx) {
            return None;
        }
        Some(&Monitor::try_current(cx)?.drawn(self.window_id)?.space.id)
    }
    pub(crate) fn rex_pane_key(&self, cx: &App) -> Option<Key> {
        if !self.rex_visible(cx) {
            return None;
        }
        Some(Monitor::try_current(cx)?.drawn(self.window_id)?.key.clone())
    }
    pub(crate) fn select_rex_device_space(
        &mut self,
        target: Option<&str>,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !Monitor::find(target, cx).is_some_and(|m| {
            m.observation
                .as_ref()
                .is_some_and(|o| o.spaces.iter().any(|s| s.id.as_ref() == id))
        }) {
            return false;
        }
        Monitor::foreground(target, cx) && self.select_rex_space(id, window, cx)
    }

    pub(crate) fn select_empty_rex_device(
        &mut self,
        target: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if Monitor::find(Some(target), cx)
            .is_some_and(|m| m.observation.as_ref().is_some_and(|o| o.spaces.is_empty()))
            && Monitor::foreground(Some(target), cx)
        {
            let surface = self.window_id;
            let monitor = Monitor::current_mut(cx);
            monitor.clear(surface);
            monitor.show_rex(surface);
            self.focus_rex(window, cx);
        }
    }

    pub(crate) fn select_rex_device_pane(
        &mut self,
        target: Option<&str>,
        key: &Key,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        Monitor::find(target, cx).is_some_and(|m| m.contains(key))
            && Monitor::foreground(target, cx)
            && self.select_rex_pane(key, window, cx)
    }

    // A request that names no device is ambiguous while two hold the block.
    pub(crate) fn preview_unique_rex_pane(
        &mut self,
        key: &Key,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let mut matches = Monitor::all(cx).into_iter().filter(|m| m.contains(key));
        let Some(monitor) = matches.next() else {
            return false;
        };
        if matches.next().is_some()
            || monitor.session.health() != Health::Live
            || !monitor.samples_screens()
        {
            return false;
        }
        let target = monitor.device.clone();
        Monitor::foreground(target.as_deref(), cx) && self.preview_rex_pane(key, window, cx)
    }

    /// The CLI names the device, so two hosts' identical IDs stay distinct.
    /// The named device must own the block, and selection stays local.
    pub(crate) fn preview_rex_device_pane(
        &mut self,
        target: &str,
        key: &Key,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let owns = Monitor::find(Some(target), cx).is_some_and(|m| {
            m.contains(key) && m.session.health() == Health::Live && m.samples_screens()
        });
        owns && Monitor::foreground(Some(target), cx) && self.preview_rex_pane(key, window, cx)
    }

    pub(crate) fn select_rex_space(
        &mut self,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(monitor) = Monitor::try_current(cx) else {
            return false;
        };
        let Some(space) = monitor
            .observation
            .as_ref()
            .and_then(|o| o.spaces.iter().find(|s| s.id.as_ref() == id))
        else {
            return false;
        };
        // A workspace this window already had open comes back on the split it
        // was left on; one it never opened shows the pane the server focused.
        let pane = monitor.pane_in_space(self.window_id, space);
        if let Some(key) = pane {
            return self.select_rex_pane(&key, window, cx);
        }
        if !matches!(monitor.session.health(), Health::Live | Health::Stale) {
            return false;
        }
        #[cfg(all(target_os = "macos", feature = "rex-terminal-preview"))]
        if self.rex_terminal.is_some() {
            return false;
        }
        let id = space.id.clone();
        let surface = self.window_id;
        let monitor = Monitor::current_mut(cx);
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        monitor.park_input();
        monitor.show_space(surface, &id);
        monitor.show_rex(surface);
        self.focus_rex(window, cx);
        true
    }
    /// Steps the selected pane inside the layout Rex published: toward a
    /// neighbour for a direction, or around the tab for next and previous
    /// pane. Rex keeps the layout and its own focus, so only this window's
    /// selection moves, and the pane it lands on takes keystrokes as a click
    /// does. False when the step lands nowhere, which leaves the selection be.
    #[cfg(any(target_os = "macos", target_os = "linux", test))]
    pub(crate) fn step_rex_pane(
        &mut self,
        command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = Monitor::try_current(cx).and_then(|monitor| {
            let drawn = monitor.drawn(self.window_id)?;
            drawn.space.stepped(drawn.key, command).cloned()
        });
        key.is_some_and(|key| self.select_rex_pane(&key, window, cx))
    }

    pub(crate) fn select_rex_pane(
        &mut self,
        key: &Key,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !Monitor::present(cx) {
            return false;
        }
        #[cfg(all(target_os = "macos", feature = "rex-terminal-preview"))]
        if let Some(shells) = &mut self.rex_terminal {
            return shells.focus(key, window, cx);
        }
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        if Monitor::current(cx).stale_device().is_some() {
            let surface = self.window_id;
            if !Monitor::current_mut(cx).select_known(key, surface) {
                return false;
            }
            self.focus_rex(window, cx);
            return true;
        }
        // Only the window already holding the attachment focuses its view: a
        // second window showing the same pane takes the attachment through
        // `request_rex_input` below, because `input_view` is the device's one
        // view and another window's keys must not focus it here.
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        if self.rex_pane_key(cx).as_ref() == Some(key)
            && Monitor::current(cx).surface_holder() == Some(self.window_id)
            && let Some(view) = Monitor::current(cx).input_view().cloned()
        {
            let surface = self.window_id;
            Monitor::current_mut(cx).take_surface(surface);
            window.focus(&view.read(cx).focus_handle().clone(), cx);
            return true;
        }
        if !self.preview_rex_pane(key, window, cx) {
            return false;
        }
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        self.request_rex_input(key, window, cx);
        true
    }

    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) fn resume_rex_input(
        &mut self,
        target: &str,
        key: Option<&Key>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.restore_rex_pane(Some(target), key, true, window, cx);
        if let Some(monitor) = Monitor::find_mut(Some(target), cx) {
            monitor.mark_replacement(key);
        }
    }

    /// Restores the pane `key` on `target`'s monitor, the device whose
    /// reconnect is landing, rather than on whichever device a second window
    /// put in front. `target` is `None` for a device with no saved address.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) fn restore_rex_pane(
        &mut self,
        target: Option<&str>,
        key: Option<&Key>,
        interactive: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let on_front =
            Monitor::try_current(cx).is_some_and(|monitor| monitor.device.as_deref() == target);
        let found = key.is_some_and(|key| {
            if interactive && on_front {
                self.select_rex_pane(key, window, cx)
            } else {
                self.preview_rex_pane_on(target, key, window, cx)
            }
        });
        if !found {
            // The target disappeared while reconnecting. Leave keyboard focus off all terminals.
            let surface = self.window_id;
            let Some(monitor) = Monitor::find_mut(target, cx) else {
                return;
            };
            monitor.clear(surface);
            monitor.show_rex(surface);
            self.focus_rex(window, cx);
        }
    }

    /// Puts a reconnected pane back on screen without taking the keyboard: a
    /// page the user opened while the request was pending keeps the keys
    /// until it closes.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) fn show_rex_pane(
        &mut self,
        target: Option<&str>,
        key: Option<&Key>,
        cx: &mut Context<Self>,
    ) {
        let surface = self.window_id;
        let Some(monitor) = Monitor::find_mut(target, cx) else {
            return;
        };
        let found = key.is_some_and(|key| monitor.select(key, surface));
        if !found {
            monitor.clear(surface);
            monitor.show_rex(surface);
        }
        cx.notify();
    }

    // CLI selection and passive checks must not create a data attachment.
    pub(crate) fn preview_rex_pane(
        &mut self,
        key: &Key,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let target = Monitor::try_current(cx).and_then(|monitor| monitor.device.clone());
        self.preview_rex_pane_on(target.as_deref(), key, window, cx)
    }

    /// Selects `key` on `target`'s monitor and shows this window's surface
    /// without opening an input attachment.
    fn preview_rex_pane_on(
        &mut self,
        target: Option<&str>,
        key: &Key,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let surface = self.window_id;
        let Some(monitor) = Monitor::find_mut(target, cx) else {
            return false;
        };
        if !monitor.select(key, surface) {
            return false;
        }
        self.focus_rex(window, cx);
        true
    }

    pub(super) fn focus_rex(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.pending_navigation = None;
        self.pending_toast = None;
        self.clear_pending_input();
        self.held_keys = Default::default();
        self.prefix_armed = false;
        self.resize_mode = false;
        self.discard_composition(cx);
        self.clear_retained_selection(cx);
        self.leave_core_group(cx);
        window.focus(&self.focus, cx);
        cx.notify();
    }
}
