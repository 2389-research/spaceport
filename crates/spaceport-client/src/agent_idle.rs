// ABOUTME: Tracks the age of an idle spell from authoritative Herdr snapshots.
// ABOUTME: Distinguishes a witnessed transition from an agent already idle on arrival.
use crate::protocol::{AgentStatus, ClientShellAgent, ClientShellSnapshot};
use std::{
    collections::HashMap,
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum IdleAgeGroup {
    Recent,
    OneToFiveHours,
    FiveHoursOrMore,
    Unplaced,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub struct IdleObservation {
    pub first_observed_ms: u64,
    pub onset_observed: bool,
}

impl IdleObservation {
    /// Use only witnessed starts for the recent group when an exact age is needed.
    pub fn group(self, confirmed_at_ms: u64) -> IdleAgeGroup {
        match self.minimum_group(confirmed_at_ms) {
            IdleAgeGroup::Recent if !self.onset_observed => IdleAgeGroup::Unplaced,
            group => group,
        }
    }

    /// Group by time observed idle. Use the last confirmation for cached rows.
    pub fn minimum_group(self, confirmed_at_ms: u64) -> IdleAgeGroup {
        if self.first_observed_ms == 0 || confirmed_at_ms < self.first_observed_ms {
            return IdleAgeGroup::Unplaced;
        }
        match confirmed_at_ms - self.first_observed_ms {
            18_000_000.. => IdleAgeGroup::FiveHoursOrMore,
            3_600_000.. => IdleAgeGroup::OneToFiveHours,
            _ => IdleAgeGroup::Recent,
        }
    }
}

pub fn now_ms() -> u64 {
    let elapsed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX)
}

/// The last status or sequence change observed for this agent in this run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub struct AgentChange {
    pub observed_ms: u64,
    pub previous: Option<PreviousReport>,
    pub idle_restored: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub struct PreviousReport {
    pub status: AgentStatus,
    pub sequence: u64,
    pub across_gap: bool,
}

#[derive(Clone, Debug)]
struct Agent {
    change: AgentChange,
    name: String,
    kind: Option<String>,
    status: AgentStatus,
    sequence: u64,
    seen: bool,
    idle: Option<IdleObservation>,
}

impl Agent {
    fn observe(&mut self, next: &ClientShellAgent, now_ms: u64, continuous: bool) {
        let name = crate::text::agent_name(next);
        let same_agent = self.name == name && self.kind == next.agent;
        if !same_agent || self.status != next.agent_status || self.sequence != next.state_change_seq
        {
            self.change.observed_ms = now_ms;
            self.change.previous = same_agent.then_some(PreviousReport {
                status: self.status,
                sequence: self.sequence,
                across_gap: !continuous,
            });
        }
        if !matches!(next.agent_status, AgentStatus::Idle | AgentStatus::Done) {
            self.idle = None;
            self.change.idle_restored = false;
        } else if !same_agent
            || self.idle.is_none()
            || self.sequence != next.state_change_seq
            || (!continuous && next.state_change_seq == 0)
        {
            self.change.idle_restored = false;
            self.idle = Some(IdleObservation {
                first_observed_ms: now_ms,
                onset_observed: continuous
                    && same_agent
                    && matches!(self.status, AgentStatus::Working | AgentStatus::Blocked),
            });
        }
        if !same_agent {
            name.clone_into(&mut self.name);
            self.kind.clone_from(&next.agent);
        }
        self.sequence = next.state_change_seq;
        self.status = next.agent_status;
        self.seen = true;
    }
}

#[derive(Clone, Debug, Default)]
pub struct IdleTracker {
    boot: String,
    revision: Option<u64>,
    continuous: bool,
    agents: Arc<HashMap<String, Agent>>,
}

impl IdleTracker {
    pub fn observe(&mut self, snapshot: &ClientShellSnapshot, now_ms: u64) {
        if self.boot != snapshot.boot_id {
            self.boot.clone_from(&snapshot.boot_id);
            self.revision = None;
            Arc::make_mut(&mut self.agents).clear();
            self.continuous = false;
        }
        if self.revision.is_some_and(|last| last > snapshot.revision) {
            return;
        }
        // A missing wall clock cannot establish an age or a witnessed transition.
        if now_ms == 0 {
            self.agents = Arc::default();
            self.revision = Some(snapshot.revision);
            self.continuous = false;
            return;
        }
        if self.revision == Some(snapshot.revision) && self.continuous {
            return;
        }
        let agents = Arc::make_mut(&mut self.agents);
        for next in &snapshot.agents {
            let previous = if let Some(previous) = agents.get_mut(&next.pane_id) {
                previous
            } else {
                agents.entry(next.pane_id.clone()).or_insert_with(|| Agent {
                    change: AgentChange {
                        observed_ms: now_ms,
                        previous: None,
                        idle_restored: false,
                    },
                    name: String::new(),
                    kind: None,
                    status: AgentStatus::Unknown,
                    sequence: 0,
                    seen: false,
                    idle: None,
                })
            };
            previous.observe(next, now_ms, self.continuous);
        }
        // A new connection can reuse a revision even when panes disappeared.
        agents.retain(|_, agent| std::mem::take(&mut agent.seen));
        self.revision = Some(snapshot.revision);
        self.continuous = true;
    }

    /// Preserve unchanged sequence evidence while ruling out a witnessed transition across the gap.
    pub fn interrupt(&mut self) {
        // Herdr numbers snapshots per connection. Only agent sequences span connections.
        self.revision = None;
        self.continuous = false;
    }

    /// Extend a matching live spell after the caller verifies the saved daemon and agent identity.
    pub fn restore(&mut self, pane_id: &str, saved: IdleObservation, confirmed_ms: u64) {
        let Some(agent) = self.agents.get(pane_id) else {
            return;
        };
        let Some(current) = agent.idle else { return };
        if agent.sequence == 0
            || current.onset_observed
            || saved.first_observed_ms == 0
            || saved.first_observed_ms > confirmed_ms
            || saved.first_observed_ms > current.first_observed_ms
            || saved == current
        {
            return;
        }
        if let Some(agent) = Arc::make_mut(&mut self.agents).get_mut(pane_id) {
            agent.idle = Some(saved);
            agent.change.idle_restored = true;
        }
    }

    pub fn get(&self, pane_id: &str) -> Option<IdleObservation> {
        self.agents.get(pane_id)?.idle
    }

    /// Only nonzero daemon sequences can order reports from different clients.
    pub fn sequence(&self, pane_id: &str) -> Option<u64> {
        let sequence = self.agents.get(pane_id)?.sequence;
        (sequence != 0).then_some(sequence)
    }

    pub fn change(&self, pane_id: &str) -> Option<AgentChange> {
        Some(self.agents.get(pane_id)?.change)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;
