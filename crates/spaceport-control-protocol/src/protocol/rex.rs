//! The Rex family: the app's last observation, a local pane selection, a
//! watch of the fleet, and the read-only doctor.
//!
//! The doctor answers from state the window already holds. It names a device
//! by a saved label or a run-local ID, never by its address, and reports only
//! counts, version numbers, states and durations. It therefore carries no
//! credential, endpoint, path, account, session label, prompt or terminal
//! cell, so a caller that pastes one cannot quote any of them. Its one resume
//! section is the exception a person asked for: it names the workspace and the
//! program of each terminal, and still never a command, a reported command or
//! a path, which the parser drops before anything reads them.
//!
//! Its probe is optional and bounded: it opens the device, verifies the saved
//! identity, reads one complete roster and closes. It never starts a daemon,
//! joins a session, changes trust or issues input.
//!
//! A device's [`Ability`] entries say what a person can ask it to do now and,
//! when they cannot, which proof is missing. Only behavior this app verified
//! makes an action available: what a server advertises is not a capability,
//! and a live roster is not proof that a key reaches a shell.
use serde::{Deserialize, Serialize};

use spaceport_backend::resume;
pub use spaceport_backend::revision::Span;

/// Bumped when a reported field changes shape or meaning. Schema 3 adds the
/// optional `resume` report, which an older reader drops. Schema 4 adds the
/// optional `speaks` span of a refused handshake, which it drops too.
pub const DOCTOR_SCHEMA: u32 = 4;
/// The api revision this client speaks. A newer server that still serves it
/// works, whatever its own newest revision and version are.
pub const EXPECTED_API_REVISION: u32 = 31;
/// The server versions checked against a real server. Any other one that agrees
/// on the revision still connects, and the doctor says it is untested.
pub const TESTED_SERVER_VERSIONS: &[&str] = &["1.0.1", "1.1.0-preview.4"];
/// How long a doctor may take when it probes, and so how long its request
/// waits before it answers with what it has.
pub const DOCTOR_PROBE_WAIT_SECONDS: u64 = 25;
/// How long a proposed device may wait for the person to accept or cancel it
/// in the app's own Add Device dialog, in seconds.
pub const PROPOSE_WAIT_SECONDS: u64 = 60;
/// How long a connect request may wait for the app to open and verify a saved
/// device, in seconds. A connection still opening at the deadline is reported
/// as such, with what the app last observed, never as connected.
pub const CONNECT_WAIT_SECONDS: u64 = 30;
/// The most recovery records one device reports. Older ones are dropped, so a
/// long-running window cannot grow its answer without bound.
pub const MAX_RECOVERY: usize = 8;
/// Bumped with [`Receipt`] when a reported outcome changes shape or meaning.
/// Schema 3 adds [`Outcome::Applied`] and the optional `subject` field; a
/// schema-2 record still decodes because every added field is optional.
pub const RECEIPT_SCHEMA: u32 = 3;

