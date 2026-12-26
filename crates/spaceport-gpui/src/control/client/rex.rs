// ABOUTME: Read the running app's last Rex observation without contacting Rex.
// ABOUTME: Show block placement and attention, and every device's agents for supervision.
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(super) mod devices;
pub(crate) use devices::run as run_devices;

/// Windows has no Rex surface, so the saved device catalog is refused before
/// a read.
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
pub(super) mod devices {
    use super::super::{Context, Output};
    use crate::{cli::control::RexDevicesCommand, control::ErrorCode};

    pub(crate) fn run(_command: RexDevicesCommand, _context: &Context) -> crate::Result<Output> {
        Err(crate::control::Error::Rejected {
            code: ErrorCode::Unsupported,
            message: "Saved Rex devices need macOS or Linux".into(),
        }
        .into())
    }
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(super) mod preset;
pub(crate) use preset::run as run_preset;

/// Windows has no Rex surface, so preset files are refused before a read.
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
pub(super) mod preset {
    use super::super::{Context, Output};
    use crate::{cli::control::PresetCommand, control::ErrorCode};

    pub(crate) fn run(_command: PresetCommand, _context: &Context) -> crate::Result<Output> {
        Err(crate::control::Error::Rejected {
            code: ErrorCode::Unsupported,
            message: "Rex project presets need macOS or Linux".into(),
        }
        .into())
    }
}

#[cfg(any(target_os = "macos", target_os = "linux", test))]
pub(super) mod watch;

/// Windows has no Rex observation, so the app answers Unsupported.
#[cfg(not(any(target_os = "macos", target_os = "linux", test)))]
pub(super) mod watch {
    use super::super::{Context, Output, unexpected};
    use crate::cli::control::Cursor;
    use crate::control::protocol::{Request, Response, RexOp};

