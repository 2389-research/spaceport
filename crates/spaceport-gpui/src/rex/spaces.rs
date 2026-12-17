// ABOUTME: Use Rex session, window and block IDs as workspace, tab and pane identities.
// ABOUTME: Keep each workspace's local selection across fresh server observations.
use super::*;
#[cfg(any(target_os = "macos", target_os = "linux", test))]
use crate::controls::Command;
use crate::{SpaceportWindow, notifications::safe_text};
use gpui::{Context, Window};
#[cfg(any(target_os = "macos", target_os = "linux", test))]
use spaceport_panes::{Direction, Rect};
use spaceport_rex_client::Session;

pub(crate) struct Space {
    pub(crate) id: Arc<str>,
    pub(crate) label: String,
    pub(crate) revision: u64,
    selected: usize,
    pub(crate) tabs: Vec<Tab>,
}

pub(crate) struct Tab {
    pub(crate) id: Option<Arc<str>>,
    index: usize,
    pub(crate) label: String,
    pub(crate) panes: Vec<Pane>,
    selected: usize,
}

pub(crate) struct Pane {
    pub(crate) key: Key,
    layer: usize,
    pub(crate) rect: [f32; 4],
    pub(crate) supported: bool,
}

impl Tab {
    pub(crate) fn key(&self) -> &Key {
        &self.current().key
    }
    pub(crate) fn current(&self) -> &Pane {
        &self.panes[self.selected]
    }
    fn holds(&self, key: &Key) -> bool {
        self.panes.iter().any(|pane| &pane.key == key)
    }
    fn show_pane(&mut self, key: &Key) -> bool {
        let Some(index) = self.panes.iter().position(|pane| &pane.key == key) else {
            return false;
        };
        self.selected = index;
        true
    }
    /// The pane `forward` places on: the next one in this tab, wrapping at
    /// either end as Herdr's next and previous pane do.
    #[cfg(any(target_os = "macos", target_os = "linux", test))]
    fn cycle(&self, forward: bool) -> Option<&Key> {
        let last = self.panes.len().checked_sub(1)?;
        let next = match forward {
            true if self.selected == last => 0,
            true => self.selected + 1,
            false if self.selected == 0 => last,
            false => self.selected - 1,
        };
        self.panes.get(next).map(|pane| &pane.key)
    }
    /// The pane beside the selected one toward `direction`: of those touching
    /// that edge, the one sharing most of it. Rex places the panes, so this
    /// reads its rectangles rather than a layout this window keeps.
    #[cfg(any(target_os = "macos", target_os = "linux", test))]
    fn beside(&self, direction: Direction) -> Option<&Key> {
        let from = rect(self.current());
        self.panes
            .iter()
            .filter(|pane| pane.key != self.current().key)
            .filter_map(|pane| {
                from.reach(&rect(pane), direction)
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
                    id: window.map(Into::into),
                    index: p.map_or(index, |p| p.window_index),
                    label: safe_text(title, 128),
                    panes: Vec::new(),
                    selected: 0,
                });
                let last = tabs.len() - 1;
                &mut tabs[last]
            };
            if p.is_some_and(|p| p.active_window) {
                active = Some(tab.index);
            }
            if p.is_some_and(|p| p.focused) {
                tab.selected = tab.panes.len();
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
            tab.selected = tab
                .panes
                .iter()
                .position(|p| p.key == key)
                .unwrap_or_default();
        }
        tabs.sort_by_key(|tab| (tab.id.is_none(), tab.index));
        let selected = tabs
            .iter()
            .position(|tab| Some(tab.index) == active)
            .unwrap_or_default();
        Self {
            id,
            label,
            revision: session.revision,
            selected,
            tabs,
        }
    }

    pub(super) fn select(&mut self, key: &Key) -> bool {
        for (index, tab) in self.tabs.iter_mut().enumerate() {
            if tab.show_pane(key) {
                self.selected = index;
                return true;
            }
        }
        false
    }

    /// Keep the pane the user picked in every tab, and the tab they were
    /// looking at, from the roster this one replaces. A block that moved to
    /// another window or left the session is not the remembered one, so its
    /// window keeps the server's focus instead of handing it to a neighbour.
    pub(super) fn restore(&mut self, previous: &Space) {
        let remembered: Vec<(usize, Key)> = previous
            .tabs
            .iter()
            .filter_map(|old| self.same_tab(old).map(|index| (index, old.key().clone())))
            .collect();
        for (index, key) in remembered {
            self.tabs[index].show_pane(&key);
        }
        if let Some(old) = previous.tab() {
            let kept = self.same_tab(old).or_else(|| match old.id {
                // The block left its window, but the window still holds splits.
                Some(_) => self.tabs.iter().position(|tab| tab.id == old.id),
                None => None,
            });
            if let Some(index) = kept {
                self.selected = index;
            }
        }
    }

    /// A detached block keeps a window-less tab of its own, so its remembered
    /// block tells those tabs apart where a window ID cannot.
    fn same_tab(&self, old: &Tab) -> Option<usize> {
        self.tabs
            .iter()
            .position(|tab| tab.id == old.id && tab.holds(old.key()))
    }

    pub(crate) fn tab(&self) -> Option<&Tab> {
        self.tabs.get(self.selected)
    }
    pub(crate) fn key(&self) -> Option<&Key> {
        self.tab().map(Tab::key)
    }
    /// The pane a focus step selects. A direction takes the pane beside the
    /// selected one; next and previous pane go around the tab. Nothing else is
    /// a step, and a tab holding one pane has nowhere to go.
    #[cfg(any(target_os = "macos", target_os = "linux", test))]
    fn stepped(&self, command: Command) -> Option<&Key> {
        let tab = self.tab()?;
        match command {
            Command::NextPane => tab.cycle(true),
            Command::PreviousPane => tab.cycle(false),
            Command::FocusLeft => tab.beside(Direction::Left),
            Command::FocusRight => tab.beside(Direction::Right),
            Command::FocusUp => tab.beside(Direction::Up),
            Command::FocusDown => tab.beside(Direction::Down),
            _ => None,
        }
    }
}

