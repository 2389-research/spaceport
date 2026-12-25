// ABOUTME: Checks how `spaceport observe` reads its arguments and refuses them.
// ABOUTME: Uses the protocol's own bounds, so the command line and the app agree.
use super::*;
use crate::cli::CliError;
use crate::cli::control::{ControlCommand, Invocation, ObserveOp, Target};
use spaceport_client::protocol::AgentStatus;
use spaceport_control_protocol::protocol::observe::{DEFAULT_PAGE, MAX_PAGE};

fn parse(args: &[&str]) -> Result<Invocation, CliError> {
    LaunchOptions::parse(args.iter().copied()).map(|options| match options.mode {
        LaunchMode::Control(invocation) => invocation,
        mode => panic!("{args:?} parsed as {mode:?}"),
    })
}

fn command(args: &[&str]) -> ControlCommand {
    parse(args).unwrap().command
}

/// The sessions page `args` asks for.
fn page(args: &[&str]) -> ObserveOp {
    match command(args) {
        ControlCommand::Observe(op) => op,
        command => panic!("{args:?} parsed as {command:?}"),
    }
}

#[test]
fn a_page_defaults_to_the_first_rows_the_protocol_bounds() {
    assert_eq!(
        page(&["observe", "sessions"]),
        ObserveOp::Sessions {
            offset: 0,
            limit: DEFAULT_PAGE,
            status: None,
        }
    );
    assert_eq!(
        page(&[
            "observe", "sessions", "--status", "blocked", "--limit", "5", "--offset", "2",
            "--json",
        ]),
        ObserveOp::Sessions {
            offset: 2,
            limit: 5,
            status: Some(AgentStatus::Blocked),
        }
    );
}

#[test]
fn every_status_the_wire_spells_is_one_the_command_line_takes() {
    for status in [
        AgentStatus::Idle,
        AgentStatus::Working,
        AgentStatus::Blocked,
        AgentStatus::Done,
        AgentStatus::Unknown,
    ] {
        assert_eq!(
            page(&["observe", "sessions", "--status", status.as_str()]),
            ObserveOp::Sessions {
                offset: 0,
                limit: DEFAULT_PAGE,
                status: Some(status),
            }
        );
    }
}

#[test]
fn a_page_outside_the_bounds_or_a_status_this_app_has_not_is_refused() {
    for words in [
        &["observe"][..],
        &["observe", "sessions", "--status", "thinking"],
        &["observe", "sessions", "--status"],
        &["observe", "sessions", "--limit", "0"],
        &["observe", "sessions", "--limit", "65"],
        &["observe", "sessions", "--offset", "-1"],
        &["observe", "sessions", "--offset", "1000001"],
        &["observe", "sessions", "extra"],
        &["observe", "read", "00ff"],
    ] {
        assert!(parse(words).is_err(), "{words:?}");
    }
    assert_eq!(
        parse(&["observe", "sessions", "--limit", "0"]).unwrap_err(),
        CliError::InvalidValue("--limit")
    );
    assert_eq!(
        parse(&["observe", "sessions", "--status", "thinking"]).unwrap_err(),
        CliError::InvalidValue("--status idle|working|blocked|done|unknown")
    );
    // A page one row past what the app sends back, and the widest one it does.
    assert!(parse(&["observe", "sessions", "--limit", "64"]).is_ok());
    assert_eq!(MAX_PAGE, 64);
}

#[test]
fn show_names_one_target_and_refuses_text_that_could_name_none() {
    assert_eq!(
        command(&["observe", "show", "00ff1a2b"]),
        ControlCommand::Observe(ObserveOp::Show {
            target: Target::checked("00ff1a2b").unwrap(),
        })
    );
    for words in [
        &["observe", "show"][..],
        &["observe", "show", ""],
        &["observe", "show", "00ff1a2b ", "extra"],
        &["observe", "show", "not-a-target"],
        &["observe", "show", "00FF"],
    ] {
        assert!(parse(words).is_err(), "{words:?}");
    }
    assert_eq!(
        parse(&["observe", "show", "not-a-target"]).unwrap_err(),
        CliError::InvalidValue("TARGET"),
        "text no app issues is refused here, before every window is walked for it"
    );
}

#[test]
fn the_family_is_listed_and_has_its_own_help() {
    assert_eq!(
        parse(&["observe", "--help"]).unwrap().command,
        ControlCommand::Help("observe")
    );
    assert!(
        control::is_family(&"observe".into()),
        "`observe` is a family `spaceport --help` lists"
    );
}

#[test]
fn agent_diagnostics_accept_a_filtered_page() {
    let op = page(&[
        "observe", "agents", "--status", "done", "--offset", "2", "--limit", "1", "--json",
    ]);
    assert_eq!(
        serde_json::to_value(op).unwrap(),
        serde_json::json!({
            "op":"agents","status":"done","offset":2,"limit":1
        })
    );
    assert!(parse(&["observe", "agents", "--limit", "0"]).is_err());
}
