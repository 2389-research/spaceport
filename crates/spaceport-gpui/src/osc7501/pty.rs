// ABOUTME: Runs one explicitly selected agent on a private controlling terminal.
// ABOUTME: Forwards input, resize and output while answering only static status queries.
use super::{Capture, Error, publisher::Publisher};
use rustix::{
    event::{PollFd, PollFlags, Timespec, poll},
    fs::{OFlags, fcntl_getfl, fcntl_setfl},
    io::{Errno, dup, ioctl_fionbio, read, write},
    termios::{OptionalActions, Termios, tcgetattr, tcgetwinsize, tcsetattr, tcsetwinsize},
};
use signal_hook::{
    consts::{SIGHUP, SIGINT, SIGTERM, SIGWINCH},
    flag,
};
use spaceport_client::new_command;
use spaceport_terminal::program::CAPABILITIES;
use std::{
    ffi::{OsStr, OsString},
    io::{self, IsTerminal},
    os::{
        fd::OwnedFd,
        unix::process::{CommandExt, ExitStatusExt},
    },
    process::Child,
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
};

// A fresh executable can acquire the terminal without a pre-exec hook.
pub(super) fn child(program: &OsStr, args: &[OsString]) -> Result<u8, Error> {
    rustix_openpty::login_tty(dup(io::stdin())?)?;
    Err(new_command(program).args(args).exec().into())
}

struct Restore(Termios, OFlags);

// With 2>&1 the two streams share flags. Never restore blocking mode during a warning.
static OUTPUT_FLAGS: Mutex<()> = Mutex::new(());

pub(super) fn warn(message: &[u8]) {
    let _guard = OUTPUT_FLAGS.lock().unwrap_or_else(PoisonError::into_inner);
    let stderr = io::stderr();
    let Ok(flags) = fcntl_getfl(&stderr) else {
        return;
    };
    let blocking = !flags.contains(OFlags::NONBLOCK);
    if blocking && fcntl_setfl(&stderr, flags | OFlags::NONBLOCK).is_err() {
        return;
    }
    let _ = write(&stderr, message);
    if blocking {
        let _ = fcntl_setfl(&stderr, flags);
    }
}

impl Drop for Restore {
    fn drop(&mut self) {
        let _guard = OUTPUT_FLAGS.lock().unwrap_or_else(PoisonError::into_inner);
        let _ = fcntl_setfl(io::stdout(), self.1);
        let _ = tcsetattr(io::stdin(), OptionalActions::Now, &self.0);
    }
}

pub(super) fn launch(program: &OsStr, args: &[OsString]) -> Result<u8, Error> {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err(Error::Pane);
    }
    let saved = tcgetattr(io::stdin())?;
    let size = tcgetwinsize(io::stdin())?;
    let pair = rustix_openpty::openpty(Some(&saved), Some(&size))?;
    ioctl_fionbio(&pair.controller, true)?;
    let stop = Arc::new(AtomicBool::new(false));
    let resize = Arc::new(AtomicBool::new(false));
    for signal in [SIGHUP, SIGINT, SIGTERM] {
        flag::register(signal, stop.clone())?;
    }
    flag::register(SIGWINCH, resize.clone())?;
    let mut raw = saved.clone();
    raw.make_raw();
    let publisher = Publisher::start()?;
    let result = (|| {
        let flags = fcntl_getfl(io::stdout())?;
        let restore = Restore(saved, flags);
        tcsetattr(io::stdin(), OptionalActions::Now, &raw)?;
        fcntl_setfl(io::stdout(), flags | OFlags::NONBLOCK)?;
        let mut child = new_command(std::env::current_exe()?)
            .args(["osc7501", "--pty-child"])
            .arg(program)
            .args(args)
            .stdin(pair.user.try_clone()?)
            .stdout(pair.user.try_clone()?)
            .stderr(pair.user)
            .spawn()?;
        let result = relay(&pair.controller, &mut child, &publisher, &stop, &resize);
        drop(pair.controller);
        drop(restore);
        // A program can close its PTY before exiting. Keep handling termination signals.
        let result = result.and_then(|()| wait_after_hangup(&mut child, &stop));
        if result.is_err() || stop.load(Ordering::Relaxed) {
            let _ = child.kill();
        }
        let exit = child.wait()?;
        result?;
        Ok(exit
            .code()
            .unwrap_or_else(|| 128 + exit.signal().unwrap_or(1)) as u8)
    })();
    publisher.close();
    result
}

