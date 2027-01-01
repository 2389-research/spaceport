// ABOUTME: Owns helper session startup, attachment, and exact child cleanup.
// ABOUTME: Reports client attachment failures without changing runtime lifecycle.
//! Starts the agent and wires the session, the attach socket, Herdr reports,
//! and the in-pane view together.

use std::{
    path::PathBuf,
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicU64, Ordering},
    },
    thread,
    time::Duration,
};

use anyhow::Context as _;
use crossbeam_channel::{Receiver, RecvTimeoutError, Sender, bounded};
use spaceport_chat_protocol::{EndpointId, NoticeLevel};

use crate::{
    agents::Launch,
    cli::{AgentChoice, Options},
    harness::{Acp, Deliver, Pipes, Reach},
    herdr::{Reporter, Target},
    process::{self, AgentProcess},
    rpc,
    session::{Config, Flow, Input, Relaunch, Session, Update, now_ms},
};

/// Inputs waiting for the session thread.
const INPUTS: usize = 1024;

/// Asks for the ACP adapter, as `--acp` does.
const ADAPTER_VARIABLE: &str = "HERDR_ACP_ADAPTER";

/// What starts the agent's program one time: the program, its arguments for
/// the session to continue, and the way to reach it.
struct Command {
    args: Vec<std::ffi::OsString>,
    program: std::ffi::OsString,
    reach: Box<dyn Reach>,
}

/// The [`Command`] that starts the agent's program for session `load`, or
/// for a new one when it is unset.
type CommandFor = Box<dyn FnMut(Option<&str>) -> crate::Result<Command> + Send>;

struct Agent {
    /// The agent's program, for the session to continue or a new one.
    command: CommandFor,
    display: String,
    /// Added to what the agent inherits.
    env: Vec<(&'static str, &'static str)>,
    /// What the agent's own log says of a session it will not replay.
    history: Option<crate::history::Result<spaceport_chat_protocol::Transcript>>,
    login_hint: Option<String>,
}

fn agent(options: &Options, cwd: &std::path::Path) -> crate::Result<Agent> {
    let name = options.name.clone();
    Ok(match &options.agent {
        AgentChoice::Builtin { agent, args: extra } => {
            let agent = *agent;
            let path = crate::agents::search_path(
                std::env::var_os("PATH").as_deref(),
                std::env::home_dir().as_deref(),
            );
            let adapter = adapter(options);
            let mut env = Vec::new();
            let mut history = None;
            let extra = extra.clone();
            let launched =
                crate::agents::launch(agent, Some(&path), adapter).map_err(|source| {
                    crate::Error::AgentSpawn {
                        program: agent.to_string(),
                        source,
                    }
                })?;
            let command: CommandFor = match launched {
                Launch::Native(program) => {
                    history = native_history(agent, options.load.as_deref(), cwd);
                    if matches!(agent, crate::agents::Agent::Claude) {
                        let set = std::env::var_os(crate::claude::TODO_TOOLS);
                        env = crate::claude::env(set.as_deref());
                    }
                    Box::new(move |load| {
                        let (args, reach) = native(agent, load)?;
                        Ok(Command {
                            args: with_extra(args, &extra),
                            program: program.clone().into_os_string(),
                            reach,
                        })
                    })
                }
                // An ACP agent replays its own history on `session/load`.
                Launch::Acp(program, args) => Box::new(move |_| {
                    Ok(Command {
                        args: with_extra(args.clone(), &extra),
                        program: program.clone(),
                        reach: Box::new(Acp),
                    })
                }),
            };
            Agent {
                command,
                display: name.unwrap_or_else(|| agent.display_name().to_owned()),
                env,
                history,
                login_hint: Some(agent.login_hint().to_owned()),
            }
        }
        AgentChoice::Command { program, args } => {
            let program =
                crate::agents::custom_program(program, std::env::var_os("PATH").as_deref())
                    .map_err(|source| crate::Error::AgentSpawn {
                        program: program.to_string_lossy().into_owned(),
                        source,
                    })?;
            let display = name.unwrap_or_else(|| {
                PathBuf::from(&program)
                    .file_name()
                    .map_or_else(|| "Agent".to_owned(), |n| n.to_string_lossy().into_owned())
            });
            let args = args.clone();
            Agent {
                command: Box::new(move |_| {
                    Ok(Command {
                        args: args.clone(),
                        program: program.clone(),
                        reach: Box::new(Acp),
                    })
                }),
                display,
                env: Vec::new(),
                history: None,
                login_hint: None,
            }
        }
    })
}

