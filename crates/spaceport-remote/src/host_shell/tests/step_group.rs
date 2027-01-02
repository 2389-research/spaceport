// ABOUTME: Pins that dropping the shell also stops the steps it started.
// ABOUTME: A timed-out step must leave no pipeline behind, reparented to init.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;

/// Whether the process `pid` is still running.
fn alive(pid: u32) -> bool {
    rustix::process::Pid::from_raw(pid as i32)
        .map(|pid| rustix::process::test_kill_process(pid).is_ok())
        .unwrap_or(false)
}

#[test]
fn dropping_the_shell_stops_the_step_it_started() {
    let home = tempfile::tempdir().unwrap();
    let mut command = Command::new("/bin/sh");
    command
        .arg("-s")
        .env_clear()
        .env("HOME", home.path())
        .env("PATH", "/usr/bin:/bin")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut shell = Shell::start(command).unwrap();
    // A step that leaves a descendant of its own: the shape of the `top | grep`
    // pipeline a timed-out load sample leaves behind.
    let output = shell
        .run("sleep 60 & echo $!", Duration::from_secs(5))
        .unwrap();
    let pid: u32 = String::from_utf8_lossy(output.stdout.as_bytes())
        .trim()
        .parse()
        .expect("the step printed the descendant's process id");
    assert!(alive(pid), "the descendant runs during the step");
    drop(shell);
    let deadline = Instant::now() + Duration::from_secs(5);
    while alive(pid) && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(10));
    }
    assert!(!alive(pid), "the descendant went with the shell");
}
