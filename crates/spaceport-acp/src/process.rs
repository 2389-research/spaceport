//! The agent's process: started in its own process group on Unix so that
//! stopping it also stops what it started, such as `npx`'s Node child.

use std::{
    collections::VecDeque,
    ffi::OsString,
    io::{BufRead, BufReader, Read},
    path::Path,
    process::{Child, ChildStdin, ChildStdout, ExitStatus, Stdio},
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

use crate::{Error, Result};

/// Lines of the agent's standard error kept to explain a failure.
const STDERR_LINES: usize = 20;
const STDERR_LINE: usize = 400;
/// Raw bytes buffered per stderr line before discarding the rest until `\n`.
/// Four bytes per UTF-8 character holds at least [`STDERR_LINE`] valid chars.
const STDERR_LINE_BYTES: usize = STDERR_LINE * 4;
const POLL: Duration = Duration::from_millis(50);
#[cfg(unix)]
const GRACE: Duration = Duration::from_secs(2);

pub(crate) struct Spawned {
    pub input: ChildStdin,
    pub output: ChildStdout,
    pub process: AgentProcess,
}

/// A handle that can stop the agent from any thread.
#[derive(Clone)]
pub(crate) struct AgentProcess {
    child: Arc<Mutex<Child>>,
    /// Set once the agent has been reaped, after which its pid may already
    /// belong to another process. The group stays identifiable from the id
    /// captured at spawn, because a recycled pid leading a new group makes
    /// the captured group gone.
    reaped: Arc<AtomicBool>,
    /// The agent's own process group, captured at spawn. Unix only; Windows
    /// has no process groups here.
    #[cfg(unix)]
    group: Option<rustix::process::Pid>,
    stderr: Arc<Mutex<VecDeque<String>>>,
    /// Set once the agent and its process group have been stopped and reaped,
    /// so repeat `stop()` calls never re-signal a historical or recycled PGID.
    stopped: Arc<AtomicBool>,
}

pub(crate) fn spawn(
    program: &OsString,
    args: &[OsString],
    env: &[(&str, &str)],
    cwd: &Path,
) -> Result<Spawned> {
    let mut command = spaceport_client::new_command(program);
    command
        .args(args)
        .envs(env.iter().copied())
        .current_dir(cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    let mut child = command.spawn().map_err(|source| Error::AgentSpawn {
        program: program.to_string_lossy().into_owned(),
        source,
    })?;
    // The group is created for this child (process_group(0) above), so the
    // group id is the child's pid while the child is unreaped: capture it at
    // spawn, the one moment the pid is certainly the agent's.
    #[cfg(unix)]
    let group = {
        use rustix::process::Pid;
        i32::try_from(child.id()).ok().and_then(Pid::from_raw)
    };
    let input = child.stdin.take().ok_or(Error::AgentPipe("input"))?;
    let output = child.stdout.take().ok_or(Error::AgentPipe("output"))?;
    let stderr = Arc::new(Mutex::new(VecDeque::new()));
    if let Some(errors) = child.stderr.take() {
        let tail = Arc::clone(&stderr);
        // Keeps the last lines only; the rest of standard error is discarded so
        // it never draws over the chat view.
        thread::Builder::new()
            .name("acp-stderr".to_owned())
            .spawn(move || collect_stderr(errors, &tail))?;
    }
    Ok(Spawned {
        input,
        output,
        process: AgentProcess {
            child: Arc::new(Mutex::new(child)),
            reaped: Arc::new(AtomicBool::new(false)),
            #[cfg(unix)]
            group,
            stderr,
            stopped: Arc::new(AtomicBool::new(false)),
        },
    })
}

/// Reads standard error as bounded raw-byte lines, decoding each with lossy
/// UTF-8 so invalid bytes or oversized lines never abort draining or OOM.
fn collect_stderr(errors: impl Read, tail: &Mutex<VecDeque<String>>) {
    let mut reader = BufReader::new(errors);
    let mut line = Vec::new();
    let mut truncated = false;
    let mut has_bytes = false;
    let push = |line: &mut Vec<u8>, truncated: bool| {
        if !truncated && line.last() == Some(&b'\r') {
            line.pop();
        }
        let decoded: String = String::from_utf8_lossy(line)
            .chars()
            .take(STDERR_LINE)
            .collect();
        let mut tail = tail.lock().unwrap_or_else(PoisonError::into_inner);
        if tail.len() == STDERR_LINES {
            tail.pop_front();
        }
        tail.push_back(decoded);
        line.clear();
    };
    loop {
        let available = match reader.fill_buf() {
            Ok([]) => {
                if has_bytes {
                    push(&mut line, truncated);
                }
                return;
            }
            Ok(bytes) => bytes,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => return,
        };
        let (chunk, consume, newline) = match available.iter().position(|byte| *byte == b'\n') {
            Some(end) => (&available[..end], end + 1, true),
            None => (available, available.len(), false),
        };
        if !chunk.is_empty() {
            has_bytes = true;
            let room = STDERR_LINE_BYTES.saturating_sub(line.len());
            let take = chunk.len().min(room);
            line.extend_from_slice(&chunk[..take]);
            if take < chunk.len() {
                truncated = true;
            }
        }
        reader.consume(consume);
        if newline {
            push(&mut line, truncated);
            truncated = false;
            has_bytes = false;
        }
    }
}

impl AgentProcess {
    fn lock(&self) -> std::sync::MutexGuard<'_, Child> {
        self.child.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Waits for the agent to exit, polling so that `stop` can still reach it.
    pub(crate) fn wait(&self) -> std::io::Result<ExitStatus> {
        loop {
            if let Some(status) = self.lock().try_wait()? {
                self.reaped.store(true, Ordering::SeqCst);
                return Ok(status);
            }
            thread::sleep(POLL);
        }
    }

    /// Whether the agent has exited, reaping it if it has. Unix only: the
    /// group probes below are the only caller.
    #[cfg(unix)]
    fn gone(&self) -> bool {
        match self.lock().try_wait() {
            Ok(Some(_)) => {
                self.reaped.store(true, Ordering::SeqCst);
                true
            }
            Ok(None) => false,
            // A child this handle can no longer wait for has already gone.
            Err(_) => true,
        }
    }

    /// The last lines the agent wrote to standard error.
    pub(crate) fn stderr_tail(&self) -> Vec<String> {
        self.stderr
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .cloned()
            .collect()
    }

    /// Whether the agent and its process group have already been stopped.
    pub(crate) fn is_stopped(&self) -> bool {
        self.stopped.load(Ordering::SeqCst)
    }

    /// Asks the agent's process group to end, then kills what is left of it
    /// after a grace period. The agent exiting is not enough: a tool it
    /// started may ignore the request, so the wait lasts until the whole
    /// group is gone.
    ///
    /// Once stopped, repeat calls are no-ops so a historical or recycled group
    /// id is never signalled again.
    pub(crate) fn stop(&self) {
        if self.stopped.load(Ordering::SeqCst) {
            return;
        }
        #[cfg(unix)]
        {
            use rustix::process::{Signal, kill_process_group, test_kill_process_group};
            let group = self.group;
            if let Some(group) = group {
                let _ = kill_process_group(group, Signal::TERM);
            }
            let deadline = std::time::Instant::now() + GRACE;
            while std::time::Instant::now() < deadline {
                let agent_gone = self.gone();
                let group_gone = group.is_none_or(|group| test_kill_process_group(group).is_err());
                if agent_gone && group_gone {
                    self.stopped.store(true, Ordering::SeqCst);
                    return;
                }
                thread::sleep(POLL);
            }
            if let Some(group) = group {
                let _ = kill_process_group(group, Signal::KILL);
            }
        }
        let mut child = self.lock();
        let _ = child.kill();
        let _ = child.wait();
        self.reaped.store(true, Ordering::SeqCst);
        self.stopped.store(true, Ordering::SeqCst);
    }
}

// Process groups are a Unix notion; Windows has no test here.
#[cfg(all(test, unix))]
mod tests;