    pub(crate) fn run(
        after: Option<Cursor>,
        wait: u64,
        json: bool,
        context: &Context,
    ) -> crate::Result<Output> {
        let _ = (after, wait, json);
        let request = RexOp::Watch {
            after: None,
            instance: None,
            wait_seconds: 0,
        };
        match context.call(Request::Rex, request)? {
            Response::Done { message } => Ok(Output::message(message)),
            response => Err(unexpected(response)),
        }
    }
}

use super::{Context, Output, exit, unexpected};
use crate::control::protocol::rex::Receipt as Record;
use crate::control::protocol::rex::{
    Ability, DoctorReport, Effect, Failure, Outcome, ProbeResult, RecoveryOutcome,
    TESTED_SERVER_VERSIONS, Transport, Verdict,
};
use crate::control::protocol::{Request, Response, RexOp};
#[cfg(any(target_os = "macos", target_os = "linux", test))]
use crate::rex::attention::{Document as AttentionDocument, Receipt};
#[cfg(any(target_os = "macos", target_os = "linux", test))]
use crate::rex::fleet::{
    Agent, Document as FleetDocument, Fleet, SCHEMA, connection_word, driving, state_word,
};
use crate::rex_filter::Filter;
use serde::Deserialize;
use serde_json::Value;
use spaceport_rex_client::Roster;
use std::fmt::Write as _;

#[derive(Deserialize)]
struct Device {
    /// What this device offers now, and the proof each refused action lacks.
    /// Absent when the app answers an older shape, which leaves the line as it was.
    #[serde(default)]
    abilities: Vec<Ability>,
    sessions: Option<usize>,
    state: String,
    target: String,
    /// The channel the device is reached over, when the app names it. A
    /// direct device answers `tailscale` and no other channel.
    #[serde(default)]
    transport: Option<Transport>,
}

#[derive(Deserialize)]
struct Report {
    #[serde(default)]
    devices: Vec<Device>,
    /// Set while the device's intake is behind, never because a cell is stale.
    #[serde(default)]
    overloaded: bool,
    observed_at: Option<u64>,
    roster: Option<Roster>,
    state: String,
    target: Option<String>,
}

pub(super) fn run(context: &Context, op: RexOp) -> crate::Result<Output> {
    // A receipt answers with the record the window kept, not with a roster, so
    // it is read as its own document.
    if let RexOp::Receipt {} = op {
        return receipt(context);
    }
    if matches!(&op, RexOp::End { .. } | RexOp::MoveTab { .. }) {
        return end(context, op);
    }
    // The attention inbox answers with its own document, and settling an
    // event with the one it changed. Windows has no inbox, so the app refuses
    // those verbs before any reply comes back.
    #[cfg(any(target_os = "macos", target_os = "linux", test))]
    let settled = match op {
        RexOp::Attention { .. } => Some(None),
        RexOp::Acknowledge { .. } => Some(Some("acknowledged")),
        RexOp::Snooze { .. } => Some(Some("snoozed")),
        _ => None,
    };
    match context.call(Request::Rex, op)? {
        #[cfg(any(target_os = "macos", target_os = "linux", test))]
        Response::Rex { reply } => match settled {
            Some(None) => attention_output(reply),
            Some(Some(word)) => settle_output(reply, word),
            None => output(reply),
        },
        #[cfg(not(any(target_os = "macos", target_os = "linux", test)))]
        Response::Rex { reply } => output(reply),
        Response::RexDoctor { reply } => doctor(&reply),
        Response::Done { message } => Ok(Output::message(message)),
        response => Err(unexpected(response)),
    }
}

/// The agents of every connected device, most urgent first: one request, one
/// read-only answer, and no terminal contents. Filters apply to the answer
/// this process received, so the request stays the same read-only one.
#[cfg(any(target_os = "macos", target_os = "linux", test))]
pub(super) fn agents(context: &Context, filter: Filter) -> crate::Result<Output> {
    match context.call(Request::Rex, RexOp::Agents {})? {
        Response::Rex { reply } => agents_output(reply, &filter),
        Response::Done { message } => Ok(Output::message(message)),
        response => Err(unexpected(response)),
    }
}

/// Windows has no Rex observation, so the app refuses the request.
#[cfg(not(any(target_os = "macos", target_os = "linux", test)))]
pub(super) fn agents(context: &Context, _filter: Filter) -> crate::Result<Output> {
    match context.call(Request::Rex, RexOp::Agents {})? {
        Response::Done { message } => Ok(Output::message(message)),
        response => Err(unexpected(response)),
    }
}

/// `rex receipt`: what became of the last Rex mutation this app asked a
/// device for, in the app's words, and the record itself as JSON.
fn receipt(context: &Context) -> crate::Result<Output> {
    match context.call(Request::Rex, RexOp::Receipt {})? {
        Response::Rex { reply } => receipt_output(reply),
        Response::Done { message } => Ok(Output::message(message)),
        response => Err(unexpected(response)),
    }
}

/// `rex end`: ask the app to end one Rex workspace and print the receipt it
/// recorded before dispatch.
fn end(context: &Context, op: RexOp) -> crate::Result<Output> {
    match context.call(Request::Rex, op)? {
        Response::Rex { reply } => receipt_output(reply),
        Response::Done { message } => Ok(Output::message(message)),
        response => Err(unexpected(response)),
    }
}

/// The receipt as a person reads it: the outcome, the operation it answers,
/// the workspace it names and the step that follows. Every outcome is a
/// successful read, because the receipt is what this app recorded and not a
/// verdict on the caller.
pub(super) fn receipt_output(json: Value) -> crate::Result<Output> {
    let record = Record::deserialize(&json).map_err(crate::control::Error::Json)?;
    let mut text = format!("Rex receipt  {}", outcome(record.outcome));
    if let Some(operation) = &record.operation {
        let _ = write!(
            text,
            "\n  operation  {}  {}  target {}",
            field(&operation.id),
            effect(operation.effect),
            field(&operation.target)
        );
    }
    if let Some(subject) = &record.subject {
        let _ = write!(text, "\n  subject  {}", field(subject));
    }
    if let Some(session) = &record.session_id {
        let _ = write!(text, "\n  workspace  {}", field(session));
    }
    if let Some(block) = &record.block_id {
        let _ = write!(text, "\n  terminal  {}", field(block));
    }
    let _ = write!(text, "\n  next  {}", field(&record.next));
    Ok(Output {
        text,
        json,
        status: 0,
        stderr: String::new(),
    })
}

fn outcome(outcome: Outcome) -> &'static str {
    match outcome {
        Outcome::None => "none",
        Outcome::Refused => "refused",
        Outcome::Undispatched => "undispatched",
        Outcome::Rejected => "rejected",
        Outcome::Created => "created",
        Outcome::Applied => "applied",
        Outcome::Partial => "partial",
        Outcome::NeedsReview => "needs_review",
        Outcome::InFlight => "in_flight",
    }
}

