#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;
use std::io::{BufRead, BufReader, Read};

/// The agent exits at once on TERM, but leaves a tool behind that ignores
/// it; stopping the chat must still end the tool.
#[test]
fn stopping_ends_a_tool_that_ignores_term_after_the_agent_exits() {
    let dir = tempfile::tempdir().unwrap();
    // The tool installs its TERM trap before it reports itself on the
    // inherited stdout, so the pid arrives only once it is ignoring TERM.
    let script = "(trap '' TERM; echo $$; exec sleep 30) & exec sleep 30";
    let spawned = spawn(
        &OsString::from("/bin/sh"),
        &[OsString::from("-c"), OsString::from(script)],
        &[],
        dir.path(),
    )
    .unwrap();
    let mut output = BufReader::new(spawned.output);
    let (started, started_rx) = std::sync::mpsc::channel();
    let (ended, ended_rx) = std::sync::mpsc::channel();
    let reader = thread::spawn(move || {
        let mut reported = String::new();
        let line = output
            .read_line(&mut reported)
            .ok()
            .filter(|read| *read > 0)
            .map(|_| reported);
        if started.send(line).is_err() {
            return;
        }
        let mut rest = Vec::new();
        let _ = ended.send(output.read_to_end(&mut rest).is_ok());
    });
    // The pipe's end is the signal; the timeout only bounds a failing run.
    let bound = Duration::from_secs(10);
    let reported = started_rx
        .recv_timeout(bound)
        .expect("the tool never started")
        .expect("the tool never reported itself");
    let tool = rustix::process::Pid::from_raw(reported.trim().parse().unwrap()).unwrap();

    spawned.process.stop();

    ended_rx
        .recv_timeout(bound)
        .expect("the tool outlived its chat");
    reader.join().unwrap();
    assert!(
        rustix::process::test_kill_process(tool).is_err(),
        "the tool outlived its chat"
    );
}

#[cfg(unix)]
#[test]
fn the_agent_gets_the_environment_it_was_started_with() {
    let dir = tempfile::tempdir().unwrap();
    let mut spawned = spawn(
        &OsString::from("/bin/sh"),
        &[
            OsString::from("-c"),
            OsString::from("printf %s \"$HERDR_ACP_TEST\""),
        ],
        &[("HERDR_ACP_TEST", "1")],
        dir.path(),
    )
    .unwrap();
    let mut seen = String::new();
    spawned.output.read_to_string(&mut seen).unwrap();
    assert_eq!(seen, "1");
}

/// The waiter thread reaps the agent as soon as it exits, but a tool the
/// agent started may keep the group alive. Stopping the handle after that
/// still cleans the group up: the group id was captured at spawn, so the
/// group the agent owned — not the reaped pid — is what gets signalled.
///
/// The test reads the tool's death from a FIFO's EOF instead of asserting
/// on a pid that a recycle could impersonate. The tool inherits an ignored
/// TERM, so only the group KILL ends it: exactly the descendant the cleanup
/// contract exists for.
#[test]
fn stopping_after_the_agent_exited_still_cleans_up_a_surviving_tool() {
    let dir = tempfile::tempdir().unwrap();
    let fifo = dir.path().join("tool.fifo");
    let made = spaceport_client::new_command("mkfifo")
        .arg(&fifo)
        .status()
        .unwrap();
    assert!(made.success(), "mkfifo failed");
    let script = format!(
        "trap '' TERM; sleep 30 > {fifo} & exec true",
        fifo = fifo.display()
    );
    let spawned = spawn(
        &OsString::from("/bin/sh"),
        &[OsString::from("-c"), OsString::from(script)],
        &[],
        dir.path(),
    )
    .unwrap();
    // Reap the agent, as the waiter thread does when it exits.
    let status = spawned.process.wait().unwrap();
    assert!(status.success());
    // Blocks until the tool opens its end: the tool is up, holding the
    // FIFO, and ignoring TERM.
    let mut death = std::fs::File::open(&fifo).unwrap();
    spawned.process.stop();
    let mut eof = Vec::new();
    death.read_to_end(&mut eof).unwrap();
}

#[test]
fn stderr_keeps_reading_past_invalid_utf8_and_bounds_long_lines() {
    let mut input = Vec::new();
    input.extend_from_slice(b"before \xff\xfe bad\r\n");
    input.extend(std::iter::repeat_n(b'a', 50_000));
    input.push(b'\n');
    input.extend_from_slice(b"after\n");

    let tail = Mutex::new(VecDeque::new());
    collect_stderr(std::io::Cursor::new(input), &tail);
    let lines: Vec<String> = tail.lock().unwrap().iter().cloned().collect();
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[0], "before \u{fffd}\u{fffd} bad");
    assert_eq!(lines[1].len(), STDERR_LINE);
    assert!(lines[1].bytes().all(|byte| byte == b'a'));
    assert_eq!(lines[2], "after");
}

#[test]
fn stopping_twice_marks_the_process_stopped_and_is_idempotent() {
    let dir = tempfile::tempdir().unwrap();
    let spawned = spawn(
        &OsString::from("/bin/sh"),
        &[OsString::from("-c"), OsString::from("exec true")],
        &[],
        dir.path(),
    )
    .unwrap();
    let status = spawned.process.wait().unwrap();
    assert!(status.success());
    assert!(
        !spawned.process.is_stopped(),
        "reaping the agent alone leaves cleanup pending for any surviving tool"
    );
    spawned.process.stop();
    assert!(spawned.process.is_stopped());
    // A second stop returns immediately without re-signalling any PGID.
    spawned.process.stop();
    assert!(spawned.process.is_stopped());
}
