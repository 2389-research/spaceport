// ABOUTME: Drives the real launcher, private PTY, daemon metadata and desktop CLI.
// ABOUTME: Keeps a conflicting daemon report throughout capture and verifies cleanup.
use super::*;

struct Launcher(Option<Child>);

impl Drop for Launcher {
    fn drop(&mut self) {
        stop_children([&mut self.0]);
    }
}

fn wait_report(test: &Isolated, expected: Value) -> Value {
    let deadline = Instant::now() + TIMEOUT;
    loop {
        let agent = diagnostics(test);
        assert_eq!(agent["status"], "working");
        assert_eq!(agent["section"], "agents-working");
        if agent["osc7501"]["state"] == expected {
            return agent;
        }
        assert!(Instant::now() < deadline, "{agent}");
    }
}

#[test]
#[ignore = "requires active desktop and explicit HERDR_TEST_BINARY"]
fn native_program_status() {
    let sandbox = Sandbox::new();
    let mut daemon = sandbox
        .command(daemon_binary(), "daemon.log")
        .arg("server")
        .spawn()
        .unwrap();
    sandbox.wait_for_daemon(&mut daemon, TIMEOUT);
    let mut test = Isolated {
        sandbox,
        daemon: Some(daemon),
        gui: None,
    };
    let pane = focused_pane(&test.sandbox);

    let pair = rustix_openpty::openpty(None, None).unwrap();
    let before = rustix::termios::tcgetattr(&pair.user).unwrap();
    let script = r#"
        set -e
        stty raw -echo
        printf '\033]7501;?\007'
        IFS= read -r -n "$1" reply
        test "$reply" = "$2"
        printf '\033]7501;state=idle:app=private\007\033]7501;state=blocked:id=dialog:kind=permission:msg=cHJpdmF0ZQ==\033\\'
        IFS= read -r -n 1 key
        test "$key" = x
        printf '\033]7501;state=clear:id=dialog\007'
        IFS= read -r -n 1 key
        test "$key" = y
        exit 17
    "#;
    let reply = spaceport_terminal::program::CAPABILITIES;
    let mut launcher = Launcher(Some(
        test.sandbox
            .command(env!("CARGO_BIN_EXE_spaceport"), "launcher.log")
            .env("HERDR_PANE_ID", &pane)
            .args(["osc7501", "--", "/bin/bash", "-c", script, "fixture"])
            .arg(reply.len().to_string())
            .arg(std::str::from_utf8(reply).unwrap())
            .stdin(pair.user.try_clone().unwrap())
            .stdout(pair.user.try_clone().unwrap())
            .spawn()
            .unwrap(),
    ));
    // Even when Herdr has no registered agent for a pane, its metadata is readable.
    let deadline = Instant::now() + TIMEOUT;
    loop {
        let (code, row) = cli(&test.sandbox, &["osc7501", "--pane", &pane]);
        assert_eq!(code, Some(0), "{row}");
        if row["osc7501"]["state"] == "blocked" {
            assert_eq!(row["osc7501"]["kind"], "permission");
            assert!(!row.to_string().contains("private"));
            break;
        }
        assert!(Instant::now() < deadline, "{row}");
    }
    report(&test.sandbox, &pane, 1, "working");
    launch(&mut test);
    assert!(age(&mut test, &pane, 4).is_null());
    let blocked = wait_report(&test, json!("blocked"));
    assert_eq!(blocked["osc7501"]["kind"], "permission");
    assert_eq!(blocked["osc7501"]["previous"], "idle");
    assert!(!blocked.to_string().contains("private"));
    rustix::io::write(&pair.controller, b"x").unwrap();
    let idle = wait_report(&test, json!("idle"));
    assert_eq!(idle["osc7501"]["previous"], "blocked");
    rustix::io::write(&pair.controller, b"y").unwrap();
    wait_report(&test, Value::Null);
    assert_eq!(
        launcher.0.as_mut().unwrap().wait().unwrap().code(),
        Some(17)
    );
    // macOS sets PENDIN until canonical mode reprocesses the next input.
    rustix::io::write(&pair.controller, b"ok\n").unwrap();
    let mut line = [0; 3];
    assert_eq!(rustix::io::read(&pair.user, &mut line[..]).unwrap(), 3);
    assert_eq!(line, *b"ok\n");
    assert_eq!(
        rustix::termios::tcgetattr(&pair.user).unwrap().local_modes,
        before.local_modes
    );
    quit(&mut test);
}
