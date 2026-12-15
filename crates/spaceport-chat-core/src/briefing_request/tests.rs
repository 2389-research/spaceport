//! What a held request keeps from its source, and what it refuses to answer.

use super::*;
use spaceport_chat_protocol::{
    Answer, AnswerError, FieldAnswer, MAX_ANSWER_SIZE, MAX_QUESTION_FIELDS, MAX_QUESTION_OPTIONS,
    MAX_QUESTION_SIZE, Question, QuestionField, QuestionId, QuestionKind, QuestionOption,
    QuestionValue,
};

/// A required field that offers `options`, in the order given.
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
        label: format!("Which {id}?"),
        required: true,
    }
}

/// An optional free-text field over several lines, with no length of its own.
fn editor_field(id: &str) -> QuestionField {
    QuestionField {
        id: id.into(),
        kind: QuestionKind::Editor { max_length: None },
        label: format!("Anything for {id}?"),
        required: false,
    }
}

/// A survey of two fields, whose choices are deliberately out of alphabetical
/// order so that a kept order can be told from a sorted one.
fn survey() -> Question {
    Question {
        call_id: None,
        fields: vec![
            select_field("scope", &["painter", "parser"]),
            editor_field("note"),
        ],
        id: QuestionId(7),
        message: "Fixture survey".into(),
    }
}

fn request(expires_at_ms: Option<u64>) -> BriefingRequest {
    BriefingRequest::new(survey(), 4, expires_at_ms).expect("the fixture survey fits")
}

fn one_choice(field: &str, choice: &str) -> FieldAnswer {
    FieldAnswer {
        field: field.into(),
        value: QuestionValue::Choice { id: choice.into() },
    }
}

/// The one answer the fixture survey accepts: its required field, and nothing
/// for the field it does not require.
fn complete() -> Answer {
    Answer::Submit {
        answers: vec![one_choice("scope", "parser")],
    }
}

#[test]
fn a_held_request_keeps_the_question_in_the_order_the_source_sent_it() {
    let held = request(Some(1_760_019_600_000));
    assert_eq!(held.id(), QuestionId(7));
    assert_eq!(held.generation(), 4);
    assert_eq!(held.expires_at_ms(), Some(1_760_019_600_000));

    let question = held.question();
    assert_eq!(question.message, "Fixture survey");
    let fields: Vec<&str> = question
        .fields
        .iter()
        .map(|field| field.id.as_str())
        .collect();
    assert_eq!(fields, ["scope", "note"]);
    let choices: Vec<&str> = question.fields[0]
        .choices()
        .iter()
        .map(|option| option.id.as_str())
        .collect();
    assert_eq!(choices, ["painter", "parser"]);
    assert_eq!(question.fields[0].label, "Which scope?");
    assert!(question.fields[0].required);
    assert!(!question.fields[1].required);
}

#[test]
fn a_question_beyond_the_transcript_bounds_is_not_held() {
    let crowded: Vec<QuestionField> = (0..=MAX_QUESTION_FIELDS)
        .map(|at| select_field(&format!("field-{at}"), &["one"]))
        .collect();
    let too_many_fields = Question {
        call_id: None,
        fields: crowded,
        id: QuestionId(1),
        message: "Many fields".into(),
    };
    assert!(BriefingRequest::new(too_many_fields, 0, None).is_none());

    let wide = QuestionField {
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
    };
    let too_many_options = Question {
        call_id: None,
        fields: vec![wide],
        id: QuestionId(2),
        message: "Many choices".into(),
    };
    assert!(BriefingRequest::new(too_many_options, 0, None).is_none());

    let too_long = Question {
        call_id: None,
        fields: vec![select_field("scope", &["one"])],
        id: QuestionId(3),
        message: "x".repeat(MAX_QUESTION_SIZE + 1),
    };
    assert!(BriefingRequest::new(too_long, 0, None).is_none());

    let exact: Vec<QuestionField> = (0..MAX_QUESTION_FIELDS)
        .map(|at| select_field(&format!("field-{at}"), &["one"]))
        .collect();
    let within = Question {
        call_id: None,
        fields: exact,
        id: QuestionId(4),
        message: "The most fields a question asks".into(),
    };
    assert!(BriefingRequest::new(within, 0, None).is_some());
}

#[test]
fn a_request_is_dead_at_its_deadline() {
    let held = request(Some(1_000));
    assert!(!held.expired(999));
    assert!(held.expired(1_000));
    assert!(held.expired(1_001));
}

#[test]
fn a_request_with_no_deadline_never_expires() {
    let held = request(None);
    assert_eq!(held.expires_at_ms(), None);
    assert!(!held.expired(0));
    assert!(!held.expired(u64::MAX));
}

#[test]
fn a_request_is_answered_only_in_the_generation_that_read_it() {
    let held = request(None);
    assert_eq!(held.check(4, 0, &complete()), Ok(()));
    assert_eq!(
        held.check(5, 0, &complete()),
        Err(Error::Generation { read: 4, now: 5 })
    );
}

