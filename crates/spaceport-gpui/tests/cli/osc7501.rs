// ABOUTME: Exercises native OSC 7501 decoding and launcher shutdown.
// ABOUTME: Checks redaction, cancellation and backpressure without a live daemon.
use super::*;

#[test]
fn reports_redact_text_preserve_transitions_and_ignore_replays() {
    use std::io::Write;
    let args = ["osc7501", "--json"];
    let mut child = isolated_cli()
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(
        b"private\x1b]7501;?\x07\x1b]7501;state=working:app=private:msg=cHJpdmF0ZQ==\x07\x1b]7501;state=done\x1b\\\x1b]7501;state=done\x07\x1b]7501;state=clear\x07"
    ).unwrap();
    let out = wait(child, &args, COMMAND_LIMIT);
    assert!(out.status.success(), "{out:?}");
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(!text.contains("private") && !text.contains("cHJpdmF0ZQ"));
    let events: Vec<serde_json::Value> = text
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(events.len(), 3);
    assert_eq!(events[0]["state"], "working");
    assert_eq!(events[1]["state"], "done");
    assert_eq!(events[1]["previous"], "working");
    assert!(events[2].is_null());
}

#[test]
fn launcher_refuses_missing_command() {
    assert_eq!(cli(&["osc7501", "--"]).status.code(), Some(2));
}

#[cfg(unix)]
fn launcher(home: &std::path::Path, terminal: &std::os::fd::OwnedFd, script: &str) -> Command {
    let mut command = isolated_cli();
    command
        .env("HOME", home)
        .current_dir(home)
        .env("HERDR_SOCKET_PATH", home.join("unused.sock"))
        .env("HERDR_PANE_ID", "w1:p1")
        .args(["osc7501", "--", "/bin/sh", "-c", script])
        .stdin(terminal.try_clone().unwrap())
        .stdout(terminal.try_clone().unwrap());
    command
}

#[cfg(unix)]
fn exit_code(mut child: Child) -> Option<i32> {
    let deadline = Instant::now() + COMMAND_LIMIT;
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            return status.code();
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("the launcher did not exit");
        }
        thread::yield_now();
    }
}

#[cfg(unix)]
#[test]
fn stalled_outer_terminal_does_not_keep_an_exited_program_alive() {
    let outer = rustix_openpty::openpty(None, None).unwrap();
    let home = tempfile::tempdir().unwrap();
    let script = "trap '' HUP; (trap '' HUP; printf x; : >ready; exec /bin/dd if=/dev/zero bs=8192 count=64 2>/dev/null) & while [ ! -f ready ]; do :; done; exit 19";
    let child = launcher(home.path(), &outer.user, script).spawn().unwrap();
    assert_eq!(exit_code(child), Some(19));
}

#[cfg(unix)]
fn fill(writer: &impl std::os::fd::AsFd) {
    use rustix::io::{Errno, ioctl_fionbio, write};
    ioctl_fionbio(writer, true).unwrap();
    let mut result = write(writer, &[0; 4096]);
    while result.is_ok() {
        result = write(writer, &[0; 4096]);
    }
    assert_eq!(result, Err(Errno::AGAIN));
    ioctl_fionbio(writer, false).unwrap();
}

#[cfg(unix)]
#[test]
fn full_stderr_does_not_block_failed_publication() {
    let outer = rustix_openpty::openpty(None, None).unwrap();
    let home = tempfile::tempdir().unwrap();
    let (_reader, writer) = std::io::pipe().unwrap();
    fill(&writer);
    let script = r"printf '\033]7501;state=working\007'; exit 23";
    let child = launcher(home.path(), &outer.user, script)
        .stderr(writer)
        .spawn()
        .unwrap();
    assert_eq!(exit_code(child), Some(23));

    // The launcher must restore the shared flags even with an unread terminal and 2>&1.
    let flags = rustix::fs::fcntl_getfl(&outer.user).unwrap();
    fill(&outer.user);
    let child = launcher(home.path(), &outer.user, script)
        .stderr(outer.user.try_clone().unwrap())
        .spawn()
        .unwrap();
    assert_eq!(exit_code(child), Some(23));
    assert_eq!(rustix::fs::fcntl_getfl(&outer.user).unwrap(), flags);
}

#[cfg(unix)]
#[test]
fn cancellation_after_the_program_closes_its_terminal() {
    use rustix::process::{Pid, Signal, kill_process};
    use rustix::termios::{LocalModes, tcgetattr};
    let outer = rustix_openpty::openpty(None, None).unwrap();
    let home = tempfile::tempdir().unwrap();
    let script = "trap '' HUP; exec /bin/sh -c ': >ready; while [ -f ready ]; do :; done' </dev/null >/dev/null 2>&1";
    let mut child = launcher(home.path(), &outer.user, script).spawn().unwrap();
    let deadline = Instant::now() + COMMAND_LIMIT;
    let restored = || {
        tcgetattr(&outer.user)
            .unwrap()
            .local_modes
            .contains(LocalModes::ICANON)
    };
    // On macOS the session can retain the controlling terminal after closing all fds.
    // Linux delivers the hangup immediately, so wait for the post-hangup path there.
    while !home.path().join("ready").exists() || (cfg!(target_os = "linux") && !restored()) {
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("the program did not reach the cancellation point");
        }
        thread::yield_now();
    }
    kill_process(Pid::from_child(&child), Signal::TERM).unwrap();
    assert_eq!(exit_code(child), Some(128 + signal_hook::consts::SIGKILL));
    assert!(restored());
}
