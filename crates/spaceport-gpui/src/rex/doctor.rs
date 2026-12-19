// ABOUTME: Explain a Rex device, or the fleet, from the state the window holds.
// ABOUTME: Report kinds and counts only, and read a device again only when asked.
use super::{Health, Monitor, utc_seconds};
use crate::menu::devices::RexDevices;
use crate::rex::hosts::Host;
use gpui::App;
use spaceport_control_protocol::protocol::rex::{
    Ability, Action, Channels, DOCTOR_SCHEMA, Device, DoctorReport, Failure, Gap, LastVerified,
    MAX_RECOVERY, Probe, ProbeResult, Recovery, Refusal, Scope, State, Transport, Verdict,
};
use spaceport_rex_client::{Error, control};
use std::sync::Weak;

/// What a doctor answers: a report, or that no device goes by that name.
pub(crate) enum Answer {
    Report(Box<Doctor>),
    Unknown,
}

/// A report under construction: what state says now, and which devices a
/// probe may still read. Nothing here holds an address for a reader.
pub(crate) struct Doctor {
    report: DoctorReport,
    jobs: Vec<ProbeJob>,
    results: Vec<(usize, ProbeOutcome)>,
}

/// One device a probe may open: the saved record it must still match, and
/// the address the app keeps private.
#[derive(Clone)]
pub(crate) struct ProbeJob {
    pub(crate) index: usize,
    pub(crate) target: String,
    pub(crate) saved: Option<Host>,
}

/// What one bounded read of a device found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ProbeOutcome {
    Ok {
        api_revision: u32,
        rex_version: String,
        sessions: usize,
        blocks: usize,
        milliseconds: u64,
    },
    /// The device opened and its roster never settled.
    Unsettled,
    /// The probe's bound ran out before this device was read.
    TimedOut,
    Failed(Failure),
}

impl Doctor {
    /// The devices a probe would read, in the order the report lists them.
    pub(crate) fn jobs(&self) -> &[ProbeJob] {
        &self.jobs
    }

    /// Merge one probe's finding into the report.
    pub(crate) fn record(&mut self, index: usize, outcome: ProbeOutcome) {
        if let Some(device) = self
            .report
            .devices
            .iter_mut()
            .find(|d| d.id == id_of(index))
        {
            match &outcome {
                ProbeOutcome::Ok {
                    api_revision,
                    rex_version,
                    sessions,
                    blocks,
                    milliseconds,
                } => {
                    device.probe = Probe {
                        ran: true,
                        result: Some(ProbeResult::Ok),
                    };
                    device.api_revision = Some(*api_revision);
                    device.rex_version = Some(rex_version.clone());
                    device.sessions = Some(*sessions);
                    device.blocks = Some(*blocks);
                    device.latency_ms = Some(*milliseconds);
                }
                ProbeOutcome::Unsettled => {
                    device.probe = Probe {
                        ran: true,
                        result: Some(ProbeResult::Unsettled),
                    }
                }
                ProbeOutcome::TimedOut => {
                    device.probe = Probe {
                        ran: true,
                        result: Some(ProbeResult::Timeout),
                    }
                }
                ProbeOutcome::Failed(failure) => {
                    device.probe = Probe {
                        ran: true,
                        result: Some(ProbeResult::Failed),
                    };
                    device.failure = Some(*failure);
                }
            }
        }
        self.results.push((index, outcome));
    }

    /// Stop waiting: every device a probe never reached is reported as such.
    pub(crate) fn timeout(&mut self) {
        let unreached: Vec<usize> = self
            .jobs
            .iter()
            .map(|job| job.index)
            .filter(|index| !self.results.iter().any(|(seen, _)| seen == index))
            .collect();
        for index in unreached {
            self.record(index, ProbeOutcome::TimedOut);
        }
    }

    pub(crate) fn finish(self) -> DoctorReport {
        let mut report = self.report;
        report.verdict = verdict(&report.devices);
        report.next_steps = next_steps(&report.devices);
        report
    }
}

/// Explains one device, or the fleet when `named` is absent, from the state
/// this app run holds.
pub(crate) fn diagnose(named: Option<&str>, cx: &App) -> Answer {
    diagnose_at(named, utc_seconds(), cx)
}

