//! A structured question: the model, the reducer, and the negotiated greeting.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use serde_json::json;

use super::*;

/// Every kind of field a question may ask, in one question.
fn every_kind(id: u64) -> Question {
    Question {
        call_id: None,
        fields: vec![
            QuestionField {
                id: "host".to_owned(),
                kind: QuestionKind::Select {
                    options: vec![QuestionOption {
                        description: Some("the staging box".to_owned()),
                        id: "staging".to_owned(),
                        label: "Staging".to_owned(),
                    }],
                },
                label: "Which host?".to_owned(),
                required: true,
            },
            QuestionField {
                id: "checks".to_owned(),
                kind: QuestionKind::MultiSelect {
                    max: Some(2),
                    options: vec![QuestionOption {
                        description: None,
                        id: "build".to_owned(),
                        label: "Build".to_owned(),
                    }],
                },
                label: "Which checks?".to_owned(),
                required: false,
            },
            QuestionField {
                id: "note".to_owned(),
                kind: QuestionKind::Text {
                    max_length: Some(80),
                },
                label: "Why?".to_owned(),
                required: false,
            },
            QuestionField {
                id: "message".to_owned(),
                kind: QuestionKind::Editor { max_length: None },
                label: "What should the notice say?".to_owned(),
                required: false,
            },
        ],
        id: QuestionId(id),
        message: "Deploy now?".to_owned(),
    }
}

/// A question whose message is the whole text budget, so any other text it
/// carries is past the limit.
fn question_with_a_full_message(field: QuestionField) -> Question {
    Question {
        call_id: None,
        fields: vec![field],
        id: QuestionId(10),
        message: "x".repeat(MAX_QUESTION_SIZE),
    }
}

/// A field of `kind` carrying no text of its own.
fn unlabelled_field(id: &str, kind: QuestionKind) -> QuestionField {
    QuestionField {
        id: id.to_owned(),
        kind,
        label: String::new(),
        required: false,
    }
}

#[test]
fn a_question_round_trips_every_field_kind() {
    let question = every_kind(3);
    let wire = serde_json::to_value(&question).unwrap();
    assert_eq!(
        wire["fields"][0]["kind"],
        json!({"type": "select", "options": [
            {"id": "staging", "label": "Staging", "description": "the staging box"}]})
    );
    assert_eq!(serde_json::from_value::<Question>(wire).unwrap(), question);
}

#[test]
fn a_transcript_with_a_pending_question_round_trips() {
    let mut transcript = Transcript::new("Claude");
    transcript
        .apply(&Change::QuestionAsked {
            question: every_kind(1),
        })
        .unwrap();
    let wire = serde_json::to_value(&transcript).unwrap();
    assert_eq!(
        serde_json::from_value::<Transcript>(wire).unwrap(),
        transcript
    );
    assert_eq!(transcript.questions, [every_kind(1)]);
}

#[test]
fn a_transcript_without_questions_still_decodes() {
    let transcript: Transcript = serde_json::from_value(json!({"agent": "Claude"})).unwrap();
    assert!(transcript.questions.is_empty());
    assert_eq!(transcript, Transcript::new("Claude"));
}

#[test]
fn the_asked_change_adds_the_question_and_its_resolution_removes_it() {
    let mut transcript = Transcript::new("Claude");
    transcript
        .apply(&Change::QuestionAsked {
            question: every_kind(4),
        })
        .unwrap();
    assert_eq!(transcript.question(QuestionId(4)), Some(&every_kind(4)));
    transcript
        .apply(&Change::QuestionResolved { id: QuestionId(4) })
        .unwrap();
    assert!(transcript.questions.is_empty());
    assert_eq!(transcript.question(QuestionId(4)), None);
}

