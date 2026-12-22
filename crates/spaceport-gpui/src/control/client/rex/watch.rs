//! `rex watch`: every connected device's agents as they change, one line per
//! changed row, each carrying the cursor to resume after it. A saved device the
//! app does not hold is observed by the watch itself and recovered on the
//! runtime's curve.
use super::super::{Context, Output, json_line, unexpected};
use super::{agent_title, failure_of, field};
use crate::cli::control::Cursor;
use crate::control::ErrorCode;
use crate::control::protocol::rex::Failure;
use crate::control::protocol::{Request, Response, RexOp};
use crate::rex::Health;
use crate::rex::fleet::{
    Agent, Device, Discontinuity, Document, Fleet, SCHEMA, connection_word, state_word,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeSet;

#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) mod recover;

/// Windows cannot open a Rex device, so a watch there recovers nothing and
/// reads only the app's fleet.
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
pub(crate) mod recover {
    use crate::rex::fleet::Device;
    use std::collections::BTreeSet;

    pub(crate) struct Recovering;

    impl Recovering {
        pub(crate) fn load() -> Self {
            Self
        }
        pub(crate) fn none() -> Self {
            Self
        }
        pub(crate) fn recovering(&self) -> bool {
            false
        }
        pub(crate) fn reconcile(&mut self, _held: &BTreeSet<String>) {}
        pub(crate) fn drain(&mut self) {}
        pub(crate) fn rows(&self) -> std::iter::Empty<&Device> {
            std::iter::empty()
        }
    }
}

/// The schema every line carries: one row that changed, and the cursor it
/// resumes after. `rex.change.v3` added `failure` to a device row.
const LINE: &str = "rex.change.v3";

/// How long the app's watch request may park while a device is recovering: the
/// app answers at once when its own fleet changes, and the watch takes the
/// recovered device's rows between two parks.
const RESCAN: u64 = 1;

pub(crate) fn run(
    after: Option<Cursor>,
    wait: u64,
    json: bool,
    context: &Context,
) -> crate::Result<Output> {
    let mut stdout = std::io::stdout().lock();
    let mut recovered = recover::Recovering::load();
    follow(after, wait, json, &mut stdout, context, &mut recovered)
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
    recovered: &mut recover::Recovering,
) -> crate::Result<Output> {
    let instance = instance();
    let mut revision = 0u64;
    let mut resume = resume(after, instance, revision);
    let mut after = after;
    let mut app_after = None;
    let mut seen: Option<Fleet> = None;
    loop {
        // The app's fleet. While a device is recovering, the request parks
        // only briefly so the device's rows print as they change.
        let park = park_for(wait, recovered.recovering());
        let (document, cursor) = next(app_after, park, context)?;
        app_after = Some(cursor);
        recovered.reconcile(&held(&document.devices));
        recovered.drain();
        let fleet = merge(&document.devices, recovered.rows());
        let observed = serde_json::to_string(&fleet).unwrap_or_default();
        let changed = seen
            .as_ref()
            .is_none_or(|last| serde_json::to_string(last).unwrap_or_default() != observed);
        if changed {
            revision += 1;
        }
        let due = resume.is_some() || after.is_none_or(|cursor| revision > cursor.seq);
        if due {
            let cursor = Cursor {
                instance: Some(instance),
                seq: revision,
            };
            let rows = match resume.take() {
                // Nothing the reader printed continues into this run: every row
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
        }
        seen = Some(fleet);
        after = Some(Cursor {
            instance: Some(instance),
            seq: revision,
        });
    }
}

/// This watch's own run, so a cursor another process printed is told apart:
/// the process ID with the time it first answered.
fn instance() -> u64 {
    static INSTANCE: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    *INSTANCE.get_or_init(|| {
        let started = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| since.as_millis() as u64);
        (u64::from(std::process::id()) << 40) ^ started
    })
}

/// Why the cursor a reader named cannot be continued: another watch printed
/// it, or the revision is ahead of anything this run handed out.
fn resume(after: Option<Cursor>, instance: u64, revision: u64) -> Option<Discontinuity> {
    match after {
        None => None,
        Some(cursor) if cursor.instance.is_some_and(|theirs| theirs != instance) => {
            Some(Discontinuity::AppRestarted)
        }
        Some(cursor) if cursor.seq > revision => Some(Discontinuity::UnknownRevision),
        Some(_) => None,
    }
}

/// How long the app's watch request may park: the whole wait when nothing is
/// recovering, and one rescan while a device is.
fn park_for(wait: u64, recovering: bool) -> u64 {
    if recovering { wait.min(RESCAN) } else { wait }
}

/// The targets the app holds now: its fleet names every device it has open.
fn held(devices: &[Device]) -> BTreeSet<String> {
    devices
        .iter()
        .filter_map(|device| device.target.clone())
        .collect()
}

/// The fleet the watch prints: the app's own rows, then a row for each device
/// the watch recovers that the app does not hold, ordered by target — the
/// order the app's own fleet is in, so a recovered device sits where the app
/// would list it.
fn merge<'a>(app: &[Device], recovered: impl Iterator<Item = &'a Device>) -> Fleet {
    let mut devices = app.to_vec();
    for row in recovered {
        if row.target.is_some() && !devices.iter().any(|held| held.target == row.target) {
            devices.push(row.clone());
        }
    }
    devices.sort_by(|left, right| left.target.cmp(&right.target));
    Fleet { devices }
}

/// One difference between the fleet a reader printed and the one the app
/// sent: a row that appeared, changed or went, or a fleet that continues no
/// earlier one.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Change {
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
        failure: Option<Failure>,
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
pub(crate) fn changes(seen: Option<&Fleet>, fleet: &Fleet) -> Vec<Change> {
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
    if (old.state, old.failure, old.sessions, old.observed_at)
        != (now.state, now.failure, now.sessions, now.observed_at)
    {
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
            failure: device.failure,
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
                failure,
                sessions,
                observed_at,
            } => {
                let mut line = json!({
                    "schema": LINE, "cursor": cursor, "change": "device",
                    "device": device, "state": state, "sessions": sessions,
                    "observed_at": observed_at,
                });
                if let Some(failure) = failure {
                    line["failure"] = json!(failure);
                }
                line
            }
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
    pub(crate) fn text(&self, cursor: Cursor) -> String {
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
                failure,
                sessions,
                observed_at,
            } => {
                let noun = if *sessions == 1 {
                    "session"
                } else {
                    "sessions"
                };
                let at = observed_at.map_or_else(|| "-".into(), |at| at.to_string());
                let diagnosis = failure
                    .map_or_else(String::new, |failure| format!("  {}", failure_of(failure)));
                format!(
                    "{cursor}  {}  {}{diagnosis}  {sessions} {noun}  observed {at}",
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