/// `args` followed by the arguments the person gave the agent.
fn with_extra(
    mut args: Vec<std::ffi::OsString>,
    extra: &[std::ffi::OsString],
) -> Vec<std::ffi::OsString> {
    args.extend(extra.iter().cloned());
    args
}

/// Whether the chat reaches a built-in agent through its ACP adapter.
fn adapter(options: &Options) -> bool {
    options.adapter || std::env::var_os(ADAPTER_VARIABLE).is_some_and(|value| value == "1")
}

/// The arguments that start `agent`'s own program, and the translator that
/// reaches it, continuing session `load` when set.
fn native(
    agent: crate::agents::Agent,
    load: Option<&str>,
) -> crate::Result<(Vec<std::ffi::OsString>, Box<dyn Reach>)> {
    use crate::agents::Agent;
    Ok(match agent {
        Agent::Codex => (crate::codex::args(), crate::codex::reach()),
        Agent::Pi => (crate::pi::args(load)?, crate::pi::reach()),
        // `launch` reaches no other agent natively; Claude is the default.
        _ => {
            let session = load.map_or_else(|| uuid::Uuid::new_v4().to_string(), str::to_owned);
            (
                crate::claude::args(&session, load.is_some()),
                crate::claude::reach(session),
            )
        }
    })
}

/// What a natively reached agent's log says of session `load`, for an agent
/// whose log this program can read.
fn native_history(
    agent: crate::agents::Agent,
    load: Option<&str>,
    cwd: &std::path::Path,
) -> Option<crate::history::Result<spaceport_chat_protocol::Transcript>> {
    let agent = crate::mirror::transcript::TranscriptAgent::try_from(agent).ok()?;
    Some(crate::history::load(agent, load?, cwd))
}

/// Which of the processes the chat started is the one it talks to. Every start
/// takes the next number, and a process is heard only while its number is the
/// current one: a process the chat has replaced goes on writing to its own
/// pipes and exiting for a moment — one that never answered, or one stopped to
/// make room — and neither its words nor its exit belong to the one that
/// replaced it.
#[derive(Clone, Debug, Default)]
struct Current(Arc<AtomicU64>);

impl Current {
    /// Takes the number for the process about to start, behind every process
    /// started before it.
    fn next(&self) -> u64 {
        self.0.fetch_add(1, Ordering::SeqCst) + 1
    }

    /// The number the process the chat talks to took.
    fn generation(&self) -> u64 {
        self.0.load(Ordering::SeqCst)
    }

    /// Whether the process that took `generation` is still the chat's.
    fn holds(&self, generation: u64) -> bool {
        self.generation() == generation
    }

    /// Hands the session what the process that took `generation` said, or drops
    /// it when the chat has replaced that process. Says whether it was handed
    /// on, which a reader takes as nobody listening any more.
    fn deliver(&self, generation: u64, inputs: &Sender<Input>, input: Input) -> bool {
        self.holds(generation) && inputs.send(input).is_ok()
    }
}

