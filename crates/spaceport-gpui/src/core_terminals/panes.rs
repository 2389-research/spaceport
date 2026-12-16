// ABOUTME: Lists every herdr-core pane a window can address, once.
// ABOUTME: Pairs each tab's panes and the stand-in shell with the owner holding it.
//! Every pane this window can address, listed once: the panes of the
//! herdr-core tabs it shows — the ones it drives and the ones that only watch
//! — and the stand-in shell shown in place of Herdr 1, which is no tab. A
//! chat's targets, the sidebar's rows, Go To's rows and a pane's label all
//! read this one list, so a pane holding an agent is reachable through all of
//! them or none. Before, each caller walked its own subset: the shell was in
//! none of them, so a chat in it could not be found and its agent showed no
//! status anywhere.

use super::{CoreTerminalView, CoreTerminals, layout};
use crate::browser::TabId;
use gpui::{App, Entity, FocusHandle};
use spaceport_backend::{TerminalId, TerminalInfo};

/// Who holds a pane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PaneOwner {
    /// The tab whose pane tree holds it.
    Tab(TabId),
    /// The stand-in shell the window shows in place of Herdr 1.
    Shell,
}

/// One pane this window can address: its terminal, what herdr-core last
/// reported of it, and who holds it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct CorePane<'a> {
    /// Whether the window types into the terminal rather than only watching
    /// it. The shell is driven: the window's own worker holds its keys.
    pub(crate) drives: bool,
    /// None until herdr-core reports the terminal, and for a terminal of
    /// another machine this core added, which it never reports.
    pub(crate) info: Option<&'a TerminalInfo>,
    pub(crate) owner: PaneOwner,
    pub(crate) terminal: &'a TerminalId,
}

impl CoreTerminals {
    /// Every pane this window can address: each herdr-core tab's panes, and
    /// the stand-in shell while the window shows one.
    pub(crate) fn panes<'a>(&'a self, cx: &'a App) -> impl Iterator<Item = CorePane<'a>> + 'a {
        let tabs = self.tabs.keys().filter_map(move |tab| {
            // Another window may have closed the tab since this one's tick.
            let (panes, observe) = layout(*tab, cx)?;
            Some((*tab, !observe, panes.terminals()))
        });
        let tab_panes = tabs.flat_map(move |(tab, drives, terminals)| {
            terminals.into_iter().map(move |terminal| CorePane {
                drives,
                info: self.infos.get(terminal),
                owner: PaneOwner::Tab(tab),
                terminal,
            })
        });
        let shell = self.fallback.shown().map(|shell| CorePane {
            drives: true,
            info: self.infos.get(&shell.terminal),
            owner: PaneOwner::Shell,
            terminal: &shell.terminal,
        });
        tab_panes.chain(shell)
    }

    /// The focus handle of `tab`'s view of `terminal`, while this window
    /// draws one, so a dialog over the pane gives the keys back to it.
    pub(crate) fn pane_focus(
        &self,
        tab: TabId,
        terminal: &TerminalId,
        cx: &App,
    ) -> Option<FocusHandle> {
        self.views
            .get(&(tab, terminal.clone()))
            .map(|view| view.read(cx).focus_handle().clone())
    }

    /// The view drawing `terminal` for `owner`, while this window has one: a
    /// tab's pane draws in its tab, the shell in the terminal slot it fills.
    pub(super) fn pane_view(
        &self,
        owner: PaneOwner,
        terminal: &TerminalId,
    ) -> Option<&Entity<CoreTerminalView>> {
        match owner {
            PaneOwner::Tab(tab) => self.views.get(&(tab, terminal.clone())),
            PaneOwner::Shell => self.fallback.shown().map(|shell| &shell.view),
        }
    }
}
