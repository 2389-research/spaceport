// ABOUTME: Tests agent command selection and which started process the chat hears.
// ABOUTME: Preserves explicit custom paths while refusing unresolved bare names.
#![allow(clippy::expect_used, clippy::unwrap_used)]
use super::*;

fn options(program: &str) -> Options {
    let crate::cli::Parsed::Run(options) =
        crate::cli::parse(["--", program].map(Into::into)).unwrap()
    else {
        panic!("expected command options");
    };
    options
}

#[test]
fn a_missing_custom_bare_name_is_refused_before_spawn() {
    let root = tempfile::tempdir().unwrap();
    let name = format!("spaceport-fixture-{}", uuid::Uuid::new_v4());
    assert!(agent(&options(&name), root.path()).is_err());
}

#[test]
fn an_explicit_custom_relative_path_stays_explicit() {
    let root = tempfile::tempdir().unwrap();
    let mut selected = agent(&options("./fixture-agent"), root.path()).unwrap();
    let Command { program, .. } = (selected.command)(None).unwrap();
    assert_eq!(program.to_str(), Some("./fixture-agent"));
}

#[test]
fn what_a_replaced_process_says_never_reaches_the_session() {
    let current = Current::default();
    let replaced = current.next();
    let replacement = current.next();
    let (inputs, session) = bounded(2);
    let said = || Input::Agent(rpc::Inbound::Closed(None));

    assert!(!current.holds(0), "no process started before the first");
    assert!(
        !current.deliver(replaced, &inputs, said()),
        "the replaced process is the chat's no more"
    );
    assert!(session.is_empty(), "nothing it says reaches the session");
    assert!(
        current.deliver(replacement, &inputs, said()),
        "the process that replaced it is the chat's"
    );
    assert_eq!(session.len(), 1, "what it says reaches the session");
}

/// The agent the chat replaces is stopped, so an agent that never answered
/// never runs beside the one that takes its place.
#[cfg(unix)]
#[test]
fn starting_a_replacement_stops_the_agent_it_replaces() {
    let root = tempfile::tempdir().unwrap();
    // The agent reports its own process before it waits, so the test knows
    // which process the chat has to stop to replace it.
    let script = "printf '{\"jsonrpc\":\"2.0\",\"method\":\"ready\",\
                  \"params\":{\"pid\":%d}}\\n' $$; exec sleep 30";
    let (inputs, session) = bounded(8);
    let mut starter = Starter {
        command: Box::new(move |_| {
            Ok(Command {
                args: vec![
                    std::ffi::OsString::from("-c"),
                    std::ffi::OsString::from(script),
                ],
                program: std::ffi::OsString::from("/bin/sh"),
                reach: Box::new(Acp),
            })
        }),
        current: Current::default(),
        cwd: root.path().to_path_buf(),
        env: Vec::new(),
        inputs,
        started: Arc::default(),
    };
    let _first = starter.start(None).expect("the first agent starts");
    let heard = session
        .recv_timeout(Duration::from_secs(10))
        .expect("the agent never reported itself");
    let Input::Agent(rpc::Inbound::Notification { params, .. }) = heard else {
        panic!("the agent reports itself as a notification");
    };
    let pid = i32::try_from(params["pid"].as_u64().expect("the agent reports its pid"))
        .expect("a pid fits in an i32");
    let agent = rustix::process::Pid::from_raw(pid).expect("the agent reported a live pid");
    let replaced = starter.current.generation();

    let _second = starter.start(None).expect("the replacement starts");

    assert!(
        !starter.current.holds(replaced),
        "the replaced process speaks for the chat no more"
    );
    assert!(
        rustix::process::test_kill_process(agent).is_err(),
        "the agent the chat replaced was stopped"
    );
    assert_eq!(
        starter.started.lock().unwrap().len(),
        1,
        "stopped processes are pruned when a replacement starts"
    );
    stop_all(&starter.started);
}