/// Starts the agent's program and keeps every process it started, so quitting
/// stops the one running then.
struct Starter {
    /// The program, for the session to continue or a new one.
    command: CommandFor,
    /// Which process it started is the chat's, so a replaced one is not heard.
    current: Current,
    /// The directory the agent runs in.
    cwd: PathBuf,
    /// Added to what the agent inherits.
    env: Vec<(&'static str, &'static str)>,
    /// The session's queue: what the agent says, and when it exits.
    inputs: Sender<Input>,
    /// Every process started, oldest first.
    started: Arc<Mutex<Vec<AgentProcess>>>,
}

impl Starter {
    /// Starts the agent's program for session `load`, wires it to the session,
    /// watches it so the session hears when it exits, and hands back the
    /// session's way to reach it. The process it replaces is stopped first, so
    /// an agent that never answered never runs beside the one that replaces it,
    /// and anything the replaced one still says is dropped.
    fn start(&mut self, load: Option<&str>) -> crate::Result<rpc::Outbox> {
        let generation = self.current.next();
        stop_latest(&self.started);
        let Command {
            args,
            program,
            reach,
        } = (self.command)(load)?;
        let spawned = process::spawn(&program, &args, &self.env, &self.cwd)?;
        let watched = spawned.process.clone();
        let mut started = self.started.lock().unwrap_or_else(PoisonError::into_inner);
        started.retain(|process| !process.is_stopped());
        started.push(watched.clone());
        drop(started);
        let to_session = self.inputs.clone();
        let write_failed = self.inputs.clone();
        let inbound_current = self.current.clone();
        let failed_current = self.current.clone();
        let outbox = reach.connect(
            Pipes {
                input: Box::new(spawned.input),
                output: Box::new(spawned.output),
            },
            Deliver {
                inbound: Box::new(move |inbound| {
                    inbound_current.deliver(generation, &to_session, Input::Agent(inbound))
                }),
                // A line the agent's input would not take ends the session
                // rather than leaving it waiting for an answer nobody sent.
                failed: Arc::new(move |error| {
                    failed_current.deliver(
                        generation,
                        &write_failed,
                        Input::Agent(rpc::Inbound::Closed(Some(error))),
                    );
                }),
            },
        )?;
        let waiter = self.inputs.clone();
        let exited_current = self.current.clone();
        thread::Builder::new()
            .name("acp-wait".to_owned())
            .spawn(move || {
                let code = watched.wait().ok().and_then(|status| status.code());
                let stderr = watched.stderr_tail();
                exited_current.deliver(generation, &waiter, Input::AgentExited { code, stderr });
            })?;
        Ok(outbox)
    }
}

/// Stops the process the chat has, so the one about to replace it starts alone.
fn stop_latest(started: &Mutex<Vec<AgentProcess>>) {
    let latest = started
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .last()
        .cloned();
    if let Some(agent_process) = latest {
        agent_process.stop();
    }
}

/// The next thing the session handles: what its queue holds, or its own clock
/// reaching the moment [`Session::wake_at`] named, so a startup the agent never
/// answers is reported rather than waited on forever.
fn next_input(session: &Session<impl FnMut(Update)>, inputs: &Receiver<Input>) -> Option<Input> {
    let Some(deadline) = session.wake_at() else {
        return inputs.recv().ok();
    };
    let delay = Duration::from_millis(deadline.saturating_sub(now_ms()));
    match inputs.recv_timeout(delay) {
        Ok(input) => Some(input),
        Err(RecvTimeoutError::Timeout) => Some(Input::Deadline { now_ms: now_ms() }),
        Err(RecvTimeoutError::Disconnected) => None,
    }
}

/// Stops every agent process the chat started; the one running now is the
/// last.
fn stop_all(started: &Mutex<Vec<AgentProcess>>) {
    for agent_process in started
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .iter()
    {
        agent_process.stop();
    }
}

