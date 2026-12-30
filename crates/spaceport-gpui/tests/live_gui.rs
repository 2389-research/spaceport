// ABOUTME: Runs isolated native GUI fixtures and explicitly selected daemon checks.
// ABOUTME: Separates lock-safe routing checks from desktop focus and live-daemon qualification.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::disallowed_methods)]
#[path = "../../test-support/sandbox.rs"]
mod sandbox;

// The Linux fixtures own their display server; every other host compiles this
// module for its unit tests only.
#[cfg(unix)]
#[path = "live_gui/display_server.rs"]
mod display_server;

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[path = "../../test-support/executable.rs"]
mod executable;

#[cfg(target_os = "macos")]
#[path = "support/clipboard_guard.rs"]
mod clipboard_guard;

use sandbox::{Sandbox, daemon_binary, stop_children};
use std::{
    ffi::OsString,
    fs,
    path::Path,
    process::{Child, Command, ExitStatus},
    thread,
    time::{Duration, Instant},
};

struct Isolated {
    sandbox: Sandbox,
    daemon: Option<Child>,
    gui: Option<Child>,
}

#[cfg(target_os = "macos")]
#[path = "live_gui/briefing_return.rs"]
mod briefing_return;

#[cfg(target_os = "macos")]
#[path = "live_gui/briefing_surface.rs"]
mod briefing_surface;

#[cfg(target_os = "macos")]
#[path = "live_gui/footer_menu.rs"]
mod footer_menu;

#[path = "live_gui/chat_start.rs"]
mod chat_start;
#[path = "live_gui/diagnostics.rs"]
mod diagnostics;

#[cfg(target_os = "macos")]
#[path = "live_gui/idle_history.rs"]
mod idle_history;

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[path = "live_gui/shutdown.rs"]
mod shutdown;

#[path = "live_gui/preview_branding.rs"]
mod preview_branding;

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[path = "live_gui/saved_state.rs"]
mod saved_state;

#[cfg(target_os = "macos")]
#[path = "live_gui/rex_device.rs"]
mod rex_device;

#[cfg(target_os = "macos")]
#[path = "live_gui/rex_workspaces.rs"]
mod rex_workspaces;

#[cfg(target_os = "macos")]
#[path = "live_gui/roster.rs"]
mod roster;

#[cfg(target_os = "macos")]
#[path = "live_gui/roster_detail.rs"]
mod roster_detail;

#[cfg(target_os = "macos")]
#[path = "live_gui/sidebar_routing.rs"]
mod sidebar_routing;

const LOG_LINES: usize = 40;
const LOG_LINE_CHARS: usize = 600;

fn assert_gui_success(status: ExitStatus, log: &str) {
    assert!(
        status.success(),
        "GUI failed: {status}\n{}",
        fixture_log_tail(log)
    );
}

