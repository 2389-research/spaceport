// ABOUTME: Report every connected Rex device's agents as one read-only fleet view.
// ABOUTME: Keep connection, terminal and agent state apart, with child reports and freshness.
use super::{Health, Monitor, Observation, Row, State};
use crate::control::Cursor;
use gpui::App;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use spaceport_rex_client::{Owner, Unknown};

/// Every connected Rex device and the agents its roster names, each device's
/// most urgent first. A window's own surface and the saved devices it keeps
/// connected are separate entries, even when their targets look alike.
#[derive(Debug, Default, Deserialize, PartialEq, Serialize)]
pub(crate) struct Fleet {
    #[serde(default)]
    pub(crate) devices: Vec<Device>,
}

/// The schema name and version every fleet document declares, so a reader
/// can tell the shape it knows from one it must refuse.
pub(crate) const SCHEMA: &str = "rex.fleet.v2";

/// One answer about the fleet: `rex agents` prints the current one, and each
/// `rex watch` wake carries the one that changed.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub(crate) struct Document {
    pub(crate) schema: String,
    /// Where a `rex watch` reader resumes: the app run and revision this
    /// fleet is. Absent from a one-shot read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) next: Option<String>,
    /// Why this fleet continues no earlier one. Absent when it does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) discontinuity: Option<Discontinuity>,
    #[serde(default)]
    pub(crate) devices: Vec<Device>,
}

/// Why a `rex watch` reader cannot resume from the cursor it named: the app
/// it watched has gone and another answers now, or the revision is not one
/// this run counts. Either way the reader is told the fleet it has is not
/// continued, rather than shown a difference against rows it never saw.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Discontinuity {
    AppRestarted,
    UnknownRevision,
}

impl Discontinuity {
    /// The word a reader sees: the JSON carries the same one.
    pub(crate) fn word(self) -> &'static str {
        match self {
            Self::AppRestarted => "app_restarted",
            Self::UnknownRevision => "unknown_revision",
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct Device {
    /// The saved device whose roster this is. Null for a window's own surface.
    pub(crate) target: Option<String>,
    /// How the connection is doing, which says nothing about its agents.
    pub(crate) state: Health,
    /// Unix seconds of that device's last complete observation.
    pub(crate) observed_at: Option<u64>,
    pub(crate) sessions: usize,
    #[serde(default)]
    pub(crate) agents: Vec<Agent>,
}

/// One terminal whose creator reports status, which is what makes it an agent.
/// A block that names no program is listed too: its state still matters.
///
/// Its device's `target`, `session_id` and `block_id` together are its stable
/// server-scoped ID: two hosts that share both IDs stay apart, and no separate
/// ID field is added to the schema.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct Agent {
    pub(crate) session_id: String,
    pub(crate) block_id: String,
    /// The program the terminal reports, when it names one.
    pub(crate) name: Option<String>,
    /// The block's own label, which outlives any one report.
    pub(crate) label: String,
    pub(crate) session: String,
    pub(crate) state: State,
    /// Whether any record was reported at all, which no idle guess replaces.
    pub(crate) reported: bool,
    /// A block with no window: running, but placed nowhere.
    pub(crate) detached: bool,
    /// Unix seconds of the newest child report, when one parses.
    pub(crate) updated_at: Option<u64>,
    #[serde(default)]
    pub(crate) reports: Vec<Report>,
}

/// One status record: the agent's own, or a child it names. Rex reports a
/// block's attention as the most urgent of these, so a blocked child under an
/// idle parent arrives here beside the parent.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct Report {
    /// The server's hierarchical ID, which names the leaf that holds the state.
    pub(crate) id: String,
    pub(crate) kind: Option<String>,
    pub(crate) state: State,
    /// What the record says it is doing, when it says.
    pub(crate) title: Option<String>,
    /// Why it holds that state, when it gives a reason.
    pub(crate) reason: Option<String>,
    pub(crate) updated_at: Option<u64>,
    /// The program the record names, when it names one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) app: Option<String>,
    /// The process that owns the terminal, when the server names one. It is
    /// process state and never agent or connection state.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) owner: Option<Owner>,
    /// A bounded progress reading, when the server sends one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) progress: Option<u8>,
    /// Fields a newer server sent that this client does not know, bounded.
    #[serde(default, skip_serializing_if = "Unknown::is_empty")]
    pub(crate) unknown: Unknown,
}

/// One `rex agents` filter: text across the rows, one agent state, and one
/// saved device. A field left out keeps everything.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Filter {
    pub(crate) query: Option<String>,
    pub(crate) state: Option<StateFilter>,
    pub(crate) target: Option<String>,
}

/// The agent state a filter names, spelled as the words `rex agents` prints,
/// with `no-report` apart from a reported `unknown`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StateFilter {
    Blocked,
    Error,
    Working,
    Done,
    Idle,
    Unknown,
    NoReport,
}