#[test]
fn a_question_blocks_the_transcript_until_it_is_answered() {
    let mut transcript = Transcript::new("Claude");
    assert!(!transcript.is_blocked());
    transcript
        .apply(&Change::QuestionAsked {
            question: every_kind(1),
        })
        .unwrap();
    assert!(transcript.is_blocked());
    transcript
        .apply(&Change::QuestionResolved { id: QuestionId(1) })
        .unwrap();
    assert!(!transcript.is_blocked());
}

#[test]
fn a_second_question_with_the_same_id_is_refused() {
    let mut transcript = Transcript::new("Claude");
    transcript
        .apply(&Change::QuestionAsked {
            question: every_kind(2),
        })
        .unwrap();
    let error = transcript
        .apply(&Change::QuestionAsked {
            question: every_kind(2),
        })
        .unwrap_err();
    assert!(matches!(error, Error::DuplicateQuestion(QuestionId(2))));
    assert_eq!(transcript.questions.len(), 1, "the transcript is unchanged");
}

#[test]
fn resolving_a_question_nobody_asked_is_refused() {
    let mut transcript = Transcript::new("Claude");
    let error = transcript
        .apply(&Change::QuestionResolved { id: QuestionId(9) })
        .unwrap_err();
    assert!(matches!(error, Error::UnknownQuestion(QuestionId(9))));
}

#[test]
fn a_question_past_the_pending_limit_is_refused() {
    let mut transcript = Transcript::new("Claude");
    for id in 0..MAX_PENDING_QUESTIONS as u64 {
        transcript
            .apply(&Change::QuestionAsked {
                question: every_kind(id),
            })
            .unwrap();
    }
    let error = transcript
        .apply(&Change::QuestionAsked {
            question: every_kind(MAX_PENDING_QUESTIONS as u64),
        })
        .unwrap_err();
    assert!(matches!(error, Error::QuestionLimit));
    assert_eq!(transcript.questions.len(), MAX_PENDING_QUESTIONS);
}

#[test]
fn a_question_past_its_size_limit_is_refused() {
    let mut question = every_kind(5);
    question.message = "x".repeat(MAX_QUESTION_SIZE + 1);
    assert!(!question.fits());
    let error = Transcript::new("Claude")
        .apply(&Change::QuestionAsked { question })
        .unwrap_err();
    assert!(matches!(error, Error::QuestionSize(QuestionId(5))));
}

#[test]
fn a_question_past_its_field_or_choice_count_is_refused() {
    let choices = |count: usize| -> Vec<QuestionOption> {
        (0..count)
            .map(|at| QuestionOption {
                description: None,
                id: format!("c{at}"),
                label: format!("Choice {at}"),
            })
            .collect()
    };
    let question = |fields: usize, offered: usize| -> Question {
        let options = choices(offered);
        Question {
            call_id: None,
            fields: (0..fields)
                .map(|at| {
                    unlabelled_field(
                        &format!("f{at}"),
                        QuestionKind::Select {
                            options: options.clone(),
                        },
                    )
                })
                .collect(),
            id: QuestionId(11),
            message: "Which?".to_owned(),
        }
    };
    assert!(
        question(MAX_QUESTION_FIELDS, MAX_QUESTION_OPTIONS).fits(),
        "a question at both limits fits"
    );
    assert!(!question(MAX_QUESTION_FIELDS + 1, 1).fits());
    assert!(!question(1, MAX_QUESTION_OPTIONS + 1).fits());
}

#[test]
fn the_tool_call_id_counts_against_the_question_size() {
    let mut question = question_with_a_full_message(unlabelled_field(
        "",
        QuestionKind::Editor { max_length: None },
    ));
    assert!(question.fits(), "the message alone is exactly the budget");
    question.call_id = Some("call-1".to_owned());
    assert!(!question.fits(), "the tool call it is about counts too");

    let mut transcript = Transcript::new("Claude");
    let error = transcript
        .apply(&Change::QuestionAsked { question })
        .unwrap_err();
    assert!(matches!(error, Error::QuestionSize(QuestionId(10))));
    assert!(
        transcript.questions.is_empty(),
        "the transcript is unchanged"
    );
}

