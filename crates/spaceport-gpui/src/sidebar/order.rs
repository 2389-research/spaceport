//! The order the sidebar lists workspaces and agents in, which the previous,
//! next, and numbered shortcuts step through, as Herdr's TUI steps through
//! its own sidebar: every listed host's rows, top to bottom. What a step lands
//! on is `spaceport-sidebar`'s; which rows the sidebar lists is the window's.

use super::{SidebarMode, agents::panel_agents, visible_workspace_entries};
use crate::{
    SpaceportWindow,
    endpoint::{Endpoint, HostView},
    state::LiveState,
};
use spaceport_client::protocol::{AgentStatus, ClientShellAgent};
use spaceport_sidebar::ambient;

pub(crate) use spaceport_sidebar::order::Row;

// What the sidebar lists. The expanded list and the rail paint through these
// and the shortcuts step through them, so a step lands on a painted row.
impl SpaceportWindow {
    /// Each host the sidebar lists, in its order, with its current state.
    pub(super) fn listed_hosts(&self) -> impl Iterator<Item = (usize, &Endpoint, &LiveState)> {
        self.displayed_devices()
            .into_iter()
            .filter(|(_, endpoint)| self.device_visible(&endpoint.id))
            .map(|(index, endpoint)| (index, endpoint, self.live_of(index)))
    }

    /// How many agents the fleet has blocked: each connected host's daemon
    /// snapshot counted by status, whatever the sidebar's own filters show.
    ///
    /// The fleet is the whole window's and not the list's. The search box
    /// filters the rows, not the state of the rooms behind them, so hiding a
    /// host cannot darken the beacon while an agent on it is blocked, nor hide
    /// its creature from the garden; and a host with no live connection has a
    /// stale snapshot, whose agents ask nothing of either scene until it answers
    /// again.
    ///
    /// What a scene may read is what the rows already show: the daemon's state
    /// for the agent and the row it stands for. No name, title, workspace label
    /// or terminal text is copied into it, so no scene can draw anything the
    /// rows do not. The fleet weather reads this same fleet counted by state
    /// (`Fleet::counts`), so its nodes answer to the snapshot the rows do.
    ///
    /// The load and the ages about the agents are what the rows show as well: see
    /// [`super::surroundings`].
    pub(crate) fn ambient_fleet(&self) -> ambient::Fleet {
        let now = spaceport_client::agent_idle::now_ms();
        let (agents, turns) = self
            .hosts()
            .filter(|(_, _, live)| live.status.is_connected())
            .filter_map(|(_, endpoint, live)| Some((endpoint, live, live.snapshot.as_deref()?)))
            .flat_map(|(endpoint, live, snapshot)| {
                snapshot
                    .agents
                    .iter()
                    .map(move |agent| (endpoint, live, agent))
            })
            .map(|(endpoint, live, agent)| {
                let creature = ambient::Creature {
                    endpoint: endpoint.id.as_str().into(),
                    pane: agent.pane_id.as_str().into(),
                    status: agent.agent_status,
                };
                (creature, super::surroundings::turn(live, agent, now))
            })
            .unzip();
        ambient::Fleet::new(agents).among(ambient::Surroundings {
            load: self.ambient_load(),
            turns,
        })
    }

    /// The inks the ambient scene draws in: the theme's own two, or the
    /// colours the handoff authored for the study in force when its spelling is
    /// listed in `ambient_colour_studies` or `[sidebar] ambient_colours =
    /// "own"`, on the side of the panel this window's theme paints. The
    /// blocked beacon keeps the theme's status red either way.
    pub(super) fn ambient_ink(&self) -> ambient::Ink {
        let style = &self.config.sidebar_style;
        ambient::Ink::for_scene(
            &self.theme,
            ambient::study::scene(style.ambient),
            style.ambient_colours_for(style.ambient),
        )
    }

    /// Whether the expanded list arranges its hosts under tag sections, which
    /// fold. `headed` is whether hosts have headers at all, and `query` what
    /// the device tree is searched for: results are not arranged by group.
    pub(super) fn lists_tag_sections(&self, headed: bool, query: &str) -> bool {
        headed && query.is_empty() && self.device_tags.any()
    }

    /// Whether the host's own arrow folds its rows away. One host alone has no
    /// header to fold.
    pub(super) fn host_folded(&self, host: &HostView<'_>) -> bool {
        self.endpoints.len() > 1 && host.collapsed
    }

