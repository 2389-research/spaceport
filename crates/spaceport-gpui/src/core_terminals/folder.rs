// ABOUTME: Chooses the folder a terminal started in herdr-core opens in.
// ABOUTME: Reads it from this computer's live Herdr state, never a saved host's.
//! The folder a new terminal opens in. herdr-core starts a program in its
//! daemon's own folder, so a new tab would open wherever that server happened
//! to start. Herdr opens a new tab of a workspace in that workspace's folder,
//! and a core tab follows it: the workspace's launch root while Herdr keeps
//! that workspace, the core pane the window shows while it does not, else the
//! home folder.

use super::Purpose;
use crate::{
    SpaceportWindow,
    browser::{Scope, Shown, Store, TabId},
};
use gpui::App;
use spaceport_backend::{Spawn, TerminalId};
use std::path::PathBuf;

impl SpaceportWindow {
    /// Gives `spawn` the folder of the workspace `purpose` opens it in, unless
    /// the spawn already names one. A split keeps the folder of the pane it
    /// splits, which the queue reads from that Core's own report, so only a
    /// new tab takes its workspace's. A terminal on another machine this Core
    /// added keeps no folder from this computer: its paths name nothing there.
    pub(super) fn give_core_folder(&self, purpose: &Purpose, spawn: &mut Spawn, cx: &App) {
        if spawn.cwd.is_some() || spawn.machine.is_some() {
            return;
        }
        let Purpose::Tab { scope, workspace } = purpose else {
            return;
        };
        spawn.cwd = self.core_tab_folder(scope, workspace, cx);
    }

    /// The folder a tab in `workspace` starts in: where that Herdr workspace
    /// started, as Herdr's own new tabs do, or the folder of the core pane the
    /// window shows for a workspace Herdr does not keep, else the home folder.
    /// A workspace id only names a folder in the daemon it belongs to, so the
    /// snapshot's launch root answers for a Herdr workspace alone; a core
    /// group's id is its own and this computer's daemon knows no folder for it.
    fn core_tab_folder(&self, scope: &Scope, workspace: &str, cx: &App) -> Option<PathBuf> {
        let launch_root = match scope {
            Scope::Core(_) => None,
            Scope::Legacy(_) => self
                .live
                .snapshot
                .as_deref()
                .and_then(|snapshot| crate::palette::launch_root(snapshot, workspace))
                .map(PathBuf::from)
                .filter(|root| root.is_absolute()),
        };
        launch_root
            .or_else(|| self.shown_core_folder(scope, workspace, cx))
            .or_else(spaceport_client::local_path::home_dir)
    }

    /// The folder of the core pane the window shows in `workspace`, when the
    /// tab it fills belongs to `scope`'s daemon: two daemons can each have a
    /// workspace `w0`, and the other daemon's panes are not this window's.
    fn shown_core_folder(&self, scope: &Scope, workspace: &str, cx: &App) -> Option<PathBuf> {
        let (tab, terminal) = self.shown_core_pane(cx)?;
        let shown = cx.try_global::<Store>()?.get(tab)?;
        if shown.scope != *scope || shown.workspace_id != workspace {
            return None;
        }
        self.core_folder(&terminal)
    }

    /// The herdr-core tab the active group shows, and the pane in use in it.
    fn shown_core_pane(&self, cx: &App) -> Option<(TabId, TerminalId)> {
        let Shown::Page(tab) = self.group_shown(self.active_group()?, cx) else {
            return None;
        };
        let shown = self.core_terminals.tabs.get(&tab)?;
        Some((tab, shown.active.clone()))
    }

    /// The folder `terminal` is in now, as this window's Core reports it.
    fn core_folder(&self, terminal: &TerminalId) -> Option<PathBuf> {
        self.core_terminals.infos.get(terminal)?.cwd.clone()
    }
}
