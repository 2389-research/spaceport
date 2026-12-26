//! Discover the exact CLI conversation already running in a pane. Reads only
//! daemon metadata and process identity; never opens unrelated session history.

use spaceport_chat_protocol::Agent;
use spaceport_client::{
    ConnectTarget, ScriptLimits,
    protocol::{ClientShellAgent, ClientShellSnapshot},
    shell_quote,
};
use spaceport_remote::{
    host_script::{self, Host},
    snapshot::{Envelope, ProcessInfoResult, SessionKind, SnapshotResult},
};
use std::{
    collections::{BTreeSet, HashMap},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

/// The client snapshot carries no agent session ids, so a new conversation in
/// the same pane is found only by probing. Probes start at `REFRESH`, back off
/// to `SETTLED` while the answer stays the same, and return to `REFRESH` when it
/// changes or the panes' reported activity does.
const REFRESH: Duration = Duration::from_secs(2);
const SETTLED: Duration = Duration::from_secs(30);
/// One unreachable probe keeps the overlays; this many in a row drop them.
const MAX_FAILURES: u8 = 2;
mod error;
pub use error::Error;

const MAX_MATCHING_PROCESSES: usize = 16;
const LIMITS: ScriptLimits = ScriptLimits {
    output: 1024 * 1024,
    idle: Duration::from_secs(10),
};

/// An answer is valid only for this particular connected daemon generation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scope {
    pub target: ConnectTarget,
    pub boot: String,
    /// How many times the window has switched daemons.
    pub selection: u64,
    /// How many times the selected daemon's connection has started.
    pub connection: u64,
}

/// The process and conversation both matter: one process may open several
/// subagent transcripts, and a pane may run another agent after this one exits.
/// A saved binding names the process it was found in, so a new one in the same
/// pane is a replacement and never inherits what the first left behind.
#[derive(Clone, Debug, Hash, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub struct Binding {
    pub pane_id: String,
    pub agent: Agent,
    pub session_id: String,
    pub herdr_session: Option<String>,
    pub pid: u32,
    pub shell_pid: u32,
    pub started_ticks: u64,
}

struct Probe {
    cancelled: Arc<AtomicBool>,
    result: mpsc::Receiver<Result<Vec<Binding>, Error>>,
}

impl Drop for Probe {
    fn drop(&mut self) {
        self.cancelled.store(true, Ordering::Release);
    }
}

#[derive(Default)]
pub struct Existing {
    activity: u64,
    bindings: Vec<Binding>,
    candidates: Vec<String>,
    due: Option<Instant>,
    error: Option<Error>,
    failures: u8,
    interval: Duration,
    probe: Option<Probe>,
    scope: Option<Scope>,
}

impl Existing {
    pub fn bindings(&self) -> &[Binding] {
        &self.bindings
    }

    pub fn error(&self) -> Option<&Error> {
        self.error.as_ref()
    }

    /// Nonblocking. Call with only panes currently reported as Codex/Claude.
    /// Losing a pane or connection removes its overlay immediately, without
    /// waiting for a probe that was started under older metadata. `activity`
    /// fingerprints what the daemon reports about those panes, such as their
    /// statuses; a change brings the next probe forward.
    pub fn poll(
        &mut self,
        scope: Option<Scope>,
        candidates: &[String],
        activity: u64,
        now: Instant,
    ) -> bool {
        let candidates: Vec<_> = candidates.iter().take(super::MAX_CHATS).cloned().collect();
        let mut changed = false;
        if self.scope != scope || self.candidates != candidates {
            self.probe = None;
            self.due = None;
            changed = true;
            if self.scope != scope {
                self.bindings.clear();
            }
            self.scope = scope;
            self.candidates = candidates;
            self.bindings
                .retain(|binding| self.candidates.contains(&binding.pane_id));
            self.error = None;
            self.failures = 0;
            self.interval = REFRESH;
        }
        if self.activity != activity {
            self.activity = activity;
            self.interval = REFRESH;
            if self.probe.is_none() {
                self.due = None;
            }
        }
        if self.scope.is_none() || self.candidates.is_empty() {
            changed |= !self.bindings.is_empty();
            self.bindings.clear();
            return changed;
        }
        let result = self
            .probe
            .as_ref()
            .and_then(|probe| match probe.result.try_recv() {
                Ok(result) => Some(result),
                Err(mpsc::TryRecvError::Empty) => None,
                Err(mpsc::TryRecvError::Disconnected) => Some(Err(Error::Stopped)),
            });
        if let Some(result) = result {
            self.probe = None;
            match result {
                Ok(bindings) => {
                    let settled = self.bindings == bindings && self.error.is_none();
                    changed |= !settled;
                    self.pace(settled);
                    self.bindings = bindings;
                    self.error = None;
                    self.failures = 0;
                }
                Err(error) => self.fail(error),
            }
            self.due = Some(now + self.interval);
            changed |= self.error.is_some();
        }
        if self.probe.is_none() && self.due.is_none_or(|due| now >= due) {
            let Some(scope) = &self.scope else {
                return changed;
            };
            match start(scope.clone(), self.candidates.clone()) {
                Ok(probe) => self.probe = Some(probe),
                Err(error) => {
                    self.fail(error);
                    self.due = Some(now + self.interval);
                    changed = true;
                }
            }
        }
        changed
    }