impl StateFilter {
    /// Parse one of the words a row shows, at the boundary.
    pub(crate) fn parse(word: &str) -> Option<Self> {
        Some(match word {
            "blocked" => Self::Blocked,
            "error" => Self::Error,
            "working" => Self::Working,
            "done" => Self::Done,
            "idle" => Self::Idle,
            "unknown" => Self::Unknown,
            "no-report" => Self::NoReport,
            _ => return None,
        })
    }

    /// The word this filter is spelled with.
    pub(crate) fn word(self) -> &'static str {
        match self {
            Self::Blocked => "blocked",
            Self::Error => "error",
            Self::Working => "working",
            Self::Done => "done",
            Self::Idle => "idle",
            Self::Unknown => "unknown",
            Self::NoReport => "no-report",
        }
    }

    /// Whether `agent` stands in the state this filter names. A terminal with
    /// no report is `no-report`, never `unknown`.
    pub(crate) fn matches(self, agent: &Agent) -> bool {
        match self {
            Self::NoReport => agent.state == State::Unknown && !agent.reported,
            Self::Unknown => agent.state == State::Unknown && agent.reported,
            Self::Blocked => agent.state == State::Blocked,
            Self::Error => agent.state == State::Error,
            Self::Working => agent.state == State::Working,
            Self::Done => agent.state == State::Done,
            Self::Idle => agent.state == State::Idle,
        }
    }
}

impl Fleet {
    /// Keep the devices and agents `filter` names. A device whose target
    /// matches the query keeps every agent it has: one search covers both a
    /// host and the work on it. A state filter still narrows those agents, and
    /// drops a device left with none.
    pub(crate) fn retain(&mut self, filter: &Filter) {
        if let Some(target) = filter.target.as_deref() {
            self.devices
                .retain(|device| device.target.as_deref() == Some(target));
        }
        if let Some(query) = filter
            .query
            .as_deref()
            .map(str::to_lowercase)
            .filter(|query| !query.is_empty())
        {
            let mut kept = Vec::new();
            for mut device in std::mem::take(&mut self.devices) {
                let named = device.target_name().contains(&query);
                if !named {
                    device.agents.retain(|agent| agent.matches(&query));
                }
                if named || !device.agents.is_empty() {
                    kept.push(device);
                }
            }
            self.devices = kept;
        }
        if let Some(state) = filter.state {
            for device in &mut self.devices {
                device.agents.retain(|agent| state.matches(agent));
            }
            self.devices.retain(|device| !device.agents.is_empty());
        }
    }
}

impl Device {
    /// The target in lower case, empty when a window's own surface has none.
    fn target_name(&self) -> String {
        self.target.as_deref().unwrap_or_default().to_lowercase()
    }
}

impl Agent {
    pub(crate) fn matches(&self, query: &str) -> bool {
        let has = |text: &str| text.to_lowercase().contains(query);
        [
            Some(self.label.as_str()),
            Some(self.session.as_str()),
            Some(self.session_id.as_str()),
            Some(self.block_id.as_str()),
            self.name.as_deref(),
        ]
        .into_iter()
        .flatten()
        .any(has)
            || has(state_word(self.state, self.reported))
            || self.reports.iter().any(|report| report.matches(query))
    }

    /// What this agent says it is doing, and why it holds its state: the most
    /// urgent report that gives either. A blocked child names itself under an
    /// idle parent. Never screen text.
    pub(crate) fn activity(&self) -> Option<String> {
        driving(&self.reports).and_then(Report::activity)
    }

    /// A block that reports status is an agent, even when it names no program.
    fn of(row: &Row, observation: &Observation) -> Option<Self> {
        Some(Self {
            session_id: row.key.0.to_string(),
            block_id: row.key.1.to_string(),
            name: row.agent.clone(),
            label: row.label.clone(),
            session: observation
                .spaces
                .iter()
                .find(|space| space.id == row.key.0)
                .map_or_else(|| row.key.0.to_string(), |space| space.label.clone()),
            state: row.state?,
            reported: row.reported,
            detached: row.detached,
            updated_at: row
                .reports
                .iter()
                .filter_map(|report| report.updated_at)
                .max(),
            reports: row.reports.clone(),
        })
    }
}

/// The most urgent report that says what an agent is doing or why it holds
/// its state. A blocked child names itself under an idle parent.
pub(crate) fn driving(reports: &[Report]) -> Option<&Report> {
    reports
        .iter()
        .filter(|report| report.title.is_some() || report.reason.is_some())
        .min_by_key(|report| report.state)
}

