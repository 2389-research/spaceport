// ABOUTME: Runs native OSC 7501 decoding without an app, a shell, or a daemon.
// ABOUTME: Verifies that reports contain only lifecycle data, including on clearing.
use super::*;

#[test]
fn reports_redact_text_preserve_transitions_and_ignore_replays() {
    use std::io::Write;
    warm_up();
    let args = ["osc7501", "--json"];
    let mut child = Command::new(env!("CARGO_BIN_EXE_spaceport"))
        .env_clear()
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
#[test]
fn stalled_outer_terminal_does_not_keep_an_exited_program_alive() {
    warm_up();
    let outer = rustix_openpty::openpty(None, None).unwrap();
    let home = tempfile::tempdir().unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_spaceport"))
        .env_clear().env("HOME", home.path()).current_dir(home.path())
        .env("HERDR_SOCKET_PATH", home.path().join("unused.sock"))
        .env("HERDR_PANE_ID", "w1:p1")
        .args(["osc7501","--","/bin/sh","-c",
            "trap '' HUP; (trap '' HUP; printf x; : >ready; exec /bin/dd if=/dev/zero bs=8192 count=64 2>/dev/null) & while [ ! -f ready ]; do :; done; exit 19"])
        .stdin(outer.user.try_clone().unwrap()).stdout(outer.user.try_clone().unwrap())
        .spawn().unwrap();
    let deadline = Instant::now() + COMMAND_LIMIT;
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            assert_eq!(status.code(), Some(19));
            return;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("the launcher stayed blocked writing to an unread terminal");
        }
        thread::yield_now();
    }
}
