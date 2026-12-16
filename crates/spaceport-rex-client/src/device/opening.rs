// ABOUTME: Bound Rex discovery before the control channels have stop handles.
// ABOUTME: Cancel socket waits and reap listener helpers when a setup ends.
use crate::{Error, Result};
use nix::{
    errno::Errno,
    poll::{PollFd, PollFlags, poll},
};
use socket2::{SockAddr, Socket, Type};
use spaceport_client::wait;
use std::{
    io::{self, Read},
    net::{SocketAddr, TcpStream},
    os::fd::AsFd,
    process::Child,
    sync::{
        Weak,
        atomic::{AtomicUsize, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

const POLL: Duration = Duration::from_millis(50);
const DIAL_TIMEOUT: Duration = Duration::from_secs(4);

pub(crate) struct Opening {
    pub(super) pending: Weak<()>,
    pub(super) deadline: Instant,
}

// The system resolver and filesystem cannot cancel a blocked lookup. Keep a
// slot until it really exits, even if the caller has already moved on.
struct Lookup;

static LOOKUPS: AtomicUsize = AtomicUsize::new(0);

impl Drop for Lookup {
    fn drop(&mut self) {
        LOOKUPS.fetch_sub(1, Ordering::Relaxed);
    }
}

impl Opening {
    pub(crate) fn new(pending: Weak<()>) -> Self {
        Self {
            pending,
            deadline: Instant::now() + Duration::from_secs(45),
        }
    }

    pub(crate) fn check(&self) -> Result<()> {
        if self.pending.strong_count() == 0 || Instant::now() >= self.deadline {
            return Err(Error::Disconnected);
        }
        Ok(())
    }

    pub(crate) fn lookup<T: Send + 'static>(
        &self,
        work: impl FnOnce() -> Result<T> + Send + 'static,
    ) -> Result<T> {
        self.check()?;
        LOOKUPS
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |n| {
                (n < 8).then_some(n + 1)
            })
            .map_err(|_| Error::Disconnected)?;
        let slot = Lookup;
        let (tx, rx) = mpsc::sync_channel(1);
        std::thread::Builder::new()
            .name("rex-lookup".into())
            .spawn(move || {
                let result = work();
                drop(slot);
                let _ = tx.send(result);
            })?;
        loop {
            self.check()?;
            let timeout = POLL.min(self.deadline.saturating_duration_since(Instant::now()));
            match rx.recv_timeout(timeout) {
                Ok(result) => {
                    self.check()?;
                    return result;
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => return Err(Error::Disconnected),
                Err(mpsc::RecvTimeoutError::Timeout) => {}
            }
        }
    }

    fn ready(&self, fd: &impl AsFd, events: PollFlags, deadline: Instant) -> Result<()> {
        let mut fds = [PollFd::new(fd.as_fd(), events)];
        loop {
            self.check()?;
            let Some(remaining) = deadline.checked_duration_since(Instant::now()) else {
                return Err(io::Error::from(io::ErrorKind::TimedOut).into());
            };
            let timeout = remaining.min(POLL).as_millis() as u16;
            match poll(&mut fds, timeout) {
                Ok(0) | Err(Errno::EINTR) => {}
                Ok(_) => return self.check(),
                Err(err) => return Err(io::Error::from(err).into()),
            }
        }
    }

    pub(crate) fn dial(&self, address: &SockAddr) -> Result<Socket> {
        self.check()?;
        let socket = Socket::new(address.domain(), Type::STREAM, None)?;
        socket.set_nonblocking(true)?;
        match socket.connect(address) {
            Ok(()) => {}
            Err(err) if err.raw_os_error() == Some(Errno::EINPROGRESS as i32) => {
                let stop = self.deadline.min(Instant::now() + DIAL_TIMEOUT);
                self.ready(&socket, PollFlags::POLLOUT, stop)?;
                if let Some(err) = socket.take_error()? {
                    return Err(err.into());
                }
            }
            // Linux reports EAGAIN when the Unix listener queue is full.
            // No connection was started, so polling would give a false success.
            Err(err) => return Err(err.into()),
        }
        self.check()?;
        socket.set_nonblocking(false)?;
        Ok(socket)
    }

    pub(super) fn connect_any(
        &self,
        addresses: impl Iterator<Item = SocketAddr>,
    ) -> Result<TcpStream> {
        let mut last = Error::Untrusted;
        for address in addresses {
            match self.dial(&address.into()) {
                Ok(socket) => return Ok(socket.into()),
                Err(err @ Error::Stream(_)) => last = err,
                Err(err) => return Err(err),
            }
        }
        Err(last)
    }

    pub(crate) fn inspect(&self, child: &mut Child) -> Result<Vec<u8>> {
        let output = self.read_output(child);
        let status = wait::exit(child, self.deadline, || {
            output.is_err() || self.check().is_err()
        });
        if status.is_err() {
            let _ = child.kill();
            let _ = child.wait();
        }
        let bytes = output?;
        self.check()?;
        match status? {
            wait::Exit::Exited(status) if status.success() => Ok(bytes),
            wait::Exit::Exited(_) => Err(Error::Untrusted),
            wait::Exit::Stopped(_) => Err(Error::Disconnected),
        }
    }

    fn read_output(&self, child: &mut Child) -> Result<Vec<u8>> {
        let mut stdout = child.stdout.take().ok_or(Error::Untrusted)?;
        let mut data = Vec::new();
        let mut buf = [0; 8192];
        loop {
            self.ready(&stdout, PollFlags::POLLIN, self.deadline)?;
            let count = stdout.read(&mut buf)?;
            if count == 0 {
                return Ok(data);
            }
            if data.len() + count > crate::MAX_ROSTER_BYTES {
                return Err(Error::TooLarge);
            }
            data.extend_from_slice(&buf[..count]);
        }
    }
}