#[test]
fn the_name_of_a_kind_this_program_cannot_show_counts_against_the_question_size() {
    let question = |kind: &str| {
        question_with_a_full_message(unlabelled_field(
            "",
            QuestionKind::Unsupported {
                kind: kind.to_owned(),
            },
        ))
    };
    assert!(question("").fits(), "a field with no text of its own fits");
    assert!(
        !question("integer").fits(),
        "the agent's own name for the kind counts too"
    );
}

#[test]
fn a_submitted_answer_is_checked_field_by_field() {
    let question = every_kind(1);
    let fits = Answer::Submit {
        answers: vec![
            FieldAnswer {
                field: "host".to_owned(),
                value: QuestionValue::Choice {
                    id: "staging".to_owned(),
                },
            },
            FieldAnswer {
                field: "checks".to_owned(),
                value: QuestionValue::Choices {
                    ids: vec!["build".to_owned()],
                },
            },
            FieldAnswer {
                field: "note".to_owned(),
                value: QuestionValue::Text {
                    text: "the release".to_owned(),
                },
            },
        ],
    };
    assert_eq!(question.validate(&fits), Ok(()));
    assert_eq!(question.validate(&Answer::Decline), Ok(()));
    assert_eq!(question.validate(&Answer::Cancel), Ok(()));

    let refused =
        |answers: Vec<FieldAnswer>| question.validate(&Answer::Submit { answers }).unwrap_err();
    assert_eq!(
        refused(vec![FieldAnswer {
            field: "checks".to_owned(),
            value: QuestionValue::Choices { ids: Vec::new() },
        }]),
        AnswerError::MissingField {
            field: "host".to_owned()
        }
    );
    assert_eq!(
        refused(vec![
            FieldAnswer {
                field: "host".to_owned(),
                value: QuestionValue::Choice {
                    id: "staging".to_owned(),
                },
            },
            FieldAnswer {
                field: "nope".to_owned(),
                value: QuestionValue::Text {
                    text: "x".to_owned()
                },
            },
        ]),
        AnswerError::UnknownField {
            field: "nope".to_owned()
        }
    );
    assert_eq!(
        refused(vec![
            FieldAnswer {
                field: "host".to_owned(),
                value: QuestionValue::Choice {
                    id: "staging".to_owned(),
                },
            },
            FieldAnswer {
                field: "host".to_owned(),
                value: QuestionValue::Choice {
                    id: "staging".to_owned(),
                },
            },
        ]),
        AnswerError::DuplicateField {
            field: "host".to_owned()
        }
    );
    assert_eq!(
        refused(vec![FieldAnswer {
            field: "host".to_owned(),
            value: QuestionValue::Choice {
                id: "elsewhere".to_owned(),
            },
        }]),
        AnswerError::UnknownOption {
            field: "host".to_owned(),
            option: "elsewhere".to_owned(),
        }
    );
    assert_eq!(
        refused(vec![FieldAnswer {
            field: "host".to_owned(),
            value: QuestionValue::Text {
                text: "staging".to_owned(),
            },
        }]),
        AnswerError::WrongKind {
            field: "host".to_owned()
        }
    );
}

#[test]
fn more_choices_than_the_field_allows_are_refused() {
    let question = Question {
        call_id: None,
        fields: vec![QuestionField {
            id: "checks".to_owned(),
            kind: QuestionKind::MultiSelect {
                max: Some(1),
                options: vec![
                    QuestionOption {
                        description: None,
                        id: "build".to_owned(),
                        label: "Build".to_owned(),
                    },
                    QuestionOption {
                        description: None,
                        id: "test".to_owned(),
                        label: "Test".to_owned(),
                    },
                ],
            },
            label: "Which checks?".to_owned(),
            required: false,
        }],
        id: QuestionId(6),
        message: "Which checks?".to_owned(),
    };
    let error = question
        .validate(&Answer::Submit {
            answers: vec![FieldAnswer {
                field: "checks".to_owned(),
                value: QuestionValue::Choices {
                    ids: vec!["build".to_owned(), "test".to_owned()],
                },
            }],
        })
        .unwrap_err();
    assert_eq!(
        error,
        AnswerError::TooManyChoices {
            field: "checks".to_owned(),
            max: 1
        }
    );
    let unknown = question
        .validate(&Answer::Submit {
            answers: vec![FieldAnswer {
                field: "checks".to_owned(),
                value: QuestionValue::Choices {
                    ids: vec!["release".to_owned()],
                },
            }],
        })
        .unwrap_err();
    assert_eq!(
        unknown,
        AnswerError::UnknownOption {
            field: "checks".to_owned(),
            option: "release".to_owned(),
        }
    );
}

