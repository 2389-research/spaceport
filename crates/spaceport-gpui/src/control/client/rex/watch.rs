//! `rex watch`: every connected device's agents as they change, one line per
//! changed row, each carrying the cursor to resume after it.
use super::super::{Context, Output, json_line, unexpected};
use super::{agent_title, field};
use crate::cli::control::Cursor;
use crate::control::ErrorCode;
use crate::control::protocol::{Request, Response, RexOp};
use crate::rex::Health;
use crate::rex::fleet::{
    Agent, Device, Discontinuity, Document, Fleet, SCHEMA, connection_word, state_word,
};
use serde::Deserialize;
use serde_json::{Value, json};

/// The schema every line carries: one row that changed, and the cursor it
/// resumes after.
const LINE: &str = "rex.change.v2";

pub(crate) fn run(
    after: Option<Cursor>,
    wait: u64,
    json: bool,
    context: &Context,
) -> crate::Result<Output> {
    let mut stdout = std::io::stdout().lock();
    follow(after, wait, json, &mut stdout, context)
}

/// One wake of the app: the fleet it holds now, and where to resume.
fn next(after: Option<Cursor>, wait: u64, context: &Context) -> crate::Result<(Document, Cursor)> {
    let request = RexOp::Watch {
        after: after.map(|cursor| cursor.seq),
        instance: after.and_then(|cursor| cursor.instance),
        wait_seconds: wait,
    };
    let response = context.call(Request::Rex, request)?;
    let Response::Rex { reply } = response else {
        return Err(unexpected(response));
    };
    let document = Document::deserialize(&reply).map_err(crate::control::Error::Json)?;
    if document.schema != SCHEMA {
        return Err(incompatible());
    }
    let cursor = document
        .next
        .as_deref()
        .and_then(|next| next.parse::<Cursor>().ok())
        .ok_or_else(incompatible)?;
    Ok((document, cursor))
}

/// An answer this command line cannot read, or one from an app of another
/// version: the exit status unsupported takes.
pub(super) fn incompatible() -> crate::Error {
    crate::control::Error::Rejected {
        code: ErrorCode::Unsupported,
        message: "The app sent a Rex fleet this command line does not know; update one of them"
            .into(),
    }
    .into()
}

/// Writes one line per change until the app goes away or refuses. Nothing is
/// dropped on the way: every wake carries the whole fleet, and the rows a
/// reader already printed are what a line is a difference from.
fn follow(
    after: Option<Cursor>,
    wait: u64,
    json: bool,
    out: &mut impl std::io::Write,
    context: &Context,
) -> crate::Result<Output> {
    let mut after = after;
    let mut seen: Option<Fleet> = None;
    loop {
        let (document, cursor) = next(after, wait, context)?;
        let fleet = Fleet {
            devices: document.devices,
        };
        let rows = match document.discontinuity {
            // Nothing the reader printed continues into this fleet: every row
            // arrives again, after the line that says so.
            Some(reason) => {
                let mut rows = vec![Change::Resnapshot(reason)];
                rows.extend(changes(None, &fleet));
                rows
            }
            None => changes(seen.as_ref(), &fleet),
        };
        for row in &rows {
            let line = if json {
                json_line(&row.json(cursor))
            } else {
                row.text(cursor)
            };
            writeln!(out, "{line}")?;
        }
        out.flush()?;
        seen = Some(fleet);
        after = Some(cursor);
    }
}

/// One difference between the fleet a reader printed and the one the app
/// sent: a row that appeared, changed or went, or a fleet that continues no
/// earlier one.
#[derive(Clone, Debug, PartialEq)]
enum Change {
    Agent {
        device: Option<String>,
        agent: Agent,
    },
    /// An agent row the fleet no longer names, as it last was.
    AgentGone {
        device: Option<String>,
        agent: Agent,
    },
    Device {
        device: Option<String>,
        state: Health,
        sessions: usize,
        observed_at: Option<u64>,
    },
    DeviceGone {
        device: Option<String>,
    },
    Resnapshot(Discontinuity),
}

/// Every row that differs between what the reader had and what the app sent,
/// in the order the fleet lists them. A row is named by its device first, so
/// two hosts that share session and block IDs stay apart.
fn changes(seen: Option<&Fleet>, fleet: &Fleet) -> Vec<Change> {
    let Some(seen) = seen else {
        return fleet.devices.iter().flat_map(appeared).collect();
    };
    let mut rows = Vec::new();
    for device in &fleet.devices {
        match seen.devices.iter().find(|old| old.target == device.target) {
            Some(old) => rows.extend(device_changes(old, device)),
            None => rows.extend(appeared(device)),
        }
    }
    for device in &seen.devices {
        if !fleet.devices.iter().any(|now| now.target == device.target) {
            rows.extend(vanished(device));
        }
    }
    rows
}

