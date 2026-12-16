// ABOUTME: Attaches and synchronizes visible Core terminal panes.
// ABOUTME: Leaves saved Core tabs untouched when the runtime feature is off.
//! Each herdr-core tab's panes as the window shows them: a view per pane,
//! the pane in use, and panes whose program ended. The layout itself is the
//! tab's, in the app's store, and every edit here goes through it.

use super::{CoreTerminalView, Mismatch, Start, TabPanes, fallback::Fallback, layout, worker};
use crate::{
    SpaceportWindow,
    browser::{Location, Scope, Store, Tab, TabId},
    window::Flash,
};
use gpui::{prelude::*, *};
use spaceport_backend::{Role, Size, TerminalId};
use spaceport_core_client::CoreBackend;
use spaceport_panes::{Axis, Direction};

pub(super) mod ending;

/// The size a terminal starts at, before its pane is laid out.
const FIRST_SIZE: (u16, u16) = (80, 24);

impl SpaceportWindow {
    /// Gives every pane of the focused workspace's herdr-core tabs a view,
    /// once the hub is connected, and drops the views of closed tabs and
    /// panes.
    pub(super) fn sync_core_views(&mut self, cx: &mut Context<Self>) {
        if !self.core_enabled() {
            return;
        }
        let Some(store) = cx.try_global::<Store>() else {
            self.core_terminals.views.clear();
            self.core_terminals.tabs.clear();
            return;
        };
        let terminals = &mut self.core_terminals;
        terminals.tabs.retain(|id, shown| {
            let Some(Location::CoreTerminal { panes, .. }) =
                store.get(*id).and_then(|tab| tab.location.as_ref())
            else {
                return false;
            };
            shown.follow(panes);
            true
        });
        let tabs = &terminals.tabs;
        terminals.views.retain(|(tab, terminal), _| {
            tabs.contains_key(tab)
                && layout(*tab, cx).is_some_and(|(panes, _)| panes.contains(terminal))
        });
        let Some((scope, workspace)) = self.active_browser_key(cx) else {
            return;
        };
        let mut missing: Vec<(TabId, TerminalId, Role)> = Vec::new();
        for tab in store.in_workspace(&scope, &workspace) {
            let Some(Location::CoreTerminal { panes, observe, .. }) = &tab.location else {
                continue;
            };
            self.core_terminals
                .tabs
                .entry(tab.id)
                .or_insert_with(|| TabPanes::new(panes.first().clone()));
            missing.extend(
                panes
                    .terminals()
                    .into_iter()
                    .filter(|terminal| {
                        // Legacy workspaces can mix panes from different Cores.
                        // Check each known driver before creating its worker.
                        if matches!(scope, Scope::Legacy(_))
                            && let Some(owner) = store.terminal_core(tab.id, terminal)
                            && let Some(backend) = self.core_terminals.hub.backend()
                            && backend.core().hello().core.id != owner
                        {
                            return false;
                        }
                        !self
                            .core_terminals
                            .views
                            .contains_key(&(tab.id, (*terminal).clone()))
                    })
                    .map(|terminal| {
                        let role = if *observe {
                            Role::Observer
                        } else {
                            Role::Active
                        };
                        (tab.id, terminal.clone(), role)
                    }),
            );
        }
        if missing.is_empty() {
            return;
        }
        // Restored tabs join a running core; only a command starts one.
        let Some(backend) = self.core_terminals.hub.backend().cloned() else {
            self.core_terminals.hub.connect(Start::Join);
            return;
        };
        if let Some(key) = self.selected_core_group() {
            match self.core_terminals.hub.backend_for(key.hub_core_id()) {
                Ok(_) => {}
                // Kept as it was: only identity is compared here, so a
                // connection to the group's own Core that dropped since the
                // group was read still attaches. Its panes fail to attach
                // and the next tick drops their views and rejoins.
                Err(Mismatch::Lost) => {}
                Err(Mismatch::Absent | Mismatch::Other) => return,
            }
        }
        let look = self.core_look();
        for (tab, terminal, role) in missing {
            let Ok(size) = Size::new(FIRST_SIZE.0, FIRST_SIZE.1) else {
                continue;
            };
            let link = match worker::spawn(backend.clone(), terminal.clone(), size, role) {
                Ok(link) => link,
                Err(error) => {
                    tracing::warn!(%error, "Could not start a herdr-core terminal worker");
                    continue;
                }
            };
            let painter = self.painter.clone();
            let look = look.clone();
            let observe = role == Role::Observer;
            let view = cx.new(|cx| {
                CoreTerminalView::new(terminal.clone(), link, look, painter, observe, cx)
            });
            self.core_terminals.views.insert((tab, terminal), view);
        }
        // The tab drew its placeholder; it shows the new views now.
        cx.notify();
    }

