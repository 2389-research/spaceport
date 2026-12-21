//! The caller's side: build a request from the command line, send it to
//! the running app (or read the app's files), and print the answer as text
//! or, with `--json`, as one JSON document.
mod app;
mod briefing;
mod chat;
mod events;
pub(crate) mod help;
mod hosts;
mod local;
mod observe;
mod rex;
mod settings;
mod share;
mod tabs;
mod work;
mod workspace;

use super::{
    ErrorCode,
    protocol::{Call, Caller, Request, Response},
};
use super::{socket, socket_path};
use crate::cli::control::{ControlCommand, Invocation};
#[cfg(any(target_os = "macos", target_os = "linux"))]
use crate::rex::hosts as rex_hosts;
use serde::Serialize;
use std::{io::IsTerminal as _, process::ExitCode};

/// Exit statuses, the same for every command. 0 is done.
pub(crate) mod exit {
    /// Refused or failed.
    pub const REFUSED: u8 = 1;
    /// Invalid arguments, or an address or file that cannot be shown.
    pub const USAGE: u8 = 2;
    /// No Sheprd is listening, so a caller can fall back to printing.
    pub const NOT_RUNNING: u8 = 3;
    /// Nothing yet: no notes, no event, or the condition waited for.
    pub const NOTHING: u8 = 4;
    /// The window, workspace, tab, host, or file named is not there.
    pub const NOT_FOUND: u8 = 5;
    /// A dialog holds the window, or the app is busy with other requests.
    pub const BUSY: u8 = 6;
    /// The app did not answer in time.
    pub const TIMEOUT: u8 = 7;
    /// This platform or this version of the app cannot do it.
    pub const UNSUPPORTED: u8 = 8;
}

/// What a command printed, and how it exits.
pub(crate) struct Output {
    text: String,
    json: serde_json::Value,
    status: u8,
    /// Text for standard error besides, which `--json` carries in `json` instead.
    stderr: String,
}

impl Output {
    /// A message for a person; JSON carries it as `{"message": ...}`.
    pub(crate) fn message(text: impl Into<String>) -> Self {
        let text = text.into();
        Self {
            json: serde_json::json!({ "message": text }),
            text,
            status: 0,
            stderr: String::new(),
        }
    }

    /// `text` for a person, `data` for a program.
    pub(crate) fn data(text: impl Into<String>, data: &impl Serialize) -> crate::Result<Self> {
        Ok(Self {
            text: text.into(),
            json: serde_json::to_value(data)?,
            status: 0,
            stderr: String::new(),
        })
    }

    /// Done, but with nothing to report: exits [`exit::NOTHING`].
    pub(crate) fn nothing(mut self) -> Self {
        self.status = exit::NOTHING;
        self
    }

    /// Done, but the answer is a failure the command reports: exits
    /// [`exit::REFUSED`], as a replay that did not converge does.
    pub(crate) fn refused(mut self) -> Self {
        self.status = exit::REFUSED;
        self
    }
}

/// Who asks and where: the pane, workspace, and daemon Herdr set in the
/// caller's environment, and the window `--window` names.
pub(crate) struct Context {
    pub json: bool,
    pub window: Option<u64>,
    /// Carries a request to the running app and brings its answer back.
    transport: fn(&Request) -> crate::Result<Response>,
}

impl Context {
    pub(crate) fn new(json: bool, window: Option<u64>) -> Self {
        Self {
            json,
            window,
            transport: send,
        }
    }

    pub(crate) fn caller(&self) -> crate::Result<Caller> {
        Ok(Caller {
            window: self.window,
            ..caller(None)?
        })
    }

    /// Sends `op` of a family and returns the app's answer, an error answer
    /// already turned into an error.
    pub(crate) fn call<T>(
        &self,
        family: impl FnOnce(Call<T>) -> Request,
        op: T,
    ) -> crate::Result<Response> {
        let request = family(Call {
            caller: self.caller()?,
            op,
        });
        match (self.transport)(&request)? {
            Response::Error { code, message } => {
                Err(crate::control::Error::Rejected { code, message }.into())
            }
            response => Ok(response),
        }
    }

    /// For operations whose answer is only `Done`.
    pub(crate) fn act<T>(
        &self,
        family: impl FnOnce(Call<T>) -> Request,
        op: T,
    ) -> crate::Result<Output> {
        match self.call(family, op)? {
            Response::Done { message } => Ok(Output::message(message)),
            response => Err(unexpected(response)),
        }
    }
}

