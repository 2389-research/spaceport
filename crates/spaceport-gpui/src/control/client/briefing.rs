//! `briefing`: one session's bounded status, its terminal, or the mark of what
//! was read, printed for a person or a script.
#[cfg(test)]
mod tests;

use super::{Context, Output, unexpected};
use crate::control::protocol::{
    Request, Response,
    briefing::{BriefingOp, BriefingStatus, Outcome, Reply},
};
use std::fmt::Write as _;

/// `pane`'s status as one line: what the reading says, how old it is, how much
/// arrived after the person's review marker, and what is unknown.
pub(super) fn describe(pane: &str, status: &BriefingStatus) -> String {
    let mut line = format!("{pane}  {}", status.label);
    match status.age_ms {
        Some(ms) => {
            let _ = write!(line, "  read {}s ago", ms / 1_000);
        }
        // A clock that stepped back cannot support an age, so none is claimed.
        None => line.push_str("  age unstated"),
    }
    let _ = write!(line, "  {} unread", status.unread);
    if !status.gaps.is_empty() {
        let _ = write!(line, "  gaps: {}", status.gaps.join(", "));
    }
    line
}

/// `pane`'s mark as one line: the boundary it reached, and what that did to the
/// review marker.
pub(super) fn describe_marked(pane: &str, through: &str, outcome: Outcome) -> String {
    format!("{pane}  reviewed through {through}  {}", phrase(outcome))
}

/// What `outcome` says in a person's words.
fn phrase(outcome: Outcome) -> &'static str {
    match outcome {
        Outcome::Advanced => "advanced",
        Outcome::AfterGap => "after a gap",
        Outcome::Unchanged => "unchanged",
    }
}

/// What `outcome` is called in an answer a script reads.
fn word(outcome: Outcome) -> &'static str {
    match outcome {
        Outcome::Advanced => "advanced",
        Outcome::AfterGap => "after_gap",
        Outcome::Unchanged => "unchanged",
    }
}

/// Prints what `spaceport briefing` answers.
pub(super) fn briefing(op: BriefingOp, context: &Context) -> crate::Result<Output> {
    match context.call(Request::Briefing, op)? {
        Response::Briefing {
            reply:
                Reply::Status {
                    pane_id,
                    through,
                    status,
                },
        } => Output::data(
            describe(&pane_id, &status),
            &serde_json::json!({
                "pane_id": pane_id,
                "through": through,
                "label": status.label,
                "unread": status.unread,
                "age_ms": status.age_ms,
                "gaps": status.gaps,
            }),
        ),
        // The pane the window asked its host to focus.
        Response::Briefing {
            reply: Reply::Open { pane_id },
        } => Output::data(
            format!("Asked the host to focus pane {pane_id}"),
            &serde_json::json!({ "pane_id": pane_id }),
        ),
        // What the window marked, and the boundary it reached.
        Response::Briefing {
            reply:
                Reply::Marked {
                    pane_id,
                    through,
                    outcome,
                },
        } => Output::data(
            describe_marked(&pane_id, &through, outcome),
            &serde_json::json!({
                "pane_id": pane_id,
                "through": through,
                "outcome": word(outcome),
            }),
        ),
        response => Err(unexpected(response)),
    }
}
