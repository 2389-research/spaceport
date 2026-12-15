//! Claude's `AskUserQuestion` call as the shared question, and the answers
//! its control request reads back.

use serde_json::{Value, json};
use spaceport_chat_protocol::QuestionKind;

use super::*;
use crate::{
    claude::{question, tools},
    question::Unread,
};

const SESSION: &str = "c3a1e0d4-0000-4000-8000-000000000001";

/// One `AskUserQuestion` call, as Claude Code 2.1 sends it.
fn call(questions: Value) -> Value {
    json!({"questions": questions})
}

/// The question `input` asks, and the answer Claude reads for `answer`.
fn answered(input: Value, answer: Value) -> (Value, Value) {
    let (request, asked) =
        question::ask(SESSION, "ctl_q".to_owned(), Some("toolu_1"), input).unwrap();
    let request = serde_json::to_value(&request).unwrap();
    (request, asked.answer(&Ok(answer)))
}

#[test]
fn a_single_choice_question_answers_with_its_label() {
    let input = call(json!([{
        "question": "Which database?",
        "header": "Database",
        "multiSelect": false,
        "options": [
            {"label": "Postgres", "description": "One server"},
            {"label": "SQLite"},
        ],
    }]));
    let fields = tools::questions(&input).unwrap();
    assert_eq!(fields.len(), 1);
    assert_eq!(fields[0].id, "Which database?");
    assert_eq!(fields[0].label, "Which database?");
    assert!(fields[0].required);
    assert_eq!(fields[0].choices().len(), 2);
    assert_eq!(
        fields[0].choices()[0].description.as_deref(),
        Some("One server")
    );

    let (request, answer) = answered(
        input,
        json!({"action": "accept", "content": {"Which database?": "SQLite"}}),
    );
    assert_eq!(request["mode"], "form");
    assert_eq!(request["sessionId"], SESSION);
    assert_eq!(request["toolCallId"], "toolu_1");
    assert_eq!(request["message"], "Which database?");
    let decision = &answer["response"]["response"];
    assert_eq!(decision["behavior"], "allow");
    assert_eq!(
        decision["updatedInput"]["answers"]["Which database?"],
        "SQLite"
    );
    // The input comes back whole, as Claude expects to read it.
    assert_eq!(
        decision["updatedInput"]["questions"][0]["header"],
        "Database"
    );
}

#[test]
fn several_questions_become_one_form() {
    let input = call(json!([
        {
            "question": "Which database?",
            "multiSelect": false,
            "options": [{"label": "Postgres"}, {"label": "SQLite"}],
        },
        {
            "question": "Which features?",
            "multiSelect": true,
            "options": [{"label": "Search"}, {"label": "Export"}],
        },
    ]));
    let fields = tools::questions(&input).unwrap();
    assert_eq!(fields.len(), 2);
    assert!(matches!(
        fields[1].kind,
        QuestionKind::MultiSelect { ref options, .. } if options.len() == 2
    ));
    let (request, answer) = answered(
        input,
        json!({"action": "accept", "content": {
            "Which database?": "Postgres",
            "Which features?": ["Search", "Export"],
        }}),
    );
    assert_eq!(request["message"], "Claude asks 2 questions.");
    assert_eq!(
        request["requestedSchema"]["required"],
        json!(["Which database?", "Which features?",])
    );
    let answers = &answer["response"]["response"]["updatedInput"]["answers"];
    assert_eq!(answers["Which database?"], "Postgres");
    // Claude reads several choices as one answer, joined with ", ".
    assert_eq!(answers["Which features?"], "Search, Export");
}

#[test]
fn several_choices_are_joined_as_claude_joins_them() {
    let input = call(json!([{
        "question": "Which features?",
        "multiSelect": true,
        "options": [{"label": "A, B"}, {"label": "Say \"hi\""}, {"label": "Plain"}],
    }]));
    let (_, answer) = answered(
        input,
        json!({"action": "accept", "content": {"Which features?": ["A, B", "Say \"hi\"", "Plain"]}}),
    );
    // A choice that holds a separator or a quote is quoted, so Claude's
    // reader takes the answer apart again.
    assert_eq!(
        answer["response"]["response"]["updatedInput"]["answers"]["Which features?"],
        "\"A, B\", \"Say \\\"hi\\\"\", Plain"
    );
}

#[test]
fn a_text_question_answers_with_what_the_user_typed() {
    let input = call(json!([{"question": "What should I call it?", "kind": "text"}]));
    let fields = tools::questions(&input).unwrap();
    assert!(matches!(fields[0].kind, QuestionKind::Text { .. }));
    let (_, answer) = answered(
        input,
        json!({"action": "accept", "content": {"What should I call it?": "Spaceport"}}),
    );
    assert_eq!(
        answer["response"]["response"]["updatedInput"]["answers"]["What should I call it?"],
        "Spaceport"
    );
}

