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

#[path = "idle_history/osc7501.rs"]
mod osc7501;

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
    let working = diagnostics(&test);
    assert_eq!(working["status"], "working");
    report(&test.sandbox, &pane, 2, "idle");
    let first = age(&mut test, &pane, 0);
    assert_eq!(first["lower_bound"], false);
    let agent = diagnostics(&test);
    let previous = &agent["change"]["previous"];
    assert_eq!(previous["across_gap"], false);
    assert!(agent["sequence"].as_u64().unwrap() > working["sequence"].as_u64().unwrap());
    // Herdr can mark the completion seen between the age and diagnostics reads.
    match (previous["status"].as_str(), agent["status"].as_str()) {
        (Some("working"), Some("idle" | "done")) => {
            assert_eq!(previous["sequence"], working["sequence"]);
        }
        (Some("done"), Some("idle")) => assert_eq!(previous["sequence"], agent["sequence"]),
        _ => panic!("unexpected completion transition: {agent}"),
    }
    assert_eq!(agent["idle"]["onset_observed"], true);
    assert_eq!(agent["change"]["idle_restored"], false);
    quit(&mut test);

    launch(&mut test);
    let restored = age(&mut test, &pane, 0);
    assert_eq!(restored["lower_bound"], false);
    let restored_agent = diagnostics(&test);
    assert_eq!(restored_agent["change"]["idle_restored"], true);
    assert_eq!(restored_agent["idle"], agent["idle"]);
    assert_ne!(restored_agent["target"], agent["target"]);
    assert!(restored["seconds"].as_u64().unwrap() >= first["seconds"].as_u64().unwrap());
    quit(&mut test);

    report(&test.sandbox, &pane, 3, "working");
    report(&test.sandbox, &pane, 4, "idle");
    launch(&mut test);
    let rediscovered = age(&mut test, &pane, 0);
    assert_eq!(rediscovered["lower_bound"], true);
    let changed = diagnostics(&test);
    assert_eq!(changed["change"]["idle_restored"], false);
    assert_eq!(changed["idle"]["onset_observed"], false);
    assert_ne!(changed["sequence"], agent["sequence"]);
    quit(&mut test);
}

fn diagnostics(test: &Isolated) -> Value {
    let (code, page) = cli(&test.sandbox, &["observe", "agents"]);
    assert_eq!(code, Some(0), "{page}");
    assert_eq!(page["total"], 1);
    page["agents"][0].clone()
}

#[test]
#[ignore = "requires active desktop and explicit HERDR_TEST_BINARY"]
fn native_workspace_briefing() {
    let sandbox = Sandbox::new();
    let config = sandbox.dir.join("config/spaceport");
    fs::create_dir_all(&config).unwrap();
    fs::write(
        config.join("config.local.toml"),
        "agent_entry = 'workspace'\n",
    )
    .unwrap();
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
    let status = ["briefing", "status", &pane];
    let (code, reading) = cli(&test.sandbox, &status);
    assert_eq!(code, Some(0), "{reading}");
    assert_eq!(reading["pane_id"], pane);
    assert_eq!(reading["label"], "working");
    assert_eq!(reading["unread"], 1);
    let through = reading["through"].as_str().unwrap();
    let (code, marked) = cli(
        &test.sandbox,
        &["briefing", "mark", &pane, "--through", through],
    );
    assert_eq!(code, Some(0), "{marked}");
    assert_eq!(marked["through"], through);
    assert_eq!(cli(&test.sandbox, &status).1["unread"], 0);
    let (code, opened) = cli(&test.sandbox, &["briefing", "open", &pane]);
    assert_eq!(code, Some(0), "{opened}");
    assert_eq!(opened["pane_id"], pane);
    assert_eq!(focused_pane(&test.sandbox), pane);
    quit(&mut test);
}
