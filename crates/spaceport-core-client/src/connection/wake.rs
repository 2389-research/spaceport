// ABOUTME: Wakes the connection worker when a frame is queued while it waits.
// ABOUTME: Pairs a non-blocking unix socket with the stream poll the worker reads.
//! A queued frame wakes the worker at once instead of waiting out the idle cap,
//! so input goes out when it is typed. One wake stands for every frame queued
//! so far, and the worker writes them all before it waits again.

use crate::Result;
use std::{
    io::{Read, Write},
    time::Duration,
};

#[cfg(unix)]
pub(crate) use unix::{Wait, Wake, pair, ready};
#[cfg(windows)]
pub(crate) use windows::{Wait, Wake, pair};

/// The worker's stream beside the wake that ends its wait. A named pipe has no
/// descriptor to poll, so there the stream's own read timeout is the pacer.
pub(crate) trait Waits: Read + Write + Send + Sized + 'static {
    /// Whether a read of the stream will not wait, after draining any wake.
    fn wait(&self, wake: &Wait, timeout: Duration) -> Result<bool>;
}

#[cfg(unix)]
impl<S: Read + Write + rustix::fd::AsFd + Send + 'static> Waits for S {
    fn wait(&self, wake: &Wait, timeout: Duration) -> Result<bool> {
        ready(self, wake, timeout)
    }
}

#[cfg(windows)]
impl<S: Read + Write + Send + 'static> Waits for S {
    fn wait(&self, _: &Wait, _: Duration) -> Result<bool> {
        Ok(true)
    }
}

#[cfg(unix)]
mod unix {
    use super::Result;
    use rustix::event::{PollFd, PollFlags, Timespec, poll};
    use std::{
        io::{self, Read, Write},
        os::unix::net::UnixStream,
        sync::Arc,
        time::Duration,
    };

    /// Each end is non-blocking: a full buffer already holds a pending wake,
    /// and draining must never block the worker.
    pub(crate) fn pair() -> io::Result<(Wake, Wait)> {
        let (wake, wait) = UnixStream::pair()?;
        wake.set_nonblocking(true)?;
        wait.set_nonblocking(true)?;
        Ok((Wake(Arc::new(wake)), Wait(wait)))
    }

    /// The sending end. Every clone shares one descriptor, so a stream's link
    /// costs no extra file descriptor.
    #[derive(Clone)]
    pub(crate) struct Wake(Arc<UnixStream>);

    impl Wake {
        pub(crate) fn wake(&self) {
            // Best effort by design: `WouldBlock` means a wake is already
            // pending, and a closed wait end means no worker is left to wake.
            // The worker's idle cap bounds anything else.
            let _ = (&*self.0).write(&[1]);
        }
    }

    pub(crate) struct Wait(UnixStream);

    /// Whether a read of `stream` will not wait, once any wake is drained.
    pub(crate) fn ready(
        stream: impl rustix::fd::AsFd,
        wait: &Wait,
        timeout: Duration,
    ) -> Result<bool> {
        // Saturate: an unrepresentable timeout means waiting indefinitely.
        let timeout = Timespec::try_from(timeout).unwrap_or(Timespec {
            tv_sec: i64::MAX,
            tv_nsec: 0,
        });
        let mut fds = [
            PollFd::new(&stream, PollFlags::IN),
            PollFd::new(&wait.0, PollFlags::IN),
        ];
        match poll(&mut fds, Some(&timeout)) {
            Ok(_) => {}
            Err(rustix::io::Errno::INTR) => return Ok(false),
            Err(error) => return Err(io::Error::from(error).into()),
        }
        // Hang-up and error count as readable so the read reports them.
        let readable = !fds[0].revents().is_empty();
        if !fds[1].revents().is_empty() {
            wait.drain()?;
        }
        Ok(readable)
    }

    impl Wait {
        /// One wake stands for every frame queued so far; the worker writes
        /// the whole queue before it waits again.
        fn drain(&self) -> io::Result<()> {
            let mut buffer = [0; 64];
            loop {
                match (&self.0).read(&mut buffer) {
                    // Every waker is gone; the core set `stop` and woke the
                    // worker before dropping its own.
                    Ok(0) => return Ok(()),
                    Ok(_) => {}
                    Err(error) if error.kind() == io::ErrorKind::WouldBlock => return Ok(()),
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                    Err(error) => return Err(error),
                }
            }
        }
    }
}

/// A named pipe has no descriptor to poll beside a wake, so the worker keeps
/// relying on the stream's receive timeout to notice queued frames.
#[cfg(windows)]
mod windows {
    use std::io;

    pub(crate) fn pair() -> io::Result<(Wake, Wait)> {
        Ok((Wake, Wait))
    }

    #[derive(Clone)]
    pub(crate) struct Wake;

    impl Wake {
        pub(crate) fn wake(&self) {}
    }

    pub(crate) struct Wait;
}
