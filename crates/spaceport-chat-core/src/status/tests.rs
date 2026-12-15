//! Every precedence pair a chat can show, and the connection state that never
//! changes one.

use super::*;
use crate::{Error, session::Session};
use spaceport_chat_protocol::{
    ByeReason, Cursor, Entry, EntryId, EntryKind, Permission, PermissionId, PermissionKind,
    PermissionOption, Question, QuestionField, QuestionId, QuestionKind, ServerMessage, VERSION,
};

fn permission() -> Permission {
    Permission {
        call_id: None,
        id: PermissionId(1),
        options: vec![PermissionOption {
            id: "allow".into(),
            kind: PermissionKind::AllowOnce,
            name: "Allow".into(),
        }],
        title: "Run the tests?".into(),
    }
}

fn settled(status: Status) -> Primary {
    Primary::Settled(status)
}

fn question() -> Question {
    Question {
        call_id: None,
        fields: vec![QuestionField {
            id: "checks".into(),
            kind: QuestionKind::MultiSelect {
                options: Vec::new(),
                max: None,
            },
            label: "Which checks should run?".into(),
            required: true,
        }],
        id: QuestionId(1),
        message: "Pick the checks.".into(),
    }
}

/// Every way a program can report the conversation between turns.
fn statuses() -> Vec<Status> {
    vec![
        Status::Starting,
        Status::Idle,
        Status::Working,
        Status::Failed {
            message: "no answer".into(),
        },
        Status::Exited {
            message: "gone".into(),
            restarts: false,
        },
        Status::Exited {
            message: "gone".into(),
            restarts: true,
        },
    ]
}

#[test]
fn a_pending_approval_needs_the_user_before_anything_else() {
    let mut transcript = Transcript::new("Claude");
    transcript.permissions = vec![permission()];
    for status in statuses() {
        transcript.status = status.clone();
        for stopping in [false, true] {
            assert_eq!(
                Primary::of(&transcript, false, stopping),
                Primary::NeedsAnswer,
                "{status:?} stopping {stopping}"
            );
        }
    }
}

#[test]
fn a_pending_question_needs_the_user_before_anything_else() {
    let mut transcript = Transcript::new("Claude");
    transcript.questions = vec![question()];
    for status in statuses() {
        transcript.status = status.clone();
        for stopping in [false, true] {
            assert_eq!(
                Primary::of(&transcript, false, stopping),
                Primary::NeedsAnswer,
                "{status:?} stopping {stopping}"
            );
        }
    }
}

#[test]
fn a_daemons_blocked_report_needs_the_user_before_anything_else() {
    let mut transcript = Transcript::new("Claude");
    for status in statuses() {
        transcript.status = status.clone();
        for stopping in [false, true] {
            assert_eq!(
                Primary::of(&transcript, true, stopping),
                Primary::NeedsAnswer,
                "{status:?} stopping {stopping}"
            );
        }
    }
}

#[test]
fn a_stop_the_program_has_not_heard_outranks_the_running_turn() {
    let mut transcript = Transcript::new("Claude");
    transcript.status = Status::Working;
    assert_eq!(
        Primary::of(&transcript, false, true),
        Primary::Stopping,
        "a turn still running is stopping, not working"
    );
    assert_eq!(Primary::of(&transcript, false, false), Primary::Working);
}

#[test]
fn a_stop_of_a_turn_already_over_leaves_the_program_its_say() {
    let mut transcript = Transcript::new("Claude");
    for status in statuses()
        .into_iter()
        .filter(|status| *status != Status::Working)
    {
        transcript.status = status.clone();
        assert_eq!(
            Primary::of(&transcript, false, true),
            settled(status.clone()),
            "{status:?}"
        );
    }
}

#[test]
fn a_running_turn_is_the_only_working_status() {
    let mut transcript = Transcript::new("Claude");
    for status in statuses() {
        transcript.status = status.clone();
        let primary = Primary::of(&transcript, false, false);
        assert_eq!(
            primary.is_working(),
            status == Status::Working,
            "{status:?}"
        );
        // The program's own status is carried as it reported it, never
        // rewritten into another settled state.
        match &primary {
            Primary::Working => assert_eq!(status, Status::Working),
            Primary::Settled(shown) => assert_eq!(shown, &status),
            Primary::NeedsAnswer | Primary::Stopping => panic!("{primary:?}"),
        }
    }
}

fn live(status: Status) -> Session {
    let mut transcript = Transcript::new("Claude");
    transcript.status = status;
    transcript.entries = vec![Entry {
        id: EntryId(1),
        kind: EntryKind::Agent {
            text: "Working on it.".into(),
        },
    }];
    let mut session = Session::default();
    session.begin();
    session
        .receive(ServerMessage::Welcome {
            agent: "Claude".into(),
            pane: Some("p1".into()),
            questions: None,
            version: VERSION,
        })
        .unwrap();
    session
        .receive(ServerMessage::Snapshot {
            cursor: Cursor {
                epoch: uuid::Uuid::from_u128(1),
                seq: 0,
            },
            transcript: Box::new(transcript),
        })
        .unwrap();
    session
}

#[test]
fn a_lost_connection_keeps_the_execution_state_it_was_told() {
    let mut session = live(Status::Working);
    let primary = Primary::of(session.transcript(), false, false);
    assert!(session.live());
    session.lost(&Error::Bye(ByeReason::Exiting));
    assert!(!session.live(), "the connection is gone");
    assert_eq!(
        session.transcript().status,
        Status::Working,
        "the daemon's last execution state stays"
    );
    assert_eq!(
        Primary::of(session.transcript(), false, false),
        primary,
        "freshness never rewrites execution state"
    );
}
