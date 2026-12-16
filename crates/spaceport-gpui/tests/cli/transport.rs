// ABOUTME: Runs the compiled CLI against isolated scripted Unix socket peers.
// ABOUTME: Checks real disconnection, timeout and protocol mismatch exit codes without retrying actions.
use super::*;
use spaceport_control_protocol::protocol::{
    ErrorCode, PROTOCOL_VERSION, Response,
    app::{CoreCatalog, Status},
};
use std::{
    io::{BufRead, BufReader, Write},
    os::unix::net::{UnixListener, UnixStream},
    sync::mpsc,
};

enum Answer {
    Eof,
    Bytes(Vec<u8>),
    Silent,
}

/// The peer reads its request on a blocking stream with a failure-only
/// deadline, so a CLI that connects and says nothing fails the test.
fn prepare_peer(stream: &UnixStream) {
    stream.set_nonblocking(false).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
}

/// Runs `args` against a peer that reads the request and answers as
/// scripted, then checks that the command never connects again. `env` adds
/// the variables a Herdr pane would set for the scenario under test.
fn scripted(
    args: &[&str],
    method: &'static str,
    answer: Answer,
    env: &[(&str, &str)],
) -> (Output, tempfile::TempDir) {
    warm_up();
    let state = tempfile::Builder::new()
        .prefix("spcli")
        .tempdir_in("/tmp")
        .unwrap();
    let app_state = state.path().join("spaceport");
    std::fs::create_dir(&app_state).unwrap();
    let listener = UnixListener::bind(app_state.join("control.sock")).unwrap();
    let (finished, done) = mpsc::channel();
    let peer = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        prepare_peer(&stream);
        let mut request = String::new();
        BufReader::new(&stream).read_line(&mut request).unwrap();
        let request: serde_json::Value = serde_json::from_str(&request).unwrap();
        assert_eq!(request["method"], method);
        let silent = matches!(&answer, Answer::Silent);
        match answer {
            Answer::Eof => {}
            Answer::Bytes(bytes) => stream.write_all(&bytes).unwrap(),
            Answer::Silent => {
                done.recv_timeout(Duration::from_secs(20)).unwrap();
            }
        }
        drop(stream);
        if !silent {
            done.recv_timeout(Duration::from_secs(20)).unwrap();
        }
        // Keep listening through command exit to detect automatic retries.
        listener.set_nonblocking(true).unwrap();
        assert!(
            matches!(listener.accept(), Err(error) if error.kind() == std::io::ErrorKind::WouldBlock)
        );
    });
    // The home and config roots are the fixture's, so no command reads or
    // writes the machine's own settings.
    let home = state.path().join("home");
    let config = state.path().join("config");
    std::fs::create_dir(&home).unwrap();
    let child = Command::new(env!("CARGO_BIN_EXE_spaceport"))
        .args(args)
        .env("HOME", &home)
        .env("XDG_CONFIG_HOME", &config)
        .env("XDG_STATE_HOME", state.path())
        .env_remove("HERDR_SOCKET_PATH")
        .env_remove("HERDR_CLIENT_SOCKET_PATH")
        .env_remove("HERDR_WORKSPACE_ID")
        .env_remove("HERDR_PANE_ID")
        .env_remove("HC_TERMINAL_ID")
        .envs(env.iter().copied())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let output = wait(child, args, Duration::from_secs(20));
    let _ = finished.send(());
    peer.join().unwrap();
    (output, state)
}

/// Runs one command that the peer refuses, and checks the exit status and
/// the error code it reports.
fn refused(args: &[&str], method: &'static str, answer: Answer, status: i32, code: &str) {
    let (output, _fixture) = scripted(args, method, answer, &[]);
    assert_eq!(output.status.code(), Some(status), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["error"]["code"], code, "{json}");
}

fn error(answer: Answer, status: i32, code: &str) {
    refused(&["status", "--json"], "status", answer, status, code);
}

fn line(response: &Response) -> Vec<u8> {
    let mut bytes = serde_json::to_vec(response).unwrap();
    bytes.push(b'\n');
    bytes
}

