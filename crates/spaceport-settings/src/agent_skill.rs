//! `[agent_skill]`: whether the app keeps its managed agent skill current on
//! its own. It wins over the answer saved in `agent-skill.json`, so it can
//! travel with dotfiles.
use serde::Deserialize;

/// Where the managed skill may go on its own.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SkillInstall {
    /// A production release keeps an installed skill current at startup on
    /// this machine; saved SSH hosts are not touched.
    #[default]
    Local,
    /// Never refresh it here, whatever choice is saved. Installing from
    /// Settings, the palette, or the command line still works, and so does
    /// removing it in Settings.
    Off,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct AgentSkillConfig {
    pub install: SkillInstall,
}
