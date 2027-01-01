//! Local forwards of a saved SSH host's listening ports. A worker thread owns
//! one SSH child per forward. On Unix that child is a private `ssh -N` master,
//! and the worker asks it for the local listener with `ssh -O forward -L`;
//! that request succeeds only once this master itself holds the port, so a
//! forward is never reported for a port some other local process took first.
//! On Windows OpenSSH has no control master, so the worker runs one direct
//! `ssh -N -L` child and waits for its [`ssh::FORWARD_READY`] line. Nothing
//! reconnects; a forward that ends stays ended until someone starts it again.
//! Callers name the remote port, so this knows nothing of how that port was
//! found.
#[cfg(unix)]
use crate::control_dir::{ControlDir, control_path};
use crate::{Error, Result, catalog::validate_target, ssh};
use std::io::Read;
#[cfg(any(windows, test))]
use std::io::{BufRead as _, BufReader};
#[cfg(unix)]
use std::path::Path;
use std::{
    net::{IpAddr, Ipv4Addr, TcpListener},
    num::NonZeroU16,
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex, MutexGuard, PoisonError, mpsc},
    thread,
    time::{Duration, Instant},
};

/// What a forward's worker reports: at most one `Listening`, then at most one
/// `Ended`. A forward stopped by its owner reports nothing more.
#[derive(Debug)]
pub enum ForwardEvent {
    /// This forward's own SSH listens on `127.0.0.1:<local_port>`.
    Listening { local_port: u16 },
    /// SSH exited, or never listened; it has been killed and reaped.
    Ended(Error),
}

/// The local port tried first for `remote`: the same number, except that a
/// privileged port moves up by 10000 (80 becomes 10080) so no local privilege
/// is needed. Orca's port forwarding remaps the same way.
pub fn preferred_local_port(remote: NonZeroU16) -> u16 {
    match remote.get() {
        port @ ..1024 => port + 10000,
        port => port,
    }
}

/// SSH connects within `ConnectTimeout` and authenticates without prompting,
/// so a master that has not opened its control socket by now never will.
#[cfg(unix)]
const READY_TIMEOUT: Duration = Duration::from_secs(30);
/// Asking a running master for a listener is local and quick.
#[cfg(unix)]
const FORWARD_TIMEOUT: Duration = Duration::from_secs(10);
#[cfg(unix)]
const STARTING_POLL: Duration = Duration::from_millis(50);
/// The bound on how long a listening forward waits without re-reading its
/// master. The master's standard output closing is the fast path; this bounds
/// the wait when no close is reported, such as a pipe a descendant of the
/// master inherited and kept open.
#[cfg(unix)]
const LISTENING_POLL: Duration = Duration::from_millis(250);
/// How long an already-exited master's stderr drain may take to deliver its
/// bounded tail for OpenSSH < 8.7 option-rejection classification.
#[cfg(unix)]
const STDERR_TIMEOUT: Duration = Duration::from_secs(2);

/// SSH connects, authenticates, and binds within its own `ConnectTimeout`.
#[cfg(windows)]
const DIRECT_READY_TIMEOUT: Duration = Duration::from_secs(15);
/// How often a direct worker checks its child for an exit or a stop.
#[cfg(any(windows, test))]
const DIRECT_POLL: Duration = Duration::from_millis(50);
/// Under `-N`, SSH's stdout carries only the readiness line, perhaps after
/// whatever the user's shell prints when it runs `LocalCommand`.
#[cfg(any(windows, test))]
const DIRECT_READY_OUTPUT: u64 = 64 * 1024;

/// The SSH child, shared so its owner can kill it at once while the worker
/// alone waits for it. Neither side holds the lock across a blocking call.
#[derive(Default)]
struct Slot {
    stopped: bool,
    child: Option<Child>,
}

fn lock(slot: &Mutex<Slot>) -> MutexGuard<'_, Slot> {
    slot.lock().unwrap_or_else(PoisonError::into_inner)
}

