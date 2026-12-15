// ABOUTME: Reads one Briefing observation per agent session from a snapshot.
// ABOUTME: Publishes identity, provenance, status and coverage, never cells or tokens.
//!
//! The phone's agent list and the desktop's reading answer the same question,
//! so this projection builds the shared
//! [`Observation`] and publishes its
//! parts: the session key the phone revalidates before it opens a terminal,
//! the daemon's own report, and the source the reading came from. Reading it
//! holds no terminal cells, no provider tokens and no input authorization, and
//! taking a reading focuses, resizes, attaches to and captures nothing.
//!
//! The phone identifies no provider conversation, so a key here names the
//! place — the saved connection, the daemon boot and the pane — and nothing
//! more. A conversation it has not identified is never guessed from a title, a
//! display name or the daemon's focus.
//!
//! A pane id the snapshot listed twice identifies nothing either: the daemon
//! listed two readings for one session, so no rule here may prefer one of them.
//! Neither the first listing nor the later status is chosen; every entry that
//! names the pane gets no reading, and the listings that do name one session
//! each keep their readings in the daemon's order.

use super::Projection;
use spaceport_client::{
    briefing_observation::{Coverage, Observation, Reading, Report, Source},
    briefing_roster::pane_listings,
    protocol::*,
    session_key::{Location, SessionKey},
};

/// Which report a reading carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum MobileReading {
    /// The snapshot this reading was taken from listed the session.
    Reported,
    /// The connection ended. This is the last report retained, and nothing
    /// here claims it still holds.
    Offline,
}

/// How the reader covers the interval since its last check.
///
/// The phone states a gap rather than "nothing happened" whenever this is
/// [`None`](Self::None).
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum MobileCoverage {
    /// At least one change was retained for the interval.
    Retained,
    /// Nothing was retained: the gap itself is what the phone states.
    None,
}

/// One timestamped reading of one agent session.
///
/// `MobileView::panes` describes the panes to draw; this describes what the
/// daemon reported about each agent session, which is why a shell pane has no
/// reading and an agent whose pane is not listed still has one. The phone
/// joins the two by `boot_id` and `pane_id` for the label and the location.
/// Nothing in this record authorizes input: the displayed terminal and its
/// [`InputTarget`](super::InputTarget) stay the separate gates they already
/// are.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct MobileAgentObservation {
    /// The saved SSH connection whose daemon was read, as the opaque key made
    /// from its account, host, session and pinned host key. A pane id names a
    /// session only together with it, so the phone keeps its saved profile
    /// beside this. Nothing displays, logs or decodes this key.
    pub host: String,
    /// The daemon boot the pane id belongs to.
    pub boot_id: String,
    /// The daemon's own pane id.
    pub pane_id: String,
    /// The agent's own state-change sequence, from the same daemon.
    pub state_change_seq: u64,
    /// The snapshot revision the reading came from.
    pub revision: u64,
    /// The daemon's own status for the session, verbatim.
    pub status: String,
    pub reading: MobileReading,
    pub coverage: MobileCoverage,
    /// When this reading was taken, by the client's clock.
    pub observed_at_ms: u64,
    /// When this reading saw that status reported: its own time while the
    /// snapshot is fresh, or the retained snapshot's time once the connection
    /// has ended. Nothing here claims the daemon still reports it.
    pub last_seen_ms: u64,
}

impl Projection {
    /// One reading for each agent session the daemon listed, in its own order.
    ///
    /// A shell pane has no agent session and so publishes none, and a
    /// projection opened without a named connection publishes none either: an
    /// absent identity is never guessed.
    pub(crate) fn observations(&self) -> Vec<MobileAgentObservation> {
        let Some(host) = self.host.as_deref().filter(|host| !host.is_empty()) else {
            return Vec::new();
        };
        let Some(snapshot) = self.snapshot.as_ref() else {
            return Vec::new();
        };
        let reading = if self.disconnected {
            MobileReading::Offline
        } else {
            MobileReading::Reported
        };
        let observed_at_ms = snapshot.observed_at_ms;
        // The desktop roster reader totals the listings, so the phone drops
        // exactly the entries the desktop drops.
        let listings = pane_listings(snapshot);
        snapshot
            .agents
            .iter()
            .filter(|agent| {
                // Two entries name one pane, so neither reading is chosen and
                // neither entry is published as this session's.
                !listings
                    .get(agent.pane_id.as_str())
                    .copied()
                    .is_some_and(|listed| listed > 1)
            })
            .filter_map(|agent| observe(host, snapshot, observed_at_ms, reading, agent))
            .collect()
    }
}

/// One session's reading, or `None` when it names nothing: an empty daemon
/// boot or pane is refused rather than published under a guessed id.
fn observe(
    host: &str,
    snapshot: &ClientShellSnapshot,
    observed_at_ms: u64,
    reading: MobileReading,
    agent: &ClientShellAgent,
) -> Option<MobileAgentObservation> {
    let host = host.to_owned();
    let (boot_id, pane_id) = (snapshot.boot_id.clone(), agent.pane_id.clone());
    let location = Location::herdr(host.clone(), boot_id.clone(), pane_id.clone())?;
    let key: SessionKey<String, (), ()> = SessionKey::new(location, None)?;
    let source = Source::new(
        snapshot.boot_id.clone(),
        snapshot.revision,
        agent.state_change_seq,
    )?;
    let report = Report::new(agent.agent_status, observed_at_ms);
    let (reading, reading_value) = match reading {
        MobileReading::Reported => (MobileReading::Reported, Reading::Reported(report)),
        MobileReading::Offline => (MobileReading::Offline, Reading::Offline(report)),
    };
    // This reader retains no per-session changes, so it publishes the gap it
    // holds instead of an empty change.
    let observation = Observation::new(
        key,
        source,
        reading_value,
        observed_at_ms,
        Coverage::None,
        None::<()>,
    )?;
    Some(MobileAgentObservation {
        host,
        boot_id,
        pane_id,
        state_change_seq: agent.state_change_seq,
        revision: observation.source().revision(),
        status: super::status(Some(report.status())).to_owned(),
        reading,
        coverage: match observation.coverage() {
            Coverage::Retained => MobileCoverage::Retained,
            Coverage::None => MobileCoverage::None,
        },
        observed_at_ms: observation.observed_at_ms(),
        last_seen_ms: observation.last_seen_ms()?,
    })
}
