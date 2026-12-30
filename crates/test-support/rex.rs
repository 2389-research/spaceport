//! An isolated Rex server for the opt-in live fixtures, beside the Herdr sandbox.
//!
//! One fixture owns a private root: its own configuration, state, home,
//! temporary files, log and the one local socket a real `rex` server serves.
//! Nothing here discovers, connects to or names a user's daemon, configuration
//! or home, and the fixture stops only the child it started. The including test
//! file gates this module to Unix and allows the panics below.
//!
//! Like [`sandbox`](sandbox.rs), a fixture fails by panic that names the log it
//! wrote: every caller is a test that wants that failure, not a `Result` it
//! would re-raise.
use spaceport_client::new_command;
use std::{
    ffi::{OsStr, OsString},
    fs::{self, DirBuilder, File},
    os::unix::fs::{DirBuilderExt, FileTypeExt, PermissionsExt},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicU64, Ordering},
        mpsc::{self, Receiver, Sender},
    },
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

/// Names the absolute `rex` executable every live fixture starts.
pub const BINARY: &str = "SPACEPORT_REX_TEST_BINARY";
/// Overrides the parent of the fixture roots. A Unix socket path holds 103
/// bytes, fewer than some default temporary roots leave under it.
pub const TMPDIR: &str = "SPACEPORT_REX_TEST_TMPDIR";

static NEXT_FIXTURE: AtomicU64 = AtomicU64::new(0);

/// How often the watch of a server re-checks for the socket it waits on. The
/// fixture's own wait is the channel receive; this cadence only shapes how soon
/// a new server is noticed, and it runs on the watch's thread, never the test's.
const READY: Duration = Duration::from_millis(20);
const SHELL: &str = "/bin/sh";
const STARTUP: Duration = Duration::from_secs(15);
/// How long a stop waits for the server to exit on its own before a kill.
const STOP: Duration = Duration::from_secs(5);
/// How long a `--version` probe may hold before it is killed.
const VERSION: Duration = Duration::from_secs(5);

/// What one fixture run is, so an evidence block can record it.
pub struct Scenario {
    /// The binary's own version line, when `--version` prints one. Set by the
    /// fixture's first start.
    pub binary: Option<String>,
    /// `<os>-<arch>`, for example `macos-aarch64`.
    pub platform: String,
    /// The fixture serves one local socket; nothing tunnels or reaches a network.
    pub transport: &'static str,
}

impl Scenario {
    /// One line for the evidence block: which platform, transport and server.
    pub fn line(&self) -> String {
        format!(
            "platform={} transport={} server={}",
            self.platform,
            self.transport,
            self.binary.as_deref().unwrap_or("no --version line")
        )
    }
}

/// What the watch of one server reports: a socket to connect to, or the exit of
/// the server that was to serve it.
enum Event {
    Ready,
    Exited,
}

/// A server this fixture started, beside the watch that reaps it.
struct Running {
    /// The notices the watcher posts: readiness first, then the exit.
    events: Receiver<Event>,
    /// The pid a stop signals; the watcher owns the `Child` itself.
    pid: u32,
    /// Reaps the server and posts its exit, so a stop never waits on the clock.
    watcher: thread::JoinHandle<()>,
}

impl Running {
    /// Stop only the child this fixture started.
    ///
    /// Termination first, then a wait on its exit, then a kill: the server may
    /// hold children of its own (a session's shell), and a server that exits on
    /// its own reaps them where a killed one leaves them. The kill is the
    /// stuck-run escape, sized so a test fails rather than hangs.
    fn stop(self) {
        // The watcher reaps the server as soon as it exits, so a finished
        // watcher means its pid may already name another process.
        if !self.watcher.is_finished() {
            // `std` has no terminate: the signal this sends is the convention
            // for "please exit", which is what the stop means.
            signal(self.pid, nix::sys::signal::SIGTERM);
            if !self.exited() {
                signal(self.pid, nix::sys::signal::SIGKILL);
            }
        }
        // A killed server is reaped by the watcher too, so nothing outlives this.
        let _ = self.watcher.join();
    }

    /// Blocks until the watch reports the exit, with `STOP` only bounding a
    /// server that holds past the signal it was sent.
    fn exited(&self) -> bool {
        let deadline = Instant::now() + STOP;
        loop {
            let Some(left) = deadline.checked_duration_since(Instant::now()) else {
                return false;
            };
            match self.events.recv_timeout(left) {
                Ok(Event::Exited) => return true,
                // A readiness notice can lose the race to a stop, and the exit
                // is still to come.
                Ok(Event::Ready) => {}
                Err(_) => return false,
            }
        }
    }
}

// A fixture owner must stop and reap its child before the root is removed.
pub struct RexFixture {
    running: Option<Running>,
    /// The private root: configuration, state, home, temporary files and socket.
    pub dir: PathBuf,
    scenario: Scenario,
}

