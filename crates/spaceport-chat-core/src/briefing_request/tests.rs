//! What a held request keeps from its source.

use super::*;
use spaceport_chat_protocol::{
    MAX_QUESTION_FIELDS, MAX_QUESTION_OPTIONS, MAX_QUESTION_SIZE, Question, QuestionField,
    QuestionId, QuestionKind, QuestionOption,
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

fn request() -> BriefingRequest {
    BriefingRequest::new(survey(), 4).expect("the fixture survey fits")
}

#[test]
fn a_held_request_keeps_the_question_in_the_order_the_source_sent_it() {
    let held = request();
    assert_eq!(held.id(), QuestionId(7));
    assert_eq!(held.generation(), 4);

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
    assert!(BriefingRequest::new(too_many_fields, 0).is_none());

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
    assert!(BriefingRequest::new(too_many_options, 0).is_none());

    let too_long = Question {
        call_id: None,
        fields: vec![select_field("scope", &["one"])],
        id: QuestionId(3),
        message: "x".repeat(MAX_QUESTION_SIZE + 1),
    };
    assert!(BriefingRequest::new(too_long, 0).is_none());

    let exact: Vec<QuestionField> = (0..MAX_QUESTION_FIELDS)
        .map(|at| select_field(&format!("field-{at}"), &["one"]))
        .collect();
    let within = Question {
        call_id: None,
        fields: exact,
        id: QuestionId(4),
        message: "The most fields a question asks".into(),
    };
    assert!(BriefingRequest::new(within, 0).is_some());
}

#[test]
fn two_readings_of_one_question_differ_by_their_generation() {
    assert_eq!(request(), request());
    assert_ne!(
        request(),
        BriefingRequest::new(survey(), 5).expect("the fixture survey fits")
    );
}