pub(crate) fn diagnose_at(named: Option<&str>, now: u64, cx: &App) -> Answer {
    let saved = RexDevices::saved(cx);
    let monitors = Monitor::all(cx);
    let mut candidates: Vec<Candidate> = Vec::new();
    for record in saved {
        let monitor = monitors
            .iter()
            .copied()
            .find(|m| m.device.as_deref() == Some(record.target.as_str()));
        candidates.push(Candidate {
            monitor,
            saved: Some(record),
            target: record.target.clone(),
        });
    }
    let mut unsaved: Vec<&Monitor> = monitors
        .into_iter()
        .filter(|m| {
            candidates
                .iter()
                .all(|c| m.device.as_deref() != Some(c.target.as_str()))
        })
        .collect();
    unsaved.sort_by_key(|m| m.device.as_deref().map(str::to_owned));
    for monitor in unsaved {
        candidates.push(Candidate {
            monitor: Some(monitor),
            saved: None,
            target: monitor.device.as_deref().unwrap_or_default().to_owned(),
        });
    }
    // A named device is one the caller can point at without its address.
    let filtered = match named {
        Some(name) => {
            let found: Vec<usize> = candidates
                .iter()
                .enumerate()
                .filter(|(index, candidate)| candidate.matches(name, *index))
                .map(|(index, _)| index)
                .collect();
            if found.is_empty() {
                return Answer::Unknown;
            }
            found
        }
        None => (0..candidates.len()).collect(),
    };
    let mut report = DoctorReport {
        schema: DOCTOR_SCHEMA,
        scope: if named.is_some() {
            Scope::Device
        } else {
            Scope::Fleet
        },
        verdict: Verdict::Unknown,
        devices: Vec::new(),
        next_steps: Vec::new(),
    };
    let mut jobs = Vec::new();
    for index in &filtered {
        let candidate = &candidates[*index];
        let device = candidate.device(*index, now, cx);
        if candidate.probeable() {
            jobs.push(ProbeJob {
                index: *index,
                target: candidate.target.clone(),
                saved: candidate.saved.cloned(),
            });
        }
        report.devices.push(device);
    }
    Answer::Report(Box::new(Doctor {
        report,
        jobs,
        results: Vec::new(),
    }))
}

struct Candidate<'a> {
    monitor: Option<&'a Monitor>,
    saved: Option<&'a Host>,
    target: String,
}

impl Candidate<'_> {
    /// A device the report names by `d1`, `d2`, … in the order it lists them:
    /// a saved label, or the address only to find what was saved.
    fn matches(&self, name: &str, index: usize) -> bool {
        id_of(index) == name
            || self
                .saved
                .is_some_and(|saved| saved.label.eq_ignore_ascii_case(name) || saved.target == name)
    }

    /// Only a device that is not connected now, and has an address a probe
    /// may open, is worth reading again.
    fn probeable(&self) -> bool {
        self.monitor.is_none_or(|m| {
            matches!(
                m.session.health(),
                Health::Stale | Health::Denied | Health::Error
            )
        }) && !self.target.is_empty()
    }

    fn device(&self, index: usize, now: u64, cx: &App) -> Device {
        let monitor = self.monitor;
        let proof = proof(monitor, cx);
        let Proof {
            roster,
            screens,
            input,
            ..
        } = proof;
        let observed = monitor.and_then(|m| m.observation.as_ref());
        let mut failure = monitor.and_then(|m| m.session.failure());
        if failure.is_none()
            && roster == State::Live
            && [screens, input].contains(&Some(State::Error))
        {
            failure = Some(Failure::TerminalOnly);
        }
        let mut gaps = Vec::new();
        if monitor.is_some() && observed.is_none() && roster != State::Disconnected {
            gaps.push(Gap::Roster);
        }
        if screens == Some(State::Error) {
            gaps.push(Gap::Screens);
        }
        if input == Some(State::Error) {
            gaps.push(Gap::Input);
        }
        Device {
            id: id_of(index),
            label: self.safe_label(),
            transport: transport_of(&self.target),
            state: roster,
            failure,
            api_revision: observed.map(|o| o.facts.api_revision),
            rex_version: observed.map(|o| o.facts.rex_version.clone()),
            capability_gaps: gaps,
            abilities: abilities(proof),
            last_verified: observed.map(|o| LastVerified {
                at: o.observed_at,
                age_seconds: now.saturating_sub(o.observed_at),
            }),
            latency_ms: None,
            probe: Probe {
                ran: false,
                result: None,
            },
            channels: Channels {
                roster,
                screens,
                input,
            },
            recovery: monitor
                .map(|m| {
                    let mut records: Vec<Recovery> = m.recovery.iter().copied().collect();
                    let keep = records.len().saturating_sub(MAX_RECOVERY);
                    records.split_off(keep)
                })
                .unwrap_or_default(),
            sessions: observed.map(|o| o.facts.sessions),
            blocks: observed.map(|o| o.facts.blocks),
        }
    }

    /// The saved label, unless it is the address itself or reads like one: a
    /// pasted report then names no path, host or user.
    fn safe_label(&self) -> Option<String> {
        let label = self.saved?.label.trim();
        let private = label == self.target || label.contains(['/', '\\', '@', ':', '~']);
        (!label.is_empty() && !private).then(|| label.to_owned())
    }
}

