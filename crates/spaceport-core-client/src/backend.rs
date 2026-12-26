// ABOUTME: Maps Core terminal records and events to backend types.
// ABOUTME: Drives terminal listings, subscriptions and attachments.
//! herdr-core in `spaceport_backend` terms: terminal records become
//! `TerminalInfo`, events become changes, and attached terminals are
//! emulated here so the app receives cells as it does from Herdr 1.

mod terminal;

use crate::{
    Core, Error, Result,
    event::{Notice, TerminalChange},
    wire::{Run, Status, StatusState, Terminal, TerminalState},
};
use spaceport_backend::{
    AgentStatus, Change, Exit, Role, RunState, Size, Spawn, TerminalId, TerminalInfo,
};
use std::{collections::BTreeMap, path::PathBuf, sync::Arc, time::Duration};

pub use terminal::CoreTerminal;

/// One core's terminals, shared by the workers that list, watch, and attach.
#[derive(Clone)]
pub struct CoreBackend {
    core: Arc<Core>,
    /// Scrollback lines each attached terminal keeps.
    scrollback: usize,
}

impl CoreBackend {
    pub fn new(core: Core, scrollback: usize) -> Self {
        Self {
            core: Arc::new(core),
            scrollback,
        }
    }

    pub fn core(&self) -> &Core {
        &self.core
    }

    /// The terminals running now.
    pub fn terminals(&self) -> Result<Vec<TerminalInfo>> {
        self.core.list(false)?.terminals.iter().map(info).collect()
    }

    /// The terminals now, and every change after that snapshot with no gap
    /// between the two.
    pub fn watch(&self) -> Result<(Vec<TerminalInfo>, CoreChanges)> {
        let subscription = self.core.subscribe()?;
        let records: BTreeMap<String, Terminal> = subscription
            .terminals
            .iter()
            .map(|terminal| (terminal.address.clone(), terminal.clone()))
            .collect();
        let snapshot = records.values().map(info).collect::<Result<_>>()?;
        let changes = CoreChanges {
            records,
            seq: subscription.seq,
            subscription,
        };
        Ok((snapshot, changes))
    }

    /// Starts a terminal; an empty `argv` starts the host's shell.
    pub fn spawn(&self, spawn: &Spawn) -> Result<TerminalInfo> {
        let cwd = spawn.cwd.as_deref().map(|cwd| cwd.to_string_lossy());
        let run = Run {
            argv: &spawn.argv,
            cwd: cwd.as_deref(),
            env: spawn
                .env
                .iter()
                .map(|(name, value)| (name.as_str(), value.as_str()))
                .collect(),
            // A terminal the user opened outlives its program's loss.
            keep: true,
            labels: spawn
                .labels
                .iter()
                .map(|(name, value)| (name.as_str(), value.as_str()))
                .collect(),
            name: spawn.name.as_deref(),
            on: spawn.machine.as_deref(),
        };
        info(&self.core.run(&run)?)
    }

    /// Ends `id` and its program.
    pub fn kill(&self, id: &TerminalId) -> Result<()> {
        self.core.kill(id.as_str()).map(drop)
    }

    /// Sets `labels` on `id`, as the app names a pane it renamed, and returns
    /// the terminal as the core reports it after.
    pub fn label(
        &self,
        id: &TerminalId,
        labels: &BTreeMap<String, String>,
    ) -> Result<TerminalInfo> {
        info(&self.core.terminal_label(id.as_str(), labels)?)
    }
}

impl spaceport_backend::Backend for CoreBackend {
    type Error = Error;
    type Terminal = CoreTerminal;

    fn attach(&self, id: &TerminalId, size: Size, role: Role) -> Result<CoreTerminal> {
        CoreTerminal::attach(&self.core, id, size, role, self.scrollback)
    }
}

/// Events after a watch snapshot, applied to the records they change so
/// every change carries the terminal's whole current facts.
pub struct CoreChanges {
    records: BTreeMap<String, Terminal>,
    seq: u64,
    subscription: crate::Subscription,
}

/// A named Core document changed; its current value must be fetched again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentInvalidation {
    pub machine: Option<String>,
    pub name: String,
    pub version: u64,
}

/// One subscribed batch. A missed event replaces terminal facts and makes
/// every watched document stale, even if no document notice appears here.
#[derive(Debug)]
pub struct CoreBatch {
    pub changes: Vec<Change>,
    pub documents: Vec<DocumentInvalidation>,
    pub missed: bool,
}

impl CoreChanges {
    /// What changed, waiting at most `timeout`; empty when nothing did.
    pub fn next_batch(&mut self, timeout: Duration) -> Result<CoreBatch> {
        let mut changes = Vec::new();
        let mut documents = Vec::new();
        let mut missed = false;
        for notice in self.subscription.next(timeout)? {
            match notice {
                Notice::Document {
                    seq,
                    machine,
                    name,
                    version,
                } if seq > self.seq => {
                    self.seq = seq;
                    documents.push(DocumentInvalidation {
                        machine,
                        name,
                        version,
                    });
                }
                Notice::Document { .. } => {}
                Notice::Heartbeat { .. } => {}
                Notice::Missed { seq, terminals } => {
                    self.seq = seq;
                    self.records = terminals
                        .into_iter()
                        .map(|terminal| (terminal.address.clone(), terminal))
                        .collect();
                    changes.clear();
                    documents.clear();
                    missed = true;
                    changes.push(Change::Resync(
                        self.records.values().map(info).collect::<Result<_>>()?,
                    ));
                }
                // Events from before a missed snapshot are already in it.
                Notice::Event(event) if event.seq <= self.seq => {}
                Notice::Event(event) => {
                    self.seq = event.seq;
                    if let Some(change) = self.apply(event.terminal, event.change)? {
                        changes.push(change);
                    }
                }
            }
        }
        Ok(CoreBatch {
            changes,
            documents,
            missed,
        })
    }