fn wait_after_hangup(child: &mut Child, stop: &AtomicBool) -> Result<(), Error> {
    while !stop.load(Ordering::Relaxed) && child.try_wait()?.is_none() {
        std::thread::park_timeout(std::time::Duration::from_millis(100));
    }
    Ok(())
}

fn flush(fd: impl std::os::fd::AsFd, queue: &mut Vec<u8>) -> Result<(), Error> {
    match write(fd, queue) {
        Ok(count) => {
            queue.drain(..count);
        }
        Err(Errno::INTR | Errno::AGAIN) => {}
        Err(error) => return Err(error.into()),
    }
    Ok(())
}

fn relay(
    master: &OwnedFd,
    child: &mut Child,
    publisher: &Publisher,
    stop: &AtomicBool,
    resize: &AtomicBool,
) -> Result<(), Error> {
    use std::time::{Duration, Instant};
    let mut capture = Capture::default();
    let mut pending = Vec::new();
    let mut display = Vec::new();
    let input = io::stdin();
    let output = io::stdout();
    let mut buffer = [0u8; 8192];
    let mut drain_until = None;
    while !stop.load(Ordering::Relaxed) {
        // A descendant may retain the slave after the program we launched exits.
        if child.try_wait()?.is_some() {
            let end =
                drain_until.get_or_insert_with(|| Instant::now() + Duration::from_millis(500));
            if Instant::now() >= *end {
                break;
            }
        }
        if resize.swap(false, Ordering::Relaxed) {
            tcsetwinsize(master, tcgetwinsize(&input)?)?;
        }
        let mut events = PollFlags::empty();
        if display.is_empty() {
            events |= PollFlags::IN;
        }
        if !pending.is_empty() {
            events |= PollFlags::OUT;
        }
        let mut fds = [
            PollFd::new(master, events),
            PollFd::new(
                &input,
                if pending.is_empty() && drain_until.is_none() {
                    PollFlags::IN
                } else {
                    PollFlags::empty()
                },
            ),
            PollFd::new(
                &output,
                if display.is_empty() {
                    PollFlags::empty()
                } else {
                    PollFlags::OUT
                },
            ),
        ];
        let timeout = Timespec {
            tv_sec: 0,
            tv_nsec: 100_000_000,
        };
        match poll(&mut fds, Some(&timeout)) {
            Err(Errno::INTR) => continue,
            Err(error) => return Err(error.into()),
            Ok(0) if drain_until.is_some() && display.is_empty() => break,
            _ => {}
        }
        let ready = fds[0].revents();
        let disconnected = PollFlags::HUP | PollFlags::ERR | PollFlags::NVAL;
        if fds[1].revents().intersects(disconnected) || fds[2].revents().intersects(disconnected) {
            stop.store(true, Ordering::Relaxed);
            break;
        }
        if fds[2].revents().contains(PollFlags::OUT) {
            flush(&output, &mut display)?;
        }
        if ready.contains(PollFlags::OUT) {
            flush(master, &mut pending)?;
        }
        if display.is_empty() && ready.intersects(PollFlags::IN | disconnected) {
            let count = match read(master, &mut buffer[..]) {
                Ok(0) | Err(Errno::IO) => break,
                Err(Errno::INTR | Errno::AGAIN) => continue,
                result => result?,
            };
            display.extend_from_slice(&buffer[..count]);
            let queries = capture.feed(&display, |value| publisher.update(value));
            for _ in 0..queries {
                if pending.len() + CAPABILITIES.len() > buffer.len() {
                    break;
                }
                pending.extend_from_slice(CAPABILITIES);
            }
        }
        if fds[1].revents().contains(PollFlags::IN) {
            match read(&input, &mut buffer[..]) {
                Ok(0) => stop.store(true, Ordering::Relaxed),
                Ok(count) => pending.extend_from_slice(&buffer[..count]),
                Err(Errno::INTR | Errno::AGAIN) => {}
                Err(error) => return Err(error.into()),
            }
        }
    }
    Ok(())
}