/// One running forward. Dropping it stops the forward.
pub struct PortForward {
    slot: Arc<Mutex<Slot>>,
    events: mpsc::Receiver<ForwardEvent>,
    #[cfg(any(test, feature = "test-support"))]
    _reaper: Option<mpsc::Sender<()>>,
}

#[cfg(unix)]
impl PortForward {
    /// Forwards `remote_port` on `target`, dialling the remote's `address`
    /// (`localhost` when None), to a local port. `preferred` is the local port
    /// tried first, when there is one. Returns at once: running SSH and
    /// choosing the port happen on a worker thread.
    pub fn start(
        target: &str,
        remote_port: NonZeroU16,
        address: Option<IpAddr>,
        preferred: Option<u16>,
    ) -> Result<Self> {
        validate_target(target)?;
        let (master_target, forward_target) = (target.to_owned(), target.to_owned());
        Self::start_with_master(
            preferred,
            READY_TIMEOUT,
            move |socket, fork_after_auth| {
                master_command_with(&master_target, socket, fork_after_auth)
            },
            move |socket, local_port| {
                forward_command(
                    &forward_target,
                    socket,
                    local_port,
                    address,
                    remote_port.get(),
                )
            },
        )
    }

    #[cfg(test)]
    fn start_with(
        preferred: Option<u16>,
        ready_timeout: Duration,
        master: impl FnOnce(&Path) -> Command + Send + 'static,
        forward: impl Fn(&Path, u16) -> Command + Send + 'static,
    ) -> Result<Self> {
        let mut master = Some(master);
        Self::start_with_master(
            preferred,
            ready_timeout,
            move |socket, _fork_after_auth| match master.take() {
                Some(build) => build(socket),
                None => Command::new("/nonexistent/herdr-test-ssh-unexpected-retry"),
            },
            forward,
        )
    }

    fn start_with_master(
        preferred: Option<u16>,
        ready_timeout: Duration,
        master: impl FnMut(&Path, bool) -> Command + Send + 'static,
        forward: impl Fn(&Path, u16) -> Command + Send + 'static,
    ) -> Result<Self> {
        let slot = Arc::new(Mutex::new(Slot::default()));
        // Two events at most, so the worker never blocks on a slow owner.
        let (sender, events) = mpsc::sync_channel(2);
        let shared = slot.clone();
        thread::Builder::new()
            .name("herdr-port-forward".into())
            .spawn(move || {
                let result = run(&shared, preferred, ready_timeout, master, forward, &sender);
                if let Err(error) = result {
                    let _ = sender.try_send(ForwardEvent::Ended(error));
                }
            })?;
        Ok(Self {
            slot,
            events,
            #[cfg(any(test, feature = "test-support"))]
            _reaper: None,
        })
    }
}

#[cfg(windows)]
impl PortForward {
    /// Forwards `remote_port` on `target`, dialling the remote's `address`
    /// (`localhost` when None), to a local port. `preferred` is the local port
    /// tried first, when there is one. Returns at once: running SSH and
    /// choosing the port happen on a worker thread.
    pub fn start(
        target: &str,
        remote_port: NonZeroU16,
        address: Option<IpAddr>,
        preferred: Option<u16>,
    ) -> Result<Self> {
        validate_target(target)?;
        let target = target.to_owned();
        Self::start_direct_with(preferred, DIRECT_READY_TIMEOUT, move |local_port| {
            ssh::forward_command(&target, local_port, address, remote_port.get())
        })
    }
}

#[cfg(any(windows, test))]
impl PortForward {
    fn start_direct_with(
        preferred: Option<u16>,
        ready_timeout: Duration,
        command: impl Fn(u16) -> Result<Command> + Send + 'static,
    ) -> Result<Self> {
        let slot = Arc::new(Mutex::new(Slot::default()));
        // Two events at most, so the worker never blocks on a slow owner.
        let (sender, events) = mpsc::sync_channel(2);
        let shared = slot.clone();
        thread::Builder::new()
            .name("herdr-port-forward".into())
            .spawn(move || {
                let result = run_direct(&shared, preferred, ready_timeout, command, &sender);
                if let Err(error) = result {
                    let _ = sender.try_send(ForwardEvent::Ended(error));
                }
            })?;
        Ok(Self {
            slot,
            events,
            #[cfg(any(test, feature = "test-support"))]
            _reaper: None,
        })
    }
}

