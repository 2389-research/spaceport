// ABOUTME: Word the three resume states and name only the selected workspace's terminals.
// ABOUTME: Prove no claim promises a resume, and a device no window draws reads nothing.
use super::*;
use spaceport_backend::resume::{Reason, Terminal as Reported};

#[test]
fn the_three_states_are_the_labels_the_issue_names() {
    assert_eq!(
        state(&Resume::Expected {
            program: "claude".into()
        }),
        fl!("resume-state-expected")
    );
    assert_eq!(
        state(&Resume::Shell {
            program: "vim".into(),
            reason: Reason::Untrusted
        }),
        fl!("resume-state-shell")
    );
    assert_eq!(
        state(&Resume::Unknown { gap: Gap::NoRecord }),
        fl!("resume-state-unknown")
    );
    // The literals the issue asks for, so a wording change is caught here.
    assert_eq!(
        state(&Resume::Expected {
            program: "claude".into()
        }),
        "Expected to resume"
    );
    assert_eq!(
        state(&Resume::Shell {
            program: "vim".into(),
            reason: Reason::NotChosen
        }),
        "Will return as a shell"
    );
    assert_eq!(state(&Resume::Unknown { gap: Gap::NoMethod }), "Unknown");
}

#[test]
fn an_expected_record_says_expected_and_never_promises() {
    let lines = lines(&Resume::Expected {
        program: "claude".into(),
    });
    assert_eq!(
        lines,
        vec![
            fl!("resume-expected-body", program = "claude"),
            fl!("resume-expected-note"),
        ]
    );
    let all = lines.join(" ");
    assert!(all.contains("claude"), "{all}");
    assert!(all.contains("expected, not promised"), "{all}");
    assert!(!all.contains("will restore"), "{all}");
}

#[test]
fn a_shell_names_the_reason_in_plain_words_and_says_rex_may_still_restore_it() {
    for (reason, message) in [
        (Reason::Untrusted, fl!("resume-reason-untrusted")),
        (Reason::NotChosen, fl!("resume-reason-not-chosen")),
        (Reason::RuleGone, fl!("resume-reason-rule-gone")),
        (Reason::Changed, fl!("resume-reason-changed")),
        (Reason::Unknown, fl!("resume-reason-unknown")),
    ] {
        let lines = lines(&Resume::Shell {
            program: "vim".into(),
            reason,
        });
        assert_eq!(
            lines,
            vec![
                fl!("resume-shell-body"),
                fl!("resume-shell-reason", reason = message.clone()),
                fl!("resume-shell-note"),
            ],
            "{reason:?}"
        );
    }
    // The reason Spaceport does not know is still a reason Rex gave.
    let unknown = lines(&Resume::Shell {
        program: "vim".into(),
        reason: Reason::Unknown,
    });
    assert!(unknown[1].contains(&fl!("resume-reason-unknown")));
    // Every shell answer carries the honesty line.
    let all = lines(&Resume::Shell {
        program: "vim".into(),
        reason: Reason::Untrusted,
    });
    assert_eq!(all[2], fl!("resume-shell-note"));
    assert!(all[2].contains("does not promise"), "{}", all[2]);
}

#[test]
fn an_unknown_says_which_read_failed_and_never_that_it_will_not_resume() {
    for (gap, message) in [
        (Gap::NoRecord, fl!("resume-why-no-record")),
        (Gap::ReadFailed, fl!("resume-why-read-failed")),
        (Gap::NoMethod, fl!("resume-why-no-method")),
    ] {
        let lines = lines(&Resume::Unknown { gap });
        assert_eq!(lines, vec![message, fl!("resume-unknown-note")], "{gap:?}");
    }
    let all = lines(&Resume::Unknown { gap: Gap::NoMethod });
    assert!(all[0].contains("program_resume_records"), "{}", all[0]);
    assert_eq!(all[1], fl!("resume-unknown-note"));
}