#[allow(clippy::too_many_lines, reason = "2026-11-27 baseline: 110 lines")]
pub(crate) fn run(options: Options) -> anyhow::Result<()> {
    let cwd = match options.cwd.clone() {
        Some(cwd) => cwd,
        None => std::env::current_dir().context("could not read the current directory")?,
    };
    let cwd = cwd
        .canonicalize()
        .with_context(|| format!("no directory {}", cwd.display()))?;
    let agent = agent(&options, &cwd)?;
    let (inputs, receiver) = bounded::<Input>(INPUTS);
    let mut starter = Starter {
        command: agent.command,
        current: Current::default(),
        cwd: cwd.clone(),
        env: agent.env,
        inputs: inputs.clone(),
        started: Arc::default(),
    };
    let outbox = starter.start(options.load.as_deref())?;
    // Quitting stops every process started, the one running then included.
    let started = Arc::clone(&starter.started);

    let mut notices = Vec::new();
    let history = agent.history.and_then(|history| match history {
        Ok(history) => Some(history),
        // The agent still has its session; only the view misses it.
        Err(error) => {
            notices.push((
                NoticeLevel::Warning,
                format!("Earlier messages cannot be shown: {error}"),
            ));
            None
        }
    });
    // Held to the end: dropping the server removes its socket.
    let (_server, endpoint) = if options.attach {
        listen(inputs.clone(), &mut notices)
    } else {
        (None, None)
    };
    let target = Target::from_env();
    let reporter = match &target {
        Some(target) => Some(Reporter::start(
            target.clone(),
            agent.display.clone(),
            endpoint.map(|id| id.to_string()),
            spaceport_client::local_path::state_dir(),
        )?),
        None => None,
    };
    let report = reporter.as_ref().map(Reporter::handle);

    let config = Config {
        agent: agent.display,
        cwd,
        exit_with_agent: options.headless,
        history,
        load: options.load,
        login_hint: agent.login_hint,
        pane: target.map(|target| target.pane),
        require_load: options.require_load,
    };
    let session_thread = thread::Builder::new()
        .name("acp-session".to_owned())
        .spawn(move || {
            let relaunch: Relaunch = Box::new(move |load| starter.start(load));
            let mut session = Session::new(config, outbox, relaunch, move |update| match update {
                Update::Activity(activity) => {
                    if let Some(report) = &report {
                        report.report(activity);
                    }
                }
                Update::Prompt(prompt) => {
                    if let Some(report) = &report {
                        report.prompt(prompt);
                    }
                }
            });
            for (level, text) in notices {
                session.notice(level, text);
            }
            session.start();
            while let Some(input) = next_input(&session, &receiver) {
                let expected = matches!(
                    &input,
                    Input::Shutdown | Input::AgentExited { code: Some(0), .. }
                );
                if session.handle(input) == Flow::Exit {
                    return expected;
                }
            }
            false
        })?;

    // Headless, the session ends when the agent does; otherwise when the view quits.
    let result = if options.headless {
        Ok(())
    } else {
        let result = crate::tui::run(&inputs);
        let _ = inputs.send(Input::Shutdown);
        result
    };
    let expected = session_thread.join().unwrap_or(false);
    stop_all(&started);
    if let Some(reporter) = reporter {
        reporter.close();
    }
    if options.headless && !expected {
        return Err(crate::Error::AgentEnded.into());
    }
    result
}

fn listen(
    inputs: Sender<Input>,
    notices: &mut Vec<(NoticeLevel, String)>,
) -> (Option<crate::attach::Server>, Option<EndpointId>) {
    let listening = crate::attach::address().and_then(|(address, id)| {
        crate::attach::Server::listen(&address, inputs).map(|server| (server, id))
    });
    match listening {
        Ok((server, id)) => (Some(server), Some(id)),
        Err(error) => {
            notices.push((
                NoticeLevel::Warning,
                format!(
                    "{} cannot attach: {:#}",
                    spaceport_client::APP_NAME,
                    anyhow::Error::from(error)
                ),
            ));
            (None, None)
        }
    }
}

#[cfg(test)]
mod tests;