impl PortForward {
    /// The worker's next report, without waiting.
    pub fn try_event(&self) -> Option<ForwardEvent> {
        self.events.try_recv().ok()
    }

    /// Whether the SSH child still runs, so a listener it reported is still
    /// its own. Never blocks; it does not wait for the worker to report the
    /// end.
    pub fn alive(&self) -> bool {
        matches!(master(&self.slot), Master::Running)
    }

    /// Kills the SSH child without waiting for it; the worker reaps it. Safe
    /// on the UI thread and while quitting, when the worker may never run
    /// again.
    pub fn stop(&self) {
        let mut slot = lock(&self.slot);
        slot.stopped = true;
        if let Some(child) = &mut slot.child {
            // A child the worker already reaped is not signalled again.
            let _ = child.kill();
        }
    }
}

#[cfg(any(test, feature = "test-support"))]
impl PortForward {
    /// A forward around `child` whose worker has already reported `events`,
    /// for tests outside this crate. Dropping it stops the child as its worker
    /// would and reaps it on a thread of its own.
    pub fn fixture(child: Option<Child>, events: impl IntoIterator<Item = ForwardEvent>) -> Self {
        let slot = Arc::new(Mutex::new(Slot {
            stopped: false,
            child,
        }));
        let (sender, receiver) = mpsc::channel();
        for event in events {
            let _ = sender.send(event);
        }
        let (reap, reaping) = mpsc::channel();
        let shared = slot.clone();
        let _ = thread::Builder::new()
            .name("herdr-forward-fixture-reaper".into())
            .spawn(move || {
                let _ = reaping.recv();
                let child = lock(&shared).child.take();
                if let Some(mut child) = child {
                    let _ = child.wait();
                }
            });
        Self {
            slot,
            events: receiver,
            _reaper: Some(reap),
        }
    }
}

impl Drop for PortForward {
    fn drop(&mut self) {
        self.stop();
    }
}

enum Master {
    Running,
    Stopped,
    Ended(Error),
}

fn master(slot: &Mutex<Slot>) -> Master {
    let mut slot = lock(slot);
    let Slot { stopped, child } = &mut *slot;
    match child {
        Some(child) if !*stopped => match child.try_wait() {
            Ok(None) => Master::Running,
            Ok(Some(status)) => Master::Ended(Error::ForwardExit(status)),
            Err(error) => Master::Ended(Error::Io(error)),
        },
        _ => Master::Stopped,
    }
}

#[cfg(unix)]
fn spawn_exit_watcher(mut output: std::process::ChildStdout, wake: mpsc::Sender<()>) -> Result<()> {
    thread::Builder::new()
        .name("herdr-forward-exit".into())
        .spawn(move || {
            let mut scratch = [0; 64];
            // Reads until true EOF. A signal-interrupted read is retried,
            // not treated as the end: a wake sent early would be consumed
            // while the master still runs, and the real exit would then
            // have no reader left to report it.
            loop {
                match output.read(&mut scratch) {
                    Ok(0) => break,
                    Ok(_) => {}
                    Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
                    Err(_) => break,
                }
            }
            let _ = wake.send(());
        })
        .map(|_| ())
        .map_err(Error::ForwardSpawn)
}

/// Whether `ssh` rejected `ForkAfterAuthentication` as an unknown option
/// (OpenSSH before 8.7). Checked against a bounded stderr tail only; stderr
/// text is never retained, logged, or shown.
#[cfg(unix)]
fn unsupported_fork_after_auth(stderr: &[u8]) -> bool {
    String::from_utf8_lossy(stderr).lines().any(|line| {
        let lower = line.to_ascii_lowercase();
        lower.contains("bad configuration option") && lower.contains("forkafterauthentication")
    })
}

#[cfg(unix)]
enum Ready {
    Listening {
        wake: mpsc::Sender<()>,
        woken: mpsc::Receiver<()>,
    },
    Stopped,
    Ended(Error),
}

