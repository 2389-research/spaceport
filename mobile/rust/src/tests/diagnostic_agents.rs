// ABOUTME: Checks the mobile diagnostics API against a disposable Herdr daemon.
// ABOUTME: Compares conflicting status signals and verifies token removal.
use super::*;
use sandbox::{Sandbox, daemon_binary, stop_children};
use serde_json::{Value, json};
use spaceport_client::{ConnectTarget, connect};
use std::{
    io::{BufRead, BufReader, Write},
    os::unix::net::UnixStream,
    process::Child,
    sync::Mutex,
    time::{Duration, Instant},
};

const LIMIT: Duration = Duration::from_secs(15);

struct Daemon(Option<Child>);

impl Drop for Daemon {
    fn drop(&mut self) {
        stop_children([&mut self.0]);
    }
}

fn report(sandbox: &Sandbox, method: &str, params: Value) {
    let mut stream = UnixStream::connect(sandbox.dir.join("a.sock")).unwrap();
    stream.set_read_timeout(Some(LIMIT)).unwrap();
    let request = json!({"id":"mobile", "method":method, "params":params});
    writeln!(stream, "{request}").unwrap();
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line).unwrap();
    let reply: Value = serde_json::from_str(&line).unwrap();
    assert!(reply.get("result").is_some(), "{reply}");
}

fn until<T>(mut read: impl FnMut() -> Option<T>) -> T {
    let deadline = Instant::now() + LIMIT;
    loop {
        if let Some(value) = read() {
            return value;
        }
        assert!(Instant::now() < deadline, "no matching roster update");
        std::thread::yield_now();
    }
}

#[test]
#[ignore = "requires an explicit HERDR_TEST_BINARY"]
fn compare_live_agent_reports() {
    let sandbox = Sandbox::new();
    let mut daemon = Daemon(Some(
        sandbox
            .command(daemon_binary(), "daemon.log")
            .arg("server")
            .spawn()
            .unwrap(),
    ));
    sandbox.wait_for_daemon(daemon.0.as_mut().unwrap(), LIMIT);
    let options = geometry(80, 24, 8, 16).unwrap();
    let client = connect(ConnectTarget::Socket(sandbox.socket()), options).unwrap();
    let session = MobileSession::from_client(
        client,
        Arc::new(Mutex::new(Projection::new(options))),
        None,
        Arc::default(),
        None,
    )
    .unwrap();
    let pane = until(|| session.poll(0)?.focused_pane);
    report(
        &sandbox,
        "pane.report_agent",
        json!({
            "pane_id":pane, "source":"claude-hook", "agent":"claude", "seq":1, "state":"working"
        }),
    );
    let token = spaceport_backend::program::TOKEN;
    for value in [Some(r#"["blocked","question",null,100,"working"]"#), None] {
        report(
            &sandbox,
            "pane.report_metadata",
            json!({
                "pane_id":pane, "source":token, "ttl_ms":45000, "tokens":{(token):value}
            }),
        );
        let row = until(|| {
            let report: Value = serde_json::from_str(&session.diagnostic_agents()?).unwrap();
            let agent = report["agents"].get(0)?;
            (agent["osc7501"].is_null() == value.is_none()).then(|| agent.clone())
        });
        assert_eq!(row["status"], "working");
        if value.is_some() {
            assert_eq!(row["osc7501"]["kind"], "question");
        }
    }
    session.disconnect();
}