impl Monitor {
    pub(crate) fn space(&self) -> Option<&Space> {
        if !self.visible() {
            return None;
        }
        let spaces = &self.observation.as_ref()?.spaces;
        spaces
            .iter()
            .find(|s| Some(&s.id) == self.selected.as_ref())
    }
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) fn stale_device(&self) -> Option<&str> {
        self.device
            .as_deref()
            .filter(|_| self.health == Health::Stale)
    }
    fn contains(&self, key: &Key) -> bool {
        self.observation
            .as_ref()
            .is_some_and(|o| o.rows.iter().any(|row| &row.key == key))
    }
    fn show_rex(&mut self, surface: gpui::WindowId) {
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
        let Some(space) = self
            .observation
            .as_mut()
            .and_then(|o| o.spaces.iter_mut().find(|s| s.id == key.0))
        else {
            return false;
        };
        if !space.select(key) {
            return false;
        }
        self.selected = Some(space.id.clone());
        true
    }

    /// The pane this device points at, whether or not a window shows it: what
    /// a launch restores without giving the device a surface.
    #[cfg(all(test, any(target_os = "macos", target_os = "linux")))]
    pub(crate) fn selected_pane(&self) -> Option<&Key> {
        let space = self
            .observation
            .as_ref()?
            .spaces
            .iter()
            .find(|space| Some(&space.id) == self.selected.as_ref())?;
        space.key()
    }

    pub(super) fn select(&mut self, key: &Key, surface: gpui::WindowId) -> bool {
        if self.health != Health::Live {
            return false;
        }
        self.select_known(key, surface)
    }

    fn select_known(&mut self, key: &Key, surface: gpui::WindowId) -> bool {
        let Some(space) = self
            .observation
            .as_mut()
            .and_then(|o| o.spaces.iter_mut().find(|s| s.id == key.0))
        else {
            return false;
        };
        if !space.select(key) {
            return false;
        }
        self.selected = Some(space.id.clone());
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
        Some(&cx.try_global::<Monitor>()?.space()?.id)
    }
    pub(crate) fn rex_pane_key(&self, cx: &App) -> Option<Key> {
        if !self.rex_visible(cx) {
            return None;
        }
        cx.try_global::<Monitor>()?.space()?.key().cloned()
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
            let monitor = cx.global_mut::<Monitor>();
            monitor.selected = None;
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
        if matches.next().is_some() || monitor.health != Health::Live || !monitor.samples_screens()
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
        let owns = Monitor::find(Some(target), cx)
            .is_some_and(|m| m.contains(key) && m.health == Health::Live && m.samples_screens());
        owns && Monitor::foreground(Some(target), cx) && self.preview_rex_pane(key, window, cx)
    }

    pub(crate) fn select_rex_space(
        &mut self,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(monitor) = cx.try_global::<Monitor>() else {
            return false;
        };
        let Some(space) = monitor
            .observation
            .as_ref()
            .and_then(|o| o.spaces.iter().find(|s| s.id.as_ref() == id))
        else {
            return false;
        };
        if let Some(key) = space.key().cloned() {
            return self.select_rex_pane(&key, window, cx);
        }
        if !matches!(monitor.health, Health::Live | Health::Stale) {
            return false;
        }
        #[cfg(all(target_os = "macos", feature = "rex-terminal-preview"))]
        if self.rex_terminal.is_some() {
            return false;
        }
        let id = space.id.clone();
        let surface = self.window_id;
        let monitor = cx.global_mut::<Monitor>();
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        monitor.park_input();
        monitor.selected = Some(id);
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
        let key = cx
            .try_global::<Monitor>()
            .and_then(|monitor| monitor.space()?.stepped(command).cloned());
        key.is_some_and(|key| self.select_rex_pane(&key, window, cx))
    }

    pub(crate) fn select_rex_pane(
        &mut self,
        key: &Key,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !cx.has_global::<Monitor>() {
            return false;
        }
        #[cfg(all(target_os = "macos", feature = "rex-terminal-preview"))]
        if let Some(shells) = &mut self.rex_terminal {
            return shells.focus(key, window, cx);
        }
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        if cx.global::<Monitor>().stale_device().is_some() {
            let surface = self.window_id;
            if !cx.global_mut::<Monitor>().select_known(key, surface) {
                return false;
            }
            self.focus_rex(window, cx);
            return true;
        }
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        if self.rex_pane_key(cx).as_ref() == Some(key)
            && let Some(view) = cx.global::<Monitor>().input_view().cloned()
        {
            let surface = self.window_id;
            cx.global_mut::<Monitor>().take_surface(surface);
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
        key: Option<&Key>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.restore_rex_pane(key, true, window, cx);
        // A second read loss before the first frame still belongs to this recovery.
        let monitor = cx.global_mut::<Monitor>();
        if monitor.input_view().is_some() {
            monitor.terminal_attempt = 1;
        }
    }

    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) fn restore_rex_pane(
        &mut self,
        key: Option<&Key>,
        interactive: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let found = key.is_some_and(|key| {
            if interactive {
                self.select_rex_pane(key, window, cx)
            } else {
                self.preview_rex_pane(key, window, cx)
            }
        });
        if !found {
            // The target disappeared while reconnecting. Leave keyboard focus off all terminals.
            let surface = self.window_id;
            let monitor = cx.global_mut::<Monitor>();
            monitor.selected = None;
            monitor.show_rex(surface);
            self.focus_rex(window, cx);
        }
    }

    /// Puts a reconnected pane back on screen without taking the keyboard: a
    /// page the user opened while the request was pending keeps the keys
    /// until it closes.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) fn show_rex_pane(&mut self, key: Option<&Key>, cx: &mut Context<Self>) {
        let surface = self.window_id;
        let found = key.is_some_and(|key| cx.global_mut::<Monitor>().select(key, surface));
        if !found {
            let monitor = cx.global_mut::<Monitor>();
            monitor.selected = None;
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
        let surface = self.window_id;
        if !cx.global_mut::<Monitor>().select(key, surface) {
            return false;
        }
        self.focus_rex(window, cx);
        true
    }

    fn focus_rex(&mut self, window: &mut Window, cx: &mut Context<Self>) {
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