#[test]
fn a_request_from_another_generation_names_the_generation_before_anything_else() {
    let held = request(Some(1_000));
    let unknown_field = Answer::Submit {
        answers: vec![one_choice("colour", "red")],
    };
    assert_eq!(
        held.check(5, 9_000, &unknown_field),
        Err(Error::Generation { read: 4, now: 5 })
    );
}

#[test]
fn a_request_past_its_deadline_takes_no_answer() {
    let held = request(Some(1_000));
    let expired = Err(Error::Expired {
        expires_at_ms: 1_000,
    });
    assert_eq!(held.check(4, 1_000, &complete()), expired);
    assert_eq!(held.check(4, 9_000, &Answer::Decline), expired);
    assert_eq!(held.check(4, 9_000, &Answer::Cancel), expired);
}

#[test]
fn two_readings_of_one_question_differ_by_their_generation_or_deadline() {
    assert_eq!(request(None), request(None));
    assert_ne!(
        request(None),
        BriefingRequest::new(survey(), 5, None).expect("the fixture survey fits")
    );
    assert_ne!(request(None), request(Some(1_000)));
}

#[test]
fn an_answer_about_a_field_the_request_does_not_ask_is_refused_whole() {
    let held = request(None);
    let elsewhere = Answer::Submit {
        answers: vec![one_choice("scope", "parser"), one_choice("colour", "red")],
    };
    assert_eq!(
        held.check(4, 0, &elsewhere),
        Err(Error::Answer(AnswerError::UnknownField {
            field: "colour".into()
        }))
    );
}

#[test]
fn an_answer_that_leaves_a_required_field_out_is_refused() {
    let held = request(None);
    assert_eq!(
        held.check(4, 0, &Answer::Submit { answers: vec![] }),
        Err(Error::Answer(AnswerError::MissingField {
            field: "scope".into()
        }))
    );
}

#[test]
fn a_choice_the_field_does_not_offer_is_refused() {
    let held = request(None);
    let invented = Answer::Submit {
        answers: vec![one_choice("scope", "editor")],
    };
    assert_eq!(
        held.check(4, 0, &invented),
        Err(Error::Answer(AnswerError::UnknownOption {
            field: "scope".into(),
            option: "editor".into(),
        }))
    );
}

#[test]
fn text_past_the_field_limit_is_refused() {
    let mut question = survey();
    question.fields.push(QuestionField {
        id: "draft".into(),
        kind: QuestionKind::Editor { max_length: None },
        label: "Draft the change".into(),
        required: true,
    });
    let held = BriefingRequest::new(question, 4, None).expect("the enlarged survey fits");
    let too_long = Answer::Submit {
        answers: vec![
            one_choice("scope", "parser"),
            FieldAnswer {
                field: "draft".into(),
                value: QuestionValue::Text {
                    text: "x".repeat(MAX_ANSWER_SIZE + 1),
                },
            },
        ],
    };
    assert_eq!(
        held.check(4, 0, &too_long),
        Err(Error::Answer(AnswerError::TextTooLong {
            field: "draft".into(),
            max: MAX_ANSWER_SIZE,
        }))
    );
}

#[test]
fn a_request_holding_a_field_this_program_cannot_show_takes_no_answer() {
    let mut question = survey();
    question.fields.push(QuestionField {
        id: "attachment".into(),
        kind: QuestionKind::Unsupported {
            kind: "file".into(),
        },
        label: "Attach a file".into(),
        required: false,
    });
    let held = BriefingRequest::new(question, 4, None).expect("the survey with a file field fits");
    assert_eq!(
        held.check(4, 0, &complete()),
        Err(Error::Unsupported {
            field: "attachment".into()
        })
    );
}

#[test]
fn a_refused_answer_keeps_the_validation_that_refused_it() {
    let held = request(None);
    let error = held
        .check(4, 0, &Answer::Submit { answers: vec![] })
        .expect_err("the required field is missing");
    assert_eq!(
        std::error::Error::source(&error)
            .expect("the answer's own failure")
            .downcast_ref::<AnswerError>(),
        Some(&AnswerError::MissingField {
            field: "scope".into()
        })
    );
}

#[test]
fn a_refusal_propagates_through_the_crate_error() {
    let held = request(None);
    let refusal = held
        .check(5, 0, &complete())
        .expect_err("another generation read the request");
    let error = crate::Error::from(refusal.clone());
    assert!(matches!(&error, crate::Error::BriefingRequest(wrapped) if *wrapped == refusal));
    assert_eq!(error.to_string(), refusal.to_string());
}

#[test]
fn a_refused_answer_reaches_the_crate_error_with_its_validation() {
    let held = request(None);
    let error = crate::Error::from(
        held.check(4, 0, &Answer::Submit { answers: vec![] })
            .expect_err("the required field is missing"),
    );
    assert_eq!(
        std::error::Error::source(&error)
            .expect("the answer's own failure")
            .downcast_ref::<AnswerError>(),
        Some(&AnswerError::MissingField {
            field: "scope".into()
        })
    );
}