fn id_of(index: usize) -> String {
    format!("d{}", index + 1)
}

/// What one device's channels prove now, which is all an ability is granted
/// by. The doctor's report and a device's own panel read it from the same
/// place, so the two cannot disagree about a device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Proof {
    /// Whether a roster is standing: a verified one, live or not.
    pub(crate) standing: bool,
    /// The roster channel's own state.
    pub(crate) roster: State,
    /// The screen exporter's state, absent when this device samples no pane.
    pub(crate) screens: Option<State>,
    /// The shared input attachment's state, absent when the device holds none.
    pub(crate) input: Option<State>,
}

/// One saved device's proof, from the monitor it holds now and what each
/// channel reports. A device this app run never opened has no monitor, and
/// nothing is proved about it.
pub(crate) fn proof(monitor: Option<&Monitor>, cx: &App) -> Proof {
    Proof {
        standing: monitor.and_then(|m| m.observation.as_ref()).is_some(),
        roster: monitor.map_or(State::Disconnected, |m| state_of(m.session.health())),
        screens: monitor.and_then(|m| m.screens_health()).map(state_of),
        input: monitor.and_then(|m| m.input_health(cx)).map(state_of),
    }
}

/// Every action with the proof it needs now, for one device: what the
/// device's own panel lists, and what `rex doctor` reports.
pub(crate) fn abilities_of(monitor: Option<&Monitor>, cx: &App) -> Vec<Ability> {
    abilities(proof(monitor, cx))
}

/// Every action with the proof it needs now. Each names its own proof: a
/// verified roster carries observation, a live roster carries creation, a
/// sampled frame the screens, and only a live attachment carries typing,
/// fitting and history. A roster never stands in for an attachment, which is
/// what keeps a snapshot from implying that a key reaches a shell.
///
/// An action names the first proof it lacks: with no roster there is nothing
/// to attach to, so that is what every action reports.
fn abilities(proof: Proof) -> Vec<Ability> {
    let Proof {
        standing,
        roster,
        screens,
        input,
    } = proof;
    let terminal = if !standing {
        Some(Refusal::NoRoster)
    } else if input != Some(State::Live) {
        Some(Refusal::NoAttachment)
    } else {
        None
    };
    let samples = if !standing {
        Some(Refusal::NoRoster)
    } else if screens != Some(State::Live) {
        Some(Refusal::NoSample)
    } else {
        None
    };
    // A stale roster stands, so reading it is offered and asking Rex for more
    // is not.
    let creation = match (roster, standing) {
        (State::Live, true) => None,
        (_, true) => Some(Refusal::StaleRoster),
        (_, false) => Some(Refusal::NoRoster),
    };
    [
        (Action::Observe, (!standing).then_some(Refusal::NoRoster)),
        (Action::Screens, samples),
        (Action::Input, terminal),
        (Action::Resize, terminal),
        (Action::History, terminal),
        (Action::Create, creation),
    ]
    .into_iter()
    .map(|(action, refusal)| Ability { action, refusal })
    .collect()
}

fn state_of(health: Health) -> State {
    match health {
        Health::Live => State::Live,
        Health::Connecting => State::Connecting,
        Health::Stale => State::Stale,
        Health::Denied => State::Denied,
        Health::Error => State::Error,
    }
}

pub(crate) fn transport_of(target: &str) -> Option<Transport> {
    use spaceport_rex_client::device::Target;
    Some(match Target::parse(target)? {
        Target::Local(_) => Transport::Local,
        Target::Tailscale(_) => Transport::Tailscale,
        Target::Ssh(_) => Transport::Ssh,
    })
}

