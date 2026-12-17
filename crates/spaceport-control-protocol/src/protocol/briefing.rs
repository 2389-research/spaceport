//! One session's bounded Briefing status, read from a window's own reading.
//!
//! A status states four things and nothing else: what the daemon says the
//! session asks of its person, how long ago this app read that, how much
//! arrived after the person's review marker, and which stretches of the
//! interval are unknown. It carries no prompt, no terminal cell, no path, no
//! draft and no session key, so a caller that prints one cannot quote any of
//! them.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum BriefingOp {
    /// One listed pane's status in the window's Briefing reading. The pane is
    /// the target: the host and daemon boot the reading supplies decide which
    /// session that pane names, so no focused pane and no client-side guess
    /// stands in for it.
    Status { pane_id: String },
}

/// What one session's Briefing status states.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BriefingStatus {
    /// "waiting", "working", "finished", "idle", "failed", "unknown",
    /// "offline" or "absent": what the source says the session asks of its
    /// person now. It is the daemon's whole claim, not an outcome or a request.
    pub label: String,
    /// How many kept changes arrived after the review marker. The changes
    /// themselves stay in the window's detail.
    pub unread: usize,
    /// Milliseconds between the reading and this answer, and absent when the
    /// caller's clock reads earlier than the reading itself.
    #[serde(default)]
    pub age_ms: Option<u64>,
    /// Each reason a stretch of the interval since the last check is unknown:
    /// "no_record", "replaced", "lost", "no_answer" or "unrecorded", each at
    /// most once.
    pub gaps: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Reply {
    /// The status of the pane the caller asked about.
    Status {
        /// The pane the caller named, echoed so one answer names its target.
        pane_id: String,
        status: BriefingStatus,
    },
}

#[cfg(test)]
mod tests;
