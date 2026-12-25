//! A private Core reports terminal facts without inferring agent activity.

use super::*;
use crate::{
    event::{Notice, TerminalChange},
    wire::StatusState,
};

#[test]
#[ignore = "needs HERDR_CORE_TEST_BINARY"]
fn reported_status_and_unreported_process_are_distinct() {
    let binary = std::env::var_os("HERDR_CORE_TEST_BINARY").expect("HERDR_CORE_TEST_BINARY");
    let mut sandbox = Sandbox::start(binary);
    let core = sandbox.connect();
    let mut events = core.subscribe().unwrap();

    let quiet = core
        .run(&Run {
            argv: &["sh".into(), "-c".into(), "sleep 30".into()],
            ..Run::default()
        })
        .unwrap();
    assert_eq!(core.terminal_get(&quiet.address).unwrap().status, None);

    let reported = core
        .run(&Run {
            argv: &[
                "sh".into(),
                "-c".into(),
                "printf '\\033]7501;state=blocked:kind=permission:app=fixture\\033\\\\'; sleep 30"
                    .into(),
            ],
            ..Run::default()
        })
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut saw_status_event = false;
    while !saw_status_event {
        assert!(
            Instant::now() < deadline,
            "Core did not report the fixture status"
        );
        saw_status_event = events.next(Duration::from_millis(100)).unwrap().into_iter().any(|notice| {
            matches!(notice, Notice::Event(event)
                if event.terminal == reported.address
                    && matches!(event.change, TerminalChange::Status { reported: true, status: Some(ref status), .. }
                        if status.state == StatusState::Blocked && status.kind.as_deref() == Some("permission")))
        });
    }
    let listed = core.list(false).unwrap();
    assert!(
        listed
            .terminals
            .iter()
            .any(|terminal| terminal.address == quiet.address && terminal.status.is_none())
    );
    assert!(listed.terminals.iter().any(|terminal| {
        terminal.address == reported.address
            && terminal.status.as_ref().is_some_and(|status| {
                status.state == StatusState::Blocked && status.kind.as_deref() == Some("permission")
            })
    }));

    core.kill(&quiet.address).unwrap();
    core.kill(&reported.address).unwrap();
    sandbox.stop().unwrap();
}

/// What tells a waiting shell from running work: a terminal's own program is
/// in front in both, so only its arguments differ, and an idle program can
/// still report on a helper that works.
#[test]
#[ignore = "needs HERDR_CORE_TEST_BINARY"]
fn a_waiting_shell_and_a_direct_program_differ_only_in_what_they_are() {
    let binary = std::env::var_os("HERDR_CORE_TEST_BINARY").expect("HERDR_CORE_TEST_BINARY");
    let mut sandbox = Sandbox::start(binary);
    let core = sandbox.connect();
    let mut events = core.subscribe().unwrap();
    let start = |argv: &[&str]| {
        let argv: Vec<String> = argv.iter().map(ToString::to_string).collect();
        let run = Run {
            argv: &argv,
            ..Run::default()
        };
        core.run(&run).unwrap().address
    };
    let shell = start(&[]);
    let program = start(&["sleep", "30"]);
    let helper = start(&[
        "sh",
        "-c",
        "printf '\\033]7501;state=idle:app=fixture\\033\\\\\\033]7501;id=one:state=working\\033\\\\'; sleep 30",
    ]);
    let deadline = Instant::now() + Duration::from_secs(10);
    let get = |address: &str| core.terminal_get(address).unwrap();
    let mut settled = false;
    while !settled {
        let facts = [get(&shell), get(&program), get(&helper)];
        assert!(Instant::now() < deadline, "not reported: {facts:#?}");
        settled = facts[..2].iter().all(|it| it.foreground.is_some())
            && facts[2]
                .records
                .values()
                .any(|it| it.state == StatusState::Working);
        // Blocks until the Core reports something, or a short while passes.
        events.next(Duration::from_millis(100)).unwrap();
    }
    for (address, name) in [(&shell, None), (&program, Some("sleep"))] {
        let terminal = get(address);
        let front = terminal.foreground.unwrap();
        assert_eq!(Some(front.pid), terminal.pid, "its own program is in front");
        if let Some(name) = name {
            assert_eq!(front.argv, [name, "30"]);
        } else {
            assert_eq!(front.argv[1..], ["-l"], "a login shell with no command");
        }
    }
    let idle = get(&helper).status.unwrap();
    assert_eq!(idle.state, StatusState::Idle, "its own word is still idle");
    for address in [&shell, &program, &helper] {
        core.kill(address).unwrap();
    }
    sandbox.stop().unwrap();
}