/// The effect a recorded operation asked Rex for, in the app's own words.
fn effect(effect: Effect) -> &'static str {
    match effect {
        Effect::CreateWorkspace => "create_workspace",
        Effect::EndWorkspace => "end_workspace",
        Effect::TransferWindow => "transfer_window",
    }
}

/// Text the app sent, made safe for a terminal: the words and the rows the
/// fleet carries are all the server's.
fn field(value: &str) -> String {
    crate::notifications::safe_text(value, usize::MAX)
}

/// When a report or observation happened, or `-` when the server sent none.
#[cfg(any(target_os = "macos", target_os = "linux", test))]
fn at(seconds: Option<u64>) -> String {
    seconds.map_or_else(|| "-".into(), |seconds| seconds.to_string())
}

/// `rex doctor` for a person: a line per device with what it is and what
/// stops it, then the next steps. Every value here is a kind, a count or a
/// duration the app computed, and no address, path or label it redacted.
pub(super) fn doctor(report: &DoctorReport) -> crate::Result<Output> {
    let mut text = format!(
        "Rex doctor  {}  {}  {}",
        scope(report),
        verdict(&report.verdict),
        count(report.devices.len(), "device")
    );
    for device in &report.devices {
        let name = device.label.as_deref().unwrap_or("unnamed");
        let transport = device.transport.map_or("unknown", transport);
        let _ = write!(
            text,
            "\n{}  {}  {}  {}",
            field(&device.id),
            field(name),
            transport,
            state(device.state)
        );
        if let (Some(version), Some(revision)) = (&device.rex_version, device.api_revision) {
            let _ = write!(text, "\n  version {}  api {revision}", field(version));
            if !TESTED_SERVER_VERSIONS.contains(&version.as_str()) {
                text.push_str("  untested");
            }
        }
        if let Some(verified) = device.last_verified {
            let _ = write!(text, "\n  updated {} ago", age(verified.age_seconds));
        }
        if let Some(sessions) = device.sessions {
            let _ = write!(
                text,
                "\n  roster {}  {}",
                count(sessions, "session"),
                count(device.blocks.unwrap_or(0), "pane")
            );
        }
        let mut channels = format!("  channels  roster {}", state(device.channels.roster));
        if let Some(screens) = device.channels.screens {
            let _ = write!(channels, "  screens {}", state(screens));
        }
        if let Some(input) = device.channels.input {
            let _ = write!(channels, "  input {}", state(input));
        }
        let _ = write!(text, "\n{channels}");
        if !device.capability_gaps.is_empty() {
            let gaps: Vec<&str> = device
                .capability_gaps
                .iter()
                .map(|gap| gap_of(*gap))
                .collect();
            let _ = write!(text, "\n  gaps  {}", gaps.join(" "));
        }
        let mut can = Vec::new();
        let mut refused = Vec::new();
        for ability in &device.abilities {
            let action = action_of(ability.action);
            match ability.refusal {
                Some(refusal) => refused.push(format!("{action}: {}", refusal_of(refusal))),
                None => can.push(action),
            }
        }
        if !can.is_empty() {
            let _ = write!(text, "\n  can  {}", can.join(" "));
        }
        if !refused.is_empty() {
            let _ = write!(text, "\n  refused  {}", refused.join("  "));
        }
        if let Some(failure) = device.failure {
            let _ = write!(text, "\n  failure  {}", failure_of(failure));
        }
        if let Some(speaks) = device.speaks {
            let _ = write!(text, "\n  speaks  api {} to {}", speaks.low, speaks.high);
        }
        recovery_lines(device, &mut text);
        resume_lines(device, &mut text);
        if device.probe.ran {
            let result = device.probe.result.map_or("ran", probe);
            let _ = write!(text, "\n  probe  {result}");
            if let Some(milliseconds) = device.latency_ms {
                let _ = write!(text, "  latency {milliseconds}ms");
            }
        }
    }
    for step in &report.next_steps {
        let _ = write!(text, "\nnext  {}", field(step));
    }
    let status = match report.verdict {
        Verdict::Failed => exit::REFUSED,
        Verdict::Unknown => exit::NOTHING,
        Verdict::Healthy | Verdict::Degraded => 0,
    };
    Ok(Output {
        text,
        json: serde_json::to_value(report)?,
        status,
        stderr: String::new(),
    })
}

