//! Informational and usage-error paths must not reach GPUI or require a desktop/daemon.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::disallowed_methods)]

#[cfg(target_os = "macos")]
#[path = "cli/clipboard.rs"]
mod clipboard;
#[cfg(unix)]
#[path = "cli/devices.rs"]
mod devices;
#[path = "cli/draining.rs"]
mod draining;
#[path = "cli/osc7501.rs"]
mod osc7501;
#[cfg(unix)]
#[path = "cli/presets.rs"]
mod presets;
#[path = "cli/refused.rs"]
mod refused;
#[cfg(target_os = "macos")]
#[path = "cli/rex.rs"]
mod rex;
#[path = "cli/settings.rs"]
mod settings;
#[cfg(unix)]
#[path = "cli/transport.rs"]
mod transport;

use std::{
    io::Read,
    process::{Child, Command, Output, Stdio},
    sync::{Once, mpsc},
    thread,
    time::{Duration, Instant},
};

/// How long one command may take once the executable has started before.
const COMMAND_LIMIT: Duration = Duration::from_secs(10);
/// The first launch of a fresh build waits for the system to check it and,
/// for an Intel build on an Apple silicon runner, for Rosetta to translate
/// it; that cost belongs to no test's command.
const FIRST_LAUNCH_LIMIT: Duration = Duration::from_secs(120);
/// How long the timeout path waits for each drained pipe, so a pipe a
/// descendant still holds fails one test rather than hanging the suite.
const DRAIN_LIMIT: Duration = Duration::from_secs(5);
static FIRST_LAUNCH: Once = Once::new();

fn cli(args: &[&str]) -> Output {
    cli_in(args, None)
}

fn isolated_cli() -> Command {
    warm_up();
    let mut command = Command::new(env!("CARGO_BIN_EXE_spaceport"));
    command.env_clear();
    // The all-feature CLI needs the pinned Sparkle framework before it can parse arguments.
    #[cfg(target_os = "macos")]
    if let Some(framework) = std::env::var_os("DYLD_FRAMEWORK_PATH") {
        command.env("DYLD_FRAMEWORK_PATH", framework);
    }
    command
}

/// Runs with `state` as the only state directory, and without the variables
/// a Herdr pane would set, so no running app or daemon is ever reached.
fn cli_in(args: &[&str], state: Option<&std::path::Path>) -> Output {
    warm_up();
    let mut command = Command::new(env!("CARGO_BIN_EXE_spaceport"));
    if let Some(state) = state {
        command
            .env("XDG_STATE_HOME", state)
            .env_remove("HERDR_SOCKET_PATH")
            .env_remove("HERDR_CLIENT_SOCKET_PATH")
            .env_remove("HERDR_WORKSPACE_ID")
            .env_remove("HERDR_PANE_ID")
            .env_remove("HC_TERMINAL_ID");
    }
    let child = command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("launch the Cargo-built GUI binary");
    wait(child, args, COMMAND_LIMIT)
}

/// Launches the executable once, so later deadlines time only commands.
fn warm_up() {
    FIRST_LAUNCH.call_once(|| {
        let child = Command::new(env!("CARGO_BIN_EXE_spaceport"))
            .arg("--help")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("launch the Cargo-built GUI binary");
        wait(child, &["--help"], FIRST_LAUNCH_LIMIT);
    });
}

/// Reads one pipe to its end on a thread of its own, so a child that fills a
/// pipe blocks in `write` for as long as it needs instead of never exiting.
/// Both pipes need one: draining only the first would leave the child stuck in
/// the other.
fn drain(mut pipe: impl Read + Send + 'static, name: &'static str) -> mpsc::Receiver<Vec<u8>> {
    let (finished, drained) = mpsc::channel();
    thread::spawn(move || {
        let mut bytes = Vec::new();
        // A failed read still closes the pipe and unblocks the child; the
        // command's own exit status reports the real problem.
        if let Err(error) = pipe.read_to_end(&mut bytes) {
            eprintln!("reading the child's {name} failed: {error}");
        }
        let _ = finished.send(bytes);
    });
    drained
}

/// Collects one drained pipe, failing the test rather than the whole suite if
/// a process that inherited the pipe keeps it open after the child exited.
fn collect(pipe: mpsc::Receiver<Vec<u8>>, name: &str, args: &[&str]) -> Vec<u8> {
    match pipe.recv_timeout(DRAIN_LIMIT) {
        Ok(bytes) => bytes,
        Err(_) => panic!("CLI {args:?} did not close its {name} within {DRAIN_LIMIT:?} of exiting"),
    }
}

