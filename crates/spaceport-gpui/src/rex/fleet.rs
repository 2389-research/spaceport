// ABOUTME: Report every connected Rex device's agents as one read-only fleet view.
// ABOUTME: Keep connection, terminal and agent state apart, with child reports and freshness.
use super::{Health, Monitor, Observation, Row, State};
use crate::control::Cursor;
use gpui::App;
use serde::{Deserialize, Serialize};
use serde_json::Value;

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
pub(crate) const SCHEMA: &str = "rex.fleet.v1";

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
}

impl Fleet {
    /// Keep the agents a search names, and the devices that still have one.
    /// A device whose target matches keeps every agent it has: one search
    /// covers both a host and the work on it.
    pub(crate) fn retain_matching(&mut self, query: Option<&str>) {
        let Some(query) = query
            .map(str::to_lowercase)
            .filter(|query| !query.is_empty())
        else {
            return;
        };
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
        }
    }

    fn matches(&self, query: &str) -> bool {
        let has = |text: &str| text.to_lowercase().contains(query);
        has(&self.id)
            || self.kind.as_deref().is_some_and(has)
            || self.title.as_deref().is_some_and(has)
            || self.reason.as_deref().is_some_and(has)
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