/// Inspect the observation, supervise every connected device's agents, watch
/// them change, focus an open pane, or explain a device.
/// No endpoint or input can be supplied.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum RexOp {
    List {},
    Agents {},
    /// The fleet as `agents` reports it, answered when it differs from the
    /// revision the caller last saw, or when `wait_seconds` runs out.
    Watch {
        /// The revision the caller last saw, in `instance`'s numbering.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        after: Option<u64>,
        /// The app run those numbers count in. Another run's numbers mean
        /// nothing here, so its caller is told what this run holds instead.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        instance: Option<u64>,
        wait_seconds: u64,
    },
    Focus {
        session_id: String,
        block_id: String,
        /// The device that owns those IDs, as `list` reports it. Absent, one
        /// device must own them.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        target: Option<String>,
    },
    /// End one workspace on its device and report the receipt for that
    /// request. The request is sent once; a lost reply is read back from a
    /// fresh roster and never replayed.
    End {
        session_id: String,
        /// The device that owns the workspace, as `list` reports it. Absent,
        /// one device must own it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        target: Option<String>,
    },
    /// Move one tab to another workspace on the same device and report the
    /// receipt for that request. That is one `session.transfer_window`,
    /// written once; a lost reply is read back from a fresh roster and never
    /// replayed. Both workspaces are on the device the request names, because
    /// a tab cannot cross devices.
    MoveTab {
        /// The workspace the tab is in now, and its ID in Rex.
        session_id: String,
        /// The tab's own Rex window ID, from the same workspace.
        window_id: String,
        /// The workspace asked to take the tab, on the same device.
        to_session_id: String,
        /// The device that owns both workspaces, as `list` reports it. Absent,
        /// one device must own them.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        target: Option<String>,
    },
    /// Explain one device, or the fleet when `device` is absent: its
    /// transport, version, capability gaps, last verified update and channel
    /// health, from state the window already holds. `probe` adds one bounded
    /// read of every device that is not connected now.
    Doctor {
        #[serde(default)]
        device: Option<String>,
        #[serde(default)]
        probe: bool,
    },
    /// The attention inbox: what agents finished, failed or need a decision
    /// on, kept across restarts. Answers from the file the app holds, without
    /// contacting a device.
    Attention {
        /// Text an event must name: a device, session, block, report, kind,
        /// title, reason or state.
        #[serde(default)]
        query: Option<String>,
        /// Only the events of this saved device.
        #[serde(default)]
        target: Option<String>,
        /// Only what nobody acknowledged.
        #[serde(default)]
        unread: bool,
        /// Everything kept, snoozed events included.
        #[serde(default)]
        history: bool,
        /// Keep snoozed events in the listing.
        #[serde(default)]
        snoozed: bool,
    },
    /// Settle one event as read. This only changes what the inbox shows: it
    /// never authorizes, resumes or answers anything on the agent's behalf.
    Acknowledge {
        id: String,
    },
    /// Hold one event out of the inbox for `seconds`, which the app bounds.
    /// As with [`Self::Acknowledge`], nothing outside the inbox changes.
    Snooze {
        id: String,
        seconds: u64,
    },
    /// What became of the last Rex mutation this app asked a device for: the
    /// outcome a person read in the window, and the step that follows it.
    /// Nothing is sent to a device to answer.
    Receipt {},
    /// Launch the one workspace a saved preset describes, on the device its
    /// binding resolved to, and report the receipt for that request. That is
    /// one `session.create`, written once; a lost reply is read back from a
    /// fresh roster and never replayed. A caller refuses a preset whose
    /// preview says a step this client cannot create, so nothing larger than
    /// one default shell is ever asked for.
    LaunchPreset {
        /// The saved device the preset's binding resolved to, as `list`
        /// reports it. A device the app does not hold is refused.
        device: String,
        /// The preset this launch names, as `rex preset list` spells it. It
        /// only names the request for the person reading it.
        name: String,
    },
    /// Ask the app to show its Add Device confirmation for one SSH target a
    /// caller proposes, wait for the person to accept or cancel it there,
    /// and report what became of it. The app verifies the target over both
    /// SSH channels and refuses one that does not answer as the expected
    /// server ID and account; nothing is saved without the person's answer,
    /// so a first trust always stays in the app. A target already saved
    /// under the same identity is reported as such and left alone.
    ProposeDevice {
        /// The SSH alias or address the caller names, as typed.
        alias: String,
        /// The label the saved device takes once the person accepts.
        label: String,
        /// The server ID the caller expects the target to answer with.
        expected_host_id: String,
        /// The account the caller expects the target to answer with.
        expected_account: String,
    },
    /// Ask the running app to connect one saved SSH device and report what it
    /// requested and what it then observed. The device must be saved and
    /// unambiguous, and must still be the server ID and account the caller
    /// expects; a disabled device, a pending trust prompt or a person's own
    /// disconnect is preserved, and an automated return needs the device's
    /// automatic opt-in. Nothing is saved, enabled or stopped on the remote.
    ConnectDevice {
        /// The saved device's label or its saved address, as typed.
        device: String,
        /// The server ID the caller expects the saved device to be.
        expected_host_id: String,
        /// The account the caller expects the saved device to be.
        expected_account: String,
    },
    /// Ask the running app to end one saved device's local connection without
    /// stopping its remote terminal or changing what is saved about it. The
    /// device must be saved and unambiguous and must be the server ID and
    /// account the caller expects; the person's own disconnect wins over any
    /// later automated return in this app run.
    DetachDevice {
        /// The saved device's label or its saved address, as typed.
        device: String,
        /// The server ID the caller expects the saved device to be.
        expected_host_id: String,
        /// The account the caller expects the saved device to be.
        expected_account: String,
    },
}