impl Report {
    /// The server sends these strings: bound them, and drop control characters.
    pub(crate) fn of(record: &spaceport_rex_client::Record) -> Self {
        Self {
            id: bounded(&record.id, 128).unwrap_or_default(),
            kind: record.kind.as_deref().and_then(|kind| bounded(kind, 64)),
            state: record.state,
            title: record
                .title
                .as_deref()
                .and_then(|title| bounded(title, 256)),
            reason: record.msg.as_deref().and_then(|msg| bounded(msg, 256)),
            updated_at: timestamp(&record.updated_at),
            app: record.app.as_deref().and_then(|app| bounded(app, 128)),
            owner: record.owner.as_ref().and_then(|owner| {
                bounded(&owner.name, 128).map(|name| Owner {
                    name,
                    pid: owner.pid,
                })
            }),
            progress: record.progress,
            unknown: record.unknown.clone(),
        }
    }

    /// What this report says is happening: its title, and the reason it
    /// holds its state when that says more. Never screen text.
    pub(crate) fn activity(&self) -> Option<String> {
        let title = self.title.as_deref().filter(|title| !title.is_empty());
        let reason = self.reason.as_deref().filter(|reason| !reason.is_empty());
        match (title, reason) {
            (Some(title), Some(reason)) if title != reason => Some(format!("{title} · {reason}")),
            (Some(text), _) | (None, Some(text)) => Some(text.to_owned()),
            (None, None) => None,
        }
    }

    pub(crate) fn matches(&self, query: &str) -> bool {
        let has = |text: &str| text.to_lowercase().contains(query);
        has(&self.id)
            || self.kind.as_deref().is_some_and(has)
            || self.title.as_deref().is_some_and(has)
            || self.reason.as_deref().is_some_and(has)
            || self.app.as_deref().is_some_and(has)
            || self
                .owner
                .as_ref()
                .is_some_and(|owner| has(&owner.name) || has(&owner.pid.to_string()))
            || self
                .progress
                .is_some_and(|progress| has(&progress.to_string()))
            || has(state_word(self.state, true))
    }
}

/// The word a supervision row shows for an agent. The JSON carries the same
/// state, so text and `--json` never disagree about it.
pub(crate) fn state_word(state: State, reported: bool) -> &'static str {
    match (state, reported) {
        (State::Blocked, _) => "blocked",
        (State::Error, _) => "error",
        (State::Working, _) => "working",
        (State::Done, _) => "done",
        (State::Idle, _) => "idle",
        (State::Unknown, true) => "unknown",
        (State::Unknown, false) => "no report",
    }
}

/// The word a supervision row shows for a connection.
pub(crate) fn connection_word(state: Health) -> &'static str {
    match state {
        Health::Connecting => "connecting",
        Health::Live => "live",
        Health::Stale => "stale",
        Health::Denied => "denied",
        Health::Error => "error",
    }
}

/// The agents of every connected device, in the order the Agents panel paints
/// them.
pub(crate) fn fleet(cx: &App) -> Fleet {
    Fleet::of(Monitor::all(cx))
}

/// The fleet as the control socket answers it, and as `rex agents` prints it.
pub(crate) fn report(cx: &App) -> Value {
    serde_json::to_value(fleet(cx).document()).unwrap_or_default()
}

impl Fleet {
    fn of<'a>(monitors: impl IntoIterator<Item = &'a Monitor>) -> Self {
        Self {
            devices: monitors.into_iter().map(Monitor::fleet_device).collect(),
        }
    }

    /// This fleet as a reader gets it, without a cursor: one read, not one
    /// wake of a watch.
    pub(crate) fn document(self) -> Document {
        Document {
            schema: SCHEMA.into(),
            next: None,
            discontinuity: None,
            devices: self.devices,
        }
    }
}

impl Document {
    /// This fleet at `next`, continuing the reader's own unless
    /// `discontinuity` says it cannot.
    pub(crate) fn watch(fleet: Fleet, next: Cursor, discontinuity: Option<Discontinuity>) -> Self {
        Self {
            schema: SCHEMA.into(),
            next: Some(next.to_string()),
            discontinuity,
            devices: fleet.devices,
        }
    }
}

impl Monitor {
    pub(crate) fn fleet_device(&self) -> Device {
        let observation = self.observation.as_ref();
        Device {
            target: self.device.as_deref().map(str::to_owned),
            state: self.session.health(),
            observed_at: observation.map(|observation| observation.observed_at),
            sessions: observation.map_or(0, |observation| observation.spaces.len()),
            agents: observation.map_or_else(Vec::new, |observation| {
                observation
                    .rows
                    .iter()
                    .filter_map(|row| Agent::of(row, observation))
                    .collect()
            }),
        }
    }
}

/// Text the server sent, bounded, and empty for control characters alone.
fn bounded(text: &str, limit: usize) -> Option<String> {
    Some(crate::notifications::safe_text(text, limit)).filter(|text| !text.is_empty())
}

/// Unix seconds of a report's timestamp, which Rex sends as RFC 3339 in any
/// offset. An unparseable one stays unknown rather than becoming now.
fn timestamp(at: &str) -> Option<u64> {
    let time = chrono::DateTime::parse_from_rfc3339(at).ok()?;
    Some(time.timestamp().max(0) as u64)
}

#[cfg(test)]
mod tests;
