// ABOUTME: Read the running app's last Rex observation without contacting Rex.
// ABOUTME: Show block placement and attention while preserving the full report for scripts.
use super::{Context, Output, unexpected};
use crate::control::protocol::{Request, Response, RexOp};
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

fn field(value: &str) -> String {
    crate::notifications::safe_text(value, usize::MAX)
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