/// The daemon a pane's agent belongs to, from the variables Herdr sets in it.
fn caller_daemon() -> crate::Result<Option<String>> {
    if std::env::var_os("HERDR_SOCKET_PATH").is_none() {
        return Ok(None);
    }
    let path = spaceport_client::ConnectTarget::Local.socket_path()?;
    Ok(path.to_str().map(str::to_owned))
}

pub(super) fn env_id(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|id| !id.is_empty())
}

/// The pane a command runs in: `HERDR_PANE_ID` in a Herdr pane, else the
/// `HC_TERMINAL_ID` of the core terminal it runs in, which is a terminal
/// address (`t7`, or `box/t7` on a machine the core added).
fn caller_pane(var: impl Fn(&str) -> Option<String>) -> Option<String> {
    var("HERDR_PANE_ID").or_else(|| var("HC_TERMINAL_ID"))
}

fn caller(workspace: Option<String>) -> crate::Result<Caller> {
    Ok(Caller {
        pane_id: caller_pane(env_id),
        workspace_id: workspace.or_else(|| env_id("HERDR_WORKSPACE_ID")),
        daemon_socket: caller_daemon()?,
        window: None,
    })
}

fn send(request: &Request) -> crate::Result<Response> {
    Ok(socket::call(&socket_path()?, request)?)
}

/// Hands a `spaceport://` link to the running app; what it did, for a
/// person. [`crate::control::Error::Unavailable`] means no app is running.
pub(crate) fn send_link(link: &crate::link::Link) -> crate::Result<String> {
    hand_off(&Request::Link(Call {
        caller: Caller::default(),
        op: super::protocol::LinkOp { url: link.to_url() },
    }))
}

/// Brings the running app's window forward, for a plain launch while it
/// runs; what it did, for a person. [`crate::control::Error::Unavailable`]
/// means no app is running.
pub(crate) fn send_focus() -> crate::Result<String> {
    hand_off(&focus_request())
}

/// `app focus` for no workspace in particular: the frontmost window.
fn focus_request() -> Request {
    Request::App(Call {
        caller: Caller::default(),
        op: super::protocol::app::AppOp::Focus,
    })
}

/// Sends what a launch hands to the running app instead of starting it.
fn hand_off(request: &Request) -> crate::Result<String> {
    // The shell lets the process it started for a click take the
    // foreground; this passes that on to the app, so its window comes
    // forward instead of flashing in the taskbar.
    #[cfg(windows)]
    allow_foreground();
    match send(request)? {
        Response::Done { message } => Ok(message),
        response => Err(rejected(response)),
    }
}

// One documented call with no pointers; windows-sys and `windows` have no
// safe wrapper for it.
#[cfg(windows)]
#[allow(unsafe_code)]
fn allow_foreground() {
    use windows::Win32::UI::WindowsAndMessaging::{ASFW_ANY, AllowSetForegroundWindow};
    // SAFETY: takes a process ID and returns whether it applied. It does
    // nothing for a process without the foreground right to pass on.
    if let Err(error) = unsafe { AllowSetForegroundWindow(ASFW_ANY) } {
        tracing::debug!(%error, "foreground not passed to the app");
    }
}

fn rejected(response: Response) -> crate::Error {
    match response {
        Response::Error { code, message } => {
            crate::control::Error::Rejected { code, message }.into()
        }
        response => unexpected(response),
    }
}

/// An answer of another kind than asked for: an app of another version.
pub(crate) fn unexpected(response: Response) -> crate::Error {
    tracing::debug!(?response, "Unexpected control response");
    crate::control::Error::Rejected {
        code: ErrorCode::Unsupported,
        message:
            "Spaceport answered with an incompatible response; update the older app or command line"
                .into(),
    }
    .into()
}

