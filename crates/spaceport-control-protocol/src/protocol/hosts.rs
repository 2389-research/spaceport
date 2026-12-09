//! Hosts and what the app gathers about them: listening and forwarded ports,
//! and their CPU and memory load.
use serde::{Deserialize, Serialize};

/// How long `ports open` may wait for a new forward to listen.
pub const FORWARD_WAIT_SECONDS: u64 = 20;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum HostOp {
    /// The window's hosts and their connection status.
    List,
    /// Show `id` in the window, as choosing it in the sidebar does.
    Select {
        id: String,
    },
    /// Mute or unmute `host` (an endpoint ID or label; absent, the caller's
    /// host) as a whole.
    Mute {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        host: Option<String>,
        muted: bool,
    },
    /// Replaces the tags that group `id` in the sidebar.
    Tag {
        id: String,
        tags: Vec<String>,
    },
    /// Ports the caller's workspace's processes listen on, and forwards.
    Ports,
    /// Each host's CPU and memory load, as the sidebar shows it.
    Load,
    /// Forward a port of the selected SSH host to this machine.
    Forward {
        port: u16,
    },
    Unforward {
        port: u16,
    },
    /// Show `localhost:port` of the caller's workspace with the system URL
    /// handler, forwarding or tunnelling a remote port first.
    OpenPort {
        port: u16,
    },
}

impl HostOp {
    pub fn wait_seconds(&self) -> u64 {
        match self {
            Self::OpenPort { .. } => FORWARD_WAIT_SECONDS,
            Self::List
            | Self::Select { .. }
            | Self::Mute { .. }
            | Self::Tag { .. }
            | Self::Ports
            | Self::Load
            | Self::Forward { .. }
            | Self::Unforward { .. } => 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PortInfo {
    pub port: u16,
    pub bind: String,
    pub process: Option<String>,
    /// Where this machine reaches it, once forwarded.
    pub local_url: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ForwardInfo {
    pub host: String,
    pub port: u16,
    /// "starting", "listening", or "ended".
    pub state: String,
    pub local_url: Option<String>,
    /// Why it ended.
    pub reason: Option<String>,
}

/// A host's memory use, in the shape its platform reports it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryPressure {
    Normal,
    Warn,
    Critical,
}

/// One host's CPU and memory load, as the window last sampled it. A value the
/// host did not report is absent, never zero, and a percentage is a measured
/// number rather than a count.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HostLoad {
    pub id: String,
    pub label: String,
    /// Percent of CPU in use, or absent while it is unknown.
    pub cpu_percent: Option<f32>,
    /// Percent of memory in use, where the host reports it as a percentage.
    pub memory_percent: Option<f32>,
    /// Memory pressure, where the host reports that instead of a percentage.
    pub memory_pressure: Option<MemoryPressure>,
}

/// A workspace's listening ports, and its host's forwards. Boxed in
/// [`Reply`], which every response carries.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ports {
    pub host: String,
    pub workspace: String,
    pub listening: Vec<PortInfo>,
    pub forwards: Vec<ForwardInfo>,
    /// Why the listing may be empty, such as scanning being turned off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Reply {
    Hosts {
        hosts: Vec<super::app::HostInfo>,
    },
    Ports(Box<Ports>),
    Load {
        hosts: Vec<HostLoad>,
        /// Why a host's load is missing or partial, such as sampling being
        /// turned off.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        note: Option<String>,
    },
}

#[cfg(test)]
mod tests;
