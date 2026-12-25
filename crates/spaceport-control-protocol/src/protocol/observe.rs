//! What this app has observed of the Herdr 1 sessions it is connected to, as
//! one bounded read-only answer.
//!
//! An observation states, per session, the labels the window's own snapshot
//! gives it: its host, workspace, tab, the agent the daemon reports in that
//! pane, and that agent's status. It carries no terminal cell, prompt, draft,
//! error wording, path or command, so a caller that prints an answer cannot
//! quote one. Each row names an opaque [`Target`] beside those labels; a
//! target is this app run's own word for one row and nothing else resolves it.
//!
//! A host that contributed no rows says why in [`Coverage`], so an empty page
//! never reads as "nothing is running": a disabled host, a host this app holds
//! no snapshot from, and a window showing no Herdr 1 host at all are three
//! different answers. Nothing here connects, focuses, sends, spawns or writes.
//! Reading is the whole family.
//!
//! # The paging
//!
//! One page holds at most [`MAX_PAGE`] rows, so a daemon with hundreds of
//! panes cannot make one answer unbounded. The rows are ordered by window,
//! then host, then the snapshot's own pane order, and `next` is the offset that
//! asks for the rest; a caller that reads no `next` has seen every row the
//! filter matched.
mod error;
pub use error::Error;
use serde::{Deserialize, Serialize};
use spaceport_client::{
    agent_idle::{AgentChange, IdleObservation},
    protocol::AgentStatus,
};

/// The most rows one answer carries, however many a caller asks for.
pub const MAX_PAGE: usize = 64;
/// The furthest offset a page asks from: a bound on the walk itself.
pub const MAX_OFFSET: usize = 1_000_000;
/// The rows a page holds when a caller does not say.
pub const DEFAULT_PAGE: usize = 24;

const fn page() -> usize {
    DEFAULT_PAGE
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum ObserveOp {
    /// The sessions this app has read, across every window's hosts.
    ///
    /// `status` keeps only rows whose daemon reported that status, so a caller
    /// asking which agents wait for a person asks for `blocked`. A pane with no
    /// agent is listed as one, and a status filter keeps none of them.
    Sessions {
        #[serde(default)]
        offset: usize,
        #[serde(default = "page")]
        limit: usize,
        #[serde(default)]
        status: Option<AgentStatus>,
    },
    /// One row, by the `target` an earlier page issued.
    Show { target: Target },
    /// Sidebar classification evidence without daemon strings or session labels.
    Agents {
        #[serde(default)]
        offset: usize,
        #[serde(default = "page")]
        limit: usize,
        #[serde(default)]
        status: Option<AgentStatus>,
    },
}

impl ObserveOp {
    /// The offset this request asks from.
    pub fn offset(&self) -> usize {
        match self {
            Self::Sessions { offset, .. } | Self::Agents { offset, .. } => *offset,
            Self::Show { .. } => 0,
        }
    }

    /// The most rows this request accepts, clamped to [`MAX_PAGE`].
    pub fn limit(&self) -> usize {
        match self {
            Self::Sessions { limit, .. } | Self::Agents { limit, .. } => (*limit).min(MAX_PAGE),
            Self::Show { .. } => 1,
        }
    }

    /// The daemon status a page keeps, and nothing when it keeps every row.
    pub fn status(&self) -> Option<AgentStatus> {
        match self {
            Self::Sessions { status, .. } | Self::Agents { status, .. } => *status,
            Self::Show { .. } => None,
        }
    }

    /// Refuses a page that asks from past [`MAX_OFFSET`] or for no rows at all,
    /// before the app walks anything.
    pub fn validated(&self) -> Result<(), Error> {
        match self {
            Self::Sessions { offset, limit, .. } | Self::Agents { offset, limit, .. } => {
                if *offset > MAX_OFFSET {
                    return Err(Error::Offset);
                }
                // A caller asking for zero rows gets the count of what it would
                // have read, which is a whole walk spent on nothing.
                if *limit == 0 {
                    return Err(Error::Limit);
                }
                Ok(())
            }
            Self::Show { target } => target.validated(),
        }
    }
}

/// This app run's own word for one row of one observation.
///
/// It is opaque: never a path, an address, a pane id or a command, and never
/// text a caller can build. The app issues it from the window and the daemon
/// boot it read the row out of, so a target from another app run or from before
/// a daemon restarted names no row, and nothing reads a target it did not
/// issue.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Target(String);

impl Target {
    /// The target this app issues for one row's digest.
    pub fn issued(digest: u64) -> Self {
        Self(format!("{digest:016x}"))
    }

    /// The target `text` names, when it is one this protocol's issuer writes:
    /// lowercase hexadecimal, which is what the app prints and the only shape
    /// it accepts back.
    pub fn checked(text: impl Into<String>) -> Result<Self, Error> {
        let target = Self(text.into());
        target.validated()?;
        Ok(target)
    }

    /// The target as it is written on the wire.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    fn validated(&self) -> Result<(), Error> {
        let lowercase_hex = self
            .0
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        if self.0.is_empty() || self.0.len() > 64 || !lowercase_hex {
            return Err(Error::Target);
        }
        Ok(())
    }
}