#[test]
fn an_answer_naming_one_choice_twice_is_refused() {
    let question = Question {
        call_id: None,
        fields: vec![QuestionField {
            id: "checks".to_owned(),
            kind: QuestionKind::MultiSelect {
                max: None,
                options: vec![
                    QuestionOption {
                        description: None,
                        id: "build".to_owned(),
                        label: "Build".to_owned(),
                    },
                    QuestionOption {
                        description: None,
                        id: "test".to_owned(),
                        label: "Test".to_owned(),
                    },
                ],
            },
            label: "Which checks?".to_owned(),
            required: false,
        }],
        id: QuestionId(12),
        message: "Deploy now?".to_owned(),
    };
    let answer = |ids: &[&str]| Answer::Submit {
        answers: vec![FieldAnswer {
            field: "checks".to_owned(),
            value: QuestionValue::Choices {
                ids: ids.iter().map(|id| (*id).to_owned()).collect(),
            },
        }],
    };
    assert!(
        question.fits(),
        "a multi-select offering distinct ids is within bounds"
    );
    assert_eq!(
        question.validate(&answer(&["build", "test"])),
        Ok(()),
        "each choice named once is an answer"
    );
    assert_eq!(
        question.validate(&answer(&["build", "build"])),
        Err(AnswerError::DuplicateOption {
            field: "checks".to_owned(),
            option: "build".to_owned(),
        })
    );
    assert_eq!(
        question.validate(&answer(&["build", "release", "release"])),
        Err(AnswerError::UnknownOption {
            field: "checks".to_owned(),
            option: "release".to_owned(),
        }),
        "a choice the field does not offer is named before a repeat"
    );
}

#[test]
fn a_required_multi_select_answered_with_nothing_is_unanswered() {
    let question = |required: bool| Question {
        call_id: None,
        fields: vec![
            QuestionField {
                id: "host".to_owned(),
                kind: QuestionKind::Select {
                    options: vec![QuestionOption {
                        description: None,
                        id: "staging".to_owned(),
                        label: "Staging".to_owned(),
                    }],
                },
                label: "Which host?".to_owned(),
                required: true,
            },
            QuestionField {
                id: "checks".to_owned(),
                kind: QuestionKind::MultiSelect {
                    max: None,
                    options: vec![QuestionOption {
                        description: None,
                        id: "build".to_owned(),
                        label: "Build".to_owned(),
                    }],
                },
                label: "Which checks?".to_owned(),
                required,
            },
        ],
        id: QuestionId(13),
        message: "Deploy now?".to_owned(),
    };
    let host = FieldAnswer {
        field: "host".to_owned(),
        value: QuestionValue::Choice {
            id: "staging".to_owned(),
        },
    };
    let nothing = FieldAnswer {
        field: "checks".to_owned(),
        value: QuestionValue::Choices { ids: Vec::new() },
    };
    let chosen = FieldAnswer {
        field: "checks".to_owned(),
        value: QuestionValue::Choices {
            ids: vec!["build".to_owned()],
        },
    };
    let submit = |answers: Vec<FieldAnswer>| Answer::Submit { answers };

    assert_eq!(
        question(false).validate(&submit(vec![host.clone(), nothing.clone()])),
        Ok(()),
        "an optional field may be submitted with nothing chosen"
    );
    assert_eq!(
        question(true).validate(&submit(vec![host.clone(), chosen])),
        Ok(()),
        "a chosen choice answers a required field"
    );
    assert_eq!(
        question(true).validate(&submit(vec![host.clone(), nothing.clone()])),
        Err(AnswerError::MissingField {
            field: "checks".to_owned()
        })
    );
    assert_eq!(
        question(true).validate(&submit(vec![nothing])),
        Err(AnswerError::MissingField {
            field: "host".to_owned()
        }),
        "the first required field without an answer is the one named"
    );
}