/// The one diagnosis that stops a device, from the error it ended on. A lost
/// channel is unreachable here; a monitor with a roster standing reports it
/// as a stale roster instead.
pub(crate) fn failure(error: &Error) -> Failure {
    match error {
        Error::Ssh(spaceport_rex_client::ssh::Error::InvalidPin(cause))
            if matches!(cause.as_ref(), Error::Version | Error::Incompatible(_)) =>
        {
            Failure::IncompatibleApi
        }
        Error::Untrusted
        | Error::Identity
        | Error::Ssh(
            spaceport_rex_client::ssh::Error::Identity
            | spaceport_rex_client::ssh::Error::InvalidPin(_),
        ) => Failure::ChangedIdentity,
        Error::Incompatible(_) | Error::Version | Error::MissingMethod(_) => {
            Failure::IncompatibleApi
        }
        // The server answered and does not serve a method this client asked
        // for, so the two builds differ; nothing about reachability is known.
        Error::Control(control::Error::Unsupported) => Failure::IncompatibleApi,
        Error::Control(control::Error::Denied | control::Error::Refused(401 | 403)) => {
            Failure::AuthorizationDenied
        }
        _ => Failure::Unreachable,
    }
}

/// Reads one device once: open it, check the saved identity, take one
/// complete roster and close. Run on a background worker; dropping the owner
/// of `pending` cancels the opening.
pub(crate) fn probe(job: &ProbeJob, pending: Weak<()>) -> ProbeOutcome {
    let started = std::time::Instant::now();
    let connection = match spaceport_rex_client::device::connect_pending(&job.target, pending) {
        Ok(connection) => connection,
        Err(error) => return ProbeOutcome::Failed(failure(&error)),
    };
    let spaceport_rex_client::device::Connection {
        guard,
        observer,
        pin,
        screens,
    } = connection;
    // A probe changes no trust: a device whose identity moved is reported, and
    // the saved record keeps standing until the user decides.
    if job
        .saved
        .as_ref()
        .is_some_and(|saved| saved.verify(&pin).is_err())
    {
        return ProbeOutcome::Failed(Failure::ChangedIdentity);
    }
    let mut found = None;
    let result = control::observe(observer, &pin, |observed| {
        let control::Observed::Settled(roster) = observed else {
            return Ok(true);
        };
        found = Some((
            roster.api_revision,
            roster.rex_version.clone(),
            roster.sessions.len(),
            roster.sessions.iter().map(|s| s.blocks.len()).sum(),
        ));
        // One complete roster is all a probe asks for.
        Ok(false)
    });
    drop((guard, screens));
    match (result, found) {
        (Ok(()), Some((api_revision, rex_version, sessions, blocks))) => ProbeOutcome::Ok {
            api_revision,
            rex_version,
            sessions,
            blocks,
            milliseconds: elapsed_ms(started),
        },
        (Ok(()), None) => ProbeOutcome::Unsettled,
        (Err(error), _) => ProbeOutcome::Failed(failure(&error)),
    }
}

fn elapsed_ms(started: std::time::Instant) -> u64 {
    u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX)
}

fn verdict(devices: &[Device]) -> Verdict {
    if devices.is_empty() {
        return Verdict::Unknown;
    }
    if devices.iter().any(|device| device.failure.is_some()) {
        return Verdict::Failed;
    }
    if devices.iter().any(|device| device.state != State::Live) {
        return Verdict::Degraded;
    }
    Verdict::Healthy
}

/// What to do next, in the order a person tries it. Every step is the app's
/// own sentence plus a run-local device ID, so none quotes a device.
fn next_steps(devices: &[Device]) -> Vec<String> {
    if devices.is_empty() {
        return vec![
            "Connect a Rex device in Devices, then run `spaceport rex doctor` again.".into(),
        ];
    }
    let mut steps = Vec::new();
    for device in devices {
        let id = &device.id;
        match device.failure {
            Some(Failure::Unreachable) => steps.push(format!(
                "{id}: check that Rex runs there and that the network reaches it, then probe again with `spaceport rex doctor --device {id} --probe`."
            )),
            Some(Failure::AuthorizationDenied) => steps.push(format!(
                "{id}: approve this client on that Rex server; Spaceport never changes trust for you."
            )),
            Some(Failure::ChangedIdentity) => steps.push(format!(
                "{id}: the server or account is not the one saved for it; confirm it, then add the device again in Devices."
            )),
            Some(Failure::IncompatibleApi) => steps.push(format!(
                "{id}: update Rex there or this Spaceport; the api revision or server version differs."
            )),
            Some(Failure::StaleRoster) => steps.push(format!(
                "{id}: reconnect it in Devices; its panes show the last verified state until then."
            )),
            Some(Failure::TerminalOnly) => steps.push(format!(
                "{id}: its roster is live and a pane channel is not; select the pane again."
            )),
            None if device.state != State::Live => steps.push(format!(
                "{id}: not connected now; connect it in Devices, or run `spaceport rex doctor --device {id} --probe`."
            )),
            None => {}
        }
    }
    steps
}

#[cfg(test)]
mod tests;
