//! Local forwards of a saved SSH host's listening ports. A worker thread owns
//! one `ssh -N` master per forward, private to that forward, and asks it for
//! the local listener with `ssh -O forward -L`. That request succeeds only once
//! this master itself holds the port, so a forward is never reported for a
//! port some other local process took first. Nothing reconnects; a forward
//! that ends stays ended until someone starts it again. Callers name the
//! remote port, so this knows nothing of how that port was found.
#[cfg(unix)]
use crate::control_dir::{ControlDir, control_path};
use crate::{Error, Result, catalog::validate_target, ssh};
#[cfg(unix)]
use std::{
    io::Read as _,
    net::{Ipv4Addr, TcpListener},
    path::Path,
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex, MutexGuard, PoisonError, mpsc},
    thread,
    time::{Duration, Instant},
};
use std::{net::IpAddr, num::NonZeroU16};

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

/// The master, shared so its owner can kill it at once while the worker
/// alone waits for it. Neither side holds the lock across a blocking call.
#[cfg(unix)]
#[derive(Default)]
struct Slot {
    stopped: bool,
    child: Option<Child>,
}

#[cfg(unix)]
fn lock(slot: &Mutex<Slot>) -> MutexGuard<'_, Slot> {
    slot.lock().unwrap_or_else(PoisonError::into_inner)
}

/// One running forward. Dropping it stops the forward.
#[cfg(unix)]
pub struct PortForward {
    slot: Arc<Mutex<Slot>>,
    events: mpsc::Receiver<ForwardEvent>,
    #[cfg(any(test, feature = "test-support"))]
    _reaper: Option<mpsc::Sender<()>>,
}

/// No SSH child is ever spawned on Windows, so this type has no values.
#[cfg(windows)]
pub enum PortForward {}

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
        Self::start_with(
            preferred,
            READY_TIMEOUT,
            move |socket| master_command(&master_target, socket),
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

    fn start_with(
        preferred: Option<u16>,
        ready_timeout: Duration,
        master: impl FnOnce(&Path) -> Command + Send + 'static,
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

    /// The worker's next report, without waiting.
    pub fn try_event(&self) -> Option<ForwardEvent> {
        self.events.try_recv().ok()
    }

    /// Whether the master still runs, so a listener it reported is still its
    /// own. Never blocks; it does not wait for the worker to report the end.
    pub fn alive(&self) -> bool {
        matches!(master(&self.slot), Master::Running)
    }

    /// Kills the master without waiting for it; the worker reaps it. Safe on
    /// the UI thread and while quitting, when the worker may never run again.
    pub fn stop(&self) {
        let mut slot = lock(&self.slot);
        slot.stopped = true;
        if let Some(child) = &mut slot.child {
            // A child the worker already reaped is not signalled again.
            let _ = child.kill();
        }
    }
}

#[cfg(all(unix, any(test, feature = "test-support")))]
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

#[cfg(unix)]
impl Drop for PortForward {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(windows)]
impl PortForward {
    pub fn start(
        target: &str,
        _remote_port: NonZeroU16,
        _address: Option<IpAddr>,
        _preferred: Option<u16>,
    ) -> Result<Self> {
        validate_target(target)?;
        Err(ssh::Error::Unsupported.into())
    }

    pub fn try_event(&self) -> Option<ForwardEvent> {
        match *self {}
    }

    pub fn alive(&self) -> bool {
        match *self {}
    }

    pub fn stop(&self) {
        match *self {}
    }
}

#[cfg(unix)]
enum Master {
    Running,
    Stopped,
    Ended(Error),
}

#[cfg(unix)]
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
fn run(
    slot: &Mutex<Slot>,
    preferred: Option<u16>,
    ready_timeout: Duration,
    master_command: impl FnOnce(&Path) -> Command,
    forward_command: impl Fn(&Path, u16) -> Command,
    events: &mpsc::SyncSender<ForwardEvent>,
) -> Result<()> {
    if lock(slot).stopped {
        return Ok(());
    }
    // Dropped last, after the master that listens in it is reaped.
    let dir = ControlDir::create("herdr-fwd").map_err(Error::ForwardControl)?;
    let socket = dir.socket();
    // Stderr can carry banners or secrets; nothing reads it.
    let mut child = master_command(&socket)
        .stdin(Stdio::null())
        // Piped only to hear the master end: closing it is the one notification
        // a child process gives this one. Nothing reads what it writes.
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(Error::ForwardSpawn)?;
    let output = child.stdout.take();
    // A stop that came while spawning is seen by the first check below.
    lock(slot).child = Some(child);
    let (wake, woken) = mpsc::channel();
    if let Some(mut output) = output {
        let wake = wake.clone();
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
            .map_err(Error::ForwardSpawn)?;
    }
    let ended = supervise(
        slot,
        preferred,
        ready_timeout,
        &socket,
        forward_command,
        events,
        &woken,
    );
    // Held until the wait is over, so a closed pipe is the only wake it can
    // have and a disconnect never has to stand for one.
    drop(wake);
    let child = lock(slot).child.take();
    if let Some(mut child) = child {
        let _ = child.kill();
        let _ = child.wait();
    }
    if let Some(error) = ended {
        let _ = events.try_send(ForwardEvent::Ended(error));
    }
    Ok(())
}

/// Waits for the master, asks it for a listener, then watches it. Returns
/// why the forward ended, or `None` once its owner stopped it.
#[cfg(unix)]
fn supervise(
    slot: &Mutex<Slot>,
    preferred: Option<u16>,
    ready_timeout: Duration,
    socket: &Path,
    forward_command: impl Fn(&Path, u16) -> Command,
    events: &mpsc::SyncSender<ForwardEvent>,
    woken: &mpsc::Receiver<()>,
) -> Option<Error> {
    // The master opens its control socket only once it has authenticated.
    let deadline = Instant::now() + ready_timeout;
    loop {
        match master(slot) {
            Master::Running => {}
            Master::Stopped => return None,
            Master::Ended(error) => return Some(error),
        }
        if socket.exists() {
            break;
        }
        if Instant::now() >= deadline {
            return Some(Error::ForwardTimeout);
        }
        thread::sleep(STARTING_POLL);
    }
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

/// A loopback port the system considers free right now.
#[cfg(unix)]
fn system_port() -> Result<u16> {
    TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .and_then(|listener| listener.local_addr())
        .map(|address| address.port())
        .map_err(Error::ForwardLocalPort)
}

/// The forward's master: noninteractive like the bridge, its own connection
/// rather than any master of the user's (which would adopt the forward and
/// keep it after this child is killed), and a master only for this forward's
/// private socket. `ExitOnForwardFailure` stays off so a `LocalForward` or
/// `RemoteForward` from the user's config that is busy elsewhere cannot end it.
#[cfg(unix)]
fn master_command(target: &str, socket: &Path) -> Command {
    let mut command = crate::environment::command("ssh");
    // The user's host key choice comes first, so it wins over the default.
    command
        .args(ssh::HostKeys::of(target).options())
        .args([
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