fn fixture_log_tail(log: &str) -> String {
    let lines = log.lines().rev().take(LOG_LINES).collect::<Vec<_>>();
    lines
        .into_iter()
        .rev()
        .map(|line| line.chars().take(LOG_LINE_CHARS).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

fn gui_command(sandbox: &Sandbox, mut env: impl FnMut(&str) -> Option<OsString>) -> Command {
    // App view settings no longer share Herdr's config. Both fixtures must
    // choose immediate creation explicitly instead of inheriting name prompts.
    let app_config = sandbox.dir.join("config/spaceport");
    fs::create_dir_all(&app_config).unwrap();
    fs::write(
        app_config.join("view.toml"),
        "[ui]\nprompt_new_tab_name = false\nprompt_new_workspace_name = false\n",
    )
    .unwrap();
    // An explicit SPACEPORT_TEST_GUI drives the fixture through another
    // binary — the installed package's /usr/bin/spaceport qualifies the
    // shipped bytes, where the default exercises the freshly built one.
    let app = std::env::var_os("SPACEPORT_TEST_GUI")
        .filter(|path| !path.is_empty())
        .unwrap_or_else(|| env!("CARGO_BIN_EXE_spaceport").into());
    let mut command = sandbox.command(app, "gui.log");
    // Only the GUI needs desktop transport; keep HOME, XDG and daemon paths private.
    for name in ["DISPLAY", "WAYLAND_DISPLAY", "XAUTHORITY"] {
        if let Some(mut value) = env(name) {
            if name == "WAYLAND_DISPLAY"
                && !value.is_empty()
                && Path::new(&value).is_relative()
                && let Some(runtime) =
                    env("XDG_RUNTIME_DIR").filter(|dir| Path::new(dir).is_absolute())
            {
                // Relative Wayland sockets belong to the parent desktop, not our runtime dir.
                value = Path::new(&runtime).join(value).into_os_string();
            }
            command.env(name, value);
        }
    }
    command
}

/// The opt-in directory a run saves native baseline frames into.
const BASELINE_CAPTURE: &str = "HERDR_TEST_BASELINE_CAPTURE";

/// The absolute directory a run asked for its baselines in, created when it is
/// missing. A relative value fails here, before a GUI could write a frame
/// anywhere the caller did not name.
fn baseline_capture_directory(value: Option<OsString>) -> Option<std::path::PathBuf> {
    let value = value.filter(|value| !value.is_empty())?;
    let directory = std::path::PathBuf::from(value);
    assert!(
        directory.is_absolute(),
        "{BASELINE_CAPTURE} must name an absolute directory, not {}",
        directory.display()
    );
    fs::create_dir_all(&directory).unwrap();
    Some(directory)
}

/// The absolute directory this fixture run named for its baselines, if any.
///
/// Only an ignored capture route runs this. A capture test hands its route the
/// directory it names instead, so a developer's own [`BASELINE_CAPTURE`] never
/// reaches a unit test.
#[cfg(target_os = "macos")]
fn named_baselines() -> Option<std::path::PathBuf> {
    baseline_capture_directory(std::env::var_os(BASELINE_CAPTURE))
}

#[path = "live_gui/baseline.rs"]
mod baseline;

/// The frames a run's log says its `fixture` saved, in order.
fn saved_frames<'a>(log: &'a str, fixture: &str) -> Vec<&'a Path> {
    let prefix = format!("{fixture} baseline saved: ");
    log.lines()
        .filter_map(|line| line.strip_prefix(prefix.as_str()))
        .map(|line| Path::new(line.rsplit_once(" (").map_or(line, |(path, _)| path)))
        .collect()
}

/// The routing fixture's core socket: inside the sandbox and bound by nothing.
///
/// An explicit socket is attach-only (D58), so the fixture route fails locally
/// against this path instead of reaching a user's daemon, and it can never
/// start a core behind the window it captures.
#[cfg(target_os = "macos")]
fn absent_core_socket(command: &mut Command, sandbox: &Sandbox) -> std::path::PathBuf {
    let socket = sandbox.dir.join("no-core.sock");
    command.env("HC_SOCKET", &socket);
    socket
}

/// The environment a capture fixture asks for: the variable that selects it,
/// the capture directory this run asked for, if any, and the core socket the
/// run must leave unbound.
#[cfg(target_os = "macos")]
fn capture_environment(
    command: &mut Command,
    sandbox: &Sandbox,
    fixture: &str,
    baselines: Option<std::path::PathBuf>,
) -> std::path::PathBuf {
    command.env(fixture, "1");
    if let Some(root) = baselines {
        command.env(BASELINE_CAPTURE, root);
    }
    absent_core_socket(command, sandbox)
}

/// The sidebar routing fixture's environment.
#[cfg(target_os = "macos")]
fn sidebar_routing_environment(
    command: &mut Command,
    sandbox: &Sandbox,
    baselines: Option<std::path::PathBuf>,
) -> std::path::PathBuf {
    capture_environment(command, sandbox, "HERDR_TEST_SIDEBAR_ROUTING", baselines)
}

/// The Briefing return frame fixture's environment.
#[cfg(target_os = "macos")]
fn briefing_return_environment(
    command: &mut Command,
    sandbox: &Sandbox,
    baselines: Option<std::path::PathBuf>,
) -> std::path::PathBuf {
    capture_environment(
        command,
        sandbox,
        "HERDR_TEST_BRIEFING_RETURN_SHOT",
        baselines,
    )
}

/// The Briefing surface frame fixture's environment.
#[cfg(target_os = "macos")]
fn briefing_surface_environment(
    command: &mut Command,
    sandbox: &Sandbox,
    baselines: Option<std::path::PathBuf>,
) -> std::path::PathBuf {
    capture_environment(
        command,
        sandbox,
        "HERDR_TEST_BRIEFING_SURFACE_SHOT",
        baselines,
    )
}

/// The roster frame fixture's environment.
#[cfg(target_os = "macos")]
fn roster_shot_environment(
    command: &mut Command,
    sandbox: &Sandbox,
    baselines: Option<std::path::PathBuf>,
) -> std::path::PathBuf {
    capture_environment(command, sandbox, "HERDR_TEST_ROSTER_SHOT", baselines)
}

