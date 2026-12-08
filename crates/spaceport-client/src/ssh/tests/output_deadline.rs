//! A command's pipe outliving the command: `ssh -G` runs a `Match exec`
//! helper, which inherits its stdout, so the read ends at the deadline instead
//! of at a close that may never come. What was read before then is kept.
use super::*;
use std::path::PathBuf;

/// What the fixtures answer for their target, as `ssh -G` does.
const ANSWER: &str = "user pen\nhostname helper.invalid\nport 2222\n";

/// An `ssh -G` stand-in that answers and leaves a grandchild holding its
/// pipes, as the helper a `Match exec` rule runs does.
const HOLDS_PIPES: &str = r#"#!/bin/sh
printf 'user pen\nhostname helper.invalid\nport 2222\n'
/bin/sleep 30 &
printf %s "$!" > "$0.pid"
"#;

/// An `ssh -G` stand-in that answers part of its output and never exits, with
/// a grandchild holding its pipes.
const NEVER_EXITS: &str = r#"#!/bin/sh
printf 'user pen\n'
/bin/sleep 30 &
printf %s "$!" > "$0.pid"
exec /bin/sleep 30
"#;

/// Long enough that a stand-in has answered before the deadline: a slow
/// machine delays the fixture, and only the bound is under test here.
const DEADLINE: Duration = Duration::from_secs(1);

/// Writes `body` as the SSH stand-in, with the directory that holds it.
fn fixture(body: &str) -> (tempfile::TempDir, PathBuf, Command) {
    let dir = tempfile::tempdir().unwrap();
    let binary = dir.path().join("ssh");
    crate::test_executable::write(&binary, body, 0o700).unwrap();
    let command = Command::new(&binary);
    (dir, binary, command)
}

/// The grandchild a fixture left holding its pipes. The fixture records it
/// before it exits, and the read ends after that, so the file is there.
fn holder(binary: &Path) -> i32 {
    std::fs::read_to_string(binary.with_extension("pid"))
        .unwrap_or_else(|error| panic!("the fixture recorded no helper: {error}"))
        .trim()
        .parse()
        .unwrap()
}

/// Ends a fixture's helper: it is that fixture's child, not this test's, so it
/// is signalled by pid and never waited on.
fn end(pid: i32) {
    if let Some(pid) = rustix::process::Pid::from_raw(pid) {
        let _ = rustix::process::kill_process(pid, rustix::process::Signal::KILL);
    }
}

/// A child whose stdout this test reads as the command's pipe.
fn shell(script: &str) -> Child {
    Command::new("/bin/sh")
        .args(["-c", script])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap()
}

#[test]
fn a_resolution_returns_the_same_output_as_before() {
    let (_dir, _binary, mut command) = fixture(&format!("#!/bin/sh\nprintf '{ANSWER}'\n"));
    let (status, output) = run(&mut command, Duration::from_secs(5), || false).unwrap();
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
    let started = Instant::now();
    let (status, output) = run(&mut command, Duration::from_secs(5), || false).unwrap();
    let elapsed = started.elapsed();
    end(holder(&binary));
    assert!(status.success());
    assert_eq!(output, ANSWER.as_bytes());
    // Only a failing run reads this clock: the helper holds the pipe for 30s,
    // so a read that waits for the close takes all of them.
    assert!(elapsed < Duration::from_secs(2), "{elapsed:?}");
}

#[test]
fn a_child_that_never_exits_reports_a_timeout() {
    let (_dir, binary, mut command) = fixture(NEVER_EXITS);
    let started = Instant::now();
    let result = run_with_stderr(&mut command, DEADLINE, || false);
    let elapsed = started.elapsed();
    end(holder(&binary));
    assert!(
        matches!(result, Err(crate::Error::Ssh(Error::Timeout))),
        "{result:?}"
    );
    // The deadline and the grace after it, not the pipe's close.
    assert!(elapsed < Duration::from_secs(5), "{elapsed:?}");
}

#[test]
fn stopping_the_reader_ends_it_with_the_pipe_still_open() {
    let mut child = ChildGuard(shell("printf partial; exec /bin/sleep 30"));
    let stdout = child.0.stdout.take().unwrap();
    // The pipe stays open for 30 seconds and so does the reader's own
    // deadline, so only a stop can end this thread.
    let mut output = ChildOutput::read(stdout, Instant::now() + Duration::from_secs(30)).unwrap();
    // Blocks until the fixture answers: that read is the signal.
    let chunk = output
        .chunks
        .recv_timeout(Duration::from_secs(5))
        .unwrap()
        .unwrap();
    assert_eq!(chunk, b"partial");
    let started = Instant::now();
    output.finish(Duration::ZERO).unwrap();
    assert!(matches!(
        output.chunks.try_recv(),
        Err(mpsc::TryRecvError::Disconnected)
    ));
    // Joined with the pipe still open, so the stop is what ended it.
    assert!(started.elapsed() < Duration::from_secs(2));
    assert!(child.0.try_wait().unwrap().is_none());
}

#[test]
fn the_reader_ends_at_its_deadline_with_the_pipe_still_open() {
    let mut child = ChildGuard(shell("printf partial; exec /bin/sleep 30"));
    let stdout = child.0.stdout.take().unwrap();
    // The child holds the write end for 30 seconds, so only the deadline ends
    // this reader; it keeps what it read to hand over.
    let mut output = ChildOutput::read(stdout, Instant::now() + DEADLINE).unwrap();
    output.finish(Duration::from_secs(5)).unwrap();
    // The channel closes only when the reader thread ends, so this is what
    // says no thread was left reading the pipe.
    assert!(matches!(
        output.chunks.try_recv(),
        Err(mpsc::TryRecvError::Disconnected)
    ));
    assert_eq!(output.into_bytes(), b"partial");
    // The child never closed the pipe, so the deadline is what ended the read.
    assert!(child.0.try_wait().unwrap().is_none());
}
