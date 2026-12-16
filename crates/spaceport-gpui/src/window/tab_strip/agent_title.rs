//! What the strip calls a tab: the daemon's label, or, with
//! `[tab_labels] agent_title` on, the terminal title of the agent in a tab
//! that has no name of its own. Only the strip's own drawing reads this; the
//! rename and close dialogs keep the daemon's label.
use crate::{SpaceportWindow, tab_layout::TabLabel};
use gpui::SharedString;
use spaceport_client::protocol::{
    AgentStatus, ClientShellAgent, ClientShellSnapshot, ClientShellTab,
};

impl SpaceportWindow {
    /// The label the strip, its drag ghost, and its stand-in show for `tab`.
    pub(in crate::window) fn strip_label(
        &self,
        snapshot: &ClientShellSnapshot,
        tab: &ClientShellTab,
    ) -> SharedString {
        self.strip_label_at(snapshot, tab, spaceport_client::agent_idle::now_ms())
            .text()
    }

    pub(super) fn strip_label_at(
        &self,
        snapshot: &ClientShellSnapshot,
        tab: &ClientShellTab,
        now: u64,
    ) -> TabLabel {
        let label = self
            .config
            .tab_labels
            .agent_title
            .then(|| title(snapshot, tab))
            .flatten()
            .unwrap_or_else(|| spaceport_client::text::tab_label(snapshot, tab).to_owned());
        if self.config.show_agent_idle_age
            && tab.agent_status == AgentStatus::Idle
            && let Some(agent) = single_agent(snapshot, tab)
            && let Some(age) = self.agent_idle_age(&self.live, agent, now)
        {
            if let Some(path) = spaceport_icons::Icons::idle_path(self.config.agent_idle_icon) {
                return TabLabel::Idle {
                    title: label.into(),
                    icon: path.into(),
                    size: self.config.tabs.size,
                    age: age.into(),
                };
            }
            return TabLabel::Plain(format!("{label} · {age}").into());
        }
        TabLabel::Plain(label.into())
    }
}

/// Count all agents on the tab, even those a plugin leaves out of its view.
fn single_agent<'a>(
    snapshot: &'a ClientShellSnapshot,
    tab: &ClientShellTab,
) -> Option<&'a ClientShellAgent> {
    let mut agents = snapshot
        .agents
        .iter()
        .filter(|agent| agent.workspace_id == tab.workspace_id && agent.tab_id == tab.tab_id);
    let agent = agents.next()?;
    agents.next().is_none().then_some(agent)
}

/// The title of `tab`'s first agent, unless the tab was named or that agent
/// has none. A terminal title is untrusted, so it is made one safe line
/// before it is measured.
pub(super) fn title(snapshot: &ClientShellSnapshot, tab: &ClientShellTab) -> Option<String> {
    if tab.custom_label {
        return None;
    }
    let line = spaceport_truncate::agent_terminal_title(first_agent(snapshot, tab)?)?;
    Some(spaceport_truncate::tab_title(&line))
}

/// The first of `tab`'s agents in `agent_order`, the daemon's layout order.
/// A plugin's agent view narrows that order and is authoritative while the
/// daemon names it, so a tab it leaves out has no agent here. Without a view
/// an agent the order does not list still counts, in the snapshot's order.
fn first_agent<'a>(
    snapshot: &'a ClientShellSnapshot,
    tab: &ClientShellTab,
) -> Option<&'a ClientShellAgent> {
    // Runs on every draw: the tab's few agents are found once, so the order
    // is not searched against every agent of every workspace.
    let held: Vec<_> = snapshot
        .agents
        .iter()
        .filter(|agent| agent.tab_id == tab.tab_id)
        .collect();
    let ordered = snapshot
        .agent_order
        .iter()
        .find_map(|pane| held.iter().find(|agent| agent.pane_id == *pane).copied());
    if snapshot.agent_view_label.is_some() {
        return ordered;
    }
    ordered.or_else(|| held.first().copied())
}
