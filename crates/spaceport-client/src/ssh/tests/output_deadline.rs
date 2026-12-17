//! A command's pipe outliving the command: `ssh -G` runs a `Match exec`
//! helper, which inherits its stdout, so the read ends at the deadline instead
//! of at a close that may never come. What was read before then is kept.
//!
//! The deadline is the code under test, so these tests wait on what the reader
//! hands over instead of on a clock: a loaded machine may take seconds to
//! start a stand-in, and only [`WAIT`] bounds a run that gets stuck.
use super::*;
use std::{
    os::{fd::OwnedFd, unix::net::UnixStream},
    path::{Path, PathBuf},
    process::ChildStdout,
};

/// What the fixtures answer for their target, as `ssh -G` does.
const ANSWER: &str = "user pen\nhostname helper.invalid\nport 2222\n";

/// An `ssh -G` stand-in that answers and leaves a grandchild holding its
/// pipes, as the helper a `Match exec` rule runs does.
const HOLDS_PIPES: &str = r#"#!/bin/sh
printf 'user pen\nhostname helper.invalid\nport 2222\n'
/bin/sleep 30 &
printf %s "$!" > "$0.pid"
"#;

/// An `ssh -G` stand-in that answers part of its output and never exits, so
/// only the deadline ends the read of its pipes.
const NEVER_EXITS: &str = r#"#!/bin/sh
printf 'user pen\n'
exec /bin/sleep 30
"#;

/// The deadline under test, short so a test that waits for it stays quick.
/// Nothing outside the code under test has to happen before it fires, so a
/// loaded machine cannot make it too short.
const DEADLINE: Duration = Duration::from_secs(1);

/// The longest a test waits for what it needs — a stand-in's answer, a chunk,
/// the reader's end — so a run that gets stuck fails instead of hanging.
const WAIT: Duration = Duration::from_secs(10);

/// How long a held pipe outlasts its reader, freeing one that is stuck. Longer
/// than any [`WAIT`], so a stuck reader cannot slip through a wait, and
/// shorter than [`UNREACHED`], so a deadline never frees it first.
const HOLD: Duration = Duration::from_secs(20);

/// A reader deadline no test here reaches: the hold ends first, so a reader
/// the stop failed to end is reported as stuck rather than timed out.
const UNREACHED: Duration = Duration::from_secs(30);

/// Writes `body` as the SSH stand-in, with the directory that holds it.
fn fixture(body: &str) -> (tempfile::TempDir, PathBuf, Command) {
    let dir = tempfile::tempdir().unwrap();
    let binary = dir.path().join("ssh");
    crate::test_executable::write(&binary, body, 0o700).unwrap();
    let command = Command::new(&binary);
    (dir, binary, command)
}

/// The grandchild a fixture left holding its pipes, and whether its hold is
/// still on. The fixture records it before it exits, and a run that returned
/// read that exit, so its pid file is there.
struct Helper(u32);

impl Helper {
    fn of(binary: &Path) -> Self {
        let pid = std::fs::read_to_string(binary.with_extension("pid"))
            .unwrap_or_else(|error| panic!("the fixture recorded no helper: {error}"))
            .trim()
            .parse()
            .unwrap_or_else(|error| panic!("the fixture's helper pid is not a number: {error}"));
        Self(pid)
    }

    /// Whether the pipes are still held: while they are, their close cannot be
    /// what ended a read that returned before it.
    fn holding(&self) -> bool {
        !crate::test_process::is_dead(self.0).unwrap()
    }
}

impl Drop for Helper {
    fn drop(&mut self) {
        // The helper is that fixture's child, not this test's, so it is
        // signalled by pid and never waited on.
        if let Some(pid) = rustix::process::Pid::from_raw(i32::try_from(self.0).unwrap()) {
            let _ = rustix::process::kill_process(pid, rustix::process::Signal::KILL);
        }
    }
}

/// The write end of a pipe this test holds open for a reader, kept by a thread
/// so the test can hand the reader what is already there. The hold ends with
/// [`HOLD`], which frees a reader that is stuck instead of hanging the run.
struct Hold {
    close: mpsc::Sender<()>,
    expired: Arc<AtomicBool>,
}

impl Hold {
    /// Whether the hold ended before this test did, which means the reader was
    /// still stuck on the pipe and something freed it other than the test.
    fn expired(&self) -> bool {
        self.expired.load(Ordering::Acquire)
    }
}

