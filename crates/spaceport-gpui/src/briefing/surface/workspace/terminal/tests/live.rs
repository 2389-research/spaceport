// ABOUTME: Read a background tab from the installed CLI in a private test home.
// ABOUTME: Ensure a second tab, a stale report and a wrong workspace cannot supply its text.
use super::*;
use std::{
    fs,
    os::unix::fs::symlink,
    process::{Child, Stdio},
    time::Instant,
};
#[path = "../../../../../../../test-support/sandbox.rs"]
// 2026-12-26: Use the shared fixture that also supports unrelated live clients.
#[allow(dead_code, clippy::disallowed_methods, clippy::expect_used)]
mod sandbox;

struct Daemon(Option<Child>);
impl Drop for Daemon {
    fn drop(&mut self) {
        sandbox::stop_children([&mut self.0]);
    }
}

#[test]
#[ignore = "requires HERDR_TEST_BINARY and a disposable daemon"]
fn reads_only_the_verified_background_pane() {
    let s = sandbox::Sandbox::new();
    let exe = sandbox::daemon_binary();
    let bin = s.dir.join(".local/bin");
    fs::create_dir_all(&bin).unwrap();
    symlink(&exe, bin.join("herdr")).unwrap();
    let timeout = Duration::from_secs(8);
    let mut daemon = Daemon(Some(
        s.command(&exe, "daemon.log").arg("server").spawn().unwrap(),
    ));
    s.wait_for_daemon(daemon.0.as_mut().unwrap(), timeout);
    let cli = |args: &[&str]| {
        let o = s
            .command(&exe, "cli.log")
            .args(args)
            .stdout(Stdio::piped())
            .output()
            .unwrap();
        assert!(o.status.success(), "{args:?}");
        String::from_utf8(o.stdout).unwrap()
    };
    cli(&["workspace", "create", "--focus"]);
    // Wait for PS1. Input sent before the shell starts echoes as plain output.
    let deadline = Instant::now() + timeout;
    while !cli(&["pane", "read", "w1:p1", "--source", "visible"]).contains("LIVE>") {
        assert!(Instant::now() < deadline);
    }
    cli(&["pane", "run", "w1:p1", "printf 'Fixed the tab order.\\n'"]);
    let deadline = Instant::now() + timeout;
    while !cli(&["pane", "read", "w1:p1", "--source", "visible"]).contains("\nFixed the tab order.")
    {
        assert!(Instant::now() < deadline);
    }
    cli(&[
        "pane",
        "report-agent",
        "w1:p1",
        "--source",
        "codex-hook",
        "--agent",
        "codex",
        "--state",
        "working",
        "--seq",
        "1",
    ]);
    cli(&["tab", "create", "--focus"]);
    let mut host = Host::new(&spaceport_client::ConnectTarget::Local).unwrap();
    host.env = s
        .command(&exe, "env.log")
        .get_envs()
        .filter_map(|(k, v)| Some((k.to_str()?.into(), v?.to_str()?.into())))
        .collect();
    let flag = AtomicBool::new(false);
    let client = spaceport_client::connect(
        spaceport_client::ConnectTarget::Socket(s.socket()),
        spaceport_client::ConnectOptions::default(),
    )
    .unwrap();
    let deadline = Instant::now() + timeout;
    let pane = loop {
        if let spaceport_client::ClientEvent::Snapshot(snapshot) =
            client.events.recv_deadline(deadline).unwrap()
            && let Some(agent) = snapshot.agents.iter().find(|a| a.pane_id == "w1:p1")
        {
            break Pane::from(agent);
        }
    };
    client.handle.disconnect();
    let read = |p: &Pane| capture(&host, std::slice::from_ref(p), &flag).unwrap();
    assert_eq!(
        read(&pane).get(&pane).map(String::as_str),
        Some("Fixed the tab order.")
    );
    for other in [
        Pane {
            workspace_id: "w2".into(),
            ..pane.clone()
        },
        Pane {
            tab_id: "w1:t2".into(),
            ..pane.clone()
        },
        Pane {
            state_change_seq: 2,
            ..pane.clone()
        },
        Pane {
            agent: "claude".into(),
            ..pane.clone()
        },
    ] {
        assert!(read(&other).is_empty());
    }
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&cli(&["api", "snapshot"])).unwrap()["result"]["snapshot"]
            ["focused_tab_id"],
        "w1:t2"
    );
}