/// What Rex expects to resume in the workspace this app read, as the pane
/// details page words it from the same report: what the workspace holds, and
/// one row per terminal with its state and why. Every row says expected and
/// never that a program will come back.
fn resume_lines(device: &crate::control::protocol::rex::Device, text: &mut String) {
    let Some(report) = &device.resume else {
        return;
    };
    let counts = report.counts();
    let _ = write!(
        text,
        "\n  resume  {} · {} expected to resume  {} will return as a shell  {} unknown",
        field(&report.label),
        counts.expected,
        counts.shell,
        counts.unknown,
    );
    for terminal in &report.terminals {
        let name = terminal
            .label
            .as_deref()
            .map_or_else(|| field(&terminal.block_id), field);
        let (state, why) = resume_word(&terminal.resume);
        let _ = write!(
            text,
            "\n    {}  {}  {state}  — {why}",
            name,
            field(&terminal.block_id),
        );
    }
}

/// One terminal's state and why, in the words the doctor's summary counts.
fn resume_word(resume: &spaceport_backend::resume::Resume) -> (&'static str, String) {
    use spaceport_backend::resume::{Gap, Reason, Resume};
    match resume {
        Resume::Expected { .. } => ("expected to resume", "chosen and trusted".into()),
        Resume::Shell { reason, .. } => (
            "will return as a shell",
            match reason {
                Reason::Untrusted => "the rule that saved it no longer trusts it".into(),
                Reason::NotChosen => "another saved record is the one Rex would run".into(),
                Reason::RuleGone => "no rule matches this pane any more".into(),
                Reason::Changed => "the saved command changed after it was saved".into(),
                Reason::Unknown => "Rex gave a reason this Spaceport does not recognise yet".into(),
            },
        ),
        Resume::Unknown { gap } => (
            "unknown",
            match gap {
                Gap::NoRecord => "no saved record for this terminal".into(),
                Gap::ReadFailed => {
                    "Spaceport couldn\u{2019}t read this terminal\u{2019}s record".into()
                }
                Gap::NoMethod => "this server has no program_resume_records method".into(),
            },
        ),
    }
}

/// What this device tried and how it ended, newest last, as ages a person
/// reads at a glance.
fn recovery_lines(device: &crate::control::protocol::rex::Device, text: &mut String) {
    if device.recovery.is_empty() {
        return;
    }
    let records: Vec<String> = device
        .recovery
        .iter()
        .map(|record| {
            let outcome = match record.outcome {
                RecoveryOutcome::Attempted => "attempted",
                RecoveryOutcome::Connected => "connected",
                RecoveryOutcome::Failed => "failed",
            };
            format!("{outcome} {} ago", age(now().saturating_sub(record.at)))
        })
        .collect();
    let _ = write!(text, "\n  recovery  {}", records.join(", "));
}