/// Every row of a device the reader had not seen: the device, then its agents.
fn appeared(device: &Device) -> Vec<Change> {
    let mut rows = vec![Change::device(device)];
    rows.extend(device.agents.iter().map(|agent| Change::Agent {
        device: device.target.clone(),
        agent: agent.clone(),
    }));
    rows
}

/// Every row of a device the reader knew and the fleet no longer names: its
/// agents, then the device itself.
fn vanished(device: &Device) -> Vec<Change> {
    let mut rows: Vec<Change> = device
        .agents
        .iter()
        .map(|agent| Change::AgentGone {
            device: device.target.clone(),
            agent: agent.clone(),
        })
        .collect();
    rows.push(Change::DeviceGone {
        device: device.target.clone(),
    });
    rows
}

/// The rows of a device the reader had and the app now reports differently:
/// its connection first, then its agents.
fn device_changes(old: &Device, now: &Device) -> Vec<Change> {
    let mut rows = Vec::new();
    if (old.state, old.sessions, old.observed_at) != (now.state, now.sessions, now.observed_at) {
        rows.push(Change::device(now));
    }
    for agent in &now.agents {
        let before = old.agents.iter().find(|old| same_row(old, agent));
        if before != Some(agent) {
            rows.push(Change::Agent {
                device: now.target.clone(),
                agent: agent.clone(),
            });
        }
    }
    for agent in &old.agents {
        if !now.agents.iter().any(|now| same_row(now, agent)) {
            rows.push(Change::AgentGone {
                device: now.target.clone(),
                agent: agent.clone(),
            });
        }
    }
    rows
}

/// Whether two agents are the same row of a device: its own session and block
/// IDs, which two devices may share.
fn same_row(old: &Agent, now: &Agent) -> bool {
    (old.session_id.as_str(), old.block_id.as_str())
        == (now.session_id.as_str(), now.block_id.as_str())
}

impl Change {
    fn device(device: &Device) -> Self {
        Self::Device {
            device: device.target.clone(),
            state: device.state,
            sessions: device.sessions,
            observed_at: device.observed_at,
        }
    }

    /// The row as one JSON object a script reads, with the cursor to resume
    /// after it.
    fn json(&self, cursor: Cursor) -> Value {
        let cursor = cursor.to_string();
        match self {
            Self::Agent { device, agent } => json!({
                "schema": LINE, "cursor": cursor, "change": "agent",
                "device": device, "agent": agent,
            }),
            Self::AgentGone { device, agent } => json!({
                "schema": LINE, "cursor": cursor, "change": "agent_gone",
                "device": device, "agent": agent,
            }),
            Self::Device {
                device,
                state,
                sessions,
                observed_at,
            } => json!({
                "schema": LINE, "cursor": cursor, "change": "device",
                "device": device, "state": state, "sessions": sessions,
                "observed_at": observed_at,
            }),
            Self::DeviceGone { device } => json!({
                "schema": LINE, "cursor": cursor, "change": "device_gone",
                "device": device,
            }),
            Self::Resnapshot(reason) => json!({
                "schema": LINE, "cursor": cursor, "change": "resnapshot",
                "reason": reason.word(),
            }),
        }
    }

    /// The row as one line, starting with the cursor to resume after it.
    fn text(&self, cursor: Cursor) -> String {
        match self {
            Self::Agent { device, agent } => format!(
                "{cursor}  {}  {}  {}/{}  {}{}",
                device_word(device.as_deref()),
                state_word(agent.state, agent.reported),
                field(&agent.session_id),
                field(&agent.block_id),
                agent_title(agent),
                if agent.detached { "  detached" } else { "" },
            ),
            Self::AgentGone { device, agent } => format!(
                "{cursor}  {}  gone  {}/{}",
                device_word(device.as_deref()),
                field(&agent.session_id),
                field(&agent.block_id),
            ),
            Self::Device {
                device,
                state,
                sessions,
                observed_at,
            } => {
                let noun = if *sessions == 1 {
                    "session"
                } else {
                    "sessions"
                };
                let at = observed_at.map_or_else(|| "-".into(), |at| at.to_string());
                format!(
                    "{cursor}  {}  {}  {sessions} {noun}  observed {at}",
                    device_word(device.as_deref()),
                    connection_word(*state),
                )
            }
            Self::DeviceGone { device } => {
                format!("{cursor}  {}  gone", device_word(device.as_deref()))
            }
            Self::Resnapshot(reason) => format!("{cursor}  resnapshot  {}", reason.word()),
        }
    }
}

/// A device's target, or `-` for a window's own surface, which has none.
fn device_word(target: Option<&str>) -> String {
    target.map_or_else(|| "-".into(), field)
}

#[cfg(test)]
mod tests;