    /// A single unreachable probe, such as one dropped SSH round trip, keeps
    /// the overlays. Repeated failures are not evidence that the old agent
    /// still owns the pane, so they return it to its original terminal. A
    /// host that keeps failing, such as one without process metadata,
    /// backs off like one that keeps answering the same.
    fn fail(&mut self, error: Error) {
        self.failures = self.failures.saturating_add(1);
        if self.failures >= MAX_FAILURES {
            self.bindings.clear();
        }
        self.error = Some(error);
        self.pace(self.failures > 1);
    }

    /// The next wait: `REFRESH` after news, doubling up to `SETTLED` while
    /// each probe only repeats the last outcome.
    fn pace(&mut self, repeated: bool) {
        self.interval = if repeated {
            (self.interval * 2).clamp(REFRESH, SETTLED)
        } else {
            REFRESH
        };
    }
}

fn start(scope: Scope, candidates: Vec<String>) -> Result<Probe, Error> {
    let cancelled = Arc::new(AtomicBool::new(false));
    let flag = cancelled.clone();
    let (sender, result) = mpsc::sync_channel(1);
    std::thread::Builder::new()
        .name("herdr-existing-agent".into())
        .spawn(move || {
            let _ = sender.send(inspect(&scope, &candidates, &flag));
        })
        .map_err(Error::Worker)?;
    Ok(Probe { cancelled, result })
}

fn query(host: &Host, body: &str, cancelled: &AtomicBool) -> Result<Vec<u8>, Error> {
    let mut output = Vec::new();
    host.stream(body, std::io::empty(), &mut output, LIMITS, cancelled)
        .map_err(Error::Query)?;
    Ok(output)
}

fn snapshot(host: &Host, cancelled: &AtomicBool) -> Result<SnapshotResult, Error> {
    // i18n: data
    let bytes = query(host, "herdr_cli api snapshot\n", cancelled)?;
    serde_json::from_slice::<Envelope<SnapshotResult>>(&bytes)
        .map(|answer| answer.result)
        .map_err(Error::Answer)
}

fn inspect(
    scope: &Scope,
    candidates: &[String],
    cancelled: &AtomicBool,
) -> Result<Vec<Binding>, Error> {
    let host = host_script::host_for(&scope.target)?;
    inspect_host(&host, scope, candidates, cancelled)
}

