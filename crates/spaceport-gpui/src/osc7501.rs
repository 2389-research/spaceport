// ABOUTME: Runs opt-in terminal status capture before the desktop starts.
// ABOUTME: Compares reported state with Herdr without claiming lifecycle authority.
mod error;
#[cfg(unix)]
mod pty;
#[cfg(unix)]
mod publisher;

pub use error::Error;
use spaceport_backend::program::{Evidence, Kind, State, Status, TOKEN};
use spaceport_terminal::program::Tracker;
use std::{
    ffi::OsString,
    io::{self, Read, Write},
    process::ExitCode,
};

pub(crate) const USAGE: &str = "spaceport osc7501 -- PROGRAM [ARG ...]   Run in a Herdr 1 pane on macOS or Linux.\nspaceport osc7501 --pane ID --json       Inspect one pane on that daemon.\nspaceport osc7501 --json                 Decode stdin to redacted JSON lines.";

pub(crate) enum Command {
    Help,
    Decode,
    Pane,
    Launch,
    Child,
}

pub(crate) fn parse(args: &[OsString]) -> Option<Command> {
    match args {
        [arg] if arg == "--help" || arg == "-h" => Some(Command::Help),
        [arg] if arg == "--json" => Some(Command::Decode),
        [flag, pane, json] if flag == "--pane" && json == "--json" && !pane.is_empty() => {
            Some(Command::Pane)
        }
        [flag, program, ..] if flag == "--" && !program.is_empty() => Some(Command::Launch),
        [flag, program, ..] if flag == "--pty-child" && !program.is_empty() => Some(Command::Child),
        _ => None,
    }
}

pub(crate) fn run(args: &[OsString]) -> ExitCode {
    let result = match parse(args) {
        Some(Command::Help) => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        Some(Command::Decode) => decode().map(|()| 0),
        #[cfg(unix)]
        Some(Command::Pane) => publisher::show(&args[1]).map(|()| 0),
        #[cfg(unix)]
        Some(Command::Launch) => pty::launch(&args[1], &args[2..]),
        #[cfg(unix)]
        Some(Command::Child) => pty::child(&args[1], &args[2..]),
        #[cfg(not(unix))]
        Some(Command::Pane | Command::Launch | Command::Child) => {
            eprintln!("The OSC 7501 launcher and pane lookup require macOS or Linux.");
            return ExitCode::from(2);
        }
        None => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            eprintln!("{}", crate::Error::from(error));
            ExitCode::FAILURE
        }
    }
}

// Herdr caps metadata values at 80 characters. The tuple fits even at u64::MAX.
type Token = (State, Option<Kind>, Option<u8>, u64, Option<State>);

pub(crate) fn evidence(tokens: &[(String, String)]) -> Option<Evidence> {
    let (_, value) = tokens.iter().find(|(key, _)| key == TOKEN)?;
    from_token(value)
}

fn from_token(value: &str) -> Option<Evidence> {
    if value.len() > 80 {
        return None;
    }
    let (state, kind, progress, observed_ms, previous): Token = serde_json::from_str(value).ok()?;
    if state == State::Unknown
        || previous == Some(State::Unknown)
        || observed_ms == 0
        || kind.is_some() && state != State::Blocked
        || progress.is_some_and(|n| n > 100 || !matches!(state, State::Working | State::Blocked))
    {
        return None;
    }
    Some(Evidence {
        state,
        kind,
        progress,
        observed_ms,
        previous,
    })
}

#[derive(Default)]
struct Capture {
    tracker: Tracker,
    latest: Option<Evidence>,
}

impl Capture {
    fn feed(&mut self, bytes: &[u8], mut emit: impl FnMut(Option<Evidence>)) -> usize {
        self.tracker.feed(bytes, |status| {
            self.latest = status.map(
                |Status {
                     state,
                     kind,
                     progress,
                 }| {
                    let old = self.latest;
                    let previous = match old {
                        Some(last) if last.state == state => last.previous,
                        _ => old.map(|last| last.state),
                    };
                    Evidence {
                        state,
                        kind,
                        progress,
                        previous,
                        observed_ms: spaceport_client::agent_idle::now_ms(),
                    }
                },
            );
            emit(self.latest);
        })
    }
}

fn decode() -> Result<(), Error> {
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    let mut bytes = [0; 8192];
    let mut capture = Capture::default();
    loop {
        let count = input.read(&mut bytes)?;
        if count == 0 {
            return Ok(());
        }
        let mut result = Ok(());
        capture.feed(&bytes[..count], |value| {
            if result.is_ok() {
                result = writeln!(output, "{}", serde_json::json!(value));
            }
        });
        result?;
        output.flush()?;
    }
}