#[test]
fn free_text_is_bounded_by_the_question_and_the_model() {
    let question = |id: &str, kind: QuestionKind| Question {
        call_id: None,
        fields: vec![QuestionField {
            id: id.to_owned(),
            kind,
            label: "Why?".to_owned(),
            required: false,
        }],
        id: QuestionId(7),
        message: "Why?".to_owned(),
    };
    let error = question(
        "note",
        QuestionKind::Text {
            max_length: Some(4),
        },
    )
    .validate(&Answer::Submit {
        answers: vec![FieldAnswer {
            field: "note".to_owned(),
            value: QuestionValue::Text {
                text: "five!".to_owned(),
            },
        }],
    })
    .unwrap_err();
    assert_eq!(
        error,
        AnswerError::TextTooLong {
            field: "note".to_owned(),
            max: 4
        }
    );

    let error = question("editor", QuestionKind::Editor { max_length: None })
        .validate(&Answer::Submit {
            answers: vec![FieldAnswer {
                field: "editor".to_owned(),
                value: QuestionValue::Text {
                    text: "x".repeat(MAX_ANSWER_SIZE + 1),
                },
            }],
        })
        .unwrap_err();
    assert_eq!(
        error,
        AnswerError::TextTooLong {
            field: "editor".to_owned(),
            max: MAX_ANSWER_SIZE
        }
    );
}

#[test]
fn an_answer_carrying_too_many_fields_is_refused() {
    let question = every_kind(1);
    let answers: Vec<FieldAnswer> = (0..=MAX_QUESTION_FIELDS)
        .map(|at| FieldAnswer {
            field: format!("field-{at}"),
            value: QuestionValue::Text {
                text: "x".to_owned(),
            },
        })
        .collect();
    assert_eq!(
        question.validate(&Answer::Submit { answers }).unwrap_err(),
        AnswerError::TooManyFields
    );
}

#[test]
fn a_question_with_an_unsupported_field_is_named_and_never_answered() {
    let question = Question {
        call_id: None,
        fields: vec![QuestionField {
            id: "count".to_owned(),
            kind: QuestionKind::Unsupported {
                kind: "integer".to_owned(),
            },
            label: "How many?".to_owned(),
            required: true,
        }],
        id: QuestionId(8),
        message: "How many?".to_owned(),
    };
    assert_eq!(
        question.unsupported().map(|field| field.id.as_str()),
        Some("count")
    );
    assert_eq!(
        question
            .validate(&Answer::Submit {
                answers: vec![FieldAnswer {
                    field: "count".to_owned(),
                    value: QuestionValue::Text {
                        text: "2".to_owned()
                    },
                }],
            })
            .unwrap_err(),
        AnswerError::Unsupported {
            field: "count".to_owned()
        }
    );
}