/// Waits for `child` to exit while its output is collected, then reports it.
fn wait(mut child: Child, args: &[&str], limit: Duration) -> Output {
    let stdout = drain(
        child.stdout.take().expect("the child's stdout is piped"),
        "stdout",
    );
    let stderr = drain(
        child.stderr.take().expect("the child's stderr is piped"),
        "stderr",
    );
    let deadline = Instant::now() + limit;
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let status = child.wait().unwrap();
            // Bounded so that a descendant holding a pipe still leaves a report.
            let output = Output {
                status,
                stdout: stdout.recv_timeout(DRAIN_LIMIT).unwrap_or_default(),
                stderr: stderr.recv_timeout(DRAIN_LIMIT).unwrap_or_default(),
            };
            panic!("CLI {args:?} did not exit before timeout: {output:?}");
        }
        thread::sleep(Duration::from_millis(10));
    };
    // Reaping the child closed the write ends this test created, so both
    // readers reach the end of their pipe.
    Output {
        status,
        stdout: collect(stdout, "stdout", args),
        stderr: collect(stderr, "stderr", args),
    }
}

fn usage_error(args: &[&str], message: &str) {
    let output = cli(args);
    // An abort or native-window failure is not a successful parser rejection.
    assert_eq!(output.status.code(), Some(2), "{args:?}: {output:?}");
    assert!(output.stdout.is_empty(), "{args:?}: {output:?}");
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains(message), "{args:?}: {stderr}");
    assert!(stderr.contains("Usage: spaceport"), "{stderr}");
}

#[test]
fn help_succeeds_and_documents_connection_options() {
    for flag in ["--help", "-h"] {
        let output = cli(&[flag]);
        assert!(output.status.success(), "{output:?}");
        assert!(output.stderr.is_empty(), "{output:?}");
        let help = String::from_utf8(output.stdout).unwrap();
        // The control overview comes first, the app's launch options after it.
        assert!(
            help.starts_with("spaceport COMMAND ... [--json] [--window ID]"),
            "{help}"
        );
        let launch_at = help
            .find("spaceport [--socket CLIENT_SOCKET]")
            .unwrap_or_else(|| panic!("no launch options: {help}"));
        let launch = &help[launch_at..];
        // The exit statuses belong to the overview, before the launch options.
        assert!(help.find("Exit status:").unwrap() < launch_at, "{help}");
        assert!(!help.contains("sheprd COMMAND"), "{help}");
        for option in ["--socket CLIENT_SOCKET", "--build-info"] {
            assert!(launch.contains(option), "missing {option}: {help}");
        }
        assert!(!help.contains("--session"), "{help}");
        assert!(!help.contains("--dev"), "{help}");
        assert_eq!(
            help.contains("--integration-test"),
            cfg!(feature = "integration-test"),
            "{help}"
        );
    }
}

#[test]
fn build_info_is_pure_and_matches_compile_identity() {
    let output = cli(&["--build-info"]);
    assert!(output.status.success(), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!(
            "worktree={}\nbranch={}\npr={}\n",
            env!("HERDR_BUILD_WORKTREE"),
            env!("HERDR_BUILD_BRANCH"),
            env!("HERDR_BUILD_PR")
        )
    );
}

#[test]
fn missing_option_values_are_usage_errors() {
    usage_error(&["--socket"], "--socket requires a path");
    usage_error(&["--socket", "--help"], "--socket requires a path");
}

#[test]
fn duplicate_options_are_usage_errors() {
    usage_error(
        &["--socket", "a", "--socket", "b"],
        "--socket may only be specified once",
    );
}

#[test]
fn unknown_flags_and_positional_arguments_are_usage_errors() {
    for arg in ["--unknown", "--socket=/unused.sock", "unexpected", "--"] {
        usage_error(&[arg], &format!("Unknown option: {arg}"));
    }
}

#[test]
fn legacy_connection_flags_are_rejected_before_startup() {
    for flag in ["--session", "--dev"] {
        usage_error(&[flag], &format!("Unknown option: {flag}"));
        usage_error(
            &["--socket", "/unused.sock", flag],
            &format!("Unknown option: {flag}"),
        );
    }
}

#[cfg(not(feature = "integration-test"))]
#[test]
fn native_test_flag_is_rejected_in_normal_builds() {
    usage_error(
        &["--integration-test"],
        "Unknown option: --integration-test",
    );
    usage_error(
        &["--socket", "/unused.sock", "--integration-test"],
        "Unknown option: --integration-test",
    );
}

#[cfg(feature = "integration-test")]
#[test]
fn native_test_flag_requires_explicit_socket() {
    usage_error(
        &["--integration-test"],
        "--integration-test requires an explicit --socket",
    );
}

