//! `agent_entry`: which way selecting an agent visits it. `existing` keeps the
//! navigation the app has always used and stays the default; `briefing` asks
//! for the agent's Briefing. `workspace` pins a tab and keeps agent clicks direct.
//! An explicit Terminal shortcut and a
//! restored window name their own destination, so neither consults this.
use serde::Deserialize;

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AgentEntry {
    /// The navigation the app has always used: the agent's own pane.
    #[default]
    Existing,
    /// The agent's Briefing, once a client can show one.
    Briefing,
    /// Pin Briefing in the workspace and keep agent clicks direct.
    Workspace,
}

impl AgentEntry {
    /// The config value that selects it, which deserializing reads back.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Existing => "existing",
            Self::Briefing => "briefing",
            Self::Workspace => "workspace",
        }
    }

    /// Whether this visit opens the agent's Briefing rather than existing
    /// navigation. Only a fresh selection asks: an explicit Terminal shortcut
    /// and a restored window already name their destination, so they reach the
    /// agent's own pane whatever this says. Reading it at the selection keeps
    /// a change to the next visit, never the view already open.
    pub fn opens_briefing(self, visit: AgentVisit) -> bool {
        self == Self::Briefing && visit == AgentVisit::Selection
    }
}

/// What asked for an agent visit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentVisit {
    /// A person chose the agent just now.
    Selection,
    /// An explicit Terminal shortcut for that agent.
    Terminal,
    /// A window restored at launch.
    Restoration,
}