impl RexFixture {
    pub fn new() -> Self {
        let parent = std::env::var_os(TMPDIR)
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        assert!(
            parent.is_dir(),
            "{TMPDIR} or the temporary directory must already exist"
        );
        // The client compares the endpoint the server reports with the socket
        // path it was given, so both must be the same string. A symlinked
        // parent (`/var` on macOS) would not be.
        let parent = fs::canonicalize(parent).unwrap();
        let dir = parent.join(format!(
            "rx{:x}-{:x}-{:x}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .subsec_nanos(),
            NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed)
        ));
        let mut builder = DirBuilder::new();
        builder.mode(0o700).create(&dir).unwrap();
        for name in ["cache", "config", "data", "home", "state", "tmp"] {
            let mut builder = DirBuilder::new();
            builder.mode(0o700).create(dir.join(name)).unwrap();
        }
        File::create(dir.join("init.lua")).unwrap();
        let fixture = Self {
            running: None,
            dir,
            scenario: Scenario {
                binary: None,
                platform: format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH),
                transport: "unix",
            },
        };
        assert!(
            fixture.socket().as_os_str().len() < 104,
            "fixture socket path too long for a Unix socket; set {TMPDIR} to a shorter parent"
        );
        fixture
    }

    /// The endpoint a client connects to, in the shape the catalog saves.
    pub fn address(&self) -> String {
        format!("unix://{}", self.socket().display())
    }

    /// The command a fixture child or probe starts under this root.
    pub fn command(&self, binary: impl AsRef<OsStr>, log: impl AsRef<Path>) -> Command {
        let log = File::create(self.dir.join(log)).unwrap();
        let mut command = new_command(binary);
        command
            .env_clear()
            .env("CFFIXED_USER_HOME", self.dir.join("home"))
            .env("HOME", self.dir.join("home"))
            .env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin")
            .env("REX_AUTOSTART", "0")
            .env("REX_CONFIG", self.config())
            .env("SHELL", SHELL)
            .env("TMPDIR", self.dir.join("tmp"))
            .env("XDG_CACHE_HOME", self.dir.join("cache"))
            .env("XDG_CONFIG_HOME", self.dir.join("config"))
            .env("XDG_DATA_HOME", self.dir.join("data"))
            .env("XDG_RUNTIME_DIR", &self.dir)
            .env("XDG_STATE_HOME", self.dir.join("state"))
            .current_dir(&self.dir)
            .stdin(Stdio::null())
            .stdout(log.try_clone().unwrap())
            .stderr(log);
        command
    }

    pub fn config(&self) -> PathBuf {
        self.dir.join("init.lua")
    }

    /// Stop this fixture's server without keeping its state, then start a new
    /// one on the same private root and socket.
    pub fn restart(&mut self) {
        self.stop();
        self.start();
    }

    pub fn scenario(&self) -> &Scenario {
        &self.scenario
    }

    pub fn socket(&self) -> PathBuf {
        self.dir.join("server.sock")
    }

    /// Start this fixture's server and wait until it serves the socket. A fresh
    /// fixture is asked not to restore a previous run's state.
    pub fn start(&mut self) {
        self.start_with(false);
    }

    /// Start this fixture's server so it saves the state it holds when it stops
    /// cleanly, and restores the state an earlier server on this root saved.
    ///
    /// An isolated server started with `--restore=true` writes a snapshot on a
    /// clean stop and starts the saved blocks again on the next start; a server
    /// started with `--restore=false` neither loads nor saves one.
    pub fn start_restoring(&mut self) {
        self.start_with(true);
    }

    /// The one place that starts a server, so `--restore` is the only difference
    /// between a fresh fixture and a restoring one.
    fn start_with(&mut self, restore: bool) {
        let restore = if restore {
            "--restore=true"
        } else {
            "--restore=false"
        };
        assert!(self.running.is_none(), "the fixture is already running");
        let binary = rex_binary();
        let version = self.binary_version(&binary);
        self.scenario.binary = version;
        let child = self
            .command(&binary, "server.log")
            .args(["server", "run", "--listen"])
            .arg(self.socket())
            .arg("--state-dir")
            .arg(self.dir.join("state"))
            .args([restore, "--no-fs", "--config"])
            .arg(self.config())
            .spawn()
            .unwrap();
        let pid = child.id();
        let socket = self.socket();
        let (events, watched) = mpsc::channel();
        let watcher = thread::spawn(move || watch(child, socket, events));
        self.running = Some(Running {
            events: watched,
            pid,
            watcher,
        });
        self.wait_for_listening();
    }

    /// Stop only the child this fixture started, and unlink the socket it owned.
    pub fn stop(&mut self) {
        if let Some(running) = self.running.take() {
            running.stop();
        }
        // A killed server cannot unlink its socket, and the path is this
        // fixture's own inside its private root.
        let _ = fs::remove_file(self.socket());
    }

    /// Waits for the server to serve its socket, completing on the watch's
    /// notice: `STARTUP` only bounds a server that never serves it.
    fn wait_for_listening(&self) {
        let log = self.dir.join("server.log");
        let running = self.running.as_ref().unwrap();
        eprintln!(
            "isolated rex server pid={} dir={}",
            running.pid,
            self.dir.display()
        );
        match running.events.recv_timeout(STARTUP) {
            Ok(Event::Ready) => {}
            Ok(Event::Exited) => panic!(
                "the rex server exited during startup; inspect {}",
                log.display()
            ),
            Err(_) => panic!(
                "the rex server served no socket within {}s; inspect {}",
                STARTUP.as_secs(),
                log.display()
            ),
        }
        // The client refuses a socket another principal can reach, so the
        // fixture restricts the socket it owns before any client connects.
        fs::set_permissions(self.socket(), fs::Permissions::from_mode(0o600)).unwrap();
    }

    /// A copy of the binary's own version, as the evidence block records the
    /// build.
    ///
    /// A probe that stalls holds a start before the fixture owns anything it
    /// could stop, so the report goes to a file under this root and the probe
    /// runs under `VERSION`, which only bounds a stuck binary.
    fn binary_version(&self, binary: &Path) -> Option<String> {
        let report = self.dir.join("version.log");
        let mut child = new_command(binary)
            .arg("--version")
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .stdin(Stdio::null())
            .stdout(Stdio::from(File::create(&report).ok()?))
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let pid = child.id();
        let (exited, exit) = mpsc::channel();
        let watcher = thread::spawn(move || {
            let _ = exited.send(child.wait().is_ok_and(|status| status.success()));
        });
        let served = match exit.recv_timeout(VERSION) {
            Ok(served) => served,
            Err(_) => {
                // A probe stuck past its bound is killed, which it cannot ignore.
                if !watcher.is_finished() {
                    signal(pid, nix::sys::signal::SIGKILL);
                }
                let _ = watcher.join();
                return None;
            }
        };
        let _ = watcher.join();
        if !served {
            return None;
        }
        first_line(&fs::read(&report).ok()?)
    }
}