#[test]
fn skill_command_answers_without_a_window() {
    let output = cli(&["skill"]);
    assert!(output.status.success(), "{output:?}");
    let skill = String::from_utf8(output.stdout).unwrap();
    assert!(skill.starts_with("---\nname: spaceport\n"), "{skill}");
    // The skill names this very executable, which need not be on PATH. The
    // path may be shell-quoted, as Windows paths always are.
    let exe = std::path::Path::new(env!("CARGO_BIN_EXE_spaceport"));
    let name = exe.file_name().unwrap().to_str().unwrap();
    let command = skill
        .lines()
        .find(|line| line.contains("Check whether the app runs"))
        .unwrap_or_else(|| panic!("{skill}"));
    assert!(
        command.contains(&format!("{name} status")) || command.contains(&format!("{name}' status")),
        "{command}"
    );
    assert!(!command.starts_with("sheprd status"), "{command}");
}

#[test]
fn browser_commands_are_rejected_before_socket_lookup() {
    let state = tempfile::tempdir().unwrap();
    for command in ["open", "eval", "reload", "list", "skill", "--help"] {
        let output = cli_in(&["browser", command], Some(state.path()));
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("Unknown option: browser"),
            "{output:?}"
        );
        assert!(output.stdout.is_empty(), "{output:?}");
    }
}

#[test]
fn code_open_is_rejected_before_socket_lookup() {
    let state = tempfile::tempdir().unwrap();
    let file = state.path().join("main.rs");
    std::fs::write(&file, "fn main() {}\n").unwrap();
    let output = cli_in(
        &["code", "open", file.to_str().unwrap()],
        Some(state.path()),
    );
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("Unknown option: code"),
        "{output:?}"
    );
    assert!(output.stdout.is_empty(), "{output:?}");
}

#[test]
fn code_edit_is_rejected_before_socket_lookup() {
    let state = tempfile::tempdir().unwrap();
    let output = cli_in(&["code", "edit", "main.rs:42"], Some(state.path()));
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("Unknown option: code"),
        "{output:?}"
    );
    assert!(output.stdout.is_empty(), "{output:?}");
}

#[test]
fn control_commands_list_and_explain_themselves_without_the_app() {
    let output = cli(&["--help"]);
    let help = String::from_utf8(output.stdout).unwrap();
    for family in ["status", "window", "events", "diagnostics"] {
        assert!(help.contains(&format!("  {family} ")), "{family}: {help}");
    }
    let output = cli(&["config", "--help"]);
    assert!(output.status.success(), "{output:?}");
    let usage = String::from_utf8(output.stdout).unwrap();
    assert!(usage.contains("spaceport config"), "{usage}");
    assert!(usage.contains("Exit status:"), "{usage}");
    let output = cli(&["commands", "--json"]);
    assert!(output.status.success(), "{output:?}");
    let commands: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(
        commands
            .as_array()
            .unwrap()
            .iter()
            .any(|command| command["name"] == "toggle_sidebar"),
        "{commands}"
    );
    usage_error(&["window", "size", "huge"], "Invalid WIDTHxHEIGHT");
    usage_error(&["app"], "app requires focus|hide|quit");
    usage_error(&["tab", "focus", "x"], "Invalid ID");
}

#[test]
fn rex_watch_documents_itself_and_refuses_a_cursor_it_cannot_read() {
    let output = cli(&["rex", "--help"]);
    assert!(output.status.success(), "{output:?}");
    let usage = String::from_utf8(output.stdout).unwrap();
    assert!(usage.contains("spaceport rex watch"), "{usage}");
    // A cursor is INSTANCE:REVISION or a revision, and a wait is at least a
    // second: both are refused before any app is looked for.
    usage_error(&["rex", "watch", "--after", "x"], "Invalid --after");
    usage_error(&["rex", "watch", "--wait", "0"], "Invalid --wait");
}

#[test]
fn control_commands_report_a_missing_app_by_status_and_in_json() {
    let parent = if cfg!(unix) {
        std::path::PathBuf::from("/tmp")
    } else {
        std::env::temp_dir()
    };
    let state = tempfile::Builder::new()
        .prefix("hgc")
        .tempdir_in(parent)
        .unwrap();
    // The state directory names a socket, or on Windows a pipe, of its own.
    let (status, code, message) = (3, "not_running", "Spaceport is not running");
    let output = cli_in(&["status"], Some(state.path()));
    assert_eq!(output.status.code(), Some(status), "{output:?}");
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains(message), "{stderr}");
    for family in ["window", "rex"] {
        let output = cli_in(&[family, "list", "--json"], Some(state.path()));
        assert_eq!(output.status.code(), Some(status), "{output:?}");
        let error: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(error["error"]["code"], code, "{error}");
        assert!(output.stderr.is_empty(), "{output:?}");
    }
}

#[test]
fn usage_errors_of_a_json_command_are_json() {
    let output = cli(&["tab", "focus", "x", "--json"]);
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    let error: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(error["error"]["code"], "usage", "{error}");
    assert!(
        error["error"]["message"]
            .as_str()
            .unwrap()
            .contains("Invalid ID"),
        "{error}"
    );
}
