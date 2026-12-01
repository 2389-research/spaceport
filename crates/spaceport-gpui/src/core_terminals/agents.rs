// ABOUTME: Gathers the herdr-core agents this computer runs for the devices overview.
// ABOUTME: Names each pane's core and tab so a row's click can show it.
//! The herdr-core agents this computer runs, gathered for the devices
//! overview: each of a herdr-core tab's panes, with the core that runs it and
//! the workspace its tab is in, so a click on its row can show it.

use super::{panes::PaneOwner, *};
use crate::{
    browser::{Store, Tab},
    devices_overview::{CoreAgent, order},
};
use gpui::App;
use spaceport_backend::AgentStatus;

impl SpaceportWindow {
    /// The herdr-core agents this window lists on the device that runs the
    /// core: every pane of a herdr-core tab it drives here whose core last
    /// reported an agent. A pane of another machine's group is that
    /// device's, and the stand-in shell is no tab, so neither is listed.
    pub(crate) fn core_agents(&self, cx: &App) -> Vec<CoreAgent> {
        if !self.core_enabled() {
            return Vec::new();
        }
        let Some(local) = self.local_core_id() else {
            return Vec::new();
        };
        let Some(store) = cx.try_global::<Store>() else {
            return Vec::new();
        };
        let mut agents: Vec<CoreAgent> = self
            .core_terminals
            .panes(cx)
            .filter(|pane| pane.drives)
            .filter_map(|pane| {
                let PaneOwner::Tab(tab) = pane.owner else {
                    return None;
                };
                let core_id = core_of(store.get(tab)?, &local)?;
                let (name, status) = self.core_pane_label(pane.owner, pane.terminal, cx);
                (status != AgentStatus::Unknown).then(|| CoreAgent {
                    core_id,
                    tab,
                    terminal: pane.terminal.clone(),
                    name,
                    status,
                    workspace: self.core_workspace_label(tab, cx),
                })
            })
            .collect();
        // Working first, as a device's Herdr agents are, and the same order
        // from one tick to the next.
        agents.sort_by(|a, b| {
            order(a.status)
                .cmp(&order(b.status))
                .then_with(|| a.terminal.cmp(&b.terminal))
        });
        agents
    }

    /// The core the window's hub answers for: a `t7` here is that core's.
    fn local_core_id(&self) -> Option<String> {
        let backend = self.core_terminals.hub.backend()?;
        Some(backend.core().hello().core.id.clone())
    }

    /// The workspace `tab` is in, as the window names it: the daemon's own
    /// label when the tab sits in one of its workspaces, else the Spaceport
    /// group's.
    fn core_workspace_label(&self, tab: TabId, cx: &App) -> String {
        let Some(held) = cx.try_global::<Store>().and_then(|store| store.get(tab)) else {
            return String::new();
        };
        let workspace = held.workspace_id.as_str();
        self.live
            .snapshot
            .as_ref()
            .and_then(|snapshot| {
                snapshot
                    .workspaces
                    .iter()
                    .find(|known| known.workspace_id == workspace)
            })
            .map(|known| known.label.clone())
            .or_else(|| {
                let key = held.core_group()?;
                core_group_workspace(&key, cx).map(|group| group.label.clone())
            })
            .unwrap_or_default()
    }
}

/// The core that runs a terminal of `tab`, when it is this computer's: a
/// legacy window's herdr-core tabs are its local core's, and a Spaceport
/// group names the core it was made for.
fn core_of(tab: &Tab, local: &str) -> Option<String> {
    match &tab.scope {
        Scope::Legacy(_) => Some(local.to_owned()),
        Scope::Core(_) => {
            let group = tab.core_group()?;
            group
                .machine_id()
                .is_none()
                .then(|| group.hub_core_id().to_owned())
        }
    }
}
