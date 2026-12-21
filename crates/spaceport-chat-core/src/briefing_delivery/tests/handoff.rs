//! What one cleared answer is handed over as, and what refuses one.

use super::*;

/// The answer error this answer earns from a session waiting on the fixture
/// survey, which then holds no command at all.
fn refusal(answer: Answer) -> AnswerError {
    let mut session = chat(survey());
    let refused = hand(&mut Answers::default(), &mut session, answer).unwrap_err();
    assert!(nothing_queued(&mut session), "a refusal queues nothing");
    match refused {
        Refusal::Answer(error) => error,
        other => panic!("{other:?} is not an answer that does not fit the form"),
    }
}

#[test]
fn a_cleared_answer_is_handed_over_as_one_question_command() {
    let mut session = chat(survey());
    let mut answers = Answers::default();
    let message = hand(&mut answers, &mut session, answered())
        .expect("the session waits on the confirmed question");
    let ClientMessage::Command { command, id } = message else {
        panic!("an answer is a command");
    };
    assert_eq!(
        command,
        Command::AnswerQuestion {
            answer: answered(),
            question: QuestionId(7),
        }
    );
    assert_eq!(
        answers.settle(id, Delivery::Accepted),
        Some((QuestionId(7), Delivery::Accepted)),
        "the command the session correlated the answer with is this question's"
    );
}

#[test]
fn a_declined_answer_carries_its_decline_and_names_the_same_question() {
    let mut session = chat(survey());
    let ClientMessage::Command { command, .. } =
        hand(&mut Answers::default(), &mut session, Answer::Decline)
            .expect("a decline needs no field of the form")
    else {
        panic!("an answer is a command");
    };
    assert_eq!(
        command,
        Command::AnswerQuestion {
            answer: Answer::Decline,
            question: QuestionId(7),
        }
    );
}

#[test]
fn an_answer_the_session_no_longer_waits_on_is_withdrawn() {
    let mut session = chat(Question {
        id: QuestionId(8),
        ..survey()
    });
    let refused = hand(&mut Answers::default(), &mut session, answered()).unwrap_err();
    assert!(matches!(
        refused,
        Refusal::Withdrawn { request } if request == QuestionId(7)
    ));
    assert!(nothing_queued(&mut session));
}

#[test]
fn an_answer_that_does_not_fit_the_form_is_refused_whole() {
    assert_eq!(
        refusal(Answer::Submit {
            answers: vec![FieldAnswer {
                field: "scope".into(),
                value: QuestionValue::Choice {
                    id: "nonesuch".into(),
                },
            }],
        }),
        AnswerError::UnknownOption {
            field: "scope".into(),
            option: "nonesuch".into(),
        },
        "an option the field does not offer"
    );
    assert_eq!(
        refusal(Answer::Submit {
            answers: Vec::new(),
        }),
        AnswerError::MissingField {
            field: "scope".into(),
        },
        "a required field left out"
    );
    assert_eq!(
        refusal(Answer::Submit {
            answers: vec![FieldAnswer {
                field: "nonesuch".into(),
                value: QuestionValue::Text {
                    text: "either".into(),
                },
            }],
        }),
        AnswerError::UnknownField {
            field: "nonesuch".into(),
        },
        "a field the request does not ask"
    );
}

#[test]
fn a_form_this_program_cannot_show_takes_no_answer_of_any_kind() {
    let answer = Answer::Decline;
    let request = unshowable_request();
    let key = session_key();
    let mut session = chat(unshowable());
    let refused = Answers::default()
        .answer(
            &mut session,
            held(request.clone(), answer.clone()),
            target(&key, Some(&request), &answer),
        )
        .unwrap_err();
    match refused {
        Refusal::Answer(AnswerError::Unsupported { field }) => assert_eq!(
            field, "colour",
            "a person could not read the whole form, so not even a decline goes out"
        ),
        other => panic!("{other:?} is not the form this program cannot show"),
    }
    assert!(nothing_queued(&mut session));
}

#[test]
fn a_read_only_transcript_takes_no_answer() {
    let mut session = opened(Transcript {
        read_only: true,
        ..chat_transcript(survey())
    });
    let refused = hand(&mut Answers::default(), &mut session, answered()).unwrap_err();
    let Refusal::Session(error) = refused else {
        panic!("{refused:?} does not keep a session failure");
    };
    assert!(matches!(*error, SessionError::ReadOnly));
    assert!(nothing_queued(&mut session));
}

#[test]
fn a_second_answer_waits_until_the_first_settles() {
    let mut session = chat(survey());
    let mut answers = Answers::default();
    let first = hand(&mut answers, &mut session, answered())
        .expect("the session waits on the confirmed question");
    let first = command_id(&first);
    let refused = hand(&mut answers, &mut session, answered()).unwrap_err();
    assert!(
        matches!(refused, Refusal::Waiting { id } if id == first),
        "one question takes one answer at a time"
    );
    assert_eq!(
        answers.settle(first, Delivery::Accepted),
        Some((QuestionId(7), Delivery::Accepted))
    );
    let second = hand(&mut answers, &mut session, answered())
        .expect("a settled answer frees the question for a new review");
    assert_ne!(command_id(&second), first);
}

#[test]
fn an_answer_past_a_fields_limit_is_refused_whole() {
    let mut question = survey();
    question.fields.push(QuestionField {
        id: "draft".into(),
        kind: QuestionKind::Editor { max_length: None },
        label: "Draft the change".into(),
        required: true,
    });
    let request = BriefingRequest::new(question.clone(), 4).expect("the enlarged survey fits");
    let answer = Answer::Submit {
        answers: vec![
            FieldAnswer {
                field: "scope".into(),
                value: QuestionValue::Choice {
                    id: "parser".into(),
                },
            },
            FieldAnswer {
                field: "draft".into(),
                value: QuestionValue::Text {
                    text: "x".repeat(MAX_ANSWER_SIZE + 1),
                },
            },
        ],
    };
    let key = session_key();
    let mut session = chat(question);
    let refused = Answers::default()
        .answer(
            &mut session,
            held(request.clone(), answer.clone()),
            target(&key, Some(&request), &answer),
        )
        .unwrap_err();
    assert_eq!(
        match refused {
            Refusal::Answer(error) => error,
            other => panic!("{other:?} is not an answer that does not fit the form"),
        },
        AnswerError::TextTooLong {
            field: "draft".into(),
            max: MAX_ANSWER_SIZE,
        }
    );
    assert!(nothing_queued(&mut session));
}
