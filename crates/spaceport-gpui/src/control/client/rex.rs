// ABOUTME: Read the running app's last Rex observation without contacting Rex.
// ABOUTME: Show block placement and attention, and every device's agents for supervision.
use super::{Context, Output, unexpected};
use crate::control::protocol::{Request, Response, RexOp};
#[cfg(any(target_os = "macos", target_os = "linux", test))]
use crate::rex::fleet::{Fleet, connection_word, state_word};
use serde::Deserialize;
use serde_json::Value;
use spaceport_rex_client::Roster;
use std::fmt::Write as _;

#[derive(Deserialize)]
struct Device {
    sessions: Option<usize>,
    state: String,
    target: String,
}

#[derive(Deserialize)]
struct Report {
    #[serde(default)]
    devices: Vec<Device>,
    observed_at: Option<u64>,
    roster: Option<Roster>,
    state: String,
    target: Option<String>,
}

pub(super) fn run(context: &Context, op: RexOp) -> crate::Result<Output> {
    match context.call(Request::Rex, op)? {
        Response::Rex { reply } => output(reply),
        Response::Done { message } => Ok(Output::message(message)),
        response => Err(unexpected(response)),
    }
}

/// The agents of every connected device, most urgent first: one request, one
/// read-only answer, and no terminal contents.
#[cfg(any(target_os = "macos", target_os = "linux", test))]
pub(super) fn agents(context: &Context, query: Option<String>) -> crate::Result<Output> {
    match context.call(Request::Rex, RexOp::Agents {})? {
        Response::Rex { reply } => agents_output(reply, query.as_deref()),
        Response::Done { message } => Ok(Output::message(message)),
        response => Err(unexpected(response)),
    }
}

/// Windows has no Rex observation, so the app refuses the request.
#[cfg(not(any(target_os = "macos", target_os = "linux", test)))]
pub(super) fn agents(context: &Context, _query: Option<String>) -> crate::Result<Output> {
    match context.call(Request::Rex, RexOp::Agents {})? {
        Response::Done { message } => Ok(Output::message(message)),
        response => Err(unexpected(response)),
    }
}

fn field(value: &str) -> String {
    crate::notifications::safe_text(value, usize::MAX)
}

/// When a report or observation happened, or `-` when the server sent none.
#[cfg(any(target_os = "macos", target_os = "linux", test))]
fn at(seconds: Option<u64>) -> String {
    seconds.map_or_else(|| "-".into(), |seconds| seconds.to_string())
}

pub(super) fn output(json: Value) -> crate::Result<Output> {
    let report = Report::deserialize(&json).map_err(crate::control::Error::Json)?;
    let mut text = format!("Rex {}", field(&report.state));
    if let Some(target) = report.target {
        let _ = write!(text, "  {}", field(&target));
    }
    if let Some(observed) = report.observed_at {
        let _ = write!(text, "  observed {observed}");
    }
    if let Some(roster) = report.roster {
        for session in roster.sessions {
            let _ = write!(
                text,
                "\n{}  {}",
                field(&session.session_id),
                field(&session.label)
            );
            for block in session.blocks {
                let placement = match (&block.window_id, &block.layer_id) {
                    (Some(window), Some(layer)) => format!("{}/{}", field(window), field(layer)),
                    _ => "detached".into(),
                };
                let attention = serde_json::to_value(block.attention())?;
                let _ = write!(
                    text,
                    "\n  {}  {}  {}  {}",
                    field(&block.block_id),
                    placement,
                    attention.as_str().unwrap_or("unsupported"),
                    field(&block.label)
                );
            }
        }
    }
    for device in report.devices {
        let _ = write!(
            text,
            "\n{}  {}",
            field(&device.target),
            field(&device.state)
        );
        if let Some(count) = device.sessions {
            let noun = if count == 1 { "session" } else { "sessions" };
            let _ = write!(text, "  {count} {noun}");
        }
    }
    Ok(Output {
        text,
        json,
        status: 0,
        stderr: String::new(),
    })
}

/// The supervision list, and the same rows as JSON for another agent to read.
#[cfg(any(target_os = "macos", target_os = "linux", test))]
pub(super) fn agents_output(json: Value, query: Option<&str>) -> crate::Result<Output> {
    let mut fleet = Fleet::deserialize(&json).map_err(crate::control::Error::Json)?;
    fleet.retain_matching(query);
    let mut lines = Vec::new();
    if let Some(query) = query.filter(|query| !query.is_empty()) {
        lines.push(format!("matching {}", field(query)));
    }
    for device in &fleet.devices {
        let target = device.target.as_deref().map_or_else(|| "-".into(), field);
        let sessions = match device.sessions {
            1 => "1 session".to_owned(),
            count => format!("{count} sessions"),
        };
        lines.push(format!(
            "{}  {}  observed {}  {sessions}",
            target,
            connection_word(device.state),
            at(device.observed_at),
        ));
        for agent in &device.agents {
            // The name the terminal reports, unless it only repeats the label.
            let named = agent.name.as_deref().filter(|name| *name != agent.label);
            let title = match named {
                Some(name) => format!(
                    "{} · {} · {}",
                    field(name),
                    field(&agent.label),
                    field(&agent.session)
                ),
                None => format!("{} · {}", field(&agent.label), field(&agent.session)),
            };
            let place = if agent.detached { "  detached" } else { "" };
            lines.push(format!(
                "  {}  {}/{}  {title}  since {}{place}",
                state_word(agent.state, agent.reported),
                field(&agent.session_id),
                field(&agent.block_id),
                at(agent.updated_at),
            ));
            for report in agent.reports.iter().filter(|report| !report.id.is_empty()) {
                let kind = report.kind.as_deref().map_or_else(|| "-".into(), field);
                let mut line = format!(
                    "    {}  {}  {kind}",
                    field(&report.id),
                    state_word(report.state, true),
                );
                if let Some(reason) = report
                    .reason
                    .as_deref()
                    .map(field)
                    .filter(|r| !r.is_empty())
                {
                    line.push_str("  ");
                    line.push_str(&reason);
                }
                lines.push(line);
            }
        }
    }
    Ok(Output {
        text: lines.join("\n"),
        json: serde_json::to_value(&fleet)?,
        status: 0,
        stderr: String::new(),
    })
}
