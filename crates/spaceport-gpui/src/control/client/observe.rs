// ABOUTME: Prints what `observe` read of the app's sessions, for a person or a script.
// ABOUTME: States the hosts it could not read, so a short page is never a claim.
#[cfg(test)]
mod tests;

use super::{Context, Output, unexpected};
use crate::control::protocol::{
    Request, Response,
    observe::{Agent, Coverage, ObserveOp, Reply, Session, Unread},
};
use std::fmt::Write as _;

/// Prints what `spaceport observe` answers.
pub(super) fn observe(op: ObserveOp, context: &Context) -> crate::Result<Output> {
    match context.call(Request::Observe, op)? {
        Response::Observe { reply } => match reply {
            Reply::Agents {
                agents,
                total,
                next,
            } => Output::data(
                agent_page(&agents, next),
                &serde_json::json!({"agents":agents, "total":total, "next":next}),
            ),
            Reply::Sessions {
                sessions,
                total,
                next,
                coverage,
            } => Output::data(
                page(&sessions, total, next, &coverage),
                &serde_json::json!({
                    "sessions": sessions,
                    "total": total,
                    "next": next,
                    "coverage": coverage,
                }),
            ),
            Reply::Session { session } => {
                Output::data(line(&session), &serde_json::json!({ "session": session }))
            }
        },
        response => Err(unexpected(response)),
    }
}

fn agent_page(agents: &[Agent], next: Option<usize>) -> String {
    let mut text = String::new();
    for agent in agents {
        let _ = write!(text, "{}  ", agent.target.as_str());
        match agent.change {
            None => text.push_str("no history -> "),
            Some(change) => match change.previous {
                None => text.push_str("first seen -> "),
                Some(previous) => {
                    let gap = if previous.across_gap { " (gap)" } else { "" };
                    let _ = write!(
                        text,
                        "{} #{}{gap} -> ",
                        previous.status.as_str(),
                        previous.sequence
                    );
                }
            },
        }
        let _ = write!(
            text,
            "{} #{}  {}",
            agent.status.as_str(),
            agent.sequence,
            agent.section
        );
        if let Some(report) = agent.osc7501 {
            let _ = write!(text, "  OSC 7501 {:?}", report.state);
        }
        if let Some(idle) = agent.idle {
            let bound = if idle.onset_observed { "" } else { ">=" };
            if let Some(ms) = agent.confirmed_ms.checked_sub(idle.first_observed_ms) {
                let _ = write!(text, "  {bound}{}s", ms / 1000);
            } else {
                text.push_str("  clock moved back");
            }
            if agent.change.is_some_and(|change| change.idle_restored) {
                text.push_str(" restored");
            }
        }
        text.push('\n');
    }
    if agents.is_empty() {
        text.push_str("No matching agents on this page\n");
    }
    if let Some(next) = next {
        let _ = writeln!(text, "More agents with --offset {next}");
    }
    text
}

/// One page: its rows, what it did not reach, and the hosts it could not read.
fn page(sessions: &[Session], total: usize, next: Option<usize>, coverage: &[Coverage]) -> String {
    let mut text = String::new();
    for session in sessions {
        let _ = writeln!(text, "{}", line(session));
    }
    if sessions.is_empty() {
        text.push_str("No observed session matches\n");
    }
    if let Some(next) = next {
        let _ = writeln!(
            text,
            "{} of {total} sessions shown; --offset {next} asks for the rest",
            sessions.len()
        );
    }
    for host in coverage.iter().filter(|host| host.unread.is_some()) {
        let _ = writeln!(text, "{}", unread(host));
    }
    text
}

/// One session as one line: its target, the host and place that hold it, the
/// agent the daemon reports in it, and that agent's status.
fn line(session: &Session) -> String {
    format!(
        "{}  {}  {}  {}  {}",
        session.target.as_str(),
        session.host_label,
        place(session),
        session.agent.as_deref().unwrap_or("-"),
        status(session),
    )
}

/// The workspace and tab a session sits in, as the snapshot labelled them.
fn place(session: &Session) -> String {
    match (&session.workspace, &session.tab) {
        (Some(workspace), Some(tab)) => format!("{workspace}/{tab}"),
        (Some(workspace), None) => workspace.clone(),
        (None, Some(tab)) => tab.clone(),
        (None, None) => "-".to_owned(),
    }
}

/// What the daemon last said about the session's agent.
fn status(session: &Session) -> &'static str {
    match session.status {
        Some(status) => status.as_str(),
        None => "no agent",
    }
}

/// One host no row came from, and why: a page that leaves it out says so
/// rather than reporting that its sessions ended.
fn unread(host: &Coverage) -> String {
    let named = host.host.as_ref().map_or_else(
        || format!("window {}", host.window),
        |host| host.label.clone(),
    );
    let why = match host.unread {
        Some(Unread::Disabled) => "is turned off, so it was not read",
        Some(Unread::NoSnapshot) => "has not been read yet, so its sessions are unknown",
        Some(Unread::NoHost) => "shows no Herdr 1 host, so it has no sessions to read",
        None => "was read",
    };
    format!("{named}  {why}")
}