#[cfg(unix)]
enum WaitReady {
    Ready,
    Stopped,
    Ended(Error),
}

#[cfg(unix)]
fn wait_ready(
    slot: &Mutex<Slot>,
    socket: &Path,
    deadline: Instant,
    woken: &mpsc::Receiver<()>,
) -> WaitReady {
    loop {
        match master(slot) {
            Master::Running => {}
            Master::Stopped => return WaitReady::Stopped,
            Master::Ended(error) => return WaitReady::Ended(error),
        }
        if socket.exists() {
            return WaitReady::Ready;
        }
        let Some(left) = deadline.checked_duration_since(Instant::now()) else {
            return WaitReady::Ended(Error::ForwardTimeout);
        };
        let _ = woken.recv_timeout(left.min(STARTING_POLL));
    }
}

/// Starts the forward's master and waits for its control socket. If OpenSSH
/// before 8.7 rejects `-o ForkAfterAuthentication=no` before dialing, retries
/// once without that option (those versions do not support it in ssh_config
/// either).
#[cfg(unix)]
fn start_master(
    slot: &Mutex<Slot>,
    ready_timeout: Duration,
    socket: &Path,
    mut master_command: impl FnMut(&Path, bool) -> Command,
    mut spawn_watcher: impl FnMut(std::process::ChildStdout, mpsc::Sender<()>) -> Result<()>,
) -> Result<Ready> {
    let deadline = Instant::now() + ready_timeout;
    let mut fork_after_auth = true;
    loop {
        if lock(slot).stopped {
            return Ok(Ready::Stopped);
        }
        // Stderr can carry banners or secrets; it is drained into a bounded
        // tail only to detect an unsupported ForkAfterAuthentication option on
        // OpenSSH < 8.7, and never retained, logged, or shown.
        let mut child = master_command(socket, fork_after_auth)
            .stdin(Stdio::null())
            // Piped only to hear the master end: closing it is the one
            // notification a child process gives this one. Nothing reads what
            // it writes.
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(Error::ForwardSpawn)?;
        let output = child.stdout.take();
        let stderr = child.stderr.take();
        // A stop that came while spawning is seen by the checks below.
        lock(slot).child = Some(child);
        let (wake, woken) = mpsc::channel();
        if let Some(output) = output
            && let Err(error) = spawn_watcher(output, wake.clone())
        {
            drop(wake);
            discard_child(slot);
            return Err(error);
        }
        let stderr = match stderr {
            Some(stderr) => match ssh::drain_stderr(stderr) {
                Ok(rx) => Some(rx),
                Err(Error::Io(io)) => {
                    drop(wake);
                    discard_child(slot);
                    return Err(Error::ForwardSpawn(io));
                }
                Err(error) => {
                    drop(wake);
                    discard_child(slot);
                    return Err(error);
                }
            },
            None => None,
        };
        match wait_ready(slot, socket, deadline, &woken) {
            WaitReady::Ready => return Ok(Ready::Listening { wake, woken }),
            WaitReady::Stopped => {
                drop(wake);
                discard_child(slot);
                return Ok(Ready::Stopped);
            }
            WaitReady::Ended(Error::ForwardExit(status))
                if fork_after_auth && status.code() == Some(255) =>
            {
                drop(wake);
                discard_child(slot);
                let tail = stderr
                    .and_then(|rx| rx.recv_timeout(STDERR_TIMEOUT).ok())
                    .unwrap_or_default();
                if unsupported_fork_after_auth(&tail) {
                    tracing::info!(
                        category = "forward",
                        "ssh rejected ForkAfterAuthentication; retrying forward master without it"
                    );
                    fork_after_auth = false;
                    continue;
                }
                return Ok(Ready::Ended(Error::ForwardExit(status)));
            }
            WaitReady::Ended(error) => {
                drop(wake);
                discard_child(slot);
                return Ok(Ready::Ended(error));
            }
        }
    }
}

