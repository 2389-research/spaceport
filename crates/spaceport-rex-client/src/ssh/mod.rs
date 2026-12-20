// ABOUTME: Attach to a running Linux Rex over two independent OpenSSH sessions.
// ABOUTME: Bind the login before any control traffic and reap both children off the UI thread.
mod error;
#[cfg(test)]
#[allow(clippy::unwrap_used)] // 2026-12-14: broken test fixtures should fail the test.
mod tests;

use crate::{MAX_ROSTER_BYTES, control::Pin};
pub use error::Error;
use std::{
    io::{self, Read},
    os::{fd::OwnedFd, unix::net::UnixStream},
    process::{Child, Command, Stdio},
    sync::{
        Arc, Weak,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

const SETUP_TIMEOUT: Duration = Duration::from_secs(16);
const AUTH_TIMEOUT: Duration = Duration::from_secs(45);
const IO_TIMEOUT: Duration = Duration::from_secs(4);

pub struct Connection {
    pub guard: Guard,
    pub observer: UnixStream,
    pub pin: Vec<u8>,
    pub screens: UnixStream,
}

/// Drop to cancel both channels. No process wait runs on the dropping thread.
pub struct Guard {
    _cancel: mpsc::SyncSender<()>,
    setup: Arc<Setup>,
}

struct Setup {
    claimed: AtomicBool,
    deadline: Instant,
    pending: Weak<()>,
}

impl Setup {
    fn expired(&self) -> bool {
        self.pending.strong_count() == 0 || Instant::now() >= self.deadline
    }

    // Activation and expiry race for the same claim. Only the winner may
    // decide whether to keep the sessions. No other data crosses this flag.
    fn claim(&self) -> bool {
        !self.claimed.swap(true, Ordering::Relaxed)
    }

    fn wait(&self, cancel: mpsc::Receiver<()>) {
        while !self.claimed.load(Ordering::Relaxed) {
            if self.expired() && self.claim() {
                return;
            }
            let remaining = self.deadline.saturating_duration_since(Instant::now());
            let poll = remaining.min(Duration::from_millis(50));
            if !matches!(
                cancel.recv_timeout(poll),
                Err(mpsc::RecvTimeoutError::Timeout)
            ) {
                return;
            }
        }
        let _ = cancel.recv();
    }
}

struct Session(Child);

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

impl Guard {
    /// Own the streams one connection opened, so dropping the guard cancels
    /// them: `sessions` is dropped off the dropping thread once the guard goes
    /// or the setup deadline passes without [`Guard::activate`].
    pub fn own(
        sessions: impl Send + 'static,
        pending: Weak<()>,
        deadline: Instant,
    ) -> io::Result<Self> {
        let setup = Arc::new(Setup {
            claimed: AtomicBool::new(false),
            deadline,
            pending,
        });
        let watchdog = Arc::clone(&setup);
        let (send, receive) = mpsc::sync_channel(0);
        std::thread::Builder::new()
            .name("rex-connection".into())
            .spawn(move || {
                watchdog.wait(receive);
                drop(sessions);
            })?;
        Ok(Self {
            _cancel: send,
            setup,
        })
    }

    /// Call once after both control channels and the initial roster pass verification.
    /// Keep the request owner alive through this call. Afterwards only guard drop cancels.
    pub fn activate(&self) -> Result<(), Error> {
        if self.setup.expired() || !self.setup.claim() {
            return Err(Error::SetupEnded);
        }
        Ok(())
    }
}

/// Accept an explicit SSH alias, host or user@host, without command-line options.
pub fn valid_target(target: &str) -> bool {
    let valid = |part: &str| {
        part.as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphanumeric)
            && part
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
    };
    target.len() <= 1024
        && match target.split_once('@') {
            Some((user, host)) => valid(user) && valid(host),
            None => valid(target),
        }
}

/// The only Linux listener accepted for a given SSH login.
pub fn endpoint(uid: u32) -> String {
    format!("unix:///run/user/{uid}/rex/server.sock")
}

/// Call on a blocking worker. Dropping the request owner cancels setup.
/// Authenticate both channels against the pin before activating the guard.
pub fn connect_pending(target: &str, pending: Weak<()>) -> Result<Connection, Error> {
    if !valid_target(target) {
        return Err(Error::InvalidTarget);
    }
    if pending.strong_count() == 0 {
        return Err(Error::SetupEnded);
    }
    let started = Instant::now();
    let (mut observer, a) = spawn(command(target))?;
    let (mut screens, b) = spawn(command(target))?;
    let guard = Guard::own([a, b], pending, started + AUTH_TIMEOUT)?;
    let pin = read_pair(&mut observer, &mut screens, started + SETUP_TIMEOUT)?;
    Ok(Connection {
        guard,
        observer,
        pin,
        screens,
    })
}

fn command(target: &str) -> Command {
    let mut ssh = spaceport_client::new_command("/usr/bin/ssh");
    ssh.arg("-T");
    for option in [
        "BatchMode=yes",
        "StrictHostKeyChecking=yes",
        "UpdateHostKeys=no",
        "VerifyHostKeyDNS=no",
        "NoHostAuthenticationForLocalhost=no",
        "ForwardAgent=no",
        "ForwardX11=no",
        "ControlMaster=no",
        "ControlPath=none",
        "PermitLocalCommand=no",
        "ClearAllForwardings=yes",
        "ForkAfterAuthentication=no",
        "ConnectTimeout=8",
        "ServerAliveInterval=5",
        "ServerAliveCountMax=2",
    ] {
        ssh.args(["-o", option]);
    }
    // Only the fixed, embedded program reaches the remote shell.
    let script = include_str!("connect.sh").replace('\'', "'\\''");
    ssh.args(["--", target]).arg(format!(
        "exec /bin/bash -c '{script}' rex-ssh {MAX_ROSTER_BYTES}"
    ));
    ssh
}

fn spawn(mut command: Command) -> io::Result<(UnixStream, Session)> {
    let (stream, child) = UnixStream::pair()?;
    stream.set_write_timeout(Some(IO_TIMEOUT))?;
    let process = command
        .stdin(OwnedFd::from(child.try_clone()?))
        .stdout(OwnedFd::from(child))
        .stderr(Stdio::null())
        .spawn()?;
    Ok((stream, Session(process)))
}

// A per-read timeout alone permits a slow trickle to hold setup open forever.
fn read_exact(stream: &mut UnixStream, mut buf: &mut [u8], deadline: Instant) -> io::Result<()> {
    while !buf.is_empty() {
        let timeout = deadline
            .checked_duration_since(Instant::now())
            .ok_or(io::ErrorKind::TimedOut)?;
        stream.set_read_timeout(Some(timeout))?;
        let n = stream.read(buf)?;
        if n == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        buf = &mut buf[n..];
    }
    Ok(())
}

fn read_pair(
    observer: &mut UnixStream,
    screens: &mut UnixStream,
    deadline: Instant,
) -> Result<Vec<u8>, Error> {
    let (pin, peer) = read_pin(observer, deadline)?;
    if read_pin(screens, deadline)?.1 != peer {
        return Err(Error::Identity);
    }
    Ok(pin)
}

fn read_pin(stream: &mut UnixStream, deadline: Instant) -> Result<(Vec<u8>, Pin), Error> {
    let mut prefix = [0; 8];
    read_exact(stream, &mut prefix, deadline)?;
    let size = str::from_utf8(&prefix)
        .ok()
        .filter(|s| s.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|s| s.parse::<usize>().ok())
        .filter(|&size| size <= MAX_ROSTER_BYTES)
        .ok_or(Error::Identity)?;
    let mut bytes = vec![0; size];
    read_exact(stream, &mut bytes, deadline)?;
    stream.set_read_timeout(Some(IO_TIMEOUT))?;
    let mut fields = str::from_utf8(&bytes)
        .map_err(|_| Error::Identity)?
        .splitn(4, '\n');
    let account = fields.next().ok_or(Error::Identity)?;
    let uid = fields.next().ok_or(Error::Identity)?;
    let gid = fields.next().ok_or(Error::Identity)?;
    let pin = fields.next().ok_or(Error::Identity)?.as_bytes();
    let peer = Pin::decode(pin).map_err(|e| Error::InvalidPin(Box::new(e)))?;
    let user = peer.principal.uid.ok_or(Error::Identity)?;
    let group = peer.principal.gid.ok_or(Error::Identity)?;
    if peer.account != account
        || user.to_string() != uid
        || group.to_string() != gid
        || peer.endpoint != endpoint(user)
    {
        return Err(Error::Identity);
    }
    Ok((pin.to_vec(), peer))
}

/// Reopen one passive stream without replacing the healthy observer.
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) fn screen(
    target: &str,
    expected: &Pin,
    pending: Weak<()>,
) -> Result<(UnixStream, Guard), Error> {
    if !valid_target(target) {
        return Err(Error::InvalidTarget);
    }
    if pending.strong_count() == 0 {
        return Err(Error::SetupEnded);
    }
    let started = Instant::now();
    let (mut stream, child) = spawn(command(target))?;
    let guard = Guard::own(child, pending, started + AUTH_TIMEOUT)?;
    if read_pin(&mut stream, started + SETUP_TIMEOUT)?.1 != *expected {
        return Err(Error::Identity);
    }
    Ok((stream, guard))
}
