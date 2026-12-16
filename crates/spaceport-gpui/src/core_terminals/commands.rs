// ABOUTME: Routes focused Core pane commands to native terminal operations.
// ABOUTME: Keeps split requests bounded and preserves pane navigation.
//! The window's pane commands, run on a herdr-core tab's panes while one
//! holds the keyboard: split, move focus, swap, resize, equalize, zoom, and
//! close. The same shortcuts work on Herdr panes, so a herdr-core tab
//! handles them here rather than letting them reach Herdr.

use super::{Purpose, TabPanes, layout};
use crate::{
    SpaceportWindow,
    browser::{Location, Store, TabId},
    controls::Command,
    i18n::{Localize, fl},
    window::Flash,
};
use gpui::{App, Context, Window};
use spaceport_backend::TerminalId;
use spaceport_panes::{Axis, Direction, Panes};

/// What closing a Core pane did about the terminal it ran: a close that took
/// the pane out of its tab may have asked nothing of any Core.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CloseEnd {
    /// The end went out to the Core that ran the terminal, or the tab closed
    /// and the store took its proven terminal to end, retrying.
    Ended,
    /// The pane closed here and its terminal runs on: a mirror, a pane the
    /// store could not prove, or a Core this window could not reach.
    Running,
}

impl SpaceportWindow {
    /// Runs `command` on the focused herdr-core tab's panes. False when no
    /// herdr-core pane has the keyboard or the command is not a pane's, so
    /// the window runs it as usual.
    pub(crate) fn core_pane_command(
        &mut self,
        command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let focused = self.core_terminals.focused_pane(window, cx);
        // A pane closes through the confirmation a Herdr pane's close goes
        // through, so a running program is not ended unasked. A chat holds its
        // pane's close the same way once the store proves the Core that ran it.
        if command == Command::ClosePane
            && let Some((tab, terminal)) = self.close_target(focused.clone(), window, cx)
        {
            return self.core_close_command(tab, &terminal, window, cx);
        }
        let Some((tab, terminal)) = focused.or_else(|| self.focused_core_chat(window, cx)) else {
            return false;
        };
        let (Some(shown), Some((panes, observe))) =
            (self.core_terminals.tabs.get_mut(&tab), layout(tab, cx))
        else {
            return false;
        };
        // A mirror only watches: it moves focus and zooms, never splits.
        if observe && matches!(command, Command::SplitRight | Command::SplitDown) {
            return true;
        }
        let direction = |command: Command| match command {
            Command::FocusLeft | Command::ResizeLeft | Command::SwapLeft => Some(Direction::Left),
            Command::FocusRight | Command::ResizeRight | Command::SwapRight => {
                Some(Direction::Right)
            }
            Command::FocusUp | Command::ResizeUp | Command::SwapUp => Some(Direction::Up),
            Command::FocusDown | Command::ResizeDown | Command::SwapDown => Some(Direction::Down),
            _ => None,
        };
        match command {
            Command::SplitRight | Command::SplitDown => {
                let axis = match command {
                    Command::SplitRight => Axis::Row,
                    _ => Axis::Column,
                };
                if let Err(error) = self.start_core_program(
                    Purpose::Split {
                        tab,
                        at: terminal,
                        axis,
                    },
                    spaceport_backend::Spawn::default(),
                    cx,
                ) {
                    self.show_flash(Flash::warning(error.localize()), cx);
                }
            }
            Command::FocusLeft | Command::FocusRight | Command::FocusUp | Command::FocusDown => {
                let Some(next) =
                    direction(command).and_then(|direction| panes.neighbor(&terminal, direction))
                else {
                    return true;
                };
                // Moving on from a zoomed pane shows the split again.
                if shown.zoom.is_open() {
                    shown.set_zoom(None);
                }
                shown.active = next;
                self.focus_core_terminal(tab, window, cx);
                cx.notify();
            }
            // The pane in use trades places with its neighbor and keeps the
            // keyboard, as Herdr's directional swaps do.
            Command::SwapLeft | Command::SwapRight | Command::SwapUp | Command::SwapDown => {
                let other =
                    direction(command).and_then(|direction| panes.neighbor(&terminal, direction));
                if let Some(other) = other {
                    swap_core_pane(shown, tab, terminal, other, cx);
                }
            }
            Command::EqualizeSplits => {
                Store::update(cx, |store| store.edit_panes(tab, |panes| panes.equalize()));
            }
            Command::ResizeLeft
            | Command::ResizeRight
            | Command::ResizeUp
            | Command::ResizeDown => {
                if let Some(direction) = direction(command) {
                    // The store's change redraws every window that shows it.
                    Store::update(cx, |store| {
                        store.edit_panes(tab, |panes| panes.resize(&terminal, direction))
                    });
                }
            }
            Command::Zoom => {
                if panes.len() > 1 {
                    let zoom = (!shown.zoom.is_open()).then_some(terminal);
                    shown.set_zoom(zoom);
                    cx.notify();
                }
            }
            Command::MirrorCorePane => self.mirror_core_pane(tab, terminal, window, cx),
            // A chat over a pane the store cannot prove closes directly. Its
            // last pane closes with the tab.
            Command::ClosePane if panes.len() > 1 => {
                self.close_core_pane(tab, &terminal, window, cx);
            }
            _ => return false,
        }
        true
    }