#[cfg(unix)]
fn run(
    slot: &Mutex<Slot>,
    preferred: Option<u16>,
    ready_timeout: Duration,
    master_command: impl FnMut(&Path, bool) -> Command,
    forward_command: impl Fn(&Path, u16) -> Command,
    events: &mpsc::SyncSender<ForwardEvent>,
) -> Result<()> {
    run_with(
        slot,
        preferred,
        ready_timeout,
        master_command,
        forward_command,
        events,
        spawn_exit_watcher,
    )
}

#[cfg(unix)]
fn run_with(
    slot: &Mutex<Slot>,
    preferred: Option<u16>,
    ready_timeout: Duration,
    master_command: impl FnMut(&Path, bool) -> Command,
    forward_command: impl Fn(&Path, u16) -> Command,
    events: &mpsc::SyncSender<ForwardEvent>,
    spawn_watcher: impl FnMut(std::process::ChildStdout, mpsc::Sender<()>) -> Result<()>,
) -> Result<()> {
    if lock(slot).stopped {
        return Ok(());
    }
    // Dropped last, after the master that listens in it is reaped.
    let dir = ControlDir::create("herdr-fwd").map_err(Error::ForwardControl)?;
    let socket = dir.socket();
    let ended = match start_master(slot, ready_timeout, &socket, master_command, spawn_watcher)? {
        Ready::Listening { wake, woken } => {
            let ended = supervise(slot, preferred, &socket, forward_command, events, &woken);
            // Held until the wait is over, so a closed pipe is the only wake
            // it can have and a disconnect never has to stand for one.
            drop(wake);
            discard_child(slot);
            ended
        }
        Ready::Stopped => None,
        Ready::Ended(error) => Some(error),
    };
    if let Some(error) = ended {
        let _ = events.try_send(ForwardEvent::Ended(error));
    }
    Ok(())
}

/// Asks a ready master for a listener, then watches it. Returns why the
/// forward ended, or `None` once its owner stopped it.
#[cfg(unix)]
fn supervise(
    slot: &Mutex<Slot>,
    preferred: Option<u16>,
    socket: &Path,
    forward_command: impl Fn(&Path, u16) -> Command,
    events: &mpsc::SyncSender<ForwardEvent>,
    woken: &mpsc::Receiver<()>,
) -> Option<Error> {
    // The preferred port, then one the system picks. Either can be taken by
    // another process first; the master then refuses it rather than this
    // forward reporting someone else's listener.
    let mut refused = None;
    let attempts = if preferred.is_some() { 2 } else { 1 };
    for attempt in 0..attempts {
        let local_port = match (attempt, preferred) {
            (0, Some(port)) => port,
            _ => match system_port() {
                Ok(port) => port,
                Err(error) => return Some(error),
            },
        };
        let request = ssh::run(
            &mut forward_command(socket, local_port),
            FORWARD_TIMEOUT,
            || lock(slot).stopped,
        );
        match request {
            Ok((status, _)) if status.success() => {
                let _ = events.try_send(ForwardEvent::Listening { local_port });
                refused = None;
                break;
            }
            Ok((status, _)) => refused = Some(Error::ForwardRefused(status)),
            Err(Error::Ssh(ssh::Error::Cancelled)) => return None,
            Err(error) => return Some(error),
        }
        match master(slot) {
            Master::Running => {}
            Master::Stopped => return None,
            Master::Ended(error) => return Some(error),
        }
    }
    if refused.is_some() {
        return refused;
    }
    loop {
        match master(slot) {
            Master::Running => {}
            Master::Stopped => return None,
            Master::Ended(error) => return Some(error),
        }
        // The master's standard output closing wakes this thread the moment it
        // exits; the wait is also bounded so a close no wake reported (a pipe
        // a descendant inherited, a lost notification) still ends the forward
        // inside the caller's own horizon rather than a 30 s one.
        let _ = woken.recv_timeout(LISTENING_POLL);
    }
}

/// What waiting for a direct child's readiness line found.
#[cfg(any(windows, test))]
#[derive(Debug)]
enum DirectReady {
    Listening,
    Stopped,
    Failed(Error),
}