fn scope(report: &DoctorReport) -> &'static str {
    match report.scope {
        crate::control::protocol::rex::Scope::Device => "device",
        crate::control::protocol::rex::Scope::Fleet => "fleet",
    }
}

fn verdict(verdict: &Verdict) -> &'static str {
    match verdict {
        Verdict::Healthy => "healthy",
        Verdict::Degraded => "degraded",
        Verdict::Failed => "failed",
        Verdict::Unknown => "unknown",
    }
}

fn transport(transport: Transport) -> &'static str {
    match transport {
        Transport::Local => "local",
        Transport::Ssh => "ssh",
        Transport::Tailscale => "tailscale",
    }
}

fn state(state: crate::control::protocol::rex::State) -> &'static str {
    use crate::control::protocol::rex::State;
    match state {
        State::Live => "live",
        State::Connecting => "connecting",
        State::Stale => "stale",
        State::Denied => "denied",
        State::Error => "error",
        State::Disconnected => "disconnected",
    }
}

/// The word a device row prints for the diagnosis that stopped it.
pub(super) fn failure_of(failure: Failure) -> &'static str {
    match failure {
        Failure::Unreachable => "unreachable",
        Failure::AuthorizationDenied => "authorization_denied",
        Failure::ChangedIdentity => "changed_identity",
        Failure::IncompatibleApi => "incompatible_api",
        Failure::StaleRoster => "stale_roster",
        Failure::TerminalOnly => "terminal_only",
    }
}

fn gap_of(gap: crate::control::protocol::rex::Gap) -> &'static str {
    use crate::control::protocol::rex::Gap;
    match gap {
        Gap::Roster => "roster",
        Gap::Screens => "screens",
        Gap::Input => "input",
    }
}

fn action_of(action: crate::control::protocol::rex::Action) -> &'static str {
    use crate::control::protocol::rex::Action;
    match action {
        Action::Observe => "observe",
        Action::Screens => "screens",
        Action::Input => "input",
        Action::Resize => "resize",
        Action::History => "history",
        Action::Create => "create",
    }
}

fn refusal_of(refusal: crate::control::protocol::rex::Refusal) -> &'static str {
    use crate::control::protocol::rex::Refusal;
    match refusal {
        Refusal::NoRoster => "no_roster",
        Refusal::StaleRoster => "stale_roster",
        Refusal::NoSample => "no_sample",
        Refusal::NoAttachment => "no_attachment",
    }
}

fn probe(result: ProbeResult) -> &'static str {
    match result {
        ProbeResult::Ok => "ok",
        ProbeResult::Failed => "failed",
        ProbeResult::Timeout => "timeout",
        ProbeResult::Unsettled => "unsettled",
        ProbeResult::Skipped => "skipped",
    }
}

fn count(number: usize, noun: &str) -> String {
    let plural = if number == 1 { "" } else { "s" };
    format!("{number} {noun}{plural}")
}

fn now() -> u64 {
    chrono::Utc::now().timestamp().max(0) as u64
}

