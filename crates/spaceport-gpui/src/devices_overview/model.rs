// ABOUTME: Builds device overview rows from endpoint state and current snapshots.
// ABOUTME: Keeps offline classification and device search independent of rendering.
//! What the overview shows for one device, gathered from its endpoint and
//! live state before drawing, and the search that narrows the list.

use super::history::Counts;
use crate::browser::TabId;
use crate::i18n::fl;
use crate::{
    endpoint::{Endpoint, Phase},
    state::LiveState,
};
use spaceport_backend::TerminalId;
use spaceport_client::{ConnectTarget, protocol::AgentStatus};

/// A device's agents by state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Tally {
    pub working: usize,
    pub blocked: usize,
    pub done: usize,
    pub idle: usize,
    pub unknown: usize,
}

impl Tally {
    pub fn of(statuses: impl IntoIterator<Item = AgentStatus>) -> Self {
        let mut tally = Self::default();
        for status in statuses {
            match status {
                AgentStatus::Working => tally.working += 1,
                AgentStatus::Blocked => tally.blocked += 1,
                AgentStatus::Done => tally.done += 1,
                AgentStatus::Idle => tally.idle += 1,
                AgentStatus::Unknown => tally.unknown += 1,
            }
        }
        tally
    }

    pub fn total(self) -> usize {
        self.working + self.blocked + self.done + self.idle + self.unknown
    }

    pub fn counts(self) -> Counts {
        let clamp = |n: usize| u16::try_from(n).unwrap_or(u16::MAX);
        Counts {
            working: clamp(self.working),
            blocked: clamp(self.blocked),
        }
    }

    /// Every device's agents together.
    pub fn sum<'a>(devices: impl IntoIterator<Item = &'a Device>) -> Self {
        devices
            .into_iter()
            .fold(Self::default(), |sum, device| sum.add(device.tally))
    }

    pub fn add(self, other: Self) -> Self {
        Self {
            working: self.working + other.working,
            blocked: self.blocked + other.blocked,
            done: self.done + other.done,
            idle: self.idle + other.idle,
            unknown: self.unknown + other.unknown,
        }
    }
}

/// A reachable device's agents, counted straight from its snapshot and the
/// herdr-core agents this window shows on it, or None while it cannot be
/// reached. The tick and the sidebar's headers need only this, not a whole
/// [`Device`].
pub(crate) fn online_tally(
    endpoint: &Endpoint,
    live: &LiveState,
    core: &[CoreAgent],
) -> Option<Tally> {
    if !endpoint.enabled() || !live.status.is_connected() {
        return None;
    }
    let snapshot = live.snapshot.as_deref()?;
    let here = runs_core(endpoint);
    Some(Tally::of(
        snapshot
            .agents
            .iter()
            .map(|agent| agent.agent_status)
            .chain(core.iter().filter(|_| here).map(|agent| agent.status)),
    ))
}

/// Whether `endpoint` is this computer's: the core the window's hub joins
/// runs here, so a saved host's device lists none of its terminals. An
/// explicit socket may forward a core on another machine, so it lists none
/// either, whatever id it was given (decision D58).
fn runs_core(endpoint: &Endpoint) -> bool {
    endpoint.id == crate::endpoint::LOCAL
        && !matches!(endpoint.connection.target, ConnectTarget::Socket(_))
}

/// Whether a device can be reached.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Link {
    Online,
    Connecting,
    Offline,
    Disabled,
}

impl From<Phase> for Link {
    /// Detached, refused, stopped, missing, and reconnecting endpoints are offline.
    fn from(phase: Phase) -> Self {
        match phase {
            Phase::Disabled => Self::Disabled,
            Phase::Detached
            | Phase::DaemonOutdated
            | Phase::ClientOutdated
            | Phase::HerdrMissing
            | Phase::HerdrStopped
            | Phase::Reconnecting => Self::Offline,
            Phase::Connecting => Self::Connecting,
            Phase::Online => Self::Online,
        }
    }
}

/// Where an agent's pane is, so a click on its row shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum AgentTarget {
    /// A Herdr 1 pane, with the tab and workspace holding it, so a click can
    /// show that tab even when the daemon's focus does not move.
    Herdr {
        pane_id: String,
        tab_id: String,
        workspace_id: String,
    },
    /// A herdr-core terminal this window shows: the core that runs it, and
    /// the tab of this window holding it.
    Core {
        core_id: String,
        tab: TabId,
        terminal: TerminalId,
    },
}

impl AgentTarget {
    /// The pane or terminal, as a row's own ID names it.
    pub(crate) fn address(&self) -> &str {
        match self {
            Self::Herdr { pane_id, .. } => pane_id,
            Self::Core { terminal, .. } => terminal.as_str(),
        }
    }
}

/// A herdr-core agent this computer runs, gathered for the overview: what
/// one of its panes reports, and where that pane is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CoreAgent {
    /// The core running the terminal. A row's click shows the pane through the
    /// tab holding it, so this names whose pane it is and routes no click.
    pub core_id: String,
    /// The tab of this window holding the pane.
    pub tab: TabId,
    pub terminal: TerminalId,
    pub name: String,
    pub status: AgentStatus,
    /// The workspace the tab is in, as the window names it.
    pub workspace: String,
}

/// One agent as an expanded device row lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AgentLine {
    pub target: AgentTarget,
    pub name: String,
    /// The agent's identity, for its icon. A herdr-core terminal reports
    /// none: it says what its program is doing, not which agent runs it.
    pub identity: Option<String>,
    pub workspace: String,
    pub status: AgentStatus,
}

