//! Codex's `requestUserInput` request as the shared question, and the answers
//! its app server reads back.

use acp::v1 as wire;
use serde_json::{Value, json};

use crate::{codex::question, question::Unread};

const THREAD: &str = "01a160d5-4de7-7262-b413-0ce5180918ce";

/// One `item/tool/requestUserInput` request, as Codex's app server sends it.
fn call(questions: Value) -> Value {
    json!({
        "threadId": THREAD,
        "turnId": "turn-1",
        "itemId": "ask-1",
        "isBlocking": true,
        "questions": questions,
    })
}

fn question_of(id: &str, text: &str, labels: &[&str]) -> Value {
    let options: Vec<Value> = labels.iter().map(|label| json!({"label": label})).collect();
    json!({"id": id, "header": "Pick", "question": text, "options": options})
}

/// The form `params` asks, and the answer Codex reads for `answer`.
fn answered(params: &Value, answer: Value) -> (Value, Value) {
    let (request, asked) = question::ask(THREAD, json!(3), params).unwrap();
    let request = serde_json::to_value(&request).unwrap();
    (request, asked.answer(&Ok(answer)))
}

#[test]
fn every_question_becomes_one_answerable_field() {
    let params = call(json!([
        question_of("db", "Which database?", &["Postgres", "SQLite"]),
        question_of("model", "Which model?", &["Sol", "Luna"]),
    ]));
    let (request, _) = answered(
        &params,
        json!({"action": "accept", "content": {"db": "Postgres", "model": "Sol"}}),
    );
    assert_eq!(request["mode"], "form");
    assert_eq!(request["sessionId"], THREAD);
    assert_eq!(request["toolCallId"], "ask-1");
    assert_eq!(request["message"], "Codex asks 2 questions.");
    assert_eq!(
        request["requestedSchema"]["required"],
        json!(["db", "model"])
    );
    assert_eq!(
        request["requestedSchema"]["properties"]["db"]["oneOf"],
        json!([{"const": "Postgres", "title": "Postgres"}, {"const": "SQLite", "title": "SQLite"}])
    );
}

#[test]
fn one_question_says_what_it_asks() {
    let params = call(json!([question_of("db", "Which database?", &["Postgres"])]));
    let (request, _) = answered(
        &params,
        json!({"action": "accept", "content": {"db": "Postgres"}}),
    );
    assert_eq!(request["message"], "Which database?");
}

#[test]
fn an_answer_is_the_exact_answer_object_codex_reads() {
    let params = call(json!([
        question_of("db", "Which database?", &["Postgres", "SQLite"]),
        question_of("model", "Which model?", &["Sol", "Luna"]),
    ]));
    let (_, answer) = answered(
        &params,
        json!({"action": "accept", "content": {"db": "Postgres", "model": "Sol"}}),
    );
    assert!(answer.get("error").is_none());
    assert_eq!(
        answer["result"],
        json!({"answers": {
            "db": {"answers": ["Postgres"]},
            "model": {"answers": ["Sol"]},
        }})
    );
    assert_eq!(answer["id"], 3);
}

#[test]
fn a_declined_question_answers_with_an_error_not_an_empty_answer() {
    for (action, expected) in [
        ("decline", "The user chose not to answer."),
        ("cancel", "The user cancelled."),
    ] {
        let params = call(json!([question_of("db", "Which?", &["Postgres"])]));
        let (_, answer) = answered(&params, json!({"action": action}));
        assert_eq!(answer["error"]["code"], question::UNANSWERED);
        assert_eq!(answer["error"]["message"], expected);
        assert!(answer.get("result").is_none());
        assert!(answer.to_string().find("answers").is_none());
    }
}

#[test]
fn a_question_the_chat_would_not_show_answers_with_an_error() {
    let params = call(json!([question_of("db", "Which?", &["Postgres"])]));
    let (request, asked) = question::ask(THREAD, json!(3), &params).unwrap();
    assert_eq!(request.message, "Which?");
    let answer = asked.answer(&Err(wire::Error::method_not_found()));
    assert_eq!(answer["error"]["code"], question::UNANSWERED);
    assert_eq!(
        answer["error"]["message"],
        "This chat would not show the question."
    );
    assert!(answer.get("result").is_none());
}

#[test]
fn an_answer_missing_a_question_is_an_error_rather_than_part_submitted() {
    let params = call(json!([
        question_of("db", "Which database?", &["Postgres"]),
        question_of("model", "Which model?", &["Sol"]),
    ]));
    let (_, answer) = answered(
        &params,
        json!({"action": "accept", "content": {"db": "Postgres"}}),
    );
    assert_eq!(answer["error"]["code"], question::UNANSWERED);
    assert_eq!(
        answer["error"]["message"],
        "The user's answer could not be read."
    );
    assert!(answer.get("result").is_none());
}

#[test]
fn a_question_with_no_options_is_refused() {
    let params = call(json!([{"id": "db", "question": "Which?", "options": []}]));
    assert_eq!(
        question::ask(THREAD, json!(3), &params).unwrap_err(),
        Unread::Kind("free-form".to_owned())
    );
}

#[test]
fn a_secret_question_is_refused() {
    let params = call(json!([{
        "id": "token",
        "question": "Which token?",
        "isSecret": true,
        "options": [{"label": "One"}],
    }]));
    assert_eq!(
        question::ask(THREAD, json!(3), &params).unwrap_err(),
        Unread::Kind("secret".to_owned())
    );
    assert_eq!(
        question::ask(THREAD, json!(3), &params)
            .unwrap_err()
            .refusal(),
        "This chat cannot show a secret question."
    );
}

#[test]
fn a_request_this_version_cannot_read_is_refused() {
    for questions in [
        json!([]),
        json!({"questions": {}}),
        json!([{"question": "Which?", "options": [{"label": "A"}]}]),
        json!([{"id": "db", "options": [{"label": "A"}]}]),
        json!([{"id": "db", "question": "Which?", "options": [{"description": "A"}]}]),
        json!([
            {"id": "db", "question": "Which?", "options": [{"label": "A"}]},
            {"id": "db", "question": "Which one?", "options": [{"label": "B"}]},
        ]),
        json!([{"id": "db", "question": "Which?", "options": [{"label": "A"}, {"label": "A"}]}]),
    ] {
        assert_eq!(
            question::ask(THREAD, json!(3), &call(questions)).unwrap_err(),
            Unread::Malformed
        );
    }
}