impl Drop for Hold {
    /// Frees the pipe on every path, so a failed assertion cannot leave a
    /// reader blocked on it.
    fn drop(&mut self) {
        let _ = self.close.send(());
    }
}

/// A command's stdout this test drives itself: the bytes are already there for
/// the reader, and the [`Hold`] keeps the write end open, so nothing but the
/// deadline or a stop can end the reader.
fn held_pipe(bytes: &[u8]) -> (ChildStdout, Hold) {
    let (read_end, mut write_end) = UnixStream::pair().unwrap();
    write_end.write_all(bytes).unwrap();
    let (close, closing) = mpsc::channel();
    let expired = Arc::new(AtomicBool::new(false));
    let held = Arc::clone(&expired);
    std::thread::spawn(move || {
        if closing.recv_timeout(HOLD).is_err() {
            // Set before the close, so a reader freed here reads as expired.
            held.store(true, Ordering::Release);
        }
        drop(write_end);
    });
    (
        ChildStdout::from(OwnedFd::from(read_end)),
        Hold { close, expired },
    )
}

#[test]
fn a_resolution_returns_the_same_output_as_before() {
    let (_dir, _binary, mut command) = fixture(&format!("#!/bin/sh\nprintf '{ANSWER}'\n"));
    let (status, output) = run(&mut command, WAIT, || false).unwrap();
    assert!(status.success());
    assert_eq!(output, ANSWER.as_bytes());
    assert_eq!(
        parse_destination(&output),
        Some(Destination {
            user: "pen".into(),
            host: "helper.invalid".into(),
            port: 2222,
        })
    );
}

#[test]
fn a_helper_holding_the_pipes_does_not_hold_the_resolution() {
    let (_dir, binary, mut command) = fixture(HOLDS_PIPES);
    let (status, output) = run(&mut command, WAIT, || false).unwrap();
    let helper = Helper::of(&binary);
    assert!(status.success());
    assert_eq!(output, ANSWER.as_bytes());
    // The helper holds the pipe for longer than the run's own bound, so a read
    // that waited for that close would come back with the helper already gone.
    assert!(
        helper.holding(),
        "the resolution waited for the helper's pipes"
    );
}

#[test]
fn a_child_that_never_exits_reports_a_timeout() {
    let (_dir, _binary, mut command) = fixture(NEVER_EXITS);
    let result = run_with_stderr(&mut command, DEADLINE, || false);
    assert!(
        matches!(result, Err(crate::Error::Ssh(Error::Timeout))),
        "{result:?}"
    );
}

#[test]
fn stopping_the_reader_ends_it_with_the_pipe_still_open() {
    let (stdout, hold) = held_pipe(b"partial");
    // Nothing closes the write end, and the deadline is [`UNREACHED`] away, so
    // a stop is the only thing that can end this reader.
    let mut output = ChildOutput::read(stdout, Instant::now() + UNREACHED).unwrap();
    // Blocks until the reader hands over what was there: that read is the
    // signal.
    let chunk = output.chunks.recv_timeout(WAIT).unwrap().unwrap();
    assert_eq!(chunk, b"partial");
    // An open channel is a reader still running, which is what a stop has to
    // be able to end.
    assert!(matches!(
        output.chunks.try_recv(),
        Err(mpsc::TryRecvError::Empty)
    ));
    output.finish(Duration::ZERO).unwrap();
    assert!(matches!(
        output.chunks.try_recv(),
        Err(mpsc::TryRecvError::Disconnected)
    ));
    assert!(
        !hold.expired(),
        "the hold ended first: the reader was stuck"
    );
}

#[test]
fn the_reader_ends_at_its_deadline_with_the_pipe_still_open() {
    let (stdout, hold) = held_pipe(b"partial");
    // Nothing closes the write end before the hold, so only the deadline can
    // end this reader.
    let output = ChildOutput::read(stdout, Instant::now() + DEADLINE).unwrap();
    // What it read before then is handed over.
    let chunk = output.chunks.recv_timeout(WAIT).unwrap().unwrap();
    assert_eq!(chunk, b"partial");
    // The channel closes only when the reader thread ends, so this is what
    // says no thread was left reading the pipe.
    assert!(matches!(
        output.chunks.recv_timeout(WAIT),
        Err(mpsc::RecvTimeoutError::Disconnected)
    ));
    assert!(
        !hold.expired(),
        "the hold ended first: the reader was stuck"
    );
}
