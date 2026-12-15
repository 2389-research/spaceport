//! The shared form every bridge asks with, and the answers it reads back.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use serde_json::json;

use super::*;
use spaceport_chat_protocol::QuestionOption;

fn field(id: &str, kind: QuestionKind) -> QuestionField {
    QuestionField {
        id: id.to_owned(),
        kind,
        label: format!("What is {id}?"),
        required: true,
    }
}

fn option(id: &str, label: &str) -> QuestionOption {
    QuestionOption {
        description: None,
        id: id.to_owned(),
        label: label.to_owned(),
    }
}

fn select(id: &str, label: &str) -> QuestionField {
    field(
        id,
        QuestionKind::Select {
            options: vec![option(id, label)],
        },
    )
}

fn several(id: &str, label: &str, max: Option<usize>) -> QuestionField {
    field(
        id,
        QuestionKind::MultiSelect {
            options: vec![option(id, label)],
            max,
        },
    )
}

fn text(id: &str) -> QuestionField {
    field(id, QuestionKind::Text { max_length: None })
}

/// The form `elicitation` writes for `fields`, which the session reads back
/// as the same request.
fn form(fields: &[QuestionField]) -> Value {
    let request = elicitation("s1", Some("call-1"), "Which one?".to_owned(), fields);
    let asked = serde_json::to_value(&request).unwrap();
    assert_eq!(
        serde_json::from_value::<wire::CreateElicitationRequest>(asked.clone()).unwrap(),
        request
    );
    asked
}

fn selected(answers: &[(&str, wire::ElicitationContentValue)]) -> Reply {
    Reply::Answered(
        answers
            .iter()
            .map(|(id, value)| ((*id).to_owned(), value.clone()))
            .collect(),
    )
}

#[test]
fn one_choice_becomes_a_titled_choice_keyed_by_its_id() {
    let mut asked = select("db", "Postgres");
    if let QuestionKind::Select { options } = &mut asked.kind {
        options[0].description = Some("A database".to_owned());
    }
    let asked = form(&[asked]);
    assert_eq!(asked["mode"], "form");
    assert_eq!(asked["sessionId"], "s1");
    assert_eq!(asked["toolCallId"], "call-1");
    assert_eq!(asked["message"], "Which one?");
    assert_eq!(asked["requestedSchema"]["type"], "object");
    assert_eq!(
        asked["requestedSchema"]["properties"]["db"],
        json!({
            "type": "string",
            "title": "What is db?",
            "oneOf": [{"const": "db", "title": "Postgres", "description": "A database"}],
        })
    );
    assert_eq!(asked["requestedSchema"]["required"], json!(["db"]));
}

#[test]
fn several_choices_become_a_multi_select_with_its_ceiling() {
    let asked = form(&[several("features", "Dark mode", Some(2))]);
    let property = &asked["requestedSchema"]["properties"]["features"];
    assert_eq!(property["type"], "array");
    assert_eq!(property["maxItems"], 2);
    assert_eq!(
        property["items"]["anyOf"],
        json!([{"const": "features", "title": "Dark mode"}])
    );
}

#[test]
fn free_text_becomes_one_line_named_by_the_field() {
    let asked = form(&[text("name")]);
    let property = &asked["requestedSchema"]["properties"]["name"];
    assert_eq!(property["type"], "string");
    assert_eq!(property["title"], "What is name?");
    assert!(property.get("oneOf").is_none());
    assert!(property.get("enum").is_none());
}

#[test]
fn a_question_with_no_tool_call_is_scoped_to_its_session() {
    let request = elicitation("s1", None, "Which one?".to_owned(), &[text("name")]);
    let asked = serde_json::to_value(&request).unwrap();
    assert_eq!(asked["sessionId"], "s1");
    assert!(asked.get("toolCallId").is_none());
}

#[test]
fn every_field_is_answered_in_the_kind_it_takes() {
    let fields = [
        select("db", "Postgres"),
        several("tags", "Dark", None),
        text("name"),
    ];
    let reply = selected(&[
        ("db", "db".into()),
        ("tags", vec!["tags".to_owned()].into()),
        ("name", "Ada".into()),
    ]);
    let answers = reply.answers(&fields).unwrap();
    assert_eq!(answers.len(), 3);
    assert_eq!(answers[0].id, "db");
    assert_eq!(answers[0].answered, Answered::One("db"));
    assert_eq!(answers[1].answered, Answered::Many(&["tags".to_owned()]));
    assert_eq!(answers[2].answered, Answered::One("Ada"));
}

#[test]
fn a_field_left_unanswered_leaves_nothing_to_submit() {
    let fields = [select("db", "Postgres"), text("name")];
    let one_of_two = selected(&[("db", "db".into())]);
    assert!(one_of_two.answers(&fields).is_none());
    let empty_text = selected(&[("db", "db".into()), ("name", "".into())]);
    assert!(empty_text.answers(&fields).is_none());
    let no_choices = selected(&[
        ("db", "db".into()),
        ("name", "Ada".into()),
        ("tags", Vec::<String>::new().into()),
    ]);
    let extra = [
        select("db", "Postgres"),
        text("name"),
        several("tags", "Dark", None),
    ];
    assert!(no_choices.answers(&extra).is_none());
}

#[test]
fn an_answer_of_the_wrong_kind_is_no_answer() {
    let fields = [select("db", "Postgres")];
    let as_choices = selected(&[("db", vec!["db".to_owned()].into())]);
    assert!(as_choices.answers(&fields).is_none());
    let fields = [text("name")];
    let as_choices = selected(&[("name", vec!["Ada".to_owned()].into())]);
    assert!(as_choices.answers(&fields).is_none());
}

#[test]
fn only_an_acceptance_carries_answers() {
    let fields = [text("name")];
    for reply in [Reply::Declined, Reply::Cancelled, Reply::Refused] {
        assert!(reply.answers(&fields).is_none());
    }
}

#[test]
fn the_sessions_words_are_read_as_the_reply_they_are() {
    let accepted = json!({"action": "accept", "content": {"name": "Ada"}});
    assert!(matches!(
        reply(&Ok(accepted)),
        Reply::Answered(content) if content.contains_key("name")
    ));
    assert!(matches!(
        reply(&Ok(json!({"action": "decline"}))),
        Reply::Declined
    ));
    assert!(matches!(
        reply(&Ok(json!({"action": "cancel"}))),
        Reply::Cancelled
    ));
    assert!(matches!(
        reply(&Err(wire::Error::method_not_found())),
        Reply::Refused
    ));
}
