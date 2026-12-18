//! What the ambient scenes may read about the fleet: one entry per agent the
//! daemon's snapshot lists, its status, and the row it stands for.
//!
//! Status comes from the daemon's snapshot, never from guessing at terminal
//! output, and nothing else about an agent reaches a scene: no name, no title,
//! no workspace label, no terminal text. A scene draws from this and from
//! nothing before it, so a fleet whose agents were renamed draws the same frame
//! as the fleet before the rename.
//!
//! The fleet is every connected host's, whatever the sidebar's own filters
//! show: the search box hides rows, not the state of the rooms behind them, and
//! a host with no live connection keeps the snapshot it last reported, whose
//! agents ask nothing of the scene until it answers again.

use gpui::SharedString;
use spaceport_client::protocol::AgentStatus;

/// One agent as a scene may read it: the state the rows announce, and the row a
/// creature of the fleet garden stands for. Two fields and a status, so no
/// scene can draw anything a person did not already see in the rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Creature {
    /// The host the agent works on, as the window names it.
    pub endpoint: SharedString,
    /// The pane the agent's row opens.
    pub pane: SharedString,
    /// The daemon's state for the agent.
    pub status: AgentStatus,
}

/// The agents a scene draws from, in the order the daemon reports them: each
/// connected host's, one host after another, each in its own daemon's order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Fleet {
    agents: Vec<Creature>,
}

impl Fleet {
    pub fn new(agents: Vec<Creature>) -> Self {
        Self { agents }
    }

    /// Every agent the fleet lists, in the order the scenes draw them.
    pub fn agents(&self) -> &[Creature] {
        &self.agents
    }

    /// How many agents the daemon reports blocked, over every connected host.
    pub fn blocked(&self) -> u32 {
        self.agents
            .iter()
            .filter(|agent| agent.status == AgentStatus::Blocked)
            .count() as u32
    }
}

#[cfg(test)]
mod tests;