/// Spawns the direct child, waits for its readiness line, then watches it.
/// Returns why the forward ended, or None once its owner stopped it.
#[cfg(any(windows, test))]
fn supervise_direct(
    slot: &Mutex<Slot>,
    preferred: Option<u16>,
    ready_timeout: Duration,
    command: impl Fn(u16) -> Result<Command>,
    events: &mpsc::SyncSender<ForwardEvent>,
) -> Option<Error> {
    let mut preferred = preferred;
    loop {
        if lock(slot).stopped {
            return None;
        }
        let local_port = match free_port(preferred) {
            Ok(port) => port,
            Err(error) => return Some(error),
        };
        let mut built = match command(local_port) {
            Ok(command) => command,
            Err(error) => return Some(error),
        };
        let mut child = match built
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
        {
            Ok(child) => child,
            Err(error) => return Some(Error::ForwardSpawn(error)),
        };
        let stdout = child.stdout.take();
        // A stop that came while spawning is seen by the ready checks below.
        lock(slot).child = Some(child);
        let outcome = match stdout {
            Some(stdout) => ready(|| master(slot), stdout, Instant::now() + ready_timeout),
            None => DirectReady::Failed(Error::ForwardSpawn(std::io::Error::other(
                "no ssh stdout pipe", // i18n: data
            ))),
        };
        match outcome {
            DirectReady::Listening => {
                let _ = events.try_send(ForwardEvent::Listening { local_port });
                break;
            }
            DirectReady::Stopped => return None,
            DirectReady::Failed(Error::ForwardExit(_))
                if preferred.is_some() && !lock(slot).stopped =>
            {
                // Someone took the preferred port meanwhile; try one the
                // system picks, as a direct child has no master to hold it.
                preferred = None;
                discard_child(slot);
            }
            DirectReady::Failed(error) => return Some(error),
        }
    }
    loop {
        match master(slot) {
            Master::Running => {}
            Master::Stopped => return None,
            Master::Ended(error) => return Some(error),
        }
        thread::sleep(DIRECT_POLL);
    }
}

/// Waits for a direct child to print [`ssh::FORWARD_READY`]. The port itself
/// is never probed: a process that bound it before SSH could would answer a
/// probe, and a page opened then would show that process instead. SSH prints
/// the line only once it holds the port.
#[cfg(any(windows, test))]
fn ready(
    mut state: impl FnMut() -> Master,
    stdout: impl Read + Send + 'static,
    deadline: Instant,
) -> DirectReady {
    let (sender, found) = mpsc::sync_channel(1);
    if let Err(error) = thread::Builder::new()
        .name("herdr-forward-ready".into())
        .spawn(move || {
            let heard = BufReader::new(stdout.take(DIRECT_READY_OUTPUT))
                .lines()
                .map_while(std::io::Result::ok)
                .any(|line| line.trim_end() == ssh::FORWARD_READY);
            let _ = sender.send(heard);
        })
    {
        return DirectReady::Failed(Error::ForwardSpawn(error));
    }
    let mut closed = false;
    loop {
        if closed {
            thread::sleep(DIRECT_POLL);
        } else {
            match found.recv_timeout(DIRECT_POLL) {
                Ok(true) => {
                    return match state() {
                        Master::Running => DirectReady::Listening,
                        Master::Stopped => DirectReady::Stopped,
                        Master::Ended(error) => DirectReady::Failed(error),
                    };
                }
                Ok(false) | Err(mpsc::RecvTimeoutError::Disconnected) => closed = true,
                Err(mpsc::RecvTimeoutError::Timeout) => {}
            }
        }
        match state() {
            Master::Running => {}
            Master::Stopped => return DirectReady::Stopped,
            Master::Ended(error) => return DirectReady::Failed(error),
        }
        if Instant::now() >= deadline {
            return DirectReady::Failed(Error::ForwardTimeout);
        }
    }
}

/// A loopback port the system considers free right now, `preferred` when it
/// is free and there is one.
#[cfg(any(windows, test))]
fn free_port(preferred: Option<u16>) -> Result<u16> {
    pick(preferred, loopback_port).map_err(Error::ForwardLocalPort)
}