    /// Takes `backend`, a link a start made to the core it restarted
    /// (`super::heal`), as this computer's in place of the link to the old
    /// one, and drops what that link held. Every pane attaches again on the
    /// new core, as does the stand-in shell; the pane that held the keyboard
    /// asks for it back once its view is there. The old link may have ended
    /// before a poll saw it, so leaving its views to be noticed would leave
    /// them attached to a core nobody can reach.
    pub(super) fn adopt_local_core(
        &mut self,
        backend: CoreBackend,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        if let Some((tab, _)) = self.core_terminals.focused_pane(window, cx) {
            self.core_terminals.focus_wanted = Some(tab);
        }
        self.core_terminals.views.clear();
        if matches!(self.core_terminals.fallback, Fallback::Shown(_)) {
            self.core_terminals.fallback = Fallback::Off;
        }
        self.core_terminals.hub.adopt(backend);
        cx.notify();
    }

    /// Takes every pane's new screen, follows the pane the keyboard moved
    /// to, closes panes whose program ended, and titles each tab after its
    /// pane in use, as a Herdr tab is titled after its program.
    pub(super) fn poll_core_panes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some((tab, terminal)) = self.core_terminals.focused_pane(window, cx)
            && let Some(shown) = self.core_terminals.tabs.get_mut(&tab)
            && shown.active != terminal
        {
            shown.active = terminal;
            cx.notify();
        }
        let views: Vec<((TabId, TerminalId), Entity<CoreTerminalView>)> = self
            .core_terminals
            .views
            .iter()
            .map(|(key, view)| (key.clone(), view.clone()))
            .collect();
        let mut ended = Vec::new();
        for ((tab, terminal), view) in views {
            view.update(cx, |view, cx| view.poll(cx));
            if view.read(cx).ended() {
                ended.push((tab, terminal));
            }
        }
        for (tab, terminal) in ended {
            self.close_ended_core_pane(tab, &terminal, window, cx);
        }
        // A pane the user named titles its tab with that name, as the
        // program's title does when it sets one.
        let titles: Vec<(TabId, String)> = self
            .core_terminals
            .tabs
            .iter()
            .filter_map(|(tab, shown)| {
                let named = self
                    .core_terminals
                    .infos
                    .get(&shown.active)
                    .and_then(|info| info.labels.get(super::menu::NAME_LABEL))
                    .filter(|name| !name.is_empty());
                let title = match named {
                    Some(name) => name.clone(),
                    None => self
                        .core_terminals
                        .views
                        .get(&(*tab, shown.active.clone()))?
                        .read(cx)
                        .title()?
                        .to_owned(),
                };
                Some((*tab, title))
            })
            .collect();
        for (tab, title) in titles {
            let stale = cx
                .try_global::<Store>()
                .and_then(|store| store.get(tab))
                .is_some_and(|shown| shown.title != title);
            if stale {
                Store::update(cx, |store| store.visited(tab, None, Some(&title)));
            }
        }
    }

    #[cfg(test)]
    pub(super) fn place_split(
        &mut self,
        tab: TabId,
        at: &TerminalId,
        axis: Axis,
        new: TerminalId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        self.place_started_split(tab, at, axis, (new, None), window, cx)
    }

    /// Puts a started terminal beside `at` in `tab`, and gives it the
    /// keyboard. One that cannot be placed is ended rather than left
    /// behind, and the answer is false.
    pub(super) fn place_started_split(
        &mut self,
        tab: TabId,
        at: &TerminalId,
        axis: Axis,
        (new, core): (TerminalId, Option<&str>),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let placed = match self.core_terminals.tabs.contains_key(&tab) {
            true => Store::update(cx, |store| store.split_terminal(tab, at, axis, &new, core)),
            false => None,
        }
        .unwrap_or_else(|| Err(spaceport_panes::Error::Missing(at.clone())));
        if let Some(shown) = self.core_terminals.tabs.get_mut(&tab)
            && placed.is_ok()
        {
            shown.active = new.clone();
            shown.set_zoom(None);
        }
        if let Err(error) = placed {
            self.show_flash(Flash::warning(error.to_string()), cx);
            self.end_core_terminal(new);
            return false;
        }
        self.sync_core_views(cx);
        self.focus_core_terminal(tab, window, cx);
        true
    }

    /// Takes the pane of `terminal` out of `tab` now that its program ended,
    /// as a Herdr pane closes when its program exits. A pane left alone in
    /// its tab closes the tab, as the last pane of a close does, and a
    /// mirror's tab goes with the terminal it watched. Nothing is ended: the
    /// terminal's program is already gone, and the store's ending read finds
    /// it finished and sends no kill. A pane a chat is drawn over stays: the
    /// chat starts its agent again with the next prompt, so closing the pane
    /// would take the conversation and its composer with it.
    fn close_ended_core_pane(
        &mut self,
        tab: TabId,
        terminal: &TerminalId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.core_pane_has_chat(tab, terminal, cx) {
            return;
        }
        let alone =
            layout(tab, cx).is_some_and(|(panes, _)| panes.len() == 1 && panes.contains(terminal));
        if alone {
            self.close_browser_tab(tab, window, cx);
            return;
        }
        self.remove_core_pane(tab, terminal, window, cx);
    }

    /// Takes `terminal` out of `tab`'s panes. The pane beside it, or else
    /// the first, is the tab's pane in use after, and takes the keyboard when
    /// the closed one had it.
    pub(super) fn remove_core_pane(
        &mut self,
        tab: TabId,
        terminal: &TerminalId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let had_focus = self
            .core_terminals
            .views
            .get(&(tab, terminal.clone()))
            .is_some_and(|view| view.read(cx).focus_handle().is_focused(window));
        if !self.core_terminals.tabs.contains_key(&tab) {
            return false;
        }
        // The pane beside it, read before it leaves the tree.
        let removed = Store::update(cx, |store| {
            store.edit_panes(tab, |panes| {
                let next = [
                    Direction::Left,
                    Direction::Up,
                    Direction::Right,
                    Direction::Down,
                ]
                .into_iter()
                .find_map(|direction| panes.neighbor(terminal, direction));
                panes
                    .remove(terminal)
                    .then(|| next.unwrap_or_else(|| panes.first().clone()))
            })
        })
        .flatten();
        let (Some(next), Some(shown)) = (removed, self.core_terminals.tabs.get_mut(&tab)) else {
            return false;
        };
        if shown.zoomed.as_ref() == Some(terminal) {
            shown.zoomed = None;
            shown.zoom = crate::motion::Toggle::default();
        }
        if &shown.active == terminal {
            shown.active = next;
        }
        self.core_terminals.views.remove(&(tab, terminal.clone()));
        if had_focus {
            self.focus_core_terminal(tab, window, cx);
        }
        cx.notify();
        true
    }

    /// Moves `terminal` out of `from` and into `to`, beside its first pane, as
    /// one edit of the store so no tick sees the pane in both tabs or in
    /// neither. The terminal keeps running: only the tab holding it changes,
    /// and a tab of another Core group switches the window to that group so the
    /// pane lands somewhere it is seen. False, with both tabs as they were,
    /// when either cannot take it.
    pub(super) fn move_core_pane(
        &mut self,
        from: TabId,
        terminal: &TerminalId,
        to: TabId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if from == to {
            return false;
        }
        let Some((panes, mirror)) = layout(from, cx) else {
            return false;
        };
        // The last pane of a tab stays: only a tab holding another can give
        // one up. A mirror only watches what it shows.
        if mirror || panes.len() <= 1 || !panes.contains(terminal) {
            return false;
        }
        // The pane beside it in the tab it leaves, read before it leaves.
        let next = [
            Direction::Left,
            Direction::Up,
            Direction::Right,
            Direction::Down,
        ]
        .into_iter()
        .find_map(|direction| panes.neighbor(terminal, direction))
        .unwrap_or_else(|| panes.first().clone());
        // A destination tab of another group is shown before the pane arrives,
        // or show_core_pane lands on a strip this window is not showing.
        let to_group = cx
            .try_global::<Store>()
            .and_then(|store| store.get(to))
            .and_then(Tab::core_group);
        if let Some(key) = &to_group
            && self.selected_core_group() != Some(key)
            && !self.core_group_available(key, cx)
        {
            // The document write has confirmed; the disagreement that leaves,
            // the document holding a member the layout does not draw, holds
            // until the sidebar's ± rows repair it.
            return false;
        }
        let moved = Store::update(cx, |store| store.move_terminal(from, terminal, to));
        if !moved {
            return false;
        }
        if let Some(shown) = self.core_terminals.tabs.get_mut(&from) {
            if shown.zoomed.as_ref() == Some(terminal) {
                shown.zoomed = None;
                shown.zoom = crate::motion::Toggle::default();
            }
            if &shown.active == terminal {
                shown.active = next;
            }
        }
        // The pane keeps its view, and its worker with it: the terminal it
        // attached to is the same one, drawn by another tab.
        let view = self.core_terminals.views.remove(&(from, terminal.clone()));
        let shown = self
            .core_terminals
            .tabs
            .entry(to)
            .or_insert_with(|| TabPanes::new(terminal.clone()));
        shown.active = terminal.clone();
        shown.set_zoom(None);
        if let Some(view) = view {
            self.core_terminals
                .views
                .insert((to, terminal.clone()), view);
        }
        // The write confirmed by now, so a switch that fails leaves the same
        // disagreement: the layout waits for the sidebar's ± rows. Laying the
        // pane out on a strip this window is not showing is the failure this
        // switch exists to prevent. A destination already shown needs no
        // switch — re-running one would refuse on a stale observation and
        // report a failure for a move that succeeded.
        if let Some(key) = &to_group
            && self.selected_core_group() != Some(key)
            && !self.show_core_group(key, cx)
        {
            return false;
        }
        self.show_core_pane(to, terminal, window, cx);
        true
    }
}