/// The exit status an error maps to.
pub(crate) fn status(error: &crate::Error) -> u8 {
    match error {
        crate::Error::Control(
            crate::control::Error::Unavailable { .. } | crate::control::Error::NoResponse,
        ) => exit::NOT_RUNNING,
        crate::Error::Control(crate::control::Error::Io(source)) => match source.kind() {
            std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock => exit::TIMEOUT,
            std::io::ErrorKind::BrokenPipe
            | std::io::ErrorKind::ConnectionReset
            | std::io::ErrorKind::ConnectionAborted
            | std::io::ErrorKind::UnexpectedEof => exit::NOT_RUNNING,
            _ => exit::REFUSED,
        },
        // A cut-off answer means the app went away; one that does not decode
        // at all comes from an app of another version. Neither proves the app
        // refused the change, so neither may report a refusal.
        crate::Error::Control(crate::control::Error::Json(source)) if source.is_eof() => {
            exit::NOT_RUNNING
        }
        crate::Error::Control(crate::control::Error::Json(source))
            if source.is_syntax() || source.is_data() || source.is_io() =>
        {
            exit::UNSUPPORTED
        }
        crate::Error::Control(crate::control::Error::Rejected { code, .. }) => match code {
            ErrorCode::InvalidUrl => exit::USAGE,
            ErrorCode::NotFound | ErrorCode::WorkspaceNotFound | ErrorCode::NoWindow => {
                exit::NOT_FOUND
            }
            ErrorCode::Busy | ErrorCode::WindowBusy | ErrorCode::TabLimit => exit::BUSY,
            ErrorCode::Timeout => exit::TIMEOUT,
            ErrorCode::Unsupported => exit::UNSUPPORTED,
            ErrorCode::InvalidRequest | ErrorCode::Ambiguous | ErrorCode::Failed => exit::REFUSED,
        },
        // A saved device the caller named is either there or not, and a name
        // that stands for one label and another device's address names two:
        // neither is the change itself being refused.
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        crate::Error::RexHosts(rex_hosts::Error::Missing | rex_hosts::Error::Ambiguous) => {
            exit::NOT_FOUND
        }
        // A name or record the catalog's own rules refuse before it writes.
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        crate::Error::RexHosts(rex_hosts::Error::Invalid | rex_hosts::Error::Label(_)) => {
            exit::USAGE
        }
        // A capture that carries a secret is one this command line refuses;
        // one it cannot read or cannot fault is a file or argument it cannot use.
        crate::Error::Replay(spaceport_rex_client::replay::Error::Private(_)) => exit::REFUSED,
        crate::Error::Replay(_) | crate::Error::FixtureRead { .. } => exit::USAGE,
        _ => exit::REFUSED,
    }
}

/// The error's code as JSON names it: the app's own code for a refusal,
/// otherwise the name of its exit status.
fn code(error: &crate::Error) -> serde_json::Value {
    if let crate::Error::Control(crate::control::Error::Rejected { code, .. }) = error {
        return serde_json::json!(code);
    }
    serde_json::json!(match status(error) {
        exit::USAGE => "usage",
        exit::NOT_RUNNING => "not_running",
        exit::NOT_FOUND => "not_found",
        exit::BUSY => "busy",
        exit::TIMEOUT => "timeout",
        exit::UNSUPPORTED => "unsupported",
        _ => "refused",
    })
}

/// Text for the caller's terminal: lines and tabs stay, every other control
/// or direction override goes, as app and terminal text is untrusted.
pub(crate) fn printable(text: &str, limit: usize) -> String {
    text.chars()
        .take(limit)
        .filter(|c| matches!(c, '\n' | '\t') || !crate::notifications::unsafe_char(*c))
        .collect()
}

/// A terminal gets text without controls, which could drive the terminal;
/// a pipe gets the source text. App answers are bounded by the socket limit.
fn for_terminal(text: &str, terminal: bool) -> std::borrow::Cow<'_, str> {
    if terminal {
        printable(text, usize::MAX).into()
    } else {
        text.into()
    }
}

/// JSON already escapes ASCII C0 controls. Escape C1 controls and direction
/// overrides too, so a terminal cannot interpret them and a reader loses no data.
fn json_line(value: &serde_json::Value) -> String {
    use std::fmt::Write as _;
    let line = value.to_string();
    if !line.contains(crate::notifications::unsafe_char) {
        return line;
    }
    let mut escaped = String::with_capacity(line.len());
    for ch in line.chars() {
        if crate::notifications::unsafe_char(ch) {
            let _ = write!(escaped, "\\u{:04x}", u32::from(ch));
        } else {
            escaped.push(ch);
        }
    }
    escaped
}