/// `preferred` when `bind` takes it, else whatever port `bind(0)` gets.
#[cfg(any(windows, test))]
fn pick(
    preferred: Option<u16>,
    mut bind: impl FnMut(u16) -> std::io::Result<u16>,
) -> std::io::Result<u16> {
    match preferred.map(&mut bind) {
        Some(Ok(port)) => Ok(port),
        _ => bind(0),
    }
}

/// The loopback port `port` bound now, or a system-picked one when zero.
#[cfg(any(unix, windows))]
fn loopback_port(port: u16) -> std::io::Result<u16> {
    TcpListener::bind((Ipv4Addr::LOCALHOST, port))
        .and_then(|listener| listener.local_addr())
        .map(|address| address.port())
}

/// A loopback port the system considers free right now.
#[cfg(unix)]
fn system_port() -> Result<u16> {
    loopback_port(0).map_err(Error::ForwardLocalPort)
}

fn discard_child(slot: &Mutex<Slot>) {
    let child = lock(slot).child.take();
    if let Some(mut child) = child {
        let _ = child.kill();
        let _ = child.wait();
    }
}

#[cfg(any(windows, test))]
fn run_direct(
    slot: &Mutex<Slot>,
    preferred: Option<u16>,
    ready_timeout: Duration,
    command: impl Fn(u16) -> Result<Command>,
    events: &mpsc::SyncSender<ForwardEvent>,
) -> Result<()> {
    if lock(slot).stopped {
        return Ok(());
    }
    let error = supervise_direct(slot, preferred, ready_timeout, command, events);
    discard_child(slot);
    match error {
        Some(error) => Err(error),
        None => Ok(()),
    }
}

/// The forward's master: noninteractive like the bridge, its own connection
/// rather than any master of the user's (which would adopt the forward and
/// keep it after this child is killed), and a master only for this forward's
/// private socket. `ExitOnForwardFailure` stays off so a `LocalForward` or
/// `RemoteForward` from the user's config that is busy elsewhere cannot end it.
#[cfg(all(unix, test))]
fn master_command(target: &str, socket: &Path) -> Command {
    master_command_with(target, socket, true)
}

#[cfg(unix)]
fn master_command_with(target: &str, socket: &Path, fork_after_auth: bool) -> Command {
    let mut command = crate::environment::command("ssh");
    // The user's host key choice comes first, so it wins over the default.
    command.args(ssh::HostKeys::of(target).options()).args([
        "-N",
        "-T",
        "-o",
        "BatchMode=yes",
        "-o",
        "NumberOfPasswordPrompts=0",
        "-o",
        "StrictHostKeyChecking=yes",
        "-o",
        "ConnectTimeout=10",
        "-o",
        "ConnectionAttempts=1",
        "-o",
        "ServerAliveInterval=15",
        "-o",
        "ServerAliveCountMax=4",
        "-o",
        "ForwardX11=no",
        "-o",
        "ForwardAgent=no",
    ]);
    if fork_after_auth {
        command.args(["-o", "ForkAfterAuthentication=no"]);
    }
    command
        .args([
            "-o",
            "ExitOnForwardFailure=no",
            "-o",
            "ControlMaster=yes",
            "-o",
            "ControlPersist=no",
            "-o",
        ])
        .arg(control_path(socket))
        .args(["--", target]);
    command
}

/// Asks the master on `socket` to listen on loopback only. It exits 0 only
/// once that master holds the port.
#[cfg(unix)]
fn forward_command(
    target: &str,
    socket: &Path,
    local_port: u16,
    address: Option<IpAddr>,
    remote_port: u16,
) -> Command {
    let mut command = crate::environment::command("ssh");
    command
        .args(["-o", "BatchMode=yes", "-o"])
        .arg(control_path(socket))
        .args(["-O", "forward", "-L"])
        .arg(ssh::forward_spec(local_port, address, remote_port))
        .args(["--", target]);
    command
}

#[cfg(all(test, unix))]
#[allow(clippy::unwrap_used)]
mod tests;
