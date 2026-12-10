// ABOUTME: Owns the private display server the Linux native fixtures render into and reaps its exact child.
// ABOUTME: Starts a cookie-protected Xvfb unless SPACEPORT_LIVE_GUI_DISPLAY asks for a headless Wayland compositor.
use crate::sandbox::{Sandbox, stop_children};
use std::{
    ffi::OsStr,
    fs::{self, File},
    io::{Read as _, Write as _},
    os::unix::fs::{OpenOptionsExt as _, PermissionsExt as _},
    path::{Path, PathBuf},
    process::{Child, Command},
};

/// Selects the fixture's display server. `wayland` starts an owned headless
/// Weston inside the sandbox; unset or `xvfb` keeps the cookie-protected Xvfb
/// these fixtures have always used, and any other value is rejected.
const SELECTION_ENV: &str = "SPACEPORT_LIVE_GUI_DISPLAY";
const XVFB: &str = "/usr/bin/Xvfb";
const WESTON: &str = "/usr/bin/weston";
/// Weston publishes this socket inside the sandbox's private `XDG_RUNTIME_DIR`,
/// which is also the `WAYLAND_DISPLAY` the GUI gets. A parent session's
/// compositor is never named, connected to, or stopped.
const WAYLAND_SOCKET: &str = "wayland-fixture";

#[derive(Clone, Copy, Debug)]
enum Selected {
    Xvfb,
    Wayland,
}

enum Server {
    Xvfb {
        authority: PathBuf,
        display_number: PathBuf,
    },
    Wayland {
        runtime: PathBuf,
        socket: String,
    },
}

/// A display server this fixture started. Ownership is exactly `child`: no
/// discovery, no process-name matching, and no other client's display.
pub struct DisplayServer {
    address: Option<String>,
    child: Option<Child>,
    server: Server,
}

impl Drop for DisplayServer {
    fn drop(&mut self) {
        stop_children([&mut self.child]);
    }
}

impl DisplayServer {
    /// Starts the server `SELECTION_ENV` selects.
    #[cfg_attr(
        not(all(target_os = "linux", target_arch = "x86_64")),
        allow(
            dead_code,
            reason = "2026-12-06: only the Linux live_gui fixtures own a display; every other host compiles this module for its unit tests"
        )
    )]
    pub fn spawn(sandbox: &Sandbox) -> Self {
        let selected = selection(std::env::var_os(SELECTION_ENV).as_deref());
        match selected {
            Selected::Xvfb => {
                let authority = sandbox.dir.join("Xauthority");
                write_authority(&authority);
                let display_number = sandbox.dir.join("display-number");
                let mut command = xvfb_command(sandbox, installed(XVFB, "xvfb"), &authority);
                command.stdout(File::create(&display_number).unwrap());
                let child = command
                    .spawn()
                    .unwrap_or_else(|error| panic!("could not start {XVFB}: {error}"));
                Self {
                    address: None,
                    child: Some(child),
                    server: Server::Xvfb {
                        authority,
                        display_number,
                    },
                }
            }
            Selected::Wayland => {
                let mut command = weston_command(sandbox, installed(WESTON, "weston"));
                let child = command
                    .spawn()
                    .unwrap_or_else(|error| panic!("could not start {WESTON}: {error}"));
                Self {
                    address: None,
                    child: Some(child),
                    server: Server::Wayland {
                        runtime: sandbox.dir.clone(),
                        socket: WAYLAND_SOCKET.to_owned(),
                    },
                }
            }
        }
    }

    /// The address the GUI connects to once the server published it, or `None`
    /// while it is still starting. Panics if the server exited instead.
    pub fn published(&mut self) -> Option<&str> {
        if self.address.is_none() {
            assert!(
                self.child.as_mut().unwrap().try_wait().unwrap().is_none(),
                "{} exited before it published a display",
                self.name()
            );
            self.address = match &self.server {
                Server::Xvfb { display_number, .. } => fs::read_to_string(display_number)
                    .ok()
                    .and_then(|text| text.strip_suffix('\n').map(str::to_owned))
                    .map(|number| format!(":{}", number.parse::<u16>().unwrap())),
                Server::Wayland { runtime, socket } => {
                    runtime.join(socket).exists().then(|| socket.clone())
                }
            };
        }
        self.address.as_deref()
    }

    /// Points `command` at this display only. A Wayland run removes `DISPLAY`
    /// and `XAUTHORITY` so the GUI cannot fall back to an X11 session.
    pub fn configure(&self, command: &mut Command) {
        let address = self
            .address
            .as_deref()
            .expect("the display server must publish its address before the GUI starts");
        match &self.server {
            Server::Xvfb { authority, .. } => {
                command.env("DISPLAY", address).env("XAUTHORITY", authority);
            }
            Server::Wayland { runtime, .. } => {
                command
                    .env("WAYLAND_DISPLAY", address)
                    .env("XDG_RUNTIME_DIR", runtime)
                    .env_remove("DISPLAY")
                    .env_remove("XAUTHORITY");
            }
        }
    }

    /// The fixtures target and capture windows with X11 tools (`xdotool`,
    /// ImageMagick, XTest). A Wayland compositor hands out no window ids.
    pub fn require_x11(&self, operation: &str) {
        assert!(
            matches!(&self.server, Server::Xvfb { .. }),
            "the private Wayland compositor cannot {operation} yet: this fixture's capture and input are X11-only (#427)"
        );
    }

    /// Kills and reaps the exact child this fixture started, and returns the
    /// receipt the evidence directory records.
    pub fn stop(&mut self) -> String {
        let name = self.name();
        let child = self
            .child
            .as_mut()
            .expect("the display server was already reaped");
        assert!(child.try_wait().unwrap().is_none(), "{name} already exited");
        child.kill().unwrap();
        let status = child.wait().unwrap();
        let receipt = format!("{} {status}\n", child.id());
        self.child = None;
        receipt
    }

    fn name(&self) -> &'static str {
        match &self.server {
            Server::Xvfb { .. } => "the private Xvfb",
            Server::Wayland { .. } => "the private Wayland compositor",
        }
    }
}