impl RexOp {
    /// Only a doctor that probes, a watch that waits, a proposed device
    /// waiting for the person's answer and a device that is connecting park;
    /// every other operation answers from what the app already holds.
    pub fn wait_seconds(&self) -> u64 {
        match self {
            Self::Watch { wait_seconds, .. } => *wait_seconds,
            Self::Doctor { probe: true, .. } => DOCTOR_PROBE_WAIT_SECONDS,
            Self::ProposeDevice { .. } => PROPOSE_WAIT_SECONDS,
            Self::ConnectDevice { .. } => CONNECT_WAIT_SECONDS,
            Self::List {}
            | Self::Agents {}
            | Self::Focus { .. }
            | Self::End { .. }
            | Self::MoveTab { .. }
            | Self::Doctor { probe: false, .. }
            | Self::Attention { .. }
            | Self::Acknowledge { .. }
            | Self::Snooze { .. }
            | Self::Receipt {}
            | Self::LaunchPreset { .. }
            | Self::DetachDevice { .. } => 0,
        }
    }
}

/// What became of a proposed SSH device once the app checked it and the
/// person answered in the app's own Add Device dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProposeOutcome {
    /// The app showed the verified destination and the person has not
    /// accepted or cancelled it in time; the catalog is unchanged.
    PendingConfirmation,
    /// The catalog already holds this target under this label and identity;
    /// nothing changed, so a disabled or disconnected device stays so.
    AlreadyVerified,
    /// The address could not be verified now, or the catalog could not be
    /// read.
    Unavailable,
    /// The target or label is taken by another saved device, or the address
    /// did not answer as the identity the caller expected.
    Conflict,
    /// The person closed the confirmation without accepting it.
    Cancelled,
    /// The person accepted it and the app saved the verified device.
    Enrolled,
}

/// What a propose request answered: the outcome and, when the app verified
/// them, the label, target, server ID and account the device is known by.
/// No credential ever reaches it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProposeReport {
    pub outcome: ProposeOutcome,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

/// What a caller asked the app to do with one saved device.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceRequest {
    Connect,
    Detach,
}

/// What became of a connect or detach request, told apart from what the app
/// last observed about the device, so a request that was accepted never
/// reads as a device that is connected.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceOutcome {
    /// The app verified the device and its roster is live.
    Connected,
    /// The device already had a live connection with the expected identity;
    /// nothing was opened, closed or selected again.
    AlreadyConnected,
    /// The attempt was still opening when the request's wait ran out.
    Connecting,
    /// The device's local connection ended. Its remote terminal keeps
    /// running and nothing saved about it changed.
    Detached,
    /// The device had no local connection to end; nothing changed.
    AlreadyDetached,
    /// The device's next Connect still has to be confirmed by a person in
    /// the app; nothing was dialled.
    PendingConfirmation,
    /// The saved device is disabled; nothing was dialled.
    Disabled,
    /// The device has no automatic opt-in, so it is not an automated return
    /// the app will make without a person.
    NeedsOptIn,
    /// The person ended this device's connection in this app run; automation
    /// does not undo that.
    ManualDisconnect,
    /// The saved device or the live connection answers a different server ID
    /// or account than the caller expects, or than the record holds; a person
    /// has to review it.
    ChangedIdentity,
    /// No saved device answers to the name the caller used.
    Unknown,
    /// More than one saved device answers to the name the caller used, so
    /// neither is touched.
    Ambiguous,
    /// The address could not be reached or verified now, the catalog could not
    /// be read, or the app could not start the attempt.
    Unavailable,
}

/// What a connect or detach request answered: what was asked, what the app
/// did, and what it then observed, so a caller can tell a device it just
/// connected from one that is stale, denied or gone.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceReport {
    pub requested: DeviceRequest,
    pub outcome: DeviceOutcome,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    /// The state the app observed for the device after the request, in the
    /// same words `rex doctor` uses, when there was a device to observe.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<State>,
    /// The diagnosis the app holds for a device that is not live, when there
    /// is one: what a person has to look at.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failure: Option<Failure>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

/// Bumped with [`DOCTOR_SCHEMA`] when the shape of a report changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    Device,
    Fleet,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    /// Every device considered is live and lacks nothing.
    Healthy,
    /// Nothing failed, but a device is not connected now.
    Degraded,
    /// At least one device failed, so a mixed answer is a failure with the
    /// healthy devices named beside it.
    Failed,
    /// Nothing to diagnose: no Rex device is saved or connected.
    Unknown,
}

