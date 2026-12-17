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
    sync::atomic::{AtomicU64, Ordering},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

/// Names the absolute `rex` executable every live fixture starts.
pub const BINARY: &str = "SPACEPORT_REX_TEST_BINARY";
/// Overrides the parent of the fixture roots. A Unix socket path holds 103
/// bytes, fewer than some default temporary roots leave under it.
pub const TMPDIR: &str = "SPACEPORT_REX_TEST_TMPDIR";

static NEXT_FIXTURE: AtomicU64 = AtomicU64::new(0);

const SHELL: &str = "/bin/sh";
const STARTUP: Duration = Duration::from_secs(15);
/// How long a stop waits for the server to exit on its own before a kill.
const STOP: Duration = Duration::from_secs(5);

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

// A fixture owner must stop and reap its child before the root is removed.
pub struct RexFixture {
    child: Option<Child>,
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
            child: None,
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
        assert!(self.child.is_none(), "the fixture is already running");
        let binary = rex_binary();
        self.scenario.binary = binary_version(&binary);
        let child = self
            .command(&binary, "server.log")
            .args(["server", "run", "--listen"])
            .arg(self.socket())
            .arg("--state-dir")
            .arg(self.dir.join("state"))
            .args(["--restore=false", "--no-fs", "--config"])
            .arg(self.config())
            .spawn()
            .unwrap();
        self.child = Some(child);
        self.wait_for_listening();
    }

    /// Stop only the child this fixture started, and unlink the socket it owned.
    ///
    /// Termination first, then a bounded wait, then a kill: the server may hold
    /// children of its own (a session's shell), and a server that exits on its
    /// own reaps them where a killed one leaves them. The kill is the stuck-run
    /// escape, sized so a test fails rather than hangs.
    pub fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            // `std` has no terminate: the signal this sends is the convention
            // for "please exit", which is what the stop means.
            #[cfg(unix)]
            terminate(&child);
            #[cfg(unix)]
            let deadline = Instant::now() + STOP;
            #[cfg(unix)]
            while child.try_wait().is_ok_and(|waited| waited.is_none()) && Instant::now() < deadline
            {
                thread::sleep(STOP / 50);
            }
            let _ = child.kill();
            let _ = child.wait();
        }
        // A killed server cannot unlink its socket, and the path is this
        // fixture's own inside its private root.
        let _ = fs::remove_file(self.socket());
    }

    fn listening(&self) -> bool {
        fs::symlink_metadata(self.socket()).is_ok_and(|meta| meta.file_type().is_socket())
    }

    fn wait_for_listening(&mut self) {
        let log = self.dir.join("server.log");
        eprintln!(
            "isolated rex server pid={} dir={}",
            self.child.as_ref().unwrap().id(),
            self.dir.display()
        );
        let deadline = Instant::now() + STARTUP;
        loop {
            if self.listening() {
                break;
            }
            let child = self.child.as_mut().unwrap();
            assert!(
                child.try_wait().unwrap().is_none(),
                "the rex server exited during startup; inspect {}",
                log.display()
            );
            assert!(
                Instant::now() < deadline,
                "the rex server served no socket within {}s; inspect {}",
                STARTUP.as_secs(),
                log.display()
            );
            thread::sleep(Duration::from_millis(20));
        }
        // The client refuses a socket another principal can reach, so the
        // fixture restricts the socket it owns before any client connects.
        fs::set_permissions(self.socket(), fs::Permissions::from_mode(0o600)).unwrap();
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

/// A copy of the binary's own version, as the evidence block records the build.
fn binary_version(binary: &Path) -> Option<String> {
    let output = new_command(binary)
        .arg("--version")
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .stdin(Stdio::null())
        .output()
        .ok()?;
    output
        .status
        .success()
        .then_some(output.stdout.as_slice())
        .and_then(first_line)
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

/// Asks `child` to exit, the way a stop means it.
#[cfg(unix)]
fn terminate(child: &Child) {
    let _ = nix::sys::signal::kill(
        nix::unistd::Pid::from_raw(child.id().try_into().unwrap_or(0)),
        nix::sys::signal::SIGTERM,
    );
}

#[cfg(test)]
#[path = "rex/tests.rs"]
mod tests;
