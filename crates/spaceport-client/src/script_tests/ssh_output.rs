//! Output that arrives after a child's stdin has ended. OpenSSH for Windows'
//! `ssh.exe` delivers only its first write into a synchronous pipe once its
//! stdin has ended, then stalls with the rest undelivered, so both runners
//! give it an overlapped pipe there; on Unix the same writes already arrive
//! whole.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use super::*;

const LIMITS: ScriptLimits = ScriptLimits {
    output: 1 << 20,
    idle: Duration::from_secs(30),
};

/// A child that prints one line, pauses, and prints another.
#[cfg(unix)]
fn writes_apart() -> Command {
    let mut command = Command::new("/bin/sh");
    command.args(["-c", "echo a; sleep 0.2; echo b"]);
    command
}

/// The same through `cmd.exe`, whose pause is one tick of `ping`.
#[cfg(windows)]
fn writes_apart() -> Command {
    let mut command = Command::new("cmd.exe");
    command.args(["/c", "echo a& ping -n 2 127.0.0.1 >nul& echo b"]);
    command
}

/// How long a runner may take to return once its child has exited: the child
/// writes and exits inside a second, and the idle deadline that would report a
/// stall is longer still. This only bounds a failing run.
const FAILURE_BOUND: Duration = Duration::from_secs(20);

/// A local child that writes, pauses, and writes again after its stdin has
/// ended is read in full through the runner's stdout, and its exit is seen.
///
/// The runner returning at all proves its drainer reached end of file: it joins
/// that worker only after reaping the child, and a pipe end still open in this
/// process holds it there. A Windows command keeps the stdio it spawned the
/// child with, so the runner replaces those after the spawn; left in place they
/// stall this, and the bound turns the stall into a failure rather than a hung
/// run.
#[test]
fn every_write_after_stdin_ends_is_read() {
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut output = Vec::new();
        let read = run_script_command(
            writes_apart(),
            std::io::empty(),
            &mut output,
            LIMITS,
            &AtomicBool::new(false),
        );
        let _ = sender.send((read, output));
    });
    let Ok((read, output)) = receiver.recv_timeout(FAILURE_BOUND) else {
        panic!("the runner never returned after its child exited");
    };
    let read = read.unwrap();
    let text = String::from_utf8(output).unwrap();
    assert_eq!(text.split_whitespace().collect::<Vec<_>>(), ["a", "b"]);
    assert_eq!(read, text.len() as u64);
}

/// A POSIX shell script whose lines arrive a second apart.
const TICKS: &str = "for i in 0 1 2; do sleep 1; echo t$i; done";

fn ticks(text: &[u8]) -> Vec<String> {
    String::from_utf8_lossy(text)
        .split_whitespace()
        .map(str::to_owned)
        .collect()
}

/// Both runners against a real SSH host, named by `HERDR_TEST_SSH`: every
/// line a script prints over several writes arrives. A Windows client loses
/// all but the first without the overlapped pipes, so this is the check for
/// the machine the stall happens on.
#[test]
#[ignore = "requires HERDR_TEST_SSH, a host reachable with noninteractive SSH"]
fn a_script_and_a_probe_over_ssh_are_read_in_full() {
    let target = std::env::var("HERDR_TEST_SSH").expect("HERDR_TEST_SSH");
    let mut scripted = Vec::new();
    run_script_command(
        crate::script_command(&target, TICKS).unwrap(),
        std::io::empty(),
        &mut scripted,
        LIMITS,
        &AtomicBool::new(false),
    )
    .unwrap();
    assert_eq!(ticks(&scripted), ["t0", "t1", "t2"]);

    // The probe runner's child has no stdin at all.
    let mut probe = crate::script_command(&target, TICKS).unwrap();
    let (status, probed) = crate::ssh::run(&mut probe, LIMITS.idle, || false).unwrap();
    assert!(status.success());
    assert_eq!(ticks(&probed), ["t0", "t1", "t2"]);
}