#[test]
fn eof_reports_that_the_app_is_gone() {
    error(Answer::Eof, 3, "not_running");
}

#[test]
fn an_answer_that_is_not_json_reports_an_unsupported_protocol() {
    error(Answer::Bytes(b"not json\n".to_vec()), 8, "unsupported");
}

#[test]
fn an_unknown_response_reports_an_unsupported_protocol() {
    error(
        Answer::Bytes(b"{\"status\":\"future_response\"}\n".to_vec()),
        8,
        "unsupported",
    );
}

#[test]
fn a_wrong_response_kind_reports_an_unsupported_protocol() {
    error(
        Answer::Bytes(line(&Response::done("unexpected"))),
        8,
        "unsupported",
    );
}

#[test]
fn a_status_version_mismatch_reports_an_unsupported_protocol() {
    let status = Response::Status(Status {
        version: "fixture".into(),
        protocol: PROTOCOL_VERSION + 1,
        pid: 1,
        windows: Vec::new(),
        core_catalog: CoreCatalog::default(),
    });
    error(Answer::Bytes(line(&status)), 8, "unsupported");
}

#[test]
fn a_silent_peer_reports_a_timeout() {
    error(Answer::Silent, 7, "timeout");
}

#[test]
fn server_error_codes_survive_the_executable_json_boundary() {
    for (code, expected, status) in [
        (ErrorCode::WorkspaceNotFound, "workspace_not_found", 5),
        (ErrorCode::NoWindow, "no_window", 5),
        (ErrorCode::InvalidRequest, "invalid_request", 1),
        (ErrorCode::Failed, "failed", 1),
    ] {
        let refusal = Response::error(code, "fixture refusal");
        error(Answer::Bytes(line(&refusal)), status, expected);
    }
}

/// The theme a command saved into the fixture's own settings file.
fn saved_theme(state: &tempfile::TempDir) -> Option<String> {
    let path = state.path().join("config/spaceport/config.local.toml");
    let text = std::fs::read_to_string(path).ok()?;
    text.lines()
        .find_map(|line| line.strip_prefix("theme = "))
        .map(|value| value.trim().to_owned())
}

/// A theme saved while no window shows the caller's workspace needs no app:
/// the file it wrote is what the app shows on its next start.
#[test]
fn theme_set_saves_to_the_file_when_no_window_shows_the_callers_workspace() {
    let (output, state) = scripted(
        &["theme", "set", "Nord", "--json"],
        "settings",
        Answer::Bytes(line(&Response::error(
            ErrorCode::WorkspaceNotFound,
            "No Spaceport window shows workspace w_1",
        ))),
        &[("HERDR_WORKSPACE_ID", "w_1")],
    );
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        json["message"], "Theme set to Nord; Spaceport shows it when it starts",
        "{json}"
    );
    assert_eq!(saved_theme(&state), Some("\"Nord\"".to_owned()));
}

/// A window the caller named is theirs to hear about: naming one that is
/// gone never saves the file as though no app were running.
#[test]
fn theme_set_refuses_a_window_the_caller_named() {
    let (output, state) = scripted(
        &["theme", "set", "Nord", "--json", "--window", "9"],
        "settings",
        Answer::Bytes(line(&Response::error(
            ErrorCode::NotFound,
            "Spaceport has no window 9",
        ))),
        &[],
    );
    assert_eq!(output.status.code(), Some(5), "{output:?}");
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["error"]["code"], "not_found", "{json}");
    assert_eq!(saved_theme(&state), None);
}

/// Any other refusal is the app's answer, not a missing window, so nothing
/// is saved for it either.
#[test]
fn theme_set_keeps_a_refusal_it_does_not_explain_as_no_window() {
    let (output, state) = scripted(
        &["theme", "set", "Nord", "--json"],
        "settings",
        Answer::Bytes(line(&Response::error(ErrorCode::Failed, "fixture refusal"))),
        &[("HERDR_WORKSPACE_ID", "w_1")],
    );
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["error"]["code"], "failed", "{json}");
    assert_eq!(saved_theme(&state), None);
}
