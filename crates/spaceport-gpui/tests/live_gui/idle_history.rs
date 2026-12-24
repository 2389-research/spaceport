// ABOUTME: Relaunches the normal desktop client against one private Herdr daemon.
// ABOUTME: Checks that the CLI reports a witnessed idle spell only while its sequence holds.
use super::*;
use serde_json::{Value, json};
use spaceport_client::{ClientEvent, ConnectOptions, ConnectTarget, connect};
use std::{
    io::{BufRead, BufReader, Write},
    os::unix::net::UnixStream,
    process::Stdio,
};

const TIMEOUT: Duration = Duration::from_secs(30);

fn focused_pane(sandbox: &Sandbox) -> String {
    let client = connect(
        ConnectTarget::Socket(sandbox.socket()),
        ConnectOptions::default(),
    )
    .unwrap();
    let deadline = Instant::now() + TIMEOUT;
    loop {
        let event = client
            .events
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .unwrap();
        if let ClientEvent::Snapshot(snapshot) = event {
            client.handle.disconnect();
            return snapshot.focused_pane_id.clone().unwrap();
        }
    }
}

fn report(sandbox: &Sandbox, pane: &str, seq: u64, state: &str) {
    let mut stream = UnixStream::connect(sandbox.dir.join("a.sock")).unwrap();
    stream.set_read_timeout(Some(TIMEOUT)).unwrap();
    let request = json!({
        "id": format!("idle-{seq}"), "method": "pane.report_agent",
        "params": {"pane_id": pane, "source": "claude-hook", "agent": "claude", "seq": seq, "state": state}
    });
    writeln!(stream, "{request}").unwrap();
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line).unwrap();
    let reply: Value = serde_json::from_str(&line).unwrap();
    assert!(reply.get("error").is_none(), "{reply}");
}

fn cli(sandbox: &Sandbox, args: &[&str]) -> (Option<i32>, Value) {
    let output = sandbox
        .command(env!("CARGO_BIN_EXE_spaceport"), "control.log")
        .args(args)
        .arg("--json")
        .stdout(Stdio::piped())
        .output()
        .unwrap();
    (
        output.status.code(),
        serde_json::from_slice(&output.stdout).unwrap_or_default(),
    )
}

fn age(test: &mut Isolated, pane: &str, code: i32) -> Value {
    let deadline = Instant::now() + TIMEOUT;
    loop {
        assert!(test.gui.as_mut().unwrap().try_wait().unwrap().is_none());
        let (status, reply) = cli(&test.sandbox, &["ui", "agent-idle", "--pane", pane]);
        if status == Some(code) && reply["pane"] == pane {
            return reply["age"].clone();
        }
        assert!(
            Instant::now() < deadline,
            "expected {code}, got {status:?} {reply}"
        );
    }
}

fn launch(test: &mut Isolated) {
    let mut gui = gui_command(&test.sandbox, |_| None);
    gui.env("SHELL", test.sandbox.dir.join("missing-shell"));
    test.gui = Some(gui.spawn().unwrap());
}

fn quit(test: &mut Isolated) {
    let child = test.gui.as_mut().unwrap();
    let (code, status) = cli(&test.sandbox, &["status"]);
    assert_eq!(code, Some(0));
    assert_eq!(status["pid"], child.id());
    assert_eq!(cli(&test.sandbox, &["app", "quit"]).0, Some(0));
    assert!(child.wait().unwrap().success());
    test.gui = None;
    assert!(test.daemon.as_mut().unwrap().try_wait().unwrap().is_none());
}

#[test]
#[ignore = "requires active desktop and explicit HERDR_TEST_BINARY"]
fn native_idle_history() {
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
    report(&test.sandbox, &pane, 1, "working");
    launch(&mut test);
    assert!(age(&mut test, &pane, 4).is_null());
    report(&test.sandbox, &pane, 2, "idle");
    let first = age(&mut test, &pane, 0);
    assert_eq!(first["lower_bound"], false);
    quit(&mut test);

    launch(&mut test);
    let restored = age(&mut test, &pane, 0);
    assert_eq!(restored["lower_bound"], false);
    assert!(restored["seconds"].as_u64().unwrap() >= first["seconds"].as_u64().unwrap());
    quit(&mut test);

    report(&test.sandbox, &pane, 3, "working");
    report(&test.sandbox, &pane, 4, "idle");
    launch(&mut test);
    assert!(age(&mut test, &pane, 4).is_null());
    quit(&mut test);
}