/// Prints the result and gives the exit status. Text that came from the
/// app or the terminal is made safe before it reaches the caller's terminal.
fn finish(result: crate::Result<Output>, json: bool) -> ExitCode {
    match result {
        Ok(output) if json => {
            println!("{}", json_line(&output.json));
            ExitCode::from(output.status)
        }
        Ok(output) => {
            let status = print(&output);
            if !output.stderr.is_empty() {
                eprint!(
                    "{}",
                    for_terminal(&output.stderr, std::io::stderr().is_terminal())
                );
            }
            ExitCode::from(status)
        }
        Err(error) => {
            let message = crate::notifications::safe_text(&error.to_string(), 4096);
            if json {
                println!(
                    "{}",
                    serde_json::json!({ "error": { "code": code(&error), "message": message } })
                );
            } else {
                eprintln!("{message}");
            }
            ExitCode::from(status(&error))
        }
    }
}

/// Prints successful output as text; the exit status.
fn print(output: &Output) -> u8 {
    if !output.text.is_empty() {
        if output.status == exit::NOTHING {
            eprintln!(
                "{}",
                for_terminal(&output.text, std::io::stderr().is_terminal())
            );
        } else {
            println!(
                "{}",
                for_terminal(&output.text, std::io::stdout().is_terminal())
            );
        }
    }
    output.status
}

/// Runs a control command without starting GPUI.
pub(crate) fn run(invocation: Invocation) -> ExitCode {
    let context = Context::new(invocation.json, invocation.window);
    let result = match invocation.command {
        ControlCommand::Help(family) => {
            println!("{}", help::usage(Some(family)));
            return ExitCode::SUCCESS;
        }
        ControlCommand::Skill => {
            print!(
                "{}",
                crate::agent_skill::text(crate::agent_skill::executable().as_deref())
            );
            return ExitCode::SUCCESS;
        }
        ControlCommand::Status => app::status(&context),
        ControlCommand::App(command) => app::app(command, &context),
        ControlCommand::Window(command) => app::window(command, &context),
        ControlCommand::Ui(command) => app::ui(command, &context),
        ControlCommand::Run { name } => app::run_command(&name, &context),
        ControlCommand::Commands => local::commands(),
        ControlCommand::Tab(command) => tabs::tab(command, &context),
        ControlCommand::Devices => tabs::devices(&context),
        ControlCommand::Chat(command) => chat::chat(command, &context),
        ControlCommand::Briefing(op) => briefing::briefing(op, &context),
        ControlCommand::Observe(op) => observe::observe(op, &context),
        ControlCommand::Share(command) => share::share(command),
        ControlCommand::Notes(command) => work::notes(command, &context),
        ControlCommand::Worktree(command) => work::worktree(command, &context),
        ControlCommand::Host(command) => hosts::host(command, &context),
        ControlCommand::Workspace(command) => workspace::workspace(command, &context),
        ControlCommand::Rex(op) => rex::run(&context, op),
        ControlCommand::RexAgents {
            query,
            state,
            target,
        } => rex::agents(
            &context,
            crate::rex::fleet::Filter {
                query,
                state,
                target,
            },
        ),
        ControlCommand::RexWatch { after, wait, jsonl } => {
            rex::watch::run(after, wait, jsonl || context.json, &context)
        }
        ControlCommand::RexPreset(command) => rex::run_preset(command, &context),
        ControlCommand::RexDevices(command) => rex::run_devices(command, &context),
        ControlCommand::RexReplay(command) => local::rex_replay(command),
        ControlCommand::Ports(command) => hosts::ports(command, &context),
        ControlCommand::Processes { pane } => local::processes(pane.as_deref()),
        ControlCommand::Config(command) => settings::config(command, &context),
        ControlCommand::Theme(command) => settings::theme(command, &context),
        ControlCommand::Language(command) => settings::language(command, &context),
        ControlCommand::Font(command) => settings::font(command, &context),
        ControlCommand::Keybinds(command) => settings::keybinds(command, &context),
        ControlCommand::Caffeine(command) => settings::caffeine(command, &context),
        ControlCommand::Sound(command) => settings::sound(command, &context),
        ControlCommand::Bell => settings::bell(&context),
        ControlCommand::Events {
            after,
            follow,
            wait,
            kinds,
        } => events::events(after, follow, wait, kinds, &context),
        ControlCommand::Wait { what, timeout } => events::wait(what, timeout, &context),
        ControlCommand::Logs { path, lines } => local::logs(path, lines),
        ControlCommand::Diagnostics { output } => local::diagnostics(&output),
        ControlCommand::Integrations(command) => settings::integrations(command, &context),
    };
    finish(result, context.json)
}

#[cfg(test)]
mod tests;