#[test]
fn the_read_names_the_selected_workspaces_terminals_only() {
    let mut monitor = Monitor::default();
    monitor.publish(crate::rex::tests::spaces::workspace_sample());
    // No window draws the device yet, so nothing is asked of Rex.
    assert!(monitor.resume_target().is_none());
    monitor.take_surface(crate::rex::tests::surface());
    let target = monitor
        .resume_target()
        .unwrap_or_else(|| panic!("the drawn workspace is read"));
    assert_eq!(target.session_id.as_ref(), "s");
    assert_eq!(target.label, "FixtureAlpha");
    let ids: Vec<&str> = target
        .terminals
        .iter()
        .map(|terminal| terminal.block_id.as_ref())
        .collect();
    // Every terminal of the workspace, across its tabs, and not its
    // nonterminal block: the fixture's "c" is a plugin and holds no program.
    assert_eq!(ids, ["a", "b"]);
    // The roster's own words, with the escape its label carried dropped.
    assert_eq!(target.terminals[0].label, "build");
    assert_eq!(target.terminals[1].label, "docs");
    // Another workspace of the same device is never read from this place.
    assert!(monitor.select(&("t".into(), "d".into()), crate::rex::tests::surface()));
    let other = monitor
        .resume_target()
        .unwrap_or_else(|| panic!("the other workspace is read once selected"));
    assert_eq!(other.session_id.as_ref(), "t");
    let ids: Vec<&str> = other
        .terminals
        .iter()
        .map(|terminal| terminal.block_id.as_ref())
        .collect();
    assert_eq!(ids, ["d"]);
    // A device whose connection ended has nothing to ask.
    monitor.fail(spaceport_control_protocol::protocol::rex::Failure::Unreachable);
    assert!(monitor.resume_target().is_none());
}

#[test]
fn a_report_counts_each_state_once() {
    let report = spaceport_backend::resume::Report {
        session_id: "s".into(),
        label: "web".into(),
        terminals: vec![
            Reported {
                block_id: "b-4f2a".into(),
                label: Some("claude".into()),
                resume: Resume::Expected {
                    program: "claude".into(),
                },
            },
            Reported {
                block_id: "b-9c31".into(),
                label: Some("vim".into()),
                resume: Resume::Shell {
                    program: "vim".into(),
                    reason: Reason::Untrusted,
                },
            },
            Reported {
                block_id: "b-1c07".into(),
                label: Some("shell".into()),
                resume: Resume::Unknown { gap: Gap::NoRecord },
            },
        ],
    };
    let counts = report.counts();
    assert_eq!((counts.expected, counts.shell, counts.unknown), (1, 1, 1));
}

#[test]
fn a_report_answers_its_own_target_and_nothing_else() {
    let mut monitor = Monitor::default();
    monitor.publish(crate::rex::tests::spaces::workspace_sample());
    monitor.take_surface(crate::rex::tests::surface());
    let target = monitor
        .resume_target()
        .unwrap_or_else(|| panic!("the drawn workspace is read"));
    let answering = spaceport_backend::resume::Report {
        session_id: "s".into(),
        label: "FixtureAlpha".into(),
        terminals: vec![
            Reported {
                block_id: "a".into(),
                label: Some("build".into()),
                resume: Resume::Expected {
                    program: "claude".into(),
                },
            },
            Reported {
                block_id: "b".into(),
                label: Some("docs".into()),
                resume: Resume::Unknown { gap: Gap::NoRecord },
            },
        ],
    };
    assert!(target.answered_by(&answering));
    // Another workspace's report, one terminal short, and one whose terminal
    // is named differently all leave the read due again.
    let mut other = answering.clone();
    other.session_id = "t".into();
    assert!(!target.answered_by(&other));
    let mut short = answering.clone();
    short.terminals.truncate(1);
    assert!(!target.answered_by(&short));
    let mut renamed = answering.clone();
    renamed.terminals[1].label = Some("shell".into());
    assert!(!target.answered_by(&renamed));
    let mut replaced = answering.clone();
    replaced.terminals[1].block_id = "c".into();
    assert!(!target.answered_by(&replaced));
    // A report for a workspace no window draws answers nothing here.
    assert!(
        monitor
            .resume_target()
            .is_some_and(|target| target.answered_by(&answering))
    );
}