/// The failures the doctor tells apart. Each is one diagnosis, not one error
/// message: a device can fail several ways and only the one that stops it is
/// reported.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Failure {
    /// The transport never reached a server, or the connection ended without
    /// a roster having stood before it.
    Unreachable,
    /// The server answered and refused this caller.
    AuthorizationDenied,
    /// The server is not the account, host or instance the saved device
    /// recorded, or its peer is not the local or tailnet identity required.
    ChangedIdentity,
    /// The server does not serve this client's api revision, or lacks a method
    /// it needs.
    IncompatibleApi,
    /// The connection ended with an earlier roster standing, so what a pane
    /// shows is the last verified state and not the server's.
    StaleRoster,
    /// The roster is live and the independent screen or input channel failed;
    /// the pane is what is stale, not the device.
    TerminalOnly,
}

/// How the app reaches a device. The address itself is private, so a report
/// names only the kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Transport {
    /// This computer's Rex socket, named or default.
    Local,
    Ssh,
    Tailscale,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    /// The roster channel is up and verified.
    Live,
    /// The channel is opening, and no roster has arrived yet.
    Connecting,
    /// An earlier roster stands and the channel that carried it ended.
    Stale,
    /// The server refused this caller, or is not the identity saved for it.
    Denied,
    /// The channel ended, with no roster standing.
    Error,
    /// Saved, and not connected in this app run.
    Disconnected,
}

/// What this client needs and the device does not provide now. A server
/// without the api revision is a [`Failure::IncompatibleApi`] instead:
/// without them no roster is verified at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Gap {
    /// No roster has been verified in this app run.
    Roster,
    /// The screen exporter the window samples is not serving panes.
    Screens,
    /// The shared input attachment failed, so no pane takes keystrokes.
    Input,
}

/// What a person can ask one device to do. Each action names the proof this
/// client needs on its own; one proof never stands in for another, so a
/// build that answers a roster can still refuse every key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    /// Read the roster: sessions, windows, blocks and their status.
    Observe,
    /// Read one pane's screen without joining the session.
    Screens,
    /// Send keys and pastes to a joined terminal.
    Input,
    /// Fit a joined terminal's grid to the pane.
    Resize,
    /// Scroll back through a joined terminal's own history.
    History,
    /// Ask Rex to create one session, which its own receipt confirms.
    Create,
}

/// Why this app does not let one action through on one device now.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Refusal {
    /// No roster was verified in this app run, so the device names no session.
    NoRoster,
    /// An earlier roster stands and the channel that carried it ended. What a
    /// pane shows is the last verified state, so an action that needs the
    /// server now is refused rather than guessed.
    StaleRoster,
    /// No fresh pane sample arrived from the screen exporter.
    NoSample,
    /// The shared input attachment is not live. A roster is no proof that a
    /// key reaches a shell, so an attachment is never inferred from one.
    NoAttachment,
}

/// One action and, when this app refuses it, the proof that is missing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ability {
    pub action: Action,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refusal: Option<Refusal>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecoveryOutcome {
    /// The app began opening the device.
    Attempted,
    /// A verified roster arrived.
    Connected,
    /// Opening or observing ended in a failure.
    Failed,
}

/// One bounded entry of a device's recovery history, newest last.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recovery {
    /// Unix seconds, clamped at zero.
    pub at: u64,
    pub outcome: RecoveryOutcome,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failure: Option<Failure>,
}

/// When this app last verified a roster, and how long ago that was.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LastVerified {
    /// Unix seconds.
    pub at: u64,
    /// Clamped at zero when the caller's clock reads earlier than the report.
    pub age_seconds: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProbeResult {
    /// The device answered, verified and sent one complete roster.
    Ok,
    /// The probe reached the device and failed.
    Failed,
    /// The probe's bound ran out first.
    Timeout,
    /// The device opened but its roster did not settle.
    Unsettled,
    /// The device is connected now, or was not asked.
    Skipped,
}

/// What the probe did for one device. Absent a probe, `ran` is false and
/// `result` is null.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Probe {
    pub ran: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<ProbeResult>,
}

/// The three channels a connected device runs. A channel the window does not
/// run now is null, which is not a failure.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Channels {
    pub roster: State,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub screens: Option<State>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input: Option<State>,
}