    /// The workspace rows the current mode paints, in its order. The rail
    /// has no tag sections, so only the expanded list hides a folded
    /// section's hosts. A hidden sidebar steps as the expanded one. The
    /// Devices layout and a lifted device paint headers only; stepping keeps
    /// the workspaces under them.
    pub(crate) fn sidebar_workspaces(&self) -> Vec<Row<'_>> {
        let sections = self.sidebar_mode() != SidebarMode::Rail
            && self.lists_tag_sections(self.endpoints.len() > 1, "");
        self.listed_hosts()
            .filter(|(_, endpoint, _)| {
                !(sections && self.device_tag_folded(&endpoint.id))
                    && !self.host_folded(&endpoint.view())
            })
            .filter_map(|(index, endpoint, live)| {
                Some((index, endpoint, live.snapshot.as_deref()?))
            })
            .flat_map(|(index, endpoint, snapshot)| {
                visible_workspace_entries(&snapshot.workspaces, &endpoint.collapsed_repos)
                    .into_iter()
                    .map(move |(row, _, _)| (index, snapshot.workspaces[row].workspace_id.as_str()))
            })
            .collect()
    }

    /// A custom agent view supplies its own order, so it has no priority headings.
    pub(super) fn filtered_agent_view(&self) -> bool {
        self.listed_hosts().any(|(_, endpoint, live)| {
            endpoint.enabled()
                && live
                    .snapshot
                    .as_deref()
                    .is_some_and(|s| s.agent_view_label.is_some())
        })
    }

    pub(super) fn shows_agent_sections(&self, filtered: bool) -> bool {
        self.config.show_agents
            && self.config.layout.mode.lists_workspaces()
            && self.config.agents_placement == crate::config::AgentsPlacement::Panel
            && self.agent_sort == crate::preferences::AgentSort::Priority
            && !filtered
    }

    /// The minute tick also updates the selected host's tabs when its sidebar
    /// rows are hidden. Priority headings still change when ages are off.
    pub(crate) fn has_live_idle_rows(&self) -> bool {
        let ages = self.config.show_agent_idle_age;
        if !ages && !self.shows_agent_sections(self.filtered_agent_view()) {
            return false;
        }
        let ticking = |live: &LiveState| {
            live.status.is_connected()
                && live.snapshot.as_deref().is_some_and(|snapshot| {
                    snapshot.agents.iter().any(|agent| {
                        agent.agent_status == AgentStatus::Idle
                            && live.agent_idle(&agent.pane_id).is_some()
                    })
                })
        };
        (ages && ticking(&self.live))
            || ((self.config.show_agents || !self.config.layout.mode.lists_workspaces())
                && self
                    .listed_hosts()
                    .any(|(_, endpoint, live)| endpoint.enabled() && ticking(live)))
    }

    /// Every listed host's agents in the panel's order, by host index. The
    /// expanded list and the rail each paint these less the rows their own
    /// rule leaves out.
    pub(super) fn panel_agents(&self) -> Vec<(usize, &ClientShellAgent)> {
        self.panel_agents_at(spaceport_client::agent_idle::now_ms())
    }

    pub(crate) fn panel_agents_at(&self, now: u64) -> Vec<(usize, &ClientShellAgent)> {
        panel_agents(
            self.listed_hosts()
                .filter(|(_, endpoint, _)| endpoint.enabled())
                .map(|(index, _, live)| (index, live)),
            self.agent_sort,
            now,
            self.config.quiet_after,
        )
    }

    /// The agent rows the current mode paints, in its order, whether or not
    /// the agents are shown, as Herdr steps through its agents either way.
    /// The rail folds a collapsed host's agents away; the expanded list
    /// leaves out an agent its configured rows have no lines for. A hidden
    /// sidebar steps as the expanded one.
    pub(crate) fn sidebar_agents(&self) -> Vec<Row<'_>> {
        let rail = self.sidebar_mode() == SidebarMode::Rail;
        let now = spaceport_client::agent_idle::now_ms();
        let respect_folds = !rail
            && !self.agent_section_folds.is_empty()
            && self.shows_agent_sections(self.filtered_agent_view());
        self.panel_agents_at(now)
            .into_iter()
            .filter(|&(index, agent)| {
                if rail {
                    !self.host_folded(&self.endpoints[index].view())
                } else {
                    !(respect_folds
                        && self.agent_section_folds.contains(&super::AgentSection::of(
                            self.live_of(index),
                            agent,
                            now,
                            self.config.quiet_after,
                        )))
                        && self.panel_agent_lines(index, agent).is_some()
                }
            })
            .map(|(index, agent)| (index, agent.pane_id.as_str()))
            .collect()
    }
}
