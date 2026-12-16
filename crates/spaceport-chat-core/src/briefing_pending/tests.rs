// ABOUTME: Checks what one chat's projection shows and what a later reading does to it.
// ABOUTME: Covers exact keys, kind, source order, replacement, withdrawal and unnamed sessions.
use super::*;
use spaceport_chat_protocol::{
    Change, MAX_QUESTION_OPTIONS, PermissionKind, PermissionOption, Question, QuestionField,
    QuestionKind, QuestionOption, SessionInfo, Status,
};

fn permission(id: u64, title: &str) -> Permission {
    Permission {
        call_id: Some("call-1".into()),
        id: PermissionId(id),
        options: vec![
            PermissionOption {
                id: "reject".into(),
                kind: PermissionKind::RejectOnce,
                name: "Reject".into(),
            },
            PermissionOption {
                id: "allow".into(),
                kind: PermissionKind::AllowOnce,
                name: "Allow".into(),
            },
        ],
        title: title.into(),
    }
}

/// A required choice among `options`, in the order given.
fn select_field(id: &str, options: &[&str]) -> QuestionField {
    QuestionField {
        id: id.into(),
        kind: QuestionKind::Select {
            options: options
                .iter()
                .map(|option| QuestionOption {
                    description: None,
                    id: (*option).into(),
                    label: (*option).into(),
                })
                .collect(),
        },
        label: "Which scope?".into(),
        required: true,
    }
}

fn question(id: u64, message: &str) -> Question {
    Question {
        call_id: Some("call-2".into()),
        fields: vec![select_field("scope", &["parser", "painter"])],
        id: QuestionId(id),
        message: message.into(),
    }
}

/// A transcript for the session `session` names, holding `changes` in order.
fn chat(session: Option<&str>, changes: Vec<Change>) -> Transcript {
    let mut transcript = Transcript::new("Claude");
    transcript.session = session.map(|id| SessionInfo {
        cwd: None,
        id: id.into(),
        title: None,
    });
    for change in changes {
        transcript
            .apply(&change)
            .expect("the fixture change fits the transcript");
    }
    transcript
}

#[test]
fn a_reading_projects_every_request_the_transcript_holds() {
    let read = chat(
        Some("session-a"),
        vec![
            Change::PermissionAsked {
                permission: permission(1, "Run cargo test?"),
            },
            Change::QuestionAsked {
                question: question(2, "Which scope?"),
            },
        ],
    );
    let pending = Pending::read(7, &read);

    assert_eq!(pending.session(), Some("session-a"));
    assert_eq!(pending.len(), 2);

    let Some(Request::Permission(held)) = pending.requests().first() else {
        panic!("the permission came first: {:?}", pending.requests());
    };
    assert!(pending.get(Key::Permission(PermissionId(1))).is_some());
    assert_eq!(held.id, PermissionId(1));
    assert_eq!(held.title, "Run cargo test?");
    assert_eq!(held.call_id.as_deref(), Some("call-1"));
    let kinds: Vec<PermissionKind> = held.options.iter().map(|option| option.kind).collect();
    assert_eq!(
        kinds,
        [PermissionKind::RejectOnce, PermissionKind::AllowOnce]
    );

    let Some(Request::Question(held)) = pending.requests().last() else {
        panic!("the question came last: {:?}", pending.requests());
    };
    assert_eq!(held.id(), QuestionId(2));
    assert_eq!(held.generation(), 7);
    assert_eq!(held.expires_at_ms(), None);
    assert_eq!(held.question().message, "Which scope?");
    assert_eq!(held.question().fields[0].label, "Which scope?");
    assert!(held.question().fields[0].required);
    let choices: Vec<&str> = held.question().fields[0]
        .choices()
        .iter()
        .map(|option| option.id.as_str())
        .collect();
    assert_eq!(choices, ["parser", "painter"]);
}

#[test]
fn a_permission_and_a_question_numbered_alike_are_two_requests() {
    let read = chat(
        Some("session-a"),
        vec![
            Change::PermissionAsked {
                permission: permission(3, "Run rm -rf?"),
            },
            Change::QuestionAsked {
                question: question(3, "Which files?"),
            },
        ],
    );
    let pending = Pending::read(1, &read);

    assert_eq!(pending.len(), 2);
    assert!(matches!(
        pending.get(Key::Permission(PermissionId(3))),
        Some(Request::Permission(_))
    ));
    assert!(matches!(
        pending.get(Key::Question(QuestionId(3))),
        Some(Request::Question(_))
    ));
    assert!(pending.get(Key::Permission(PermissionId(4))).is_none());
    assert!(pending.get(Key::Question(QuestionId(1))).is_none());
}