/// A duration a person reads at a glance, never a raw stamp.
fn age(seconds: u64) -> String {
    match seconds {
        0..=119 => format!("{seconds}s"),
        120..=7199 => format!("{}m", seconds / 60),
        _ => format!("{}h", seconds / 3600),
    }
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
    if report.overloaded {
        text.push_str("  overloaded");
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
        if let Some(kind) = device.transport {
            let _ = write!(text, "  {}", transport(kind));
        }
        if let Some(count) = device.sessions {
            let noun = if count == 1 { "session" } else { "sessions" };
            let _ = write!(text, "  {count} {noun}");
        }
        if !device.abilities.is_empty() {
            let mut can = Vec::new();
            let mut refused = Vec::new();
            for ability in &device.abilities {
                let action = action_of(ability.action);
                match ability.refusal {
                    Some(refusal) => refused.push(format!("{action}: {}", refusal_of(refusal))),
                    None => can.push(action),
                }
            }
            if !can.is_empty() {
                let _ = write!(text, "\n  can  {}", can.join(" "));
            }
            if !refused.is_empty() {
                let _ = write!(text, "\n  refused  {}", refused.join("  "));
            }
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
pub(super) fn agents_output(json: Value, filter: &Filter) -> crate::Result<Output> {
    let document = FleetDocument::deserialize(&json).map_err(crate::control::Error::Json)?;
    if document.schema != SCHEMA {
        return Err(watch::incompatible());
    }
    let mut fleet = Fleet {
        devices: document.devices,
    };
    fleet.retain(filter);
    let mut lines = Vec::new();
    let mut applied = Vec::new();
    if let Some(query) = filter.query.as_deref().filter(|query| !query.is_empty()) {
        applied.push(format!("matching {}", field(query)));
    }
    if let Some(state) = filter.state {
        applied.push(format!("state {}", state.word()));
    }
    if let Some(target) = filter.target.as_deref() {
        applied.push(format!("target {}", field(target)));
    }
    if !applied.is_empty() {
        lines.push(applied.join("  "));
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
            let title = agent_title(agent);
            let place = if agent.detached { "  detached" } else { "" };
            // A report with an ID of its own follows on an indented line, so
            // only a root report's activity joins the agent line.
            let root_says_it = driving(&agent.reports).is_some_and(|report| report.id.is_empty());
            let mut line = format!(
                "  {}  {}/{}  {title}",
                state_word(agent.state, agent.reported),
                field(&agent.session_id),
                field(&agent.block_id),
            );
            if root_says_it && let Some(activity) = agent.activity() {
                line.push_str("  ");
                line.push_str(&field(&activity));
            }
            let _ = write!(line, "  since {}{place}", at(agent.updated_at));
            lines.push(line);
            for report in agent.reports.iter().filter(|report| !report.id.is_empty()) {
                let kind = report.kind.as_deref().map_or_else(|| "-".into(), field);
                let mut line = format!(
                    "    {}  {}  {kind}",
                    field(&report.id),
                    state_word(report.state, true),
                );
                for text in [report.title.as_deref(), report.reason.as_deref()]
                    .into_iter()
                    .flatten()
                    .map(field)
                    .filter(|text| !text.is_empty())
                {
                    line.push_str("  ");
                    line.push_str(&text);
                }
                if let Some(app) = report
                    .app
                    .as_deref()
                    .map(field)
                    .filter(|app| !app.is_empty())
                {
                    line.push_str("  app ");
                    line.push_str(&app);
                }
                if let Some(owner) = &report.owner {
                    let _ = write!(line, "  owner {}:{}", field(&owner.name), owner.pid);
                }
                if let Some(progress) = report.progress {
                    let _ = write!(line, "  progress {progress}");
                }
                lines.push(line);
            }
        }
    }
    if lines.is_empty() {
        // An empty fleet is an answer, and silence reads as a failure.
        lines.push("No Rex device is connected".into());
    }
    Ok(Output {
        text: lines.join("\n"),
        json: serde_json::to_value(fleet.document())?,
        status: 0,
        stderr: String::new(),
    })
}

/// An agent's name, label and session, leaving the name out when it only
/// repeats the label.
#[cfg(any(target_os = "macos", target_os = "linux", test))]
fn agent_title(agent: &Agent) -> String {
    match agent.name.as_deref().filter(|name| *name != agent.label) {
        Some(name) => format!(
            "{} · {} · {}",
            field(name),
            field(&agent.label),
            field(&agent.session)
        ),
        None => format!("{} · {}", field(&agent.label), field(&agent.session)),
    }
}

/// The attention inbox for a person: a line for each unreadable stretch, then
/// one line per event, most recently seen first, and the same document as
/// JSON to settle one by ID.
#[cfg(any(target_os = "macos", target_os = "linux", test))]
pub(super) fn attention_output(json: Value) -> crate::Result<Output> {
    attention_output_at(json, &chrono::Local::now())
}

/// `attention_output` at `now`, so a gap's ends read in the caller's own time
/// and a test can pass a fixed offset.
#[cfg(any(target_os = "macos", target_os = "linux", test))]
pub(super) fn attention_output_at<Tz: chrono::TimeZone>(
    json: Value,
    now: &chrono::DateTime<Tz>,
) -> crate::Result<Output>
where
    Tz::Offset: std::fmt::Display,
{
    let document = AttentionDocument::deserialize(&json).map_err(crate::control::Error::Json)?;
    let mut lines = vec![format!(
        "Rex attention  {}  at {}",
        count(document.unread, "unread"),
        document.now
    )];
    for gap in &document.gaps {
        lines.push(gap_line(gap, now));
    }
    for item in &document.items {
        lines.push(item_line(item));
    }
    Ok(Output {
        text: lines.join("\n"),
        json: serde_json::to_value(&document)?,
        status: 0,
        stderr: String::new(),
    })
}

/// One unreadable stretch on a line of its own, never an event row anybody
/// could settle: where and when the span runs, and what it means.
#[cfg(any(target_os = "macos", target_os = "linux", test))]
fn gap_line<Tz: chrono::TimeZone>(
    gap: &crate::rex::attention::Gap,
    now: &chrono::DateTime<Tz>,
) -> String
where
    Tz::Offset: std::fmt::Display,
{
    format!(
        "gap {}\u{2013}{} ({}): activity not recoverable",
        gap_when(gap.from, now),
        gap_when(gap.to, now),
        field(&gap.target),
    )
}

/// One end of a gap in `now`'s timezone: `09:12` on its day, else `Mon 09:12`.
#[cfg(any(target_os = "macos", target_os = "linux", test))]
fn gap_when<Tz: chrono::TimeZone>(at: u64, now: &chrono::DateTime<Tz>) -> String
where
    Tz::Offset: std::fmt::Display,
{
    let end = crate::rex::attention::when::at(at, now);
    match end.day {
        Some(day) => format!("{day} {}", end.clock),
        None => end.clock,
    }
}

/// What settling one event answered with: the event as it now stands, and how
/// many are left unread.
#[cfg(any(target_os = "macos", target_os = "linux", test))]
pub(super) fn settle_output(json: Value, word: &str) -> crate::Result<Output> {
    let receipt = Receipt::deserialize(&json).map_err(crate::control::Error::Json)?;
    let Some(item) = &receipt.item else {
        // The app answers a receipt with the event it settled, or a refusal;
        // one without it comes from an app of another version.
        return Err(unexpected(Response::Rex { reply: json }));
    };
    let text = format!(
        "{word} {}  {}",
        field(&item.id),
        count(receipt.unread, "unread")
    );
    Ok(Output {
        text,
        json: serde_json::to_value(&receipt)?,
        status: 0,
        stderr: String::new(),
    })
}

/// One event's row: where it happened, what it said, and whether anybody has
/// settled it.
#[cfg(any(target_os = "macos", target_os = "linux", test))]
fn item_line(item: &crate::rex::attention::Item) -> String {
    let target = if item.target.is_empty() {
        "-".to_owned()
    } else {
        field(&item.target)
    };
    let marks = match (item.acknowledged_at, item.snoozed_until) {
        (Some(_), _) => "  acknowledged",
        (None, Some(_)) => "  snoozed",
        (None, None) => "",
    };
    let mut line = format!(
        "{}  {}  {}/{}  {}  seen {}{marks}",
        target,
        state_word(item.state, true),
        field(&item.session_id),
        field(&item.block_id),
        field(&item.report_id),
        item.last_seen,
    );
    for text in [item.title.as_deref(), item.reason.as_deref()]
        .into_iter()
        .flatten()
        .map(field)
        .filter(|text| !text.is_empty())
    {
        line.push_str("  ");
        line.push_str(&text);
    }
    line
}