/// One device's diagnosis.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Device {
    /// A run-local ID, `d1` and up, so two devices that share a label stay
    /// distinct. It is also how a caller names one to the doctor.
    pub id: String,
    /// The saved label, and null when the saved label is the address itself
    /// or looks like one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transport: Option<Transport>,
    pub state: State,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failure: Option<Failure>,
    /// The roster's api revision, once one is verified.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api_revision: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rex_version: Option<String>,
    pub capability_gaps: Vec<Gap>,
    /// Every action, in [`Action`]'s own order, with the proof each needs now.
    /// [`Self::capability_gaps`] names the channels that are missing instead.
    pub abilities: Vec<Ability>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_verified: Option<LastVerified>,
    /// Whole milliseconds from opening the device to its first complete
    /// roster, from a probe only. Runtime state carries no round trip.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latency_ms: Option<u64>,
    pub probe: Probe,
    pub channels: Channels,
    /// Newest last, at most [`MAX_RECOVERY`].
    pub recovery: Vec<Recovery>,
    /// Sessions and blocks in the last verified roster: counts only, never
    /// their labels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sessions: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blocks: Option<usize>,
    /// What Rex says about the selected workspace's terminals, when this app
    /// holds a read for the device. The pane details page words this same
    /// report, so the two surfaces cannot disagree.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resume: Option<resume::Report>,
    /// The api revisions the server named when it refused the handshake, so a
    /// person can see which side of revision 31 it is on. Absent unless a
    /// probe read that refusal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speaks: Option<Span>,
}

/// The doctor's answer: one device or the fleet, its verdict, and what to do
/// next. `next_steps` holds only the app's own sentences, so a caller pastes
/// them without quoting a device.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DoctorReport {
    pub schema: u32,
    pub scope: Scope,
    pub verdict: Verdict,
    pub devices: Vec<Device>,
    pub next_steps: Vec<String>,
}

/// What became of one mutation the app asked a device for. Each state is one
/// thing a person can act on, so a caller never has to read a message to tell
/// them apart: a refusal here, a request that never left, a server's refusal,
/// a confirmed result, work that appeared without proof of it, and an answer
/// that was lost.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    /// This app run asked for nothing.
    None,
    /// The window refused to ask, so nothing left it.
    Refused,
    /// The request was recorded and never left the window: the connection or
    /// the saved identity failed before it could be sent.
    Undispatched,
    /// The device answered and refused it.
    Rejected,
    /// The device confirmed it, and the IDs name what it made.
    Created,
    /// The device confirmed a non-create effect: the receipt's `subject`
    /// names the workspace the mutation applied to.
    Applied,
    /// One workspace the app had not listed appeared, and nothing proves it is
    /// this request's. It is named so a person reviews it before asking again.
    Partial,
    /// The reply was lost and one read of the device could not settle it.
    NeedsReview,
    /// The request is out and has not answered yet.
    InFlight,
}

/// What one recorded mutation asks Rex to change. Closed alternatives, so a
/// reader matches the variant and never a message.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Effect {
    /// One workspace holding one default shell.
    CreateWorkspace,
    /// End one existing workspace and everything running in it.
    EndWorkspace,
    /// Move one tab, with the blocks it holds, into another workspace on the
    /// same device. Nothing is created or ended: both workspaces stay.
    TransferWindow,
}

/// One mutation's operation, recorded before dispatch: the window's own word
/// for the request, the verified target it was recorded against, and the
/// effect it asked for. A receipt carries it so a reader knows which request
/// an outcome answers. Nothing here carries a device address, a saved label or
/// a terminal cell.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Operation {
    /// This app run's own word for the request. Opaque and never reused while
    /// the run lasts.
    pub id: String,
    /// The verified target the request was recorded against, as an opaque
    /// fingerprint: never the address, account, path or label itself.
    pub target: String,
    /// The effect the request asked Rex for.
    pub effect: Effect,
}

/// One mutation's receipt: what became of it, the operation it answers, the
/// workspace it names, and the step that follows. Nothing here carries a
/// device address, a saved label or a terminal cell.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Receipt {
    pub schema: u32,
    pub outcome: Outcome,
    /// The workspace a creation confirmed, or the one that appeared without
    /// proof of it. Absent for every other outcome.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    /// The terminal a confirmed creation holds. Absent for every other
    /// outcome.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub block_id: Option<String>,
    /// The workspace a non-create mutation targeted, such as the session an
    /// end asked Rex to remove. Absent for a creation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// What to do next, in the app's own words.
    pub next: String,
    /// The operation this receipt answers, recorded before dispatch. Absent
    /// when this run asked for nothing or refused before recording one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operation: Option<Operation>,
}

#[cfg(test)]
mod tests;
