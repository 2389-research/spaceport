// ABOUTME: Names, as one closed type, what one observed session asks of a person.
// ABOUTME: Keeps waiting, failed, finished, idle, unknown, offline and absent apart.
//! What one Briefing row says about a session: one label, derived only from the
//! observation a reader already holds.
//!
//! A label answers "why is this row here, and what might it need?" and nothing
//! else. It carries no wording, no action and no question, so each client
//! writes its own word for an [`Attention`] and decides what its row offers. The
//! desktop snapshot reader and the mobile projection derive it the same way, so
//! one [`Observation`](crate::briefing_observation::Observation) gives both
//! readers the same word. The label alone says nothing about which reading it
//! came from: the provenance, the interval's coverage and the request stay in
//! the observation.
//!
//! The states clients have merged by accident stay apart here:
//!
//! - [`Attention::Waiting`] is the daemon's `Blocked`: the agent waits for the
//!   person. It does not say what for. A question, its fields and its reply
//!   route exist only where a source supplied them, in the observation's own
//!   `request`; this label never invents one, and a supplied request does not
//!   change it.
//! - [`Attention::Finished`] is `Done`: work a person can review. It is
//!   finished, never reviewed, and not a claim that it succeeded. Finished work
//!   is what a review marker advances over.
//! - [`Attention::Failed`] is a failure a source reported. A failed session is
//!   never drawn as finished or as working, and the error's wording and time
//!   stay with the report that gave them.
//! - [`Attention::Unknown`] is the daemon saying it does not know the status:
//!   the source answered. [`Attention::Offline`] is no fresh answer at all, so
//!   the observation's retained report and last seen time are what the caller
//!   shows, and it shows them as retained.
//! - [`Attention::Absent`] is the source answering without listing the session,
//!   so no supported terminal is known for it. It is neither offline nor
//!   unknown.
//!
//! The coverage a reader holds for the interval since its last check belongs to
//! the observation, not to the label: a missing interval is stated as a gap by
//! the caller and never turns a label into a claim that nothing happened.
//!
//! Nothing here reads a clock, a terminal, a store or a connection, and nothing
//! changes focus, a badge or a badge policy. The caller supplies the failure
//! fact and keeps its own report.

use crate::{
    briefing_observation::{Observation, Reading},
    protocol::AgentStatus,
};

/// Whether the source that reports a session's own turn said it failed.
///
/// The daemon's status has no failure: `Done` says work finished, never that it
/// succeeded or failed. A failure reaches a client only from the source that
/// reported it, and that source keeps the error's wording and time. This is the
/// one fact a label needs from it.
///
/// A caller passes [`Reported`](Self::Reported) only for a failure its source
/// reported and still holds as the latest word about the session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// No source reported the session failing.
    Unreported,
    /// A source reported the session failing.
    Reported,
}

/// What one observed session asks of the person reading its row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Attention {
    /// The daemon says the agent is working, so a change is in progress and the
    /// last known change is what the row shows.
    Working,
    /// The daemon says the agent waits for the person, without saying what for.
    /// A request is present only when the observation carries one.
    Waiting,
    /// Work finished and can be reviewed. Not reviewed, and not a claim that it
    /// succeeded: [`Failed`](Self::Failed) is the state a failure gets.
    Finished,
    /// The agent is idle: its last activity, which is not a claim of success.
    Idle,
    /// A source reported the session failing. Kept apart from finished work.
    Failed,
    /// The daemon's own status is unknown. The source answered;
    /// [`Offline`](Self::Offline) is the state for having no fresh answer.
    Unknown,
    /// No fresh answer was read. The observation's last seen time and retained
    /// report are what the caller may show, as retained.
    Offline,
    /// The source answered and did not list the session, so no supported
    /// terminal is known for it.
    Absent,
}

/// The label `observation` gives its row. `failure` is the fact the source
/// that owns the session's turn reported about it.
///
/// A fresh reading's status decides the label, except that a reported failure
/// replaces it: a failed session is never finished or working. A reading with
/// no fresh answer decides the label on its own, because it says nothing about
/// the session now.
pub fn attention<I, R>(observation: &Observation<I, R>, failure: Failure) -> Attention {
    match (observation.reading(), failure) {
        (&Reading::Reported(_), Failure::Reported) => Attention::Failed,
        (&Reading::Reported(report), Failure::Unreported) => status_attention(report.status()),
        (&Reading::Offline(_), _) => Attention::Offline,
        (&Reading::Absent { .. }, _) => Attention::Absent,
    }
}

/// The label one daemon status earns on its own, with no failure reported.
fn status_attention(status: AgentStatus) -> Attention {
    match status {
        AgentStatus::Working => Attention::Working,
        AgentStatus::Blocked => Attention::Waiting,
        AgentStatus::Done => Attention::Finished,
        AgentStatus::Idle => Attention::Idle,
        AgentStatus::Unknown => Attention::Unknown,
    }
}