#[test]
fn claudes_own_title_is_what_the_question_says() {
    let input = json!({
        "title": "Before I build your deck",
        "questions": [{"question": "Which theme?", "options": [{"label": "Dark"}]}],
    });
    let (request, _) = answered(
        input,
        json!({"action": "accept", "content": {"Which theme?": "Dark"}}),
    );
    assert_eq!(request["message"], "Before I build your deck");
}

#[test]
fn a_number_question_is_refused_rather_than_guessed_at() {
    let input = call(json!([{
        "question": "How many slides?",
        "kind": "number",
        "min": 1,
        "max": 12,
    }]));
    assert_eq!(
        tools::questions(&input).unwrap_err(),
        Unread::Kind("number".to_owned())
    );
}

#[test]
fn a_call_this_version_cannot_read_is_refused() {
    for questions in [
        json!([]),
        json!({"questions": {}}),
        // Claude answers by question text, so two of them are one answer.
        json!([
            {"question": "Which?", "options": [{"label": "A"}]},
            {"question": "Which?", "options": [{"label": "B"}]},
        ]),
        // A choice with nothing to choose, and an option with no label.
        json!([{"question": "Which?"}]),
        json!([{"question": "Which?", "options": [{"description": "One"}]}]),
        json!([{"question": "", "options": [{"label": "A"}]}]),
    ] {
        assert_eq!(
            tools::questions(&call(questions)).unwrap_err(),
            Unread::Malformed
        );
    }
}

#[test]
fn a_refused_question_says_what_this_chat_cannot_show() {
    let input = call(json!([{"question": "How many?", "kind": "number"}]));
    let unread = question::ask(SESSION, "ctl_q".to_owned(), None, input).unwrap_err();
    assert_eq!(unread.refusal(), "This chat cannot show a number question.");
    assert_eq!(
        tools::questions(&call(json!([]))).unwrap_err().refusal(),
        "This chat could not read the question."
    );
}

#[test]
fn a_declined_question_is_refused_without_answers() {
    let (_, answer) = answered(
        call(json!([{
            "question": "Which database?",
            "options": [{"label": "Postgres"}],
        }])),
        json!({"action": "decline"}),
    );
    let decision = &answer["response"]["response"];
    assert_eq!(decision["behavior"], "deny");
    assert_eq!(decision["message"], "The user chose not to answer.");
    assert!(decision.get("updatedInput").is_none());
    assert!(decision.get("interrupt").is_none());
}

#[test]
fn a_cancelled_question_stops_the_turn() {
    let (_, answer) = answered(
        call(json!([{
            "question": "Which database?",
            "options": [{"label": "Postgres"}],
        }])),
        json!({"action": "cancel"}),
    );
    let decision = &answer["response"]["response"];
    assert_eq!(decision["behavior"], "deny");
    assert_eq!(decision["message"], "The user cancelled.");
    assert_eq!(decision["interrupt"], true);
    assert!(decision.get("updatedInput").is_none());
}

#[test]
fn a_question_the_chat_would_not_show_sends_claude_back_to_the_reply() {
    let (request, asked) = question::ask(
        SESSION,
        "ctl_q".to_owned(),
        None,
        call(json!([{
            "question": "Which database?",
            "options": [{"label": "Postgres"}],
        }])),
    )
    .unwrap();
    assert_eq!(request.message, "Which database?");
    let answer = asked.answer(&Err(wire::Error::method_not_found()));
    let decision = &answer["response"]["response"];
    assert_eq!(decision["behavior"], "deny");
    assert!(decision.get("interrupt").is_none());
    assert_eq!(
        decision["message"],
        "Ask these questions in your reply instead; the user will answer there."
    );
}

#[test]
fn an_answer_missing_a_question_is_refused_rather_than_part_submitted() {
    let (_, answer) = answered(
        call(json!([
            {"question": "Which database?", "options": [{"label": "Postgres"}]},
            {"question": "Which region?", "options": [{"label": "EU"}]},
        ])),
        json!({"action": "accept", "content": {"Which database?": "Postgres"}}),
    );
    let decision = &answer["response"]["response"];
    assert_eq!(decision["behavior"], "deny");
    assert!(decision.get("updatedInput").is_none());
    assert_eq!(
        decision["message"],
        "The user's answer could not be read; ask again in your reply."
    );
}