    /// The pane a `ClosePane` asks about: the one holding the keyboard, or the
    /// one a chat holds while the store proves the Core that ran its terminal.
    /// None for a chat over a pane it cannot prove, whose close ends nothing.
    fn close_target(
        &self,
        focused: Option<(TabId, TerminalId)>,
        window: &Window,
        cx: &App,
    ) -> Option<(TabId, TerminalId)> {
        match focused {
            Some(pane) => Some(pane),
            None => self
                .focused_core_chat(window, cx)
                .filter(|(tab, terminal)| self.core_pane_end(*tab, terminal, cx).is_some()),
        }
    }

    /// Runs a close on the Core pane `terminal` of `tab`, wherever it was asked
    /// from: a mirror stops watching, and a driving pane asks through the
    /// confirmation a Herdr pane's close goes through, its last one included,
    /// since that asks before the tab closes. False only for a mirror's last
    /// pane, which has no terminal of its own to end: the caller closes the tab.
    pub(super) fn core_close_command(
        &mut self,
        tab: TabId,
        terminal: &TerminalId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some((panes, observe)) = layout(tab, cx) else {
            return false;
        };
        if observe {
            // A mirror's pane stops watching; the terminal runs on.
            if panes.len() <= 1 {
                return false;
            }
            self.remove_core_pane(tab, terminal, window, cx);
            return true;
        }
        self.open_core_close(tab, terminal, window, cx);
        true
    }

    /// Closes a pane, ending its terminal only on the Core that ran it. The
    /// last pane closes as its tab does, whose store queues the ends it may
    /// take. None when the tab no longer holds `terminal`, so a dialog opened
    /// over the pane closes nothing.
    pub(crate) fn close_core_pane(
        &mut self,
        tab: TabId,
        terminal: &TerminalId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<CloseEnd> {
        let (panes, _) = layout(tab, cx)?;
        if !panes.contains(terminal) {
            return None;
        }
        // The store loses the pane's owner on removal. A mirror has no owner.
        let proof = self.core_pane_end(tab, terminal, cx);
        if panes.len() <= 1 {
            // The tab's close queues only the ends its store will take, which
            // it must be asked before the tab leaves the store.
            let queues = cx.try_global::<Store>().is_some_and(|store| {
                store
                    .get(tab)
                    .is_some_and(|shown| store.will_queue_end(shown, terminal))
            });
            self.close_browser_tab(tab, window, cx);
            return Some(match queues {
                true => CloseEnd::Ended,
                false => CloseEnd::Running,
            });
        }
        if !self.remove_core_pane(tab, terminal, window, cx) {
            return Some(CloseEnd::Running);
        }
        Some(if self.end_core_pane(proof) {
            CloseEnd::Ended
        } else {
            CloseEnd::Running
        })
    }

    /// Opens a watch-only view of `terminal` in a new tab of `tab`'s
    /// workspace, which a second group can show beside the first.
    pub(super) fn mirror_core_pane(
        &mut self,
        tab: TabId,
        terminal: TerminalId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((scope, workspace)) = cx
            .try_global::<Store>()
            .and_then(|store| store.get(tab))
            .map(|shown| (shown.scope.clone(), shown.workspace_id.clone()))
        else {
            return;
        };
        let location = Location::CoreTerminal {
            panes: Panes::single(terminal),
            observe: true,
            name: None,
        };
        let Some(id) = Store::update(cx, |store| {
            store.open(scope, &workspace, Some(location), None)
        }) else {
            self.show_flash(
                crate::browser::tab_open_failure(cx, fl!("core-terminals-too-many-tabs")),
                cx,
            );
            return;
        };
        self.sync_core_views(cx);
        self.show_browser_tab(id, window, cx);
    }
}

/// Trades the pane in use with its neighbour `other` on a herdr-core tab,
/// keeping the keyboard on the moved pane, as Herdr's directional swaps do.
fn swap_core_pane(
    shown: &mut TabPanes,
    tab: TabId,
    terminal: TerminalId,
    other: TerminalId,
    cx: &mut Context<SpaceportWindow>,
) {
    // A zoomed tab shows one pane, so it lifts first: a swap behind it
    // would move panes the user cannot see.
    if shown.zoom.is_open() {
        shown.set_zoom(None);
        cx.notify();
    }
    // The store's change redraws every window that shows it.
    Store::update(cx, |store| {
        store.edit_panes(tab, |panes| panes.swap(&terminal, &other))
    });
}