#[test]
fn a_permission_is_projected_as_a_request_and_never_as_a_reply() {
    let read = chat(
        Some("session-a"),
        vec![Change::PermissionAsked {
            permission: permission(1, "Run cargo test?"),
        }],
    );
    let pending = Pending::read(1, &read);

    assert_eq!(
        pending.len(),
        1,
        "one request waits, and no form is made of it"
    );
    let Some(Request::Permission(held)) = pending.requests().first() else {
        panic!("a permission stays a permission: {:?}", pending.requests());
    };
    assert_eq!(held.id, PermissionId(1));
    assert_eq!(
        held.options.len(),
        2,
        "its own options, not a form's choices"
    );
    assert!(
        pending.get(Key::Question(QuestionId(1))).is_none(),
        "a permission answers no question"
    );
    assert!(
        read.entries.is_empty(),
        "projecting writes nothing into the conversation"
    );
    assert!(read.questions.is_empty());
}

#[test]
fn permissions_come_before_questions_in_the_one_list_a_view_draws() {
    let read = chat(
        Some("session-a"),
        vec![
            Change::QuestionAsked {
                question: question(1, "Which scope?"),
            },
            Change::PermissionAsked {
                permission: permission(2, "Run cargo test?"),
            },
        ],
    );
    let pending = Pending::read(1, &read);

    let keys: Vec<Key> = pending.requests().iter().map(Request::key).collect();
    assert_eq!(
        keys,
        [
            Key::Permission(PermissionId(2)),
            Key::Question(QuestionId(1))
        ]
    );
}

#[test]
fn a_reading_of_the_same_transcript_again_changes_nothing() {
    let read = chat(
        Some("session-a"),
        vec![
            Change::PermissionAsked {
                permission: permission(1, "Run cargo test?"),
            },
            Change::QuestionAsked {
                question: question(2, "Which scope?"),
            },
        ],
    );
    let mut pending = Pending::read(3, &read);
    let before = pending.clone();

    assert!(!pending.reread(3, &read));
    assert_eq!(pending, before);
}

#[test]
fn a_replacement_updates_only_the_request_it_names() {
    let mut read = chat(
        Some("session-a"),
        vec![
            Change::PermissionAsked {
                permission: permission(1, "Run cargo test?"),
            },
            Change::PermissionAsked {
                permission: permission(2, "Run git push?"),
            },
        ],
    );
    let mut pending = Pending::read(1, &read);
    let untouched = pending.requests()[1].clone();

    read.apply(&Change::PermissionResolved {
        id: PermissionId(1),
    })
    .expect("the permission was asked");
    read.apply(&Change::PermissionAsked {
        permission: permission(1, "Run cargo test --all?"),
    })
    .expect("the id is free again");

    assert!(pending.reread(2, &read));
    assert_eq!(pending.len(), 2);
    assert_eq!(
        pending.requests()[0],
        untouched,
        "the request this reading does not name keeps its exact wording"
    );
    let Some(Request::Permission(replaced)) = pending.requests().last() else {
        panic!("the replaced request waits again: {:?}", pending.requests());
    };
    assert_eq!(replaced.id, PermissionId(1));
    assert_eq!(replaced.title, "Run cargo test --all?");
}

#[test]
fn a_withdrawn_request_leaves_no_reply_behind() {
    let mut read = chat(
        Some("session-a"),
        vec![
            Change::PermissionAsked {
                permission: permission(1, "Run cargo test?"),
            },
            Change::PermissionAsked {
                permission: permission(2, "Run git push?"),
            },
        ],
    );
    let mut pending = Pending::read(1, &read);

    read.apply(&Change::PermissionResolved {
        id: PermissionId(1),
    })
    .expect("the permission was asked");

    assert!(pending.reread(1, &read));
    assert_eq!(pending.len(), 1);
    assert!(
        pending.get(Key::Permission(PermissionId(1))).is_none(),
        "an answered or withdrawn permission is not drawn as an answer"
    );
    assert!(read.entries.is_empty(), "the resolution writes no entry");
    assert_eq!(
        pending.requests()[0].key(),
        Key::Permission(PermissionId(2))
    );
}

#[test]
fn another_session_does_not_continue_a_request_it_numbers_alike() {
    let first = chat(
        Some("session-a"),
        vec![Change::QuestionAsked {
            question: question(1, "Ship it?"),
        }],
    );
    let mut pending = Pending::read(1, &first);

    let second = chat(
        Some("session-b"),
        vec![Change::QuestionAsked {
            question: question(1, "Delete it?"),
        }],
    );

    assert!(pending.reread(1, &second));
    assert_eq!(pending.session(), Some("session-b"));
    assert_eq!(pending.len(), 1);
    let Some(Request::Question(held)) = pending.requests().first() else {
        panic!("the new session's question waits: {:?}", pending.requests());
    };
    assert_eq!(
        held.question().message,
        "Delete it?",
        "the first session's wording is not carried across"
    );
}