/// The roster detail frame fixture's environment.
#[cfg(target_os = "macos")]
fn roster_detail_environment(
    command: &mut Command,
    sandbox: &Sandbox,
    baselines: Option<std::path::PathBuf>,
) -> std::path::PathBuf {
    capture_environment(command, sandbox, "HERDR_TEST_ROSTER_DETAIL_SHOT", baselines)
}

/// The capture a daemon-free fixture route must produce: the Core socket it
/// leaves unbound, the directory the run named, and the primary frame saved there.
/// A builder is handed that directory instead of reading the environment, so a
/// test can hold a route to a directory it names itself.
#[cfg(target_os = "macos")]
struct Capture {
    fixture: &'static str,
    frame: &'static str,
    root: Option<std::path::PathBuf>,
    socket: std::path::PathBuf,
}

#[cfg(target_os = "macos")]
fn sidebar_capture(
    command: &mut Command,
    sandbox: &Sandbox,
    baselines: Option<std::path::PathBuf>,
) -> Capture {
    let socket = sidebar_routing_environment(command, sandbox, baselines.clone());
    Capture {
        fixture: "SIDEBAR",
        frame: "sidebar-multi-host.png",
        root: baselines,
        socket,
    }
}

#[cfg(target_os = "macos")]
fn briefing_return_capture(
    command: &mut Command,
    sandbox: &Sandbox,
    baselines: Option<std::path::PathBuf>,
) -> Capture {
    let socket = briefing_return_environment(command, sandbox, baselines.clone());
    Capture {
        fixture: "BRIEFING RETURN",
        frame: "briefing-return.png",
        root: baselines,
        socket,
    }
}

#[cfg(target_os = "macos")]
fn briefing_surface_capture(
    command: &mut Command,
    sandbox: &Sandbox,
    baselines: Option<std::path::PathBuf>,
) -> Capture {
    let socket = briefing_surface_environment(command, sandbox, baselines.clone());
    Capture {
        fixture: "BRIEFING SURFACE",
        frame: "briefing-surface.png",
        root: baselines,
        socket,
    }
}

#[cfg(target_os = "macos")]
fn roster_capture(
    command: &mut Command,
    sandbox: &Sandbox,
    baselines: Option<std::path::PathBuf>,
) -> Capture {
    let socket = roster_shot_environment(command, sandbox, baselines.clone());
    Capture {
        fixture: "ROSTER",
        frame: "briefing-roster.png",
        root: baselines,
        socket,
    }
}

fn forward_capture_paths(command: &mut Command) {
    for key in [
        "HERDR_TEST_SETTINGS_CAPTURE",
        "HERDR_TEST_CHAT_START_CAPTURE",
    ] {
        if let Some(path) = std::env::var_os(key) {
            command.env(key, path);
        }
    }
}

#[cfg(target_os = "macos")]
fn roster_detail_capture(
    command: &mut Command,
    sandbox: &Sandbox,
    baselines: Option<std::path::PathBuf>,
) -> Capture {
    let socket = roster_detail_environment(command, sandbox, baselines.clone());
    Capture {
        fixture: "ROSTER DETAIL",
        frame: "briefing-roster-detail.png",
        root: baselines,
        socket,
    }
}

#[test]
fn gui_view_settings_use_private_app_path_and_leave_daemon_config_alone() {
    let sandbox = Sandbox::new();
    let daemon_path = sandbox.dir.join("config.toml");
    let daemon = fs::read(&daemon_path).unwrap();
    let _command = gui_command(&sandbox, |_| None);
    let view = fs::read_to_string(sandbox.dir.join("config/spaceport/view.toml")).unwrap();
    let settings: toml::Table = toml::from_str(&view).unwrap();
    assert_eq!(settings["ui"]["prompt_new_tab_name"].as_bool(), Some(false));
    assert_eq!(
        settings["ui"]["prompt_new_workspace_name"].as_bool(),
        Some(false)
    );
    assert_eq!(fs::read(daemon_path).unwrap(), daemon);
}

#[test]
#[ignore = "requires active native desktop; GUI-only fixtures, no daemon"]
fn native_sidebar() {
    native_fixture(Fixture::Sidebar);
}

