// ABOUTME: Hold each window's own place in one device's roster.
// ABOUTME: A window draws the workspace it picked, never the one another window picked.
//! One device's roster is observed once, but two of its windows may show two
//! different workspaces at the same time. What a window shows therefore cannot
//! live on the device: it lives in a [`Selection`] per window, keyed by the
//! window that draws it, and every read names the window it answers for.
use super::{
    Key, Monitor,
    spaces::{Pane, Space, Tab},
};
use std::sync::Arc;

/// One pick a window made: the tab it was on, and the block it picked there.
#[derive(Clone)]
struct Pick {
    /// The tab's server window ID, which is how a pick whose block left the
    /// roster still names the tab to come back to. Absent for a detached
    /// block's own window-less tab, which only its block tells apart.
    tab: Option<Arc<str>>,
    pane: Key,
}

/// Where one window stands inside one device's roster: the workspace it shows
/// and the block it picked in each tab it visited. The tab follows the pane, so
/// a window holds no index into a list the server may reorder, and its picks
/// stand through every fresh roster without being copied forward.
#[derive(Clone, Default)]
pub(crate) struct Selection {
    /// The picks this place made, oldest first: one per tab, replaced when the
    /// window picks again in that tab, so the list is bounded by the tabs of
    /// the roster.
    picked: Vec<Pick>,
    /// The workspace this place shows. Absent shows none, and a workspace the
    /// roster dropped is never replaced by another.
    space: Option<Arc<str>>,
}

/// A window that draws one device's surface, and the place it holds in that
/// device's roster. A window that only claimed the surface holds no place of
/// its own yet and draws the device's.
pub(super) struct Surface {
    pub(super) selection: Option<Selection>,
    pub(super) window: gpui::WindowId,
}

/// What one window draws of a device's roster: the workspace, the tab in it and
/// the pane in that tab. All of them resolve from the same place, so a caller
/// never mixes one window's workspace with another window's tab.
#[derive(Clone, Copy)]
pub(crate) struct Drawn<'a> {
    pub(crate) key: &'a Key,
    pub(crate) pane: &'a Pane,
    pub(crate) space: &'a Space,
    pub(crate) tab: &'a Tab,
}

impl Selection {
    /// The workspace this place shows, once it has one.
    pub(super) fn space(&self) -> Option<&Arc<str>> {
        self.space.as_ref()
    }

    /// Points a place with nothing picked yet at `space`, which is where a
    /// fresh roster leaves a device no window has moved.
    pub(super) fn start_at(&mut self, space: Option<Arc<str>>) {
        self.space = space;
    }

    /// Records `pane` as the pick of its own tab, replacing an earlier pick in
    /// that tab. A place holds one pick per tab, so a window that picked in two
    /// window-less tabs keeps the later one.
    pub(super) fn show(&mut self, pane: &Key, tab: Option<&Arc<str>>) {
        self.picked.retain(|pick| pick.tab.as_ref() != tab);
        self.picked.push(Pick {
            tab: tab.cloned(),
            pane: pane.clone(),
        });
    }

    /// The tab this place shows of `space`: the one holding its newest pick the
    /// roster still has, else the tab that pick came from while that tab is
    /// still there, else the tab the server had active.
    fn tab<'a>(&'a self, space: &'a Space) -> Option<&'a Tab> {
        for pick in self.picked.iter().rev() {
            if let Some(tab) = space.tabs.iter().find(|tab| tab.holds(&pick.pane)) {
                return Some(tab);
            }
        }
        // A block that left the roster is not the remembered one, so its tab
        // keeps the focus the server reports instead of handing it to a
        // neighbour.
        self.picked
            .iter()
            .rev()
            .filter_map(|pick| pick.tab.as_ref())
            .find_map(|id| space.tabs.iter().find(|tab| tab.id.as_ref() == Some(id)))
            .or_else(|| space.tab())
    }

    /// The pane this place shows of `tab`: its newest pick there the tab still
    /// holds, else the pane the server focused.
    pub(super) fn key<'a>(&'a self, tab: &'a Tab) -> &'a Key {
        self.picked
            .iter()
            .rev()
            .find(|pick| tab.holds(&pick.pane))
            .map_or_else(|| tab.key(), |pick| &pick.pane)
    }
}

