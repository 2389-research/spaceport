// ABOUTME: Exercise Mac discovery against a disposable Herdr and the built observer.
// ABOUTME: Verify the session, foreground process and reply through the real chat protocol.
use super::*;
use spaceport_chat_protocol::{
    ClientKind, ClientMessage, EntryKind, REVISION, ServerMessage, VERSION, read_frame, write_frame,
};
use std::{
    fs,
    os::unix::fs::symlink,
    path::PathBuf,
    process::{Child, Stdio},
};

#[path = "../../../../test-support/sandbox.rs"]
// 2026-12-25: The shared fixture also serves integration tests with more setup.
#[allow(dead_code, clippy::disallowed_methods, clippy::expect_used)]
mod sandbox;

const SESSION: &str = "01941f29-7c00-7000-8000-000000000001";
struct Children {
    daemon: Option<Child>,
    reader: Option<Child>,
}
impl Drop for Children {
    fn drop(&mut self) {
        sandbox::stop_children([&mut self.reader, &mut self.daemon]);
    }
}

#[test]
#[ignore = "needs HERDR_TEST_BINARY and SPACEPORT_TEST_ACP_BINARY"]
fn observes_existing_mac_sessions() {
    for agent in [Agent::Codex, Agent::Claude] {
        observe(agent);
    }
}

fn observe(agent: Agent) {
    let s = sandbox::Sandbox::new();
    let exe = sandbox::daemon_binary();
    let helper = PathBuf::from(std::env::var_os("SPACEPORT_TEST_ACP_BINARY").unwrap());
    assert!(helper.is_absolute() && helper.is_file());
    let bin = s.dir.join(".local/bin");
    fs::create_dir_all(&bin).unwrap();
    symlink(&exe, bin.join("herdr")).unwrap();
    symlink(&helper, bin.join("sheprd-acp")).unwrap();
    let mut children = Children {
        daemon: Some(s.command(&exe, "daemon.log").arg("server").spawn().unwrap()),
        reader: None,
    };
    s.wait_for_daemon(children.daemon.as_mut().unwrap(), Duration::from_secs(5));
    let cli = |args: &[&str]| {
        let out = s
            .command(&exe, "cli.log")
            .args(args)
            .stdout(Stdio::piped())
            .output()
            .unwrap();
        assert!(out.status.success(), "{args:?}");
        String::from_utf8(out.stdout).unwrap()
    };
    cli(&["workspace", "create", "--focus"]);
    // Keep the foreground process alive without credentials or a network request.
    let name = agent.name();
    let program = s.dir.join(name);
    symlink("/bin/cat", &program).unwrap();
    cli(&["pane", "run", "w1:p1", program.to_str().unwrap()]);
    let deadline = Instant::now() + Duration::from_secs(5);
    while !cli(&["pane", "process-info", "--pane", "w1:p1"]).contains(name) {
        assert!(Instant::now() < deadline);
    }
    cli(&[
        "pane",
        "report-agent",
        "w1:p1",
        "--source",
        &format!("{name}-hook"),
        "--agent",
        name,
        "--state",
        "working",
        "--seq",
        "1",
        "--agent-session-id",
        SESSION,
    ]);
    let mut host = Host::new(&ConnectTarget::Local).unwrap();
    host.env = s
        .command(&exe, "env.log")
        .get_envs()
        .filter_map(|(k, v)| Some((k.to_str()?.into(), v?.to_str()?.into())))
        .collect();
    let inspect =
        || inspect_host(&host, &scope(), &["w1:p1".into()], &AtomicBool::new(false)).unwrap();
    assert!(
        inspect().is_empty(),
        "a status alone cannot name a conversation"
    );
    cli(&[
        "pane",
        "report-agent-session",
        "w1:p1",
        "--source",
        &format!("herdr:{name}"),
        "--agent",
        name,
        "--agent-session-id",
        SESSION,
        "--seq",
        "2",
    ]);
    let bindings = inspect();
    let [binding] = bindings.as_slice() else {
        panic!("missing verified {name} binding")
    };
    assert_eq!(binding.session_id, SESSION);
    assert_eq!(binding.agent, agent);
    // Exercise SSH helper selection with the same isolated host and no network.
    let remote = Scope {
        target: ConnectTarget::Ssh {
            target: "fixture".into(),
            session: "default".into(),
        },
        ..scope()
    };
    let remote_bindings =
        inspect_host(&host, &remote, &["w1:p1".into()], &AtomicBool::new(false)).unwrap();
    assert_eq!(
        remote_bindings,
        vec![Binding {
            herdr_session: Some("default".into()),
            ..binding.clone()
        }]
    );
    check_transcript(&s, binding, &mut children);
}

fn check_transcript(s: &sandbox::Sandbox, binding: &Binding, children: &mut Children) {
    let agent = binding.agent;
    let name = agent.name();
    let helper = s.dir.join(".local/bin/sheprd-acp");
    let path = if agent == Agent::Codex {
        s.dir.join(format!(
            ".codex/sessions/2025/01/01/rollout-2025-01-01-{SESSION}.jsonl"
        ))
    } else {
        s.dir
            .join(format!(".claude/projects/-work/{SESSION}.jsonl"))
    };
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let log = if agent == Agent::Codex {
        r#"{"type":"session_meta","payload":{"id":"SESSION"}}
{"type":"response_item","payload":{"type":"message","role":"assistant","content":[{"type":"output_text","text":"Fixed the tab order."}]}}
"#
    } else {
        r#"{"type":"assistant","sessionId":"SESSION","message":{"content":"Fixed the tab order."}}
"#
    };
    let read = |started: u64, children: &mut Children| {
        children.reader = Some(
            s.command(&helper, "reader.log")
                .args([
                    "observe",
                    name,
                    SESSION,
                    &binding.pid.to_string(),
                    &started.to_string(),
                    "--pane",
                    "w1:p1",
                ])
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
                .unwrap(),
        );
        let child = children.reader.as_mut().unwrap();
        write_frame(
            child.stdin.as_mut().unwrap(),
            &ClientMessage::Hello {
                client: ClientKind::Gui,
                questions: false,
                revision: REVISION,
                since: None,
                version: VERSION,
            },
        )
        .unwrap();
        let output = child.stdout.as_mut().unwrap();
        let Some(ServerMessage::Welcome { .. }) = read_frame(output).unwrap() else {
            return None;
        };
        let Some(ServerMessage::Snapshot { transcript, .. }) = read_frame(output).unwrap() else {
            panic!("missing transcript")
        };
        Some(transcript)
    };
    fs::write(&path, log.replace("SESSION", "wrong-session")).unwrap();
    assert!(read(binding.started_ticks, children).is_none());
    sandbox::stop_children([&mut children.reader]);
    fs::write(&path, log.replace("SESSION", SESSION)).unwrap();
    assert!(read(binding.started_ticks + 1, children).is_none());
    sandbox::stop_children([&mut children.reader]);
    let transcript = read(binding.started_ticks, children).unwrap();
    assert!(transcript.read_only);
    assert_eq!(transcript.session.unwrap().id, SESSION);
    assert!(
        matches!(&transcript.entries[0].kind,EntryKind::Agent{text} if text=="Fixed the tab order.")
    );
}