#[test]
fn a_question_keeps_the_generation_of_the_reading_that_holds_it() {
    let read = chat(
        Some("session-a"),
        vec![Change::QuestionAsked {
            question: question(1, "Which scope?"),
        }],
    );
    let mut pending = Pending::read(4, &read);

    assert!(
        pending.reread(9, &read),
        "another generation is another reading"
    );
    let Some(Request::Question(held)) = pending.requests().first() else {
        panic!("the question still waits: {:?}", pending.requests());
    };
    assert_eq!(held.generation(), 9);
    assert_eq!(held.expires_at_ms(), None);
}

#[test]
fn a_permissions_only_reading_is_a_display_no_op_under_a_new_generation() {
    let read = chat(
        Some("session-a"),
        vec![Change::PermissionAsked {
            permission: permission(1, "Run cargo test?"),
        }],
    );
    let mut pending = Pending::read(4, &read);
    let before = pending.clone();

    assert!(
        !pending.reread(9, &read),
        "a permission carries no generation, so another one shows the same request"
    );
    assert_eq!(pending, before);
    let Some(Request::Permission(held)) = pending.requests().first() else {
        panic!("a permission stays a permission: {:?}", pending.requests());
    };
    assert_eq!(
        held,
        &permission(1, "Run cargo test?"),
        "the source's own request, with no authority inferred from the reading"
    );
    assert!(
        pending.get(Key::Question(QuestionId(1))).is_none(),
        "another generation never makes a permission an answered form"
    );

    let asked = chat(
        Some("session-a"),
        vec![Change::QuestionAsked {
            question: question(1, "Which scope?"),
        }],
    );
    let mut question_only = Pending::read(4, &asked);
    assert!(
        question_only.reread(9, &asked),
        "a question holds its generation, so another one is another reading"
    );
}

#[test]
fn a_transcript_that_names_no_session_projects_its_requests_without_one() {
    let unnamed = chat(
        None,
        vec![Change::PermissionAsked {
            permission: permission(1, "Run cargo test?"),
        }],
    );
    let pending = Pending::read(1, &unnamed);
    assert_eq!(pending.session(), None);
    assert_eq!(pending.len(), 1);

    let empty_id = chat(Some(""), Vec::new());
    assert_eq!(
        Pending::read(1, &empty_id).session(),
        None,
        "an empty id names no session"
    );
}

#[test]
fn a_whitespace_only_session_id_names_no_session_and_an_id_is_kept_as_sent() {
    for blank in [" ", "\t", "\n", "  \t\n "] {
        let read = chat(Some(blank), Vec::new());
        assert_eq!(
            Pending::read(1, &read).session(),
            None,
            "a whitespace-only id names no session: {blank:?}"
        );
    }

    let read = chat(Some("session-a"), Vec::new());
    assert_eq!(Pending::read(1, &read).session(), Some("session-a"));

    let padded = "  session-a  ";
    let read = chat(Some(padded), Vec::new());
    assert_eq!(
        Pending::read(1, &read).session(),
        Some(padded),
        "an id with content is opaque, so it is kept without trimming"
    );
}

#[test]
fn a_read_only_transcript_still_projects_the_requests_it_waits_on() {
    let mut read = chat(
        Some("session-a"),
        vec![Change::QuestionAsked {
            question: question(1, "Which scope?"),
        }],
    );
    read.read_only = true;

    let pending = Pending::read(1, &read);
    assert_eq!(pending.len(), 1);
    assert_eq!(pending.requests()[0].key(), Key::Question(QuestionId(1)));
}

#[test]
fn a_question_beyond_the_transcript_bounds_is_not_held_at_all() {
    let mut read = chat(Some("session-a"), Vec::new());
    // A field of more choices than a transcript keeps: `Question::fits`
    // refuses it, so no reading of a real transcript could hold it.
    read.questions.push(Question {
        call_id: None,
        fields: vec![QuestionField {
            id: "pick".into(),
            kind: QuestionKind::Select {
                options: (0..=MAX_QUESTION_OPTIONS)
                    .map(|at| QuestionOption {
                        description: None,
                        id: format!("option-{at}"),
                        label: format!("Option {at}"),
                    })
                    .collect(),
            },
            label: "Pick one".into(),
            required: true,
        }],
        id: QuestionId(1),
        message: "More choices than a transcript keeps".into(),
    });

    assert!(Pending::read(1, &read).is_empty());
}

#[test]
fn a_chat_that_waits_without_a_request_projects_nothing() {
    let mut read = chat(Some("session-a"), Vec::new());
    read.status = Status::Working;

    assert!(
        Pending::read(1, &read).is_empty(),
        "a running turn is no request to show"
    );
}

#[test]
fn a_chat_that_has_read_no_transcript_holds_nothing() {
    let pending = Pending::default();
    assert!(pending.is_empty());
    assert_eq!(pending.session(), None);
    assert!(pending.requests().is_empty());
}