#[test]
#[ignore = "requires native rendering; isolated local controls, no daemon"]
fn native_local_controls() {
    for light in [false, true] {
        native_fixture(Fixture::LocalControls { light });
    }
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires active Linux desktop; GUI-only menu fixtures, no daemon"]
fn native_application_menus() {
    native_fixture(Fixture::ApplicationMenus);
}

#[test]
#[ignore = "requires active native desktop; intentionally invalid paint fixture, no daemon"]
fn native_sidebar_probe_failure_exits_without_aborting() {
    native_fixture(Fixture::InvalidChildWidth);
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "requires active native desktop; intentionally invalid preferences, no daemon"]
fn native_sidebar_preferences_failure_exits_without_aborting() {
    native_fixture(Fixture::InvalidSettings);
}

#[test]
#[ignore = "requires active native desktop; notification fixtures, no daemon"]
fn native_notifications() {
    native_fixture(Fixture::Notifications);
}

#[test]
#[ignore = "requires active native desktop; a seeded shared settings file, no daemon"]
fn native_shared_settings_fallback() {
    native_fixture(Fixture::SharedSettings);
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires active Wayland desktop; input shutdown fixtures, no daemon"]
fn native_input_shutdown_terminal() {
    native_input_shutdown("terminal");
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires active Wayland desktop; input shutdown fixtures, no daemon"]
fn native_input_shutdown_dialog() {
    native_input_shutdown("dialog");
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires active Wayland desktop; input shutdown fixtures, no daemon"]
fn native_input_shutdown_search() {
    native_input_shutdown("search");
}

/// Closing Settings and main windows on macOS once crashed inside AppKit's
/// accessibility teardown; this runs the real close paths under an observer.
#[cfg(target_os = "macos")]
#[test]
#[ignore = "requires active macOS desktop; GUI-only window close fixture, no daemon"]
fn native_window_close() {
    native_fixture(Fixture::WindowClose);
}

#[cfg(target_os = "linux")]
fn native_input_shutdown(field: &'static str) {
    assert!(
        std::env::var_os("WAYLAND_DISPLAY").is_some(),
        "Wayland required"
    );
    native_fixture(Fixture::InputShutdown(field));
}

enum Fixture {
    LocalControls {
        light: bool,
    },
    Preview {
        light: bool,
        narrow: bool,
    },
    ChatStart,
    #[cfg(target_os = "macos")]
    BriefingReturnShot,
    #[cfg(target_os = "macos")]
    BriefingSurfaceShot,
    #[cfg(target_os = "macos")]
    FooterMenuShot,
    #[cfg(target_os = "macos")]
    RosterShot,
    #[cfg(target_os = "macos")]
    RosterDetailShot,
    #[cfg(target_os = "macos")]
    SidebarRouting,
    Sidebar,
    #[cfg(target_os = "linux")]
    ApplicationMenus,
    Notifications,
    SharedSettings,
    InvalidChildWidth,
    #[cfg(target_os = "macos")]
    InvalidSettings,
    #[cfg(target_os = "macos")]
    WindowClose,
    #[cfg(target_os = "linux")]
    InputShutdown(&'static str),
}

const TIMEOUT_ATTEMPTS: usize = 3;

/// Shared CI desktops are sometimes slow enough to miss a deadline mid-run.
/// Only a timeout is retried, each attempt in a fresh sandbox; a wrong exit
/// status or a failed check still fails on the first attempt.
fn retry_timeouts<T>(name: &str, mut attempt: impl FnMut() -> Option<T>) -> T {
    for n in 1..=TIMEOUT_ATTEMPTS {
        if let Some(value) = attempt() {
            return value;
        }
        eprintln!("{name} timeout (attempt {n} of {TIMEOUT_ATTEMPTS})");
    }
    panic!("{name} timeout after {TIMEOUT_ATTEMPTS} attempts");
}

fn native_fixture(fixture: Fixture) {
    let (status, log) = retry_timeouts("native sidebar", || run_fixture(&fixture));
    #[cfg(target_os = "macos")]
    if matches!(fixture, Fixture::InvalidSettings) {
        assert_eq!(
            status.code(),
            Some(1),
            "preferences must fail without a signal: {status}"
        );
        assert!(
            log.contains("SIDEBAR native preferences FAIL: shared settings load:"),
            "{log}"
        );
        assert!(!log.contains("panicked at"), "{log}");
        assert!(!log.contains("SIDEBAR native PASS:"), "{log}");
        return;
    }
    if matches!(fixture, Fixture::InvalidChildWidth) {
        assert_eq!(
            status.code(),
            Some(1),
            "probe must fail without a signal: {status}"
        );
        assert!(
            log.contains("native paint probe \"sidebar-child\""),
            "{log}"
        );
        assert!(log.contains("child label width: actual"), "{log}");
        assert!(log.contains("expected"), "{log}");
        assert!(!log.contains("panicked at"), "{log}");
        assert!(!log.contains("SIDEBAR native PASS:"), "{log}");
        return;
    }
    assert!(status.success(), "native sidebar failed: {status}");
    assert!(log.contains(match fixture {
        Fixture::Preview { .. } => "RICH CHAT native fixture PASS",
        #[cfg(target_os = "macos")]
        Fixture::SidebarRouting => "SIDEBAR routing PASS:",
        #[cfg(target_os = "macos")]
        Fixture::BriefingReturnShot => "BRIEFING RETURN native PASS:",
        #[cfg(target_os = "macos")]
        Fixture::BriefingSurfaceShot => "BRIEFING SURFACE native PASS:",
        #[cfg(target_os = "macos")]
        Fixture::FooterMenuShot => "FOOTER MENU native PASS:",
        #[cfg(target_os = "macos")]
        Fixture::RosterShot => "ROSTER native PASS:",
        #[cfg(target_os = "macos")]
        Fixture::RosterDetailShot => "ROSTER DETAIL native PASS:",
        #[cfg(target_os = "macos")]
        Fixture::WindowClose => "WINDOW CLOSE native PASS:",
        Fixture::LocalControls { .. } => "LOCAL CONTROLS native PASS:",
        #[cfg(target_os = "linux")]
        Fixture::ApplicationMenus => "APPLICATION MENUS native PASS",
        Fixture::Notifications => "NOTIFICATIONS native PASS:",
        Fixture::SharedSettings => "SHARED SETTINGS native PASS:",
        #[cfg(target_os = "linux")]
        Fixture::InputShutdown(_) => "INPUT shutdown ready:",
        _ => "SIDEBAR native PASS:",
    }));
}

fn preview_environment(command: &mut Command, light: bool, narrow: bool) {
    let theme = if light { "light" } else { "dark" };
    let size = if narrow { "narrow" } else { "wide" };
    command
        .env("HERDR_TEST_RICH_CHAT", "conversation")
        .env("HERDR_TEST_RICH_CHAT_THEME", theme)
        .env("HERDR_TEST_RICH_CHAT_SIZE", size)
        .env("HERDR_TEST_RICH_CHAT_HOLD_MS", "0");
    if let Some(root) = std::env::var_os("HERDR_TEST_PREVIEW_CAPTURE") {
        let root = std::path::PathBuf::from(root);
        assert!(root.is_absolute(), "preview capture path must be absolute");
        fs::create_dir_all(&root).unwrap();
        command.env(
            "HERDR_TEST_RICH_CHAT_CAPTURE",
            root.join(format!("{theme}-{size}.png")),
        );
    }
}

fn local_controls_environment(command: &mut Command, light: bool) {
    command.env("HERDR_TEST_LOCAL_CONTROLS_ONLY", "1");
    if light {
        command.env("HERDR_TEST_LOCAL_CONTROLS_LIGHT", "1");
    }
    if let Some(root) = std::env::var_os("HERDR_TEST_LOCAL_CONTROLS_CAPTURE") {
        assert!(
            Path::new(&root).is_absolute(),
            "local-controls capture root must be absolute"
        );
        command.env("HERDR_TEST_LOCAL_CONTROLS_CAPTURE", root);
    }
}

#[cfg(target_os = "macos")]
fn fixture_capture_environment(
    command: &mut Command,
    sandbox: &Sandbox,
    fixture: &Fixture,
) -> Option<Capture> {
    let baselines = named_baselines();
    match fixture {
        Fixture::SidebarRouting => Some(sidebar_capture(command, sandbox, baselines)),
        Fixture::BriefingReturnShot => Some(briefing_return_capture(command, sandbox, baselines)),
        Fixture::BriefingSurfaceShot => Some(briefing_surface_capture(command, sandbox, baselines)),
        Fixture::FooterMenuShot => Some(footer_menu::capture(command, sandbox, baselines)),
        Fixture::RosterShot => Some(roster_capture(command, sandbox, baselines)),
        Fixture::RosterDetailShot => Some(roster_detail_capture(command, sandbox, baselines)),
        _ => None,
    }
}

fn run_fixture(fixture: &Fixture) -> Option<(ExitStatus, String)> {
    let mut isolated = Isolated {
        sandbox: Sandbox::new(),
        daemon: None,
        gui: None,
    };
    let mut command = gui_command(&isolated.sandbox, |name| std::env::var_os(name));
    #[cfg(target_os = "macos")]
    let capture = fixture_capture_environment(&mut command, &isolated.sandbox, fixture);
    #[cfg(unix)]
    let core_probe = matches!(fixture, Fixture::LocalControls { .. }).then(|| {
        let socket = isolated.sandbox.dir.join("core.sock");
        let listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
        listener.set_nonblocking(true).unwrap();
        command.env("HC_SOCKET", socket);
        listener
    });
    forward_capture_paths(&mut command);
    match fixture {
        Fixture::Preview { light, narrow } => preview_environment(&mut command, *light, *narrow),
        #[cfg(target_os = "macos")]
        Fixture::SidebarRouting
        | Fixture::BriefingReturnShot
        | Fixture::BriefingSurfaceShot
        | Fixture::FooterMenuShot
        | Fixture::RosterShot
        | Fixture::RosterDetailShot => {}
        #[cfg(target_os = "macos")]
        Fixture::WindowClose => {
            command.env("HERDR_TEST_WINDOW_CLOSE", "1");
        }
        Fixture::ChatStart => {
            command.env("HERDR_TEST_CHAT_START_ERRORS", "1");
        }
        Fixture::LocalControls { light } => local_controls_environment(&mut command, *light),
        Fixture::Sidebar => {}
        #[cfg(target_os = "linux")]
        Fixture::ApplicationMenus => {
            command.env("HERDR_TEST_APPLICATION_MENUS", "1");
        }
        Fixture::Notifications => {
            command.env("HERDR_TEST_NOTIFICATIONS_ONLY", "1");
        }
        Fixture::SharedSettings => {
            command.env("HERDR_TEST_SHARED_SETTINGS_ONLY", "1");
        }
        Fixture::InvalidChildWidth => {
            command.env("HERDR_TEST_SIDEBAR_PROBE_FAILURE", "1");
        }
        #[cfg(target_os = "macos")]
        Fixture::InvalidSettings => {
            fs::write(
                isolated.sandbox.dir.join("config/spaceport/view.toml"),
                "[invalid",
            )
            .unwrap();
        }
        #[cfg(target_os = "linux")]
        Fixture::InputShutdown(field) => {
            command.env_remove("DISPLAY");
            command.env("HERDR_TEST_INPUT_SHUTDOWN", field);
            command.env("LEAK_BACKTRACE", "1");
        }
    }
    isolated.gui = Some(command.arg("--sidebar-test").spawn().unwrap());
    let gui = isolated.gui.as_mut().unwrap();
    // A bound on a hung fixture, not a performance budget (`just test-perf`
    // measures that): the debug build's startup, catalog loading, and every
    // layout already take about 17 seconds on a shared Windows runner.
    let deadline = Instant::now() + Duration::from_secs(40);
    while gui.try_wait().unwrap().is_none() {
        if Instant::now() >= deadline {
            let _ = gui.kill();
            let _ = gui.wait();
            return None;
        }
        thread::sleep(Duration::from_millis(50));
    }
    let status = gui.wait().unwrap();
    let log = fs::read_to_string(isolated.sandbox.dir.join("gui.log")).unwrap();
    if status.success() && matches!(fixture, Fixture::LocalControls { .. }) {
        diagnostics::assert_startup_capture(&isolated.sandbox.dir);
        #[cfg(unix)]
        assert!(
            matches!(
                core_probe.as_ref().unwrap().accept(),
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock
            ),
            "disabled native fixture connected to the private Core socket"
        );
    }
    // A daemon-free route proves it by leaving the sandbox's own sockets unbound
    // and, when the run asked for captures, writing the frames its fixture
    // paints under the directory the caller named.
    #[cfg(target_os = "macos")]
    if let Some(capture) = capture.filter(|_| status.success()) {
        assert_capture(&isolated.sandbox, &capture, &log);
    }
    eprintln!("{log}");
    Some((status, log))
}

#[cfg(target_os = "macos")]
fn assert_capture(sandbox: &Sandbox, capture: &Capture, log: &str) {
    assert!(
        !capture.socket.exists(),
        "the {} fixture bound a Core socket",
        capture.fixture
    );
    assert!(
        !sandbox.socket().exists(),
        "the {} fixture started a daemon",
        capture.fixture
    );
    if let Some(root) = capture.root.as_deref() {
        let mut expected = vec![root.join(capture.frame)];
        if capture.fixture == "SIDEBAR" {
            expected
                .extend([1280, 390].map(|width| root.join(format!("sidebar-idle-{width}.png"))));
        }
        if capture.fixture == "FOOTER MENU" {
            expected.extend(
                [
                    "footer-menu-connected-notes.png",
                    "footer-menu-last-row.png",
                ]
                .map(|name| root.join(name)),
            );
        }
        assert_eq!(saved_frames(log, capture.fixture), expected, "{log}");
        for path in expected {
            assert!(path.is_file(), "missing native frame {}", path.display());
        }
    }
}

impl Drop for Isolated {
    fn drop(&mut self) {
        stop_children([&mut self.gui, &mut self.daemon]);
        // The daemon's own log says why it refused or failed a request.
        for name in ["gui.log", "daemon.log", "config/herdr/herdr-server.log"] {
            if let Ok(log) = fs::read_to_string(self.sandbox.dir.join(name)) {
                eprintln!(
                    "{name} (last {LOG_LINES} lines, at most {LOG_LINE_CHARS} chars each):\n{}",
                    fixture_log_tail(&log)
                );
            }
        }
    }
}

#[test]
#[ignore = "requires active desktop and explicit HERDR_TEST_BINARY; launches a native GUI and isolated daemon"]
fn native_gui_live() {
    let binary = daemon_binary();
    #[cfg(target_os = "macos")]
    let _clipboard = clipboard_guard::ClipboardGuard::acquire();
    let (mut isolated, status) = retry_timeouts("native GUI", || launch_gui_live(&binary, |_| {}));
    let log = fs::read_to_string(isolated.sandbox.dir.join("gui.log")).unwrap();
    assert_gui_success(status, &log);
    assert!(
        log.contains("GUI integration PASS:"),
        "GUI exited without completing harness"
    );
    assert!(
        log.contains("GUI input pipeline verified:"),
        "GUI did not verify native action, key, and text delivery"
    );
    #[cfg(target_os = "macos")]
    assert!(
        log.contains("GUI clipboard native PASS: local")
            && log.contains("GUI clipboard native PASS: remote"),
        "native clipboard matrix did not complete"
    );
    #[cfg(target_os = "macos")]
    assert!(
        log.contains("GUI CJK selection verified:"),
        "GUI did not verify CJK native drag, clipboard, and paste byte readback"
    );
    assert!(
        log.contains("GUI second window verified:") && log.contains("windows=2 first_space="),
        "GUI did not verify a second window on its own space"
    );
    assert!(
        log.contains("GUI external workspace push verified:")
            && log.contains("bound_ms=3000 observation_poll_ms=100 unchanged_connection=true unchanged_focus=true no_refresh=true")
            && log.contains("3 workspaces / 4 tabs"),
        "GUI did not verify bounded external workspace delivery without refresh/reconnect"
    );
    assert!(
        isolated
            .daemon
            .as_mut()
            .unwrap()
            .try_wait()
            .unwrap()
            .is_none(),
        "GUI exit killed daemon"
    );
    eprintln!(
        "GUI exited successfully; isolated daemon is still alive; cleaning up only owned children"
    );
}

fn launch_gui_live(
    binary: &Path,
    configure: impl FnOnce(&mut Command),
) -> Option<(Isolated, ExitStatus)> {
    let mut isolated = Isolated {
        sandbox: Sandbox::new(),
        daemon: None,
        gui: None,
    };
    let socket = isolated.sandbox.socket();
    let mut daemon = isolated.sandbox.command(binary, "daemon.log");
    // macOS /bin/sh otherwise edits UTF-8 input in the C locale, interpreting
    // high-bit bytes as editing keys before the selection fixture can run.
    #[cfg(target_os = "macos")]
    daemon.env("LC_ALL", "en_US.UTF-8");
    isolated.daemon = Some(daemon.arg("server").spawn().unwrap());
    isolated
        .sandbox
        .wait_for_daemon(isolated.daemon.as_mut().unwrap(), Duration::from_secs(20));
    let mut gui_command = gui_command(&isolated.sandbox, |name| std::env::var_os(name));
    #[cfg(target_os = "macos")]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::write(
            isolated.sandbox.dir.join("clipboard_capture.py"),
            include_str!("support/clipboard_capture.py"),
        )
        .unwrap();
        // Every SSH child the app starts gets a PATH of its own
        // (`spaceport_client::login_env::apply`), which for the sandbox HOME
        // starts at `.local/bin`; the fake `ssh` goes there so the app's own
        // resolution finds it ahead of a real SSH on this machine.
        let tools = isolated.sandbox.dir.join(".local/bin");
        fs::create_dir_all(&tools).unwrap();
        let ssh = tools.join("ssh");
        fs::write(&ssh, include_str!("support/clipboard_ssh.py")).unwrap();
        fs::set_permissions(&ssh, fs::Permissions::from_mode(0o700)).unwrap();
    }
    configure(&mut gui_command);
    isolated.gui = Some(
        gui_command
            .arg("--socket")
            .arg(&socket)
            .arg("--integration-test")
            .spawn()
            .unwrap(),
    );
    let deadline = Instant::now() + Duration::from_secs(120);
    let status = loop {
        if let Some(status) = isolated.gui.as_mut().unwrap().try_wait().unwrap() {
            break status;
        }
        // Check the daemon first so a crash at the deadline is never retried.
        assert!(
            isolated
                .daemon
                .as_mut()
                .unwrap()
                .try_wait()
                .unwrap()
                .is_none(),
            "daemon died while GUI was running"
        );
        if Instant::now() >= deadline {
            eprintln!("native GUI timeout (active desktop required)");
            return None;
        }
        thread::sleep(Duration::from_millis(50));
    };
    Some((isolated, status))
}

// Windows has no display variables to forward; the GUI reaches the desktop
// of the session it runs in.
#[cfg(unix)]
#[test]
fn gui_desktop_environment_preserves_sandbox_isolation() {
    use std::{collections::BTreeMap, ffi::OsStr, os::unix::ffi::OsStrExt};

    let sandbox = Sandbox::new();
    let daemon = sandbox.command("/usr/bin/env", "daemon.log");
    let base = daemon.get_envs().collect::<BTreeMap<_, _>>();
    assert_eq!(
        base[OsStr::new("XDG_RUNTIME_DIR")],
        Some(sandbox.dir.as_os_str())
    );
    for name in ["DISPLAY", "WAYLAND_DISPLAY", "XAUTHORITY"] {
        assert!(!base.contains_key(OsStr::new(name)));
    }
    assert_eq!(
        gui_command(&sandbox, |_| None)
            .get_envs()
            .collect::<BTreeMap<_, _>>(),
        base
    );

    for (display, runtime, expected) in [
        (
            Some("wayland-1"),
            Some("/run/user/1000"),
            Some("/run/user/1000/wayland-1"),
        ),
        (
            Some("nested/wayland-1"),
            Some("/run/user/1000"),
            Some("/run/user/1000/nested/wayland-1"),
        ),
        (
            Some("/desktop/wayland-1"),
            Some("/run/user/1000"),
            Some("/desktop/wayland-1"),
        ),
        (Some("/desktop/wayland-1"), None, Some("/desktop/wayland-1")),
        (Some("wayland-1"), None, Some("wayland-1")),
        (Some("wayland-1"), Some("relative"), Some("wayland-1")),
        (Some("wayland-1"), Some(""), Some("wayland-1")),
        (Some(""), Some("/run/user/1000"), Some("")),
        (None, Some("/run/user/1000"), None),
    ] {
        let command = gui_command(&sandbox, |name| match name {
            "DISPLAY" => Some(":42".into()),
            "XAUTHORITY" => Some("/desktop/auth".into()),
            "WAYLAND_DISPLAY" => display.map(Into::into),
            "XDG_RUNTIME_DIR" => runtime.map(Into::into),
            _ => panic!("must not inherit {name}"),
        });
        let mut expected_env = base.clone();
        expected_env.insert(OsStr::new("DISPLAY"), Some(OsStr::new(":42")));
        expected_env.insert(OsStr::new("XAUTHORITY"), Some(OsStr::new("/desktop/auth")));
        if let Some(expected) = expected {
            expected_env.insert(OsStr::new("WAYLAND_DISPLAY"), Some(OsStr::new(expected)));
        }
        assert_eq!(command.get_envs().collect::<BTreeMap<_, _>>(), expected_env);
        assert_eq!(command.get_current_dir(), daemon.get_current_dir());
    }

    let command = gui_command(&sandbox, |name| match name {
        "WAYLAND_DISPLAY" => Some(OsStr::from_bytes(b"wayland-\xff").to_owned()),
        "XDG_RUNTIME_DIR" => Some(OsStr::from_bytes(b"/run/user/\xfe").to_owned()),
        _ => None,
    });
    let env = command.get_envs().collect::<BTreeMap<_, _>>();
    assert_eq!(
        env[OsStr::new("WAYLAND_DISPLAY")],
        Some(OsStr::from_bytes(b"/run/user/\xfe/wayland-\xff"))
    );
}