    fn apply(&mut self, address: String, change: TerminalChange) -> Result<Option<Change>> {
        if let TerminalChange::Removed = change {
            self.records.remove(&address);
            return TerminalId::new(address)
                .map(Change::Removed)
                .map(Some)
                .map_err(Error::from);
        }
        let record = match change {
            TerminalChange::Created(record) | TerminalChange::Restarted(record) => {
                self.records.insert(address.clone(), *record);
                self.records.get_mut(&address)
            }
            TerminalChange::Labels {
                record: Some(record),
                ..
            } => {
                self.records.insert(address.clone(), *record);
                self.records.get_mut(&address)
            }
            change => {
                let Some(record) = self.records.get_mut(&address) else {
                    return Ok(None);
                };
                if !update(record, change) {
                    return Ok(None);
                }
                Some(record)
            }
        };
        record
            .map(|record| info(record).map(Change::Upsert))
            .transpose()
    }
}

/// Applies one event to its record, as herdr-core's API documents it;
/// false when nothing the app shows changed.
pub(crate) fn update(record: &mut Terminal, change: TerminalChange) -> bool {
    match change {
        TerminalChange::Finished(ended) => {
            record.state = TerminalState::Finished;
            record.exit_code = ended.exit_code;
            record.reason = ended.reason;
            record.foreground = None;
            record.records.clear();
            record.status = None;
        }
        TerminalChange::Foreground(foreground) => record.foreground = foreground,
        TerminalChange::Keep(keep) => record.keep = keep,
        TerminalChange::Labels { labels, .. } => record.labels = labels,
        TerminalChange::Lost(ended) => {
            record.exit_code = ended.exit_code;
            record.reason = ended.reason;
            record.pid = None;
            record.foreground = None;
        }
        TerminalChange::Size { cols, rows } => (record.cols, record.rows) = (cols, rows),
        TerminalChange::Status {
            records, status, ..
        } => (record.records, record.status) = (records, status),
        TerminalChange::Title(title) => record.title = title,
        TerminalChange::Turn { .. } | TerminalChange::Unknown(_) => return false,
        TerminalChange::Created(_) | TerminalChange::Removed | TerminalChange::Restarted(_) => {
            return false;
        }
    }
    true
}

pub(crate) fn info(terminal: &Terminal) -> Result<TerminalInfo> {
    let cwd = terminal
        .foreground
        .as_ref()
        .map(|foreground| foreground.cwd.as_str())
        .filter(|cwd| !cwd.is_empty())
        .or(Some(terminal.cwd.as_str()).filter(|cwd| !cwd.is_empty()))
        .map(PathBuf::from);
    let root = terminal.status.as_ref().map(agent);
    // An idle helper says nothing about the program. An unfamiliar report
    // from either must still warn, even when a shell owns the foreground.
    let helpers = terminal
        .records
        .values()
        .map(agent)
        .filter(|status| *status != AgentStatus::Idle);
    Ok(TerminalInfo {
        agent: root.unwrap_or(AgentStatus::Unknown),
        close_status: root.into_iter().chain(helpers).max_by_key(urgency),
        cwd,
        foreground: terminal
            .foreground
            .as_ref()
            .and_then(foreground_of)
            .map(Box::new),
        id: TerminalId::new(terminal.address.clone())?,
        labels: terminal.labels.clone(),
        name: terminal.name.clone(),
        pid: terminal.pid.and_then(pid),
        state: run_state(terminal),
        title: terminal.title.clone().filter(|title| !title.is_empty()),
    })
}

/// A process ID the core reported, which it sends as a signed number: a
/// signal name or `0` there names no process here.
fn pid(pid: i32) -> Option<u32> {
    u32::try_from(pid).ok().filter(|pid| *pid > 0)
}

/// What the core reports of the foreground process group, or nothing when
/// it names no process.
fn foreground_of(foreground: &crate::wire::Foreground) -> Option<spaceport_backend::Foreground> {
    Some(spaceport_backend::Foreground {
        argv: foreground.argv.clone(),
        cwd: Some(PathBuf::from(&foreground.cwd)).filter(|cwd| !cwd.as_os_str().is_empty()),
        name: Some(foreground.name.clone()).filter(|name| !name.is_empty()),
        pid: pid(foreground.pid)?,
    })
}

/// herdr-core's error state asks for the user's attention, as blocked does.
fn agent(status: &Status) -> AgentStatus {
    match status.state {
        StatusState::Blocked | StatusState::Error => AgentStatus::Blocked,
        StatusState::Done => AgentStatus::Done,
        StatusState::Idle => AgentStatus::Idle,
        StatusState::Working => AgentStatus::Working,
        StatusState::Other => AgentStatus::Unknown,
    }
}

/// Ranks each report by what closing its terminal would lose. A word
/// newer than this client could mean work, so it outranks idle.
fn urgency(status: &AgentStatus) -> u8 {
    match status {
        AgentStatus::Idle => 0,
        AgentStatus::Unknown => 1,
        AgentStatus::Done => 2,
        AgentStatus::Working => 3,
        AgentStatus::Blocked => 4,
    }
}

fn run_state(terminal: &Terminal) -> RunState {
    match terminal.state {
        TerminalState::Finished => RunState::Exited(Exit {
            code: terminal.exit_code,
        }),
        // A kept terminal stays live after its program is lost.
        TerminalState::Live if terminal.pid.is_none() && terminal.reason.is_some() => {
            RunState::Lost
        }
        TerminalState::Live | TerminalState::Other => RunState::Running,
    }
}
