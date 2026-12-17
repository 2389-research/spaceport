//! One session's bounded Briefing status, the open of its pane, and the mark of
//! what was read.
//!
//! A status states four things and nothing else: what the daemon says the
//! session asks of its person, how long ago this app read that, how much
//! arrived after the person's review marker, and which stretches of the
//! interval are unknown. It carries no prompt, no terminal cell, no path, no
//! draft and no session key, so a caller that prints one cannot quote any of
//! them. The boundary it names is the place in the window's own record that
//! answer was read as of, written `ISSUER:ORDINAL`, which only the window that
//! made it can place.
//!
//! Opening names the one pane of a listed session. The host and the daemon boot
//! beside that pane are the reading's to supply, because a pane id names a
//! session only inside one boot on one host; naming the pane here is the whole
//! target, and nothing spawns a pane, creates a session or sends input.
//!
//! A mark is the person's own act, taken from outside the window: it moves one
//! session's review marker through exactly the boundary a caller was shown, so
//! a change that arrived after that boundary stays unread.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum BriefingOp {
    /// One listed pane's status in the window's Briefing reading. The pane is
    /// the target: the host and daemon boot the reading supplies decide which
    /// session that pane names, so no focused pane and no client-side guess
    /// stands in for it.
    Status { pane_id: String },
    /// Open the terminal of the session the window's Briefing reading lists for
    /// one pane, by focusing that same pane.
    ///
    /// The app answers only for a row its reading holds and that the snapshot
    /// it shows still verifies: a pane the reading does not list, a pane it
    /// lists twice, and a row whose daemon boot or place the snapshot no longer
    /// holds each refuse, and a refusal sends no focus request at all.
    Open { pane_id: String },
    /// Marks one listed pane's session reviewed through `through`: the
    /// boundary a status answer carried, which is the newest fact that answer
    /// was read as of. An interval a caller did not observe has no boundary to
    /// name, so nothing is marked by naming the newest fact the window holds.
    Mark {
        /// The pane whose session is marked, as `status` names it.
        pane_id: String,
        /// The `through` a `briefing status` answer printed. A boundary from
        /// another window, another connection or an earlier app run, and one
        /// ahead of every fact this window observed, is refused rather than
        /// read into the record in hand.
        through: String,
    },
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
        /// The boundary this answer was read as of, which `briefing mark PANE
        /// --through` takes to review exactly what this answer counted.
        through: String,
        /// Boxed because a control response is passed by value: the server
        /// answers with this reply as the error half of a result, and one
        /// answer's four facts would otherwise put every response over the
        /// size a result may carry.
        status: Box<BriefingStatus>,
    },
    /// The exact pane the window asked its host to focus, echoed so one answer
    /// names its target.
    Open { pane_id: String },
    /// What a mark did to the marker of the session the caller named.
    Marked {
        /// The pane the caller named, echoed so one answer names its target.
        pane_id: String,
        /// The boundary the mark reached, echoed as it was given, so a caller
        /// keeps the one it saw rather than the one the window holds now.
        through: String,
        outcome: Outcome,
    },
}

/// What an explicit mark did to one session's review marker. Only the first two
/// move it, and both were a boundary this window issued and had not reached.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    /// The marker moved forward over an interval the window kept whole.
    Advanced,
    /// The marker moved forward, and part of the interval it now covers was
    /// never observed: the window dropped facts to stay within its ceilings,
    /// the daemon started again, or the record the older marker was measured
    /// against was replaced.
    AfterGap,
    /// Everything through that boundary was already reviewed, so nothing moved
    /// and marking one interval twice is harmless.
    Unchanged,
}

#[cfg(test)]
mod tests;