/// One session, as the window's snapshot describes it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Session {
    /// The opaque target that names this row, for `show`.
    pub target: Target,
    /// The window whose host listed it.
    pub window: u64,
    /// The host's catalog id and the label a person reads.
    pub host: String,
    pub host_label: String,
    /// The daemon boot and snapshot revision the row was read from, so two
    /// readings of one pane id are told apart and never merged.
    pub boot: String,
    pub revision: u64,
    /// The Herdr pane, as the host named it, and the labels the snapshot lists
    /// for the workspace and tab it belongs to. A label the daemon lists for
    /// neither is absent rather than invented.
    pub pane: String,
    pub workspace: Option<String>,
    pub tab: Option<String>,
    /// The agent the daemon reports in this pane, when it reports one, and that
    /// agent's status exactly as the daemon worded it.
    pub agent: Option<String>,
    pub status: Option<AgentStatus>,
    /// When this app read the snapshot the row came from, in milliseconds since
    /// the Unix epoch, so a caller can state how old its answer is; absent when
    /// this app run has not stamped the reading.
    pub observed_ms: Option<u64>,
}

/// One host's contribution, so a caller can tell an empty answer from a
/// partial one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Coverage {
    /// The window this host belongs to.
    pub window: u64,
    /// The host, and the label a person reads; `None` when the window showed no
    /// Herdr 1 host at all, so none of its sessions are observed here.
    pub host: Option<Host>,
    /// The rows this host held that the page's filter kept, before paging.
    pub sessions: usize,
    /// Why this host contributed no rows, and `None` when it was read.
    pub unread: Option<Unread>,
}

/// The host a [`Coverage`] row is about.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Host {
    pub id: String,
    pub label: String,
}

/// Why one host was not read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Unread {
    /// The person turned this host off, so this app does not connect to it.
    Disabled,
    /// This app holds no snapshot from the host: it is connecting, stopped, or
    /// waiting for its daemon.
    NoSnapshot,
    /// The window showed a Core group or a Rex surface. Neither is a Herdr 1
    /// session host, and this app observes no Core session as one.
    NoHost,
}

/// A row of the Agents panel before section folding. Times are Unix milliseconds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Agent {
    pub target: Target,
    pub window: u64,
    pub revision: u64,
    pub status: AgentStatus,
    pub sequence: u64,
    pub section: String,
    pub change: Option<AgentChange>,
    pub osc7501: Option<spaceport_backend::program::Evidence>,
    pub idle: Option<IdleObservation>,
    pub confirmed_ms: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "reply", rename_all = "snake_case", deny_unknown_fields)]
pub enum Reply {
    Agents {
        agents: Vec<Agent>,
        total: usize,
        next: Option<usize>,
    },
    Sessions {
        sessions: Vec<Session>,
        /// Every row the filter matched, in every window, before paging.
        total: usize,
        /// The offset that asks for the rows after this page, and `None` when
        /// this page held the last of them.
        next: Option<usize>,
        /// One row per host this app looked at, read or not.
        coverage: Vec<Coverage>,
    },
    Session {
        session: Box<Session>,
    },
}

#[cfg(test)]
mod tests;