fn inspect_host(
    host: &Host,
    scope: &Scope,
    candidates: &[String],
    cancelled: &AtomicBool,
) -> Result<Vec<Binding>, Error> {
    let first = snapshot(host, cancelled)?;
    let mut selected = Vec::new();
    for pane in &first.snapshot.panes {
        if !candidates.contains(&pane.pane_id) {
            continue;
        }
        let Some(session) = &pane.agent_session else {
            continue;
        };
        if session.kind != SessionKind::Id || uuid::Uuid::parse_str(&session.value).is_err() {
            continue;
        }
        // The session and the pane must name the same agent.
        let Some(agent) =
            observable(&session.agent).filter(|agent| pane.agent.as_deref() == Some(agent.name()))
        else {
            continue;
        };
        selected.push(Selected {
            pane,
            agent,
            session,
        });
    }
    if selected.is_empty() {
        return Ok(Vec::new());
    }
    let process_script = selected.iter().map(|selected| {
        let pane = shell_quote(&selected.pane.pane_id);
        // i18n: data
        format!("printf '\\036%s\\n' {pane}\nherdr_cli pane process-info --pane {pane} 2>/dev/null || :\n")
    }).collect::<String>();
    let bytes = query(host, &process_script, cancelled)?;
    let infos: HashMap<_, _> = sections(&bytes)
        .filter_map(|(pane, json)| {
            let info = serde_json::from_str::<Envelope<ProcessInfoResult>>(json).ok()?;
            Some((pane, info.result.process_info))
        })
        .collect();
    let pids: BTreeSet<_> = selected
        .iter()
        .filter_map(|selected| {
            agent_processes(selected.agent, infos.get(selected.pane.pane_id.as_str())?)
        })
        .flatten()
        .map(|process| process.pid)
        .collect();
    if pids.is_empty() {
        return Ok(Vec::new());
    }
    let bytes = query(host, &process_script_for(&scope.target, &pids), cancelled)?;
    let processes: HashMap<_, _> = sections(&bytes)
        .filter_map(|(pid, fields)| {
            let mut fields = fields.split_whitespace();
            let process = ProcessIdentity {
                parent: fields.next()?.parse().ok()?,
                group: fields.next()?.parse().ok()?,
                started: fields.next()?.parse::<u64>().ok().filter(|n| *n > 0)?,
            };
            if fields.next().is_some() {
                return None;
            }
            Some((pid.parse::<u32>().ok()?, process))
        })
        .collect();
    let last = snapshot(host, cancelled)?;
    let herdr_session = match &scope.target {
        ConnectTarget::Session { name, .. } => Some(name.clone()),
        ConnectTarget::Ssh { session, .. } => Some(session.clone()),
        _ => None,
    };
    Ok(selected
        .iter()
        .filter_map(|selected| {
            let &Selected {
                pane,
                agent,
                session,
            } = selected;
            let info = infos.get(pane.pane_id.as_str())?;
            let pid = agent_pid(agent, info, &processes)?;
            let unchanged = last.snapshot.pane(&pane.pane_id).is_some_and(|after| {
                pane.agent_session == after.agent_session && pane.agent == after.agent
            });
            if !unchanged {
                return None;
            }
            Some(Binding {
                pane_id: pane.pane_id.clone(),
                agent,
                session_id: session.value.clone(),
                herdr_session: herdr_session.clone(),
                pid,
                shell_pid: info.shell_pid?,
                started_ticks: processes.get(&pid)?.started,
            })
        })
        .collect())
}

/// Read only foreground candidates. Keep globbing off for Linux process names.
fn process_script_for(target: &ConnectTarget, pids: &BTreeSet<u32>) -> String {
    let mut script = String::from("set -f\ncase \"$(uname -s)\" in\nLinux)\n");
    let mut args = String::from("observe-processes");
    for pid in pids {
        script.push_str(&STAT_SCRIPT.replace("{pid}", &pid.to_string()));
        args.push(' ');
        args.push_str(&pid.to_string());
    }
    script.push_str(";;\nDarwin)\n");
    if matches!(target, ConnectTarget::Ssh { .. }) {
        script.push_str(&crate::program::remote_program_script(&args));
    } else {
        let helper = std::env::current_exe()
            .ok()
            .map(|path| path.with_file_name("sheprd-acp"))
            .filter(|path| path.is_file())
            .and_then(|path| path.into_os_string().into_string().ok())
            .unwrap_or_else(|| "sheprd-acp".into());
        script.push_str(&format!("exec {} {args}", shell_quote(&helper)));
    }
    script.push_str("\n;;\n*) exit 1;;\nesac\n");
    script
}