impl Monitor {
    /// Whether `window` holds this device's surface, whether or not the
    /// device is showing it. A window that already holds it keeps it, and a
    /// device's own retry lands in a holder rather than taking a surface from
    /// another window.
    pub(crate) fn holds(&self, window: gpui::WindowId) -> bool {
        self.surfaces.iter().any(|surface| surface.window == window)
    }

    /// Whether `window` draws this device's surface.
    pub(crate) fn shows(&self, window: gpui::WindowId) -> bool {
        self.visible() && self.holds(window)
    }

    /// Whether any window draws this device, which is what makes its screens
    /// worth sampling at all.
    pub(crate) fn drawn_by_any(&self) -> bool {
        !self.surfaces.is_empty()
    }

    /// What `window` holds in the roster, whatever the device's own view is:
    /// the place it picked, else the place the device itself holds. A window
    /// that is about to show the device reads this to know what it would draw.
    pub(super) fn held(&self, window: gpui::WindowId) -> Option<Drawn<'_>> {
        self.on_place(self.place(window)?)
    }

    /// What `window` draws, resolved from its own place in the roster. A
    /// device showing Herdr draws nothing, so this answers nothing either.
    pub(crate) fn drawn(&self, window: gpui::WindowId) -> Option<Drawn<'_>> {
        if !self.visible() {
            return None;
        }
        self.held(window)
    }

    /// What the app reports for this device where no window names one: the
    /// place of the window that picked last, else the device's own. A quit
    /// saves from this, and so does a control reply that names no window.
    pub(crate) fn shown(&self) -> Option<Drawn<'_>> {
        match self.surfaces.last().map(|surface| surface.window) {
            Some(window) => self.on_place(self.place(window)?),
            None => self.on_place(&self.own),
        }
    }

    /// What every window drawing this device draws, so a device whose windows
    /// show two workspaces samples both their tabs.
    pub(crate) fn drawn_windows(&self) -> impl Iterator<Item = Drawn<'_>> + '_ {
        self.surfaces
            .iter()
            .filter_map(|surface| self.drawn(surface.window))
    }

    /// The workspace `window` draws.
    pub(crate) fn space(&self, window: gpui::WindowId) -> Option<&Space> {
        Some(self.drawn(window)?.space)
    }

    fn on_place<'a>(&'a self, place: &'a Selection) -> Option<Drawn<'a>> {
        let spaces = &self.observation.as_ref()?.spaces;
        let space = spaces
            .iter()
            .find(|space| Some(&space.id) == place.space())?;
        let tab = place.tab(space)?;
        let key = place.key(tab);
        let pane = tab.panes.iter().find(|pane| &pane.key == key)?;
        Some(Drawn {
            key,
            pane,
            space,
            tab,
        })
    }

    /// The place `window` holds, or the device's own while it has picked none.
    pub(super) fn place(&self, window: gpui::WindowId) -> Option<&Selection> {
        Some(
            self.surfaces
                .iter()
                .find(|s| s.window == window)
                .and_then(|surface| surface.selection.as_ref())
                // A window that has picked nothing draws the place the device
                // itself holds, which is where a launch left it.
                .unwrap_or(&self.own),
        )
    }

    /// The pane `window` shows in `tab`: the split it left there, else the one
    /// the server focused, which is what clicking that tab selects.
    pub(crate) fn pane_in<'a>(&'a self, window: gpui::WindowId, tab: &'a Tab) -> Option<&'a Key> {
        Some(self.place(window)?.key(tab))
    }

    /// The pane `window` shows in `space`: the split it left there, else the
    /// pane the server focused in the tab it would show. A workspace the
    /// window never opened therefore takes the server's focus.
    pub(crate) fn pane_in_space(&self, window: gpui::WindowId, space: &Space) -> Option<Key> {
        let place = self.place(window)?;
        let tab = place.tab(space)?;
        Some(place.key(tab).clone())
    }

    /// The tab the roster files `key` in, and that tab's server window ID.
    pub(super) fn tab_of(&self, key: &Key) -> Option<Option<Arc<str>>> {
        let space = self
            .observation
            .as_ref()?
            .spaces
            .iter()
            .find(|space| space.id == key.0)?;
        space
            .tabs
            .iter()
            .find(|tab| tab.holds(key))
            .map(|tab| tab.id.clone())
    }

    /// The place `window` holds, which a window takes by drawing the surface.
    /// A window that draws last stands last, so it is the one a reader without
    /// a window reports.
    fn place_mut(&mut self, window: gpui::WindowId) -> &mut Option<Selection> {
        if let Some(index) = self.surfaces.iter().position(|s| s.window == window) {
            let surface = self.surfaces.remove(index);
            self.surfaces.push(surface);
        } else {
            self.surfaces.push(Surface {
                selection: None,
                window,
            });
        }
        let last = self.surfaces.len() - 1;
        &mut self.surfaces[last].selection
    }

    /// Records that `window` picked `key`, and says whether the roster holds
    /// it: a pick it does not have changes nothing.
    pub(crate) fn pick(&mut self, window: gpui::WindowId, key: &Key) -> bool {
        let Some(tab) = self.tab_of(key) else {
            return false;
        };
        let place = self
            .place_mut(window)
            .get_or_insert_with(Selection::default);
        place.space = Some(key.0.clone());
        place.show(key, tab.as_ref());
        true
    }

    /// Shows `window` in the workspace `id` with no pane picked, which is what
    /// a workspace the roster lists but has not opened yet looks like.
    pub(crate) fn show_space(&mut self, window: gpui::WindowId, id: &Arc<str>) -> bool {
        let known = self
            .observation
            .as_ref()
            .is_some_and(|o| o.spaces.iter().any(|space| &space.id == id));
        if !known {
            return false;
        }
        *self.place_mut(window) = Some(Selection {
            picked: Vec::new(),
            space: Some(id.clone()),
        });
        true
    }

    /// Lets go of what `window` picked, so it draws the surface with nothing in
    /// it: what a window that found no pane to show leaves behind.
    pub(crate) fn clear(&mut self, window: gpui::WindowId) {
        *self.place_mut(window) = Some(Selection::default());
    }

    /// Gives `window` the device's surface when no window draws it, which is
    /// how a window opening after the last one closed brings a device back on
    /// screen where it was left.
    pub(crate) fn claim_unheld(&mut self, window: gpui::WindowId) {
        if self.surfaces.is_empty() {
            self.place_mut(window);
        }
    }

    /// Gives the streams of another window back to the server when `window`
    /// takes the surface: those views belong to frames that window no longer
    /// draws, so they are not reused here. A device holds one input attachment,
    /// so the window that picked last is the one whose keys reach the shell.
    pub(crate) fn take_surface(&mut self, window: gpui::WindowId) {
        if self.surface_holder().is_some_and(|held| held != window) {
            self.release_streams();
        }
        self.place_mut(window);
    }

    /// Gives `window`'s hold on every device back to the fleet, so a window
    /// that closed while another device was in front does not leave a dead
    /// entry on the device it held behind it.
    pub(crate) fn release_window_everywhere(window: gpui::WindowId, cx: &mut gpui::App) {
        let targets: Vec<Option<String>> = Self::all(cx)
            .into_iter()
            .map(|monitor| monitor.device.as_deref().map(str::to_owned))
            .collect();
        for target in targets {
            if let Some(monitor) = Self::find_mut(target.as_deref(), cx) {
                monitor.release_window(window);
            }
        }
    }

    /// Gives the surface back only if `window` was one of the windows holding
    /// it, which is what a closing window asks.
    pub(crate) fn release_window(&mut self, window: gpui::WindowId) {
        let Some(index) = self.surfaces.iter().position(|s| s.window == window) else {
            return;
        };
        let surface = self.surfaces.remove(index);
        if self.surfaces.is_empty() {
            // Nothing draws this device any more, so nothing types into it or
            // samples it. The device keeps the place the last window held, and
            // its sessions stay where they are.
            if let Some(selection) = surface.selection {
                self.own = selection;
            }
            self.release_streams();
        } else if self.surface_holder() == Some(window) {
            self.release_streams();
        }
    }

    /// The window holding the input attachment, when one does.
    pub(super) fn surface_holder(&self) -> Option<gpui::WindowId> {
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        return self.input.surface();
        #[cfg(not(any(target_os = "macos", target_os = "linux")))]
        None
    }
}