#[test]
fn a_question_with_an_optional_unsupported_field_refuses_a_submission_that_skips_it() {
    let question = Question {
        call_id: None,
        fields: vec![
            QuestionField {
                id: "note".to_owned(),
                kind: QuestionKind::Text { max_length: None },
                label: "Why?".to_owned(),
                required: false,
            },
            QuestionField {
                id: "count".to_owned(),
                kind: QuestionKind::Unsupported {
                    kind: "integer".to_owned(),
                },
                label: "How many?".to_owned(),
                required: false,
            },
        ],
        id: QuestionId(9),
        message: "How many?".to_owned(),
    };
    let refused = AnswerError::Unsupported {
        field: "count".to_owned(),
    };
    assert_eq!(
        question.validate(&Answer::Submit {
            answers: Vec::new(),
        }),
        Err(refused.clone()),
        "an answer carrying nothing is refused all the same"
    );
    assert_eq!(
        question.validate(&Answer::Submit {
            answers: vec![FieldAnswer {
                field: "note".to_owned(),
                value: QuestionValue::Text {
                    text: "the release".to_owned(),
                },
            }],
        }),
        Err(refused),
        "answering the other fields is refused all the same"
    );
    assert_eq!(question.validate(&Answer::Decline), Ok(()));
    assert_eq!(question.validate(&Answer::Cancel), Ok(()));
}

#[test]
fn the_greeting_carries_whether_a_client_answers_questions() {
    let asking = ClientMessage::Hello {
        client: ClientKind::Gui,
        questions: true,
        revision: REVISION,
        since: None,
        version: VERSION,
    };
    assert_eq!(
        serde_json::to_value(&asking).unwrap()["questions"],
        json!(true)
    );
    // A client that predates questions says nothing about them.
    let older: ClientMessage = serde_json::from_value(json!({
        "type": "hello", "client": "gui", "revision": 0, "since": null, "version": VERSION,
    }))
    .unwrap();
    assert_eq!(
        older,
        ClientMessage::Hello {
            client: ClientKind::Gui,
            questions: false,
            revision: 0,
            since: None,
            version: VERSION,
        }
    );
}

#[test]
fn a_welcome_without_questions_tells_a_client_the_program_cannot_ask() {
    let asking = ServerMessage::Welcome {
        agent: "Claude".to_owned(),
        pane: None,
        questions: Some(QUESTIONS),
        version: VERSION,
    };
    assert_eq!(
        serde_json::to_value(&asking).unwrap()["questions"],
        json!(QUESTIONS)
    );
    let silent: ServerMessage =
        serde_json::from_value(json!({"type": "welcome", "agent": "Claude", "version": VERSION}))
            .unwrap();
    assert_eq!(
        silent,
        ServerMessage::Welcome {
            agent: "Claude".to_owned(),
            pane: None,
            questions: None,
            version: VERSION,
        }
    );
    assert_eq!(
        serde_json::to_value(&silent).unwrap(),
        json!({"type": "welcome", "agent": "Claude", "pane": null, "version": VERSION}),
        "a program that asks nothing says nothing"
    );
}

#[test]
fn an_answer_command_round_trips() {
    let command = Command::AnswerQuestion {
        answer: Answer::Submit {
            answers: vec![FieldAnswer {
                field: "host".to_owned(),
                value: QuestionValue::Choice {
                    id: "staging".to_owned(),
                },
            }],
        },
        question: QuestionId(4),
    };
    assert_eq!(
        serde_json::to_value(&command).unwrap(),
        json!({"command": "answer_question", "question": 4,
            "answer": {"answer": "submit", "answers": [
                {"field": "host", "value": {"value": "choice", "id": "staging"}}]}})
    );
    assert_eq!(
        serde_json::from_value::<Command>(serde_json::to_value(&command).unwrap()).unwrap(),
        command
    );
}

#[test]
fn the_losing_answer_is_refused_by_name() {
    let rejection: Rejection = serde_json::from_value(json!("unknown_question")).unwrap();
    assert_eq!(rejection, Rejection::UnknownQuestion);
    assert_eq!(
        serde_json::from_value::<Rejection>(json!("invalid_answer")).unwrap(),
        Rejection::InvalidAnswer
    );
    assert_ne!(Rejection::UnknownQuestion, Rejection::UnknownPermission);
    assert_eq!(
        serde_json::from_value::<Rejection>(json!("no_questions")).unwrap(),
        Rejection::NoQuestions
    );
}