/// Prints `{pid}`'s parent, process group, and start time from its
/// `/proc/<pid>/stat`, after a record separator naming it. The command name
/// before them may hold spaces or `)`, so the fields are read after its
/// last `) `.
// i18n: data
const STAT_SCRIPT: &str = r#"printf '\036%s\n' {pid}
if [ -r /proc/{pid}/stat ]; then
  IFS= read -r stat < /proc/{pid}/stat || :
  fields=${stat##*) }
  set -- $fields
  if [ "$#" -ge 20 ]; then printf '%s %s %s\n' "$2" "$3" "${20}"; fi
fi
"#;

/// The agents in `snapshot` that discovery may observe: Codex and Claude
/// running in their own CLIs, not through a chat program already.
pub fn candidates(snapshot: &ClientShellSnapshot) -> Vec<&ClientShellAgent> {
    snapshot
        .agents
        .iter()
        .filter(|agent| agent.agent.as_deref().and_then(observable).is_some())
        .filter(|agent| super::endpoint(&agent.tokens).is_none())
        .take(super::MAX_CHATS)
        .collect()
}

/// The agent named `name`, when it is one whose running conversation can be
/// observed: its CLI reports a session id the observer can read.
fn observable(name: &str) -> Option<Agent> {
    match name.parse() {
        Ok(agent @ (Agent::Codex | Agent::Claude)) => Some(agent),
        _ => None,
    }
}

#[derive(Clone, Copy)]
struct ProcessIdentity {
    parent: u32,
    group: u32,
    started: u64,
}

/// npm launchers remain in the foreground alongside their native child. Pick
/// that child only when all other matches are verified launcher ancestors.
fn agent_pid(
    agent: Agent,
    info: &spaceport_remote::snapshot::ProcessInfo,
    processes: &HashMap<u32, ProcessIdentity>,
) -> Option<u32> {
    let group = info.foreground_process_group_id?;
    let matching = agent_processes(agent, info)?;
    if matching.is_empty()
        || matching.iter().any(|process| {
            processes
                .get(&process.pid)
                .is_none_or(|stat| stat.group != group)
        })
    {
        return None;
    }
    if matching.len() == 1 {
        return Some(matching[0].pid);
    }
    let mut native = matching
        .iter()
        .filter(|process| program(&process.argv) == Some(agent.name()));
    let pid = native.next()?.pid;
    if native.next().is_some() {
        return None;
    }
    for wrapper in matching.iter().filter(|process| process.pid != pid) {
        let mut child = pid;
        let ancestor = (0..matching.len()).any(|_| {
            let Some(stat) = processes.get(&child) else {
                return false;
            };
            let Some(parent) = processes.get(&stat.parent) else {
                return false;
            };
            if parent.started > stat.started
                || parent.group != group
                || !matching.iter().any(|process| process.pid == stat.parent)
            {
                return false;
            }
            child = stat.parent;
            child == wrapper.pid
        });
        if !ancestor {
            return None;
        }
    }
    Some(pid)
}

fn sections(bytes: &[u8]) -> impl Iterator<Item = (&str, &str)> {
    std::str::from_utf8(bytes)
        .unwrap_or_default()
        .split('\u{1e}')
        .filter_map(|part| part.split_once('\n'))
}

/// A pane whose reported session names an agent that may be observed.
struct Selected<'a> {
    pane: &'a spaceport_remote::snapshot::Pane,
    agent: Agent,
    session: &'a spaceport_remote::snapshot::AgentSession,
}

/// The foreground processes running `agent`, unless there are more than
/// [`MAX_MATCHING_PROCESSES`] to verify.
fn agent_processes(
    agent: Agent,
    info: &spaceport_remote::snapshot::ProcessInfo,
) -> Option<Vec<&spaceport_remote::snapshot::Process>> {
    let matching: Vec<_> = info
        .foreground_processes
        .iter()
        .filter(|process| is_agent(agent, &process.argv))
        .take(MAX_MATCHING_PROCESSES + 1)
        .collect();
    (matching.len() <= MAX_MATCHING_PROCESSES).then_some(matching)
}

/// The program an argument vector runs, without its directory.
fn program(argv: &[String]) -> Option<&str> {
    argv.first()?.rsplit('/').next()
}

fn is_agent(agent: Agent, argv: &[String]) -> bool {
    let Some(program) = program(argv) else {
        return false;
    };
    if program == agent.name() {
        return true;
    }
    if !matches!(program, "node" | "nodejs" | "bun") {
        return false;
    }
    argv.get(1).is_some_and(|script| match agent {
        Agent::Claude => {
            script.ends_with("/@anthropic-ai/claude-code/cli.js") || script.ends_with("/claude")
        }
        Agent::Codex => {
            script.ends_with("/@openai/codex/bin/codex.js") || script.ends_with("/codex")
        }
        _ => false,
    })
}

#[cfg(test)]
mod tests;