/// The most agent dots a device's row draws; the count says the rest.
pub(crate) const DOTS: usize = 8;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Device {
    pub index: usize,
    pub id: String,
    pub label: String,
    /// How the device is reached: `ssh mac-studio`, `WSL · Ubuntu`.
    pub address: String,
    pub link: Link,
    pub tally: Tally,
    /// The first [`DOTS`] agents' states, working first.
    pub dots: Vec<AgentStatus>,
    /// Every agent, working first, for an expanded row.
    pub agents: Vec<AgentLine>,
    /// Agent and workspace names, lowercased, for the search.
    names: Vec<String>,
}

impl Device {
    /// `core` is the herdr-core agents this window shows on this computer,
    /// which the device that runs the core lists beside its Herdr agents.
    pub(crate) fn new(
        index: usize,
        endpoint: &Endpoint,
        live: &LiveState,
        core: &[CoreAgent],
    ) -> Self {
        let link = Link::from(endpoint.phase());
        // A device out of reach shows no agents rather than stale ones.
        let online = link == Link::Online;
        let snapshot = live.snapshot.as_deref().filter(|_| online);
        let agents = snapshot.map_or(&[][..], |snapshot| &snapshot.agents[..]);
        let mut lines: Vec<AgentLine> = agents
            .iter()
            .map(|agent| AgentLine {
                target: AgentTarget::Herdr {
                    pane_id: agent.pane_id.clone(),
                    tab_id: agent.tab_id.clone(),
                    workspace_id: agent.workspace_id.clone(),
                },
                name: crate::sidebar::agent_name(agent).to_owned(),
                identity: agent.agent.clone(),
                workspace: snapshot
                    .and_then(|snapshot| {
                        snapshot
                            .workspaces
                            .iter()
                            .find(|workspace| workspace.workspace_id == agent.workspace_id)
                    })
                    .map(|workspace| workspace.label.clone())
                    .unwrap_or_default(),
                status: agent.agent_status,
            })
            .collect();
        // A core this window is joined to answers, so its agents are as
        // current as the daemon's; one out of reach shows none either.
        lines.extend(
            core.iter()
                .filter(|_| online && runs_core(endpoint))
                .map(|agent| AgentLine {
                    target: AgentTarget::Core {
                        core_id: agent.core_id.clone(),
                        tab: agent.tab,
                        terminal: agent.terminal.clone(),
                    },
                    name: agent.name.clone(),
                    identity: None,
                    workspace: agent.workspace.clone(),
                    status: agent.status,
                }),
        );
        // Stable, so agents in one state keep the daemon's order.
        lines.sort_by_key(|line| order(line.status));
        let dots = lines.iter().take(DOTS).map(|line| line.status).collect();
        let mut names: Vec<String> = agents
            .iter()
            .map(|agent| crate::sidebar::agent_name(agent).to_lowercase())
            .collect();
        names.extend(lines.iter().map(|line| line.name.to_lowercase()));
        if let Some(snapshot) = snapshot {
            names.extend(
                snapshot
                    .workspaces
                    .iter()
                    .map(|workspace| workspace.label.to_lowercase()),
            );
        }
        Self {
            index,
            id: endpoint.id.clone(),
            label: endpoint.label.clone(),
            address: address(&endpoint.connection.target),
            link,
            tally: Tally::of(lines.iter().map(|line| line.status)),
            dots,
            agents: lines,
            names,
        }
    }

    /// Whether every word of `query` names this device, how it is reached,
    /// or one of its agents or workspaces.
    pub(crate) fn matches(&self, query: &str) -> bool {
        let fields = [self.label.to_lowercase(), self.address.to_lowercase()];
        query.split_whitespace().all(|word| {
            let word = word.to_lowercase();
            fields
                .iter()
                .chain(&self.names)
                .any(|field| field.contains(&word))
        })
    }

    #[cfg(test)]
    pub(crate) fn for_test(label: &str, link: Link, statuses: &[AgentStatus]) -> Self {
        let mut dots = statuses.to_vec();
        dots.sort_by_key(|status| order(*status));
        dots.truncate(DOTS);
        Self {
            index: 0,
            id: label.to_owned(),
            label: label.to_owned(),
            address: format!("ssh {label}"), // i18n: data
            link,
            tally: Tally::of(statuses.iter().copied()),
            dots,
            agents: Vec::new(),
            names: vec!["claude".into(), "herdr-gpui".into()],
        }
    }
}

/// Working agents first, then those waiting, then finished and idle ones.
pub(crate) fn order(status: AgentStatus) -> u8 {
    match status {
        AgentStatus::Working => 0,
        AgentStatus::Blocked => 1,
        AgentStatus::Done => 2,
        AgentStatus::Idle => 3,
        AgentStatus::Unknown => 4,
    }
}

/// How a device is reached, as its row's second line says it.
pub(crate) fn address(target: &ConnectTarget) -> String {
    match target {
        ConnectTarget::Local => fl!("devices-overview-this-machine"),
        ConnectTarget::Session { name, .. } => {
            fl!("devices-overview-session", name = name.as_str())
        }
        ConnectTarget::Socket(path) => path.display().to_string(),
        ConnectTarget::Ssh { target, .. } => {
            fl!("devices-overview-ssh", target = target.as_str())
        }
        ConnectTarget::Wsl { distro, .. } => {
            fl!("devices-overview-wsl", distro = distro.as_str())
        }
    }
}