impl Drop for RexFixture {
    fn drop(&mut self) {
        self.stop();
        let _ = fs::remove_dir_all(&self.dir);
    }
}

/// The absolute `rex` executable the live fixtures start.
pub fn rex_binary() -> PathBuf {
    explicit_binary(std::env::var_os(BINARY))
}

fn explicit_binary(value: Option<OsString>) -> PathBuf {
    let binary = PathBuf::from(
        value.unwrap_or_else(|| panic!("set {BINARY} to an explicit absolute rex executable")),
    );
    assert!(
        binary.is_absolute()
            && binary.is_file()
            && fs::metadata(&binary).unwrap().permissions().mode() & 0o111 != 0,
        "the explicit rex binary must be an absolute executable file"
    );
    binary
}

/// The first non-empty line of a version report.
fn first_line(stdout: &[u8]) -> Option<String> {
    std::str::from_utf8(stdout)
        .ok()?
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(str::to_owned)
}

/// Whether `path` already names a socket a server bound there.
fn is_socket(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_socket())
}

/// Watches one server for the fixture: waits for the socket it serves, then for
/// the server to exit, and posts each on `events`.
///
/// A socket's appearance and a child's exit are both outside what `std` blocks
/// on, so the readiness leg retries a cheap stat on this thread. What the test
/// waits on is the receive on the channel, and `STARTUP` bounds only a server
/// stuck before it serves.
fn watch(mut child: Child, socket: PathBuf, events: Sender<Event>) {
    let deadline = Instant::now() + STARTUP;
    loop {
        if is_socket(&socket) {
            let _ = events.send(Event::Ready);
            break;
        }
        // A server that exits before it serves is reported at once instead of at
        // the deadline.
        if child.try_wait().is_ok_and(|waited| waited.is_some()) {
            let _ = events.send(Event::Exited);
            return;
        }
        if Instant::now() >= deadline {
            break;
        }
        thread::sleep(READY);
    }
    // A server past its deadline is still reaped, so a stop sees its exit.
    let _ = child.wait();
    let _ = events.send(Event::Exited);
}

/// Sends `signal` to the child this fixture started, by the pid it was given.
#[cfg(unix)]
fn signal(pid: u32, signal: nix::sys::signal::Signal) {
    let _ = nix::sys::signal::kill(
        nix::unistd::Pid::from_raw(pid.try_into().unwrap_or(0)),
        signal,
    );
}

// Fixtures these tests execute are written by the shared ETXTBSY-safe writer,
// never by this process, which forks children from sibling test threads.
#[cfg(test)]
#[path = "executable.rs"]
#[expect(
    clippy::disallowed_methods,
    reason = "the shared fixture writer runs /bin/sh; rex fixtures are Unix-only"
)]
mod test_executable;

#[cfg(test)]
#[path = "rex/tests.rs"]
mod tests;