/// Parses the fixture's display selection at the boundary so no later code
/// has to guess which window system it owns.
fn selection(value: Option<&OsStr>) -> Selected {
    match value {
        None => Selected::Xvfb,
        Some(value) if value == "xvfb" => Selected::Xvfb,
        Some(value) if value == "wayland" => Selected::Wayland,
        Some(other) => panic!("{SELECTION_ENV} must be `xvfb` or `wayland`, not {other:?}"),
    }
}

/// A missing display binary must say what to install instead of surfacing an
/// exec error from the middle of a fixture run.
fn installed(path: &'static str, package: &str) -> &'static str {
    let executable = fs::metadata(path).is_ok_and(|meta| meta.permissions().mode() & 0o111 != 0);
    assert!(
        executable,
        "the Linux native fixtures need {path}; install {package}"
    );
    path
}

/// The program is passed in so a host without the server can still build and
/// check the command it would run.
fn xvfb_command(sandbox: &Sandbox, program: &str, authority: &Path) -> Command {
    let mut command = sandbox.command(program, "xvfb.log");
    command
        .args([
            "-displayfd",
            "1",
            "-screen",
            "0",
            "1280x900x24",
            "-dpi",
            "96",
            "-nolisten",
            "tcp",
            "-noreset",
            "-auth",
        ])
        .arg(authority);
    command
}

fn weston_command(sandbox: &Sandbox, program: &str) -> Command {
    let mut command = sandbox.command(program, "weston.log");
    command
        .args([
            "--backend=headless-backend.so",
            "--idle-time=0",
            "--no-config",
            "--socket",
        ])
        .arg(WAYLAND_SOCKET);
    command
}

/// Xvfb chooses its free display number after startup. One FamilyWild cookie
/// with an empty display number lets Xlib authenticate that allocation.
fn write_authority(path: &Path) {
    let mut auth = File::options()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
        .unwrap();
    let mut cookie = [0; 16];
    File::open("/dev/urandom")
        .unwrap()
        .read_exact(&mut cookie)
        .unwrap();
    auth.write_all(&u16::MAX.to_be_bytes()).unwrap();
    for field in [&[][..], &[][..], b"MIT-MAGIC-COOKIE-1", &cookie] {
        auth.write_all(&(field.len() as u16).to_be_bytes()).unwrap();
        auth.write_all(field).unwrap();
    }
}

/// A stand-in server: teardown only needs a child this fixture started.
fn sleep_child(sandbox: &Sandbox, log: &str) -> Child {
    sandbox
        .command("/bin/sleep", log)
        .arg("60")
        .spawn()
        .unwrap()
}

fn owned(sandbox: &Sandbox, log: &str, server: Server) -> DisplayServer {
    DisplayServer {
        address: None,
        child: Some(sleep_child(sandbox, log)),
        server,
    }
}

fn xvfb_server(sandbox: &Sandbox) -> Server {
    Server::Xvfb {
        authority: sandbox.dir.join("Xauthority"),
        display_number: sandbox.dir.join("display-number"),
    }
}

fn environment(
    command: &Command,
) -> std::collections::BTreeMap<std::ffi::OsString, Option<std::ffi::OsString>> {
    command
        .get_envs()
        .map(|(name, value)| (name.to_owned(), value.map(ToOwned::to_owned)))
        .collect()
}

fn arguments(command: &Command) -> Vec<String> {
    command
        .get_args()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect()
}

fn panic_message(error: Box<dyn std::any::Any + Send>) -> String {
    error
        .downcast_ref::<String>()
        .cloned()
        .unwrap_or_else(|| String::from("non-string panic payload"))
}

#[test]
fn xvfb_is_the_default_display_and_an_unknown_selection_is_rejected() {
    assert!(matches!(selection(None), Selected::Xvfb));
    assert!(matches!(
        selection(Some(OsStr::new("xvfb"))),
        Selected::Xvfb
    ));
    assert!(matches!(
        selection(Some(OsStr::new("wayland"))),
        Selected::Wayland
    ));
    let message =
        panic_message(std::panic::catch_unwind(|| selection(Some(OsStr::new("mir")))).unwrap_err());
    assert!(
        message.contains(SELECTION_ENV) && message.contains("mir"),
        "{message}"
    );
}

#[test]
fn xvfb_gets_a_1280x900_screen_on_a_cookie_only_its_gui_can_read() {
    let sandbox = Sandbox::new();
    let authority = sandbox.dir.join("Xauthority");
    write_authority(&authority);
    assert_eq!(
        fs::metadata(&authority).unwrap().permissions().mode() & 0o777,
        0o600
    );
    let cookie = fs::read(&authority).unwrap();
    // FamilyWild, empty display number, MIT-MAGIC-COOKIE-1, and 16 raw bytes.
    assert_eq!(cookie.len(), 44, "{cookie:?}");
    assert_eq!(&cookie[..2], &u16::MAX.to_be_bytes());
    assert!(
        cookie
            .windows(b"MIT-MAGIC-COOKIE-1".len())
            .any(|window| window == b"MIT-MAGIC-COOKIE-1")
    );

    let command = xvfb_command(&sandbox, XVFB, &authority);
    assert_eq!(command.get_program(), OsStr::new(XVFB));
    assert_eq!(
        arguments(&command),
        [
            "-displayfd",
            "1",
            "-screen",
            "0",
            "1280x900x24",
            "-dpi",
            "96",
            "-nolisten",
            "tcp",
            "-noreset",
            "-auth",
            authority.to_str().unwrap(),
        ]
    );
}

#[test]
fn wayland_selection_starts_an_owned_headless_compositor() {
    let sandbox = Sandbox::new();
    let command = weston_command(&sandbox, WESTON);
    assert_eq!(command.get_program(), OsStr::new(WESTON));
    assert_eq!(
        arguments(&command),
        [
            "--backend=headless-backend.so",
            "--idle-time=0",
            "--no-config",
            "--socket",
            WAYLAND_SOCKET,
        ]
    );
    let env = environment(&command);
    assert_eq!(
        env.get(OsStr::new("XDG_RUNTIME_DIR")),
        Some(&Some(sandbox.dir.as_os_str().to_owned())),
        "the compositor must publish inside the sandbox's private runtime dir"
    );
    for name in ["DISPLAY", "WAYLAND_DISPLAY", "XAUTHORITY"] {
        assert!(
            !env.contains_key(OsStr::new(name)),
            "the compositor must not inherit the parent session's {name}"
        );
    }
}

#[test]
fn a_missing_display_binary_names_what_to_install() {
    let message = panic_message(
        std::panic::catch_unwind(|| installed("/nonexistent/weston", "weston")).unwrap_err(),
    );
    assert!(
        message.contains("/nonexistent/weston") && message.contains("install weston"),
        "{message}"
    );
}

#[test]
fn an_xvfb_display_points_its_gui_at_the_owned_cookie() {
    let sandbox = Sandbox::new();
    let authority = sandbox.dir.join("Xauthority");
    let mut server = owned(&sandbox, "server.log", xvfb_server(&sandbox));
    server.address = Some(":7".to_owned());
    let mut command = sandbox.command("/usr/bin/env", "command.log");
    server.configure(&mut command);
    let env = environment(&command);
    assert_eq!(env.get(OsStr::new("DISPLAY")), Some(&Some(":7".into())));
    assert_eq!(
        env.get(OsStr::new("XAUTHORITY")),
        Some(&Some(authority.into_os_string()))
    );
}

#[test]
fn a_wayland_display_points_only_its_gui_at_the_private_socket() {
    let sandbox = Sandbox::new();
    let mut server = owned(
        &sandbox,
        "server.log",
        Server::Wayland {
            runtime: sandbox.dir.clone(),
            socket: WAYLAND_SOCKET.to_owned(),
        },
    );
    server.address = Some(WAYLAND_SOCKET.to_owned());
    let mut command = sandbox.command("/usr/bin/env", "command.log");
    // An inherited X11 session must be dropped, not merely left unset.
    command
        .env("DISPLAY", ":0")
        .env("XAUTHORITY", "/desktop/auth");
    server.configure(&mut command);
    let env = environment(&command);
    assert_eq!(
        env.get(OsStr::new("WAYLAND_DISPLAY")),
        Some(&Some(WAYLAND_SOCKET.into()))
    );
    assert_eq!(
        env.get(OsStr::new("XDG_RUNTIME_DIR")),
        Some(&Some(sandbox.dir.clone().into_os_string()))
    );
    for name in ["DISPLAY", "XAUTHORITY"] {
        assert_eq!(
            env.get(OsStr::new(name)),
            None,
            "a Wayland run must not leave {name} for the GUI to fall back to"
        );
    }
}

#[test]
fn a_wayland_display_refuses_the_x11_capture_and_input_tools() {
    let sandbox = Sandbox::new();
    let server = owned(
        &sandbox,
        "server.log",
        Server::Wayland {
            runtime: sandbox.dir.clone(),
            socket: WAYLAND_SOCKET.to_owned(),
        },
    );
    let message = panic_message(
        std::panic::catch_unwind(move || server.require_x11("find the GUI's window")).unwrap_err(),
    );
    assert!(
        message.contains("capture and input are X11-only") && message.contains("#427"),
        "{message}"
    );
}

#[test]
fn an_xvfb_display_publishes_the_number_its_server_writes() {
    let sandbox = Sandbox::new();
    let display_number = sandbox.dir.join("display-number");
    fs::write(&display_number, "").unwrap();
    let mut server = owned(&sandbox, "server.log", xvfb_server(&sandbox));
    assert_eq!(server.published(), None);
    fs::write(&display_number, "9\n").unwrap();
    assert_eq!(server.published(), Some(":9"));
    fs::write(&display_number, "10\n").unwrap();
    assert_eq!(server.published(), Some(":9"), "the address is read once");
}

#[test]
fn teardown_kills_and_reaps_only_the_owned_server() {
    let sandbox = Sandbox::new();
    let mut server = owned(&sandbox, "server.log", xvfb_server(&sandbox));
    let pid = server.child.as_ref().unwrap().id();
    let mut survivor = sleep_child(&sandbox, "other.log");
    let receipt = server.stop();
    assert!(receipt.starts_with(&format!("{pid} ")), "{receipt}");
    assert!(!receipt.contains("exit status: 0"), "{receipt}");
    assert!(
        survivor.try_wait().unwrap().is_none(),
        "an unrelated child was stopped"
    );
    assert!(
        !running(pid),
        "the owned display server was not reaped: {receipt}"
    );
    survivor.kill().unwrap();
    survivor.wait().unwrap();
}

#[test]
fn dropping_the_owner_reaps_the_server_it_started() {
    let sandbox = Sandbox::new();
    let pid = {
        let server = owned(&sandbox, "server.log", xvfb_server(&sandbox));
        server.child.as_ref().unwrap().id()
    };
    assert!(!running(pid), "the owned display server outlived its owner");
}

/// Ask the kernel whether a pid still exists, so a reaped child can be told
/// apart from one whose wait was skipped.
fn running(pid: u32) -> bool {
    rustix::process::Pid::from_raw(pid as i32)
        .is_some_and(|pid| rustix::process::test_kill_process(pid).is_ok())
}
