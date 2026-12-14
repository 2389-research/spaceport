// ABOUTME: Use Rex session, window and block IDs as workspace, tab and pane identities.
// ABOUTME: Keep each workspace's local selection across fresh server observations.
use super::*;
use crate::{SpaceportWindow, notifications::safe_text};
use gpui::{Context, Window};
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
            if let Some(pane) = tab.panes.iter().position(|p| p.key == *key) {
                self.selected = index;
                tab.selected = pane;
                return true;
            }
        }
        false
    }
    pub(crate) fn tab(&self) -> Option<&Tab> {
        self.tabs.get(self.selected)
    }
    pub(crate) fn key(&self) -> Option<&Key> {
        self.tab().map(Tab::key)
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
    fn show_rex(&mut self) {
        if self.view == View::Herdr {
            self.view = View::Rex;
        }
    }

    pub(super) fn select(&mut self, key: &Key) -> bool {
        if self.health != Health::Live {
            return false;
        }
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
        self.show_rex();
        true
    }
}

impl SpaceportWindow {
    pub(crate) fn rex_space_id<'a>(&'a self, cx: &'a App) -> Option<&'a str> {
        Some(&cx.try_global::<Monitor>()?.space()?.id)
    }
    pub(crate) fn rex_pane_key(&self, cx: &App) -> Option<Key> {
        cx.try_global::<Monitor>()?.space()?.key().cloned()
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
        if monitor.health != Health::Live {
            return false;
        }
        #[cfg(all(target_os = "macos", feature = "rex-terminal-preview"))]
        if self.rex_terminal.is_some() {
            return false;
        }
        let id = space.id.clone();
        let monitor = cx.global_mut::<Monitor>();
        monitor.selected = Some(id);
        monitor.show_rex();
        self.focus_rex(window, cx);
        true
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
        if !cx.global_mut::<Monitor>().select(key) {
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
