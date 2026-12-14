//! Structured questions: one authoritative answer, a reconnect, and two
//! clients answering the same question.

use super::*;
use spaceport_chat_protocol::{Answer, FieldAnswer, QuestionId, QuestionKind, QuestionValue};

/// A form the agent asks for, as ACP's `elicitation/create` writes it: one
/// required choice and one optional line of text.
fn form() -> Value {
    json!({
        "mode": "form",
        "sessionId": "s1",
        "message": "Which host should I deploy to?",
        "requestedSchema": {
            "type": "object",
            "properties": {
                "host": {
                    "type": "string",
                    "title": "Which host?",
                    "oneOf": [
                        {"const": "staging", "title": "Staging"},
                        {"const": "production", "title": "Production"},
                    ],
                },
                "note": {"type": "string", "title": "Why?"},
            },
            "required": ["host"],
        },
    })
}

/// Asks the session the form above, and returns the question it became.
fn ask(harness: &mut Harness, request: i64) -> QuestionId {
    harness.input(Input::Agent(Inbound::Request {
        id: wire::RequestId::Number(request),
        method: "elicitation/create".to_owned(),
        params: form(),
    }));
    harness.transcript().questions.last().unwrap().id
}

/// Answers one question from `conn`, returning the program's refusal if any.
fn answer(harness: &mut Harness, conn: u64, id: QuestionId, answer: Answer) -> Option<Rejection> {
    harness.command(
        conn,
        Command::AnswerQuestion {
            answer,
            question: id,
        },
    );
    harness.session.handled.back().unwrap().1
}

fn chosen(host: &str) -> Answer {
    Answer::Submit {
        answers: vec![FieldAnswer {
            field: "host".to_owned(),
            value: QuestionValue::Choice {
                id: host.to_owned(),
            },
        }],
    }
}

/// Everything the session wrote to the agent about `request`, draining what
/// the session sent since the last call.
fn answered(harness: &mut Harness, request: i64) -> Vec<Value> {
    harness
        .sent()
        .into_iter()
        .filter(|message| message["id"] == request)
        .collect()
}

/// The position a client holds after the messages it received.
fn position(messages: &[ServerMessage]) -> Option<Cursor> {
    messages.iter().rev().find_map(|message| match message {
        ServerMessage::Change { cursor, .. } | ServerMessage::Snapshot { cursor, .. } => {
            Some(*cursor)
        }
        ServerMessage::Welcome { .. } | ServerMessage::Ack { .. } | ServerMessage::Bye { .. } => {
            None
        }
    })
}

#[test]
fn one_answer_settles_the_question_for_the_agent_and_every_client() {
    let mut harness = ready();
    let answering = harness.subscribe_with(1, false, None, true);
    let watching = harness.subscribe(2, false, None);
    let id = ask(&mut harness, 40);
    let question = harness.transcript().questions[0].clone();
    assert_eq!(question.id, id);
    assert_eq!(question.message, "Which host should I deploy to?");
    assert_eq!(question.fields.len(), 2);
    assert_eq!(question.fields[0].id, "host");
    assert!(question.fields[0].required);
    assert_eq!(question.fields[0].choices().len(), 2);
    assert!(harness.transcript().is_blocked());
    assert_eq!(harness.reports.borrow().last(), Some(&Activity::Blocked));

    let asked = drain(&answering);
    assert!(asked.iter().any(|message| matches!(
        message,
        ServerMessage::Change {
            change: Change::QuestionAsked { .. },
            ..
        }
    )));
    assert!(
        !drain(&watching).iter().any(|message| matches!(
            message,
            ServerMessage::Change {
                change: Change::QuestionAsked { .. },
                ..
            }
        )),
        "a client that shows no question is never sent one"
    );

    assert_eq!(answer(&mut harness, 1, id, chosen("staging")), None);
    let response = answered(&mut harness, 40);
    assert_eq!(response.len(), 1, "the agent is answered once");
    assert_eq!(
        response[0]["result"],
        json!({"action": "accept", "content": {"host": "staging"}})
    );
    assert!(harness.transcript().questions.is_empty());
    assert!(!harness.transcript().is_blocked());
    assert_eq!(harness.reports.borrow().last(), Some(&Activity::Idle));
    assert!(drain(&answering).iter().any(|message| matches!(
        message,
        ServerMessage::Change { change: Change::QuestionResolved { id: resolved }, .. } if *resolved == id
    )));
}

#[test]
fn the_losing_answer_of_two_clients_is_refused_and_settles_nothing() {
    let mut harness = ready();
    let first = harness.subscribe_with(1, false, None, true);
    let second = harness.subscribe_with(2, false, None, true);
    let id = ask(&mut harness, 41);
    assert!(drain(&first).iter().any(|message| matches!(
        message,
        ServerMessage::Change {
            change: Change::QuestionAsked { .. },
            ..
        }
    )));
    assert!(drain(&second).iter().any(|message| matches!(
        message,
        ServerMessage::Change {
            change: Change::QuestionAsked { .. },
            ..
        }
    )));

    assert_eq!(answer(&mut harness, 1, id, chosen("staging")), None);
    assert_eq!(
        answer(&mut harness, 2, id, chosen("production")),
        Some(Rejection::UnknownQuestion)
    );
    assert_eq!(
        answer(&mut harness, 1, id, chosen("staging")),
        Some(Rejection::UnknownQuestion),
        "a client answering twice is refused the second time too"
    );
    let response = answered(&mut harness, 41);
    assert_eq!(response.len(), 1);
    assert_eq!(
        response[0]["result"]["content"],
        json!({"host": "staging"}),
        "the first answer is the one the agent hears"
    );
    assert!(harness.transcript().questions.is_empty());
}

#[test]
fn a_question_is_refused_while_no_attached_client_shows_one() {
    let mut harness = ready();
    let watching = harness.subscribe(1, false, None);
    harness.input(Input::Agent(Inbound::Request {
        id: wire::RequestId::Number(42),
        method: "elicitation/create".to_owned(),
        params: form(),
    }));
    assert!(harness.transcript().questions.is_empty());
    assert!(!harness.transcript().is_blocked());
    let response = answered(&mut harness, 42);
    assert_eq!(response.len(), 1);
    assert_eq!(
        response[0]["error"]["code"], -32601,
        "refused, not answered"
    );
    let (level, text) = harness.notices().last().unwrap().clone();
    assert_eq!(level, NoticeLevel::Warning);
    assert!(
        text.contains("no attached window shows questions"),
        "{text}"
    );
    assert!(
        !drain(&watching).iter().any(|message| matches!(
            message,
            ServerMessage::Change {
                change: Change::QuestionAsked { .. },
                ..
            }
        )),
        "nothing was shown for a question nobody can answer"
    );
}

#[test]
fn auto_accept_answers_no_question_and_widens_nothing() {
    let mut harness = ready();
    let _answering = harness.subscribe_with(1, false, None, true);
    harness.command(1, Command::SetAutoAccept { on: true });
    let turn = prompt(&mut harness, 1, "deploy");
    harness.input(Input::Agent(Inbound::Request {
        id: wire::RequestId::Number(43),
        method: "session/request_permission".to_owned(),
        params: json!({"sessionId": "s1",
            "toolCall": {"toolCallId": "call-1", "title": "Run cargo test", "kind": "execute"},
            "options": [{"optionId": "allow", "name": "Allow", "kind": "allow_once"}]}),
    }));
    assert!(
        harness.transcript().permissions.is_empty(),
        "auto-accept answered the permission request"
    );
    let granted = answered(&mut harness, 43);
    assert_eq!(
        granted[0]["result"]["outcome"],
        json!({"outcome": "selected", "optionId": "allow"})
    );

    let id = ask(&mut harness, 44);
    assert_eq!(harness.transcript().questions.len(), 1);
    assert!(
        answered(&mut harness, 44).is_empty(),
        "auto-accept answered no question"
    );
    assert!(harness.transcript().auto_accept);
    assert_eq!(answer(&mut harness, 1, id, chosen("production")), None);
    assert_eq!(answered(&mut harness, 44).len(), 1);
    harness.respond(turn, json!({"stopReason": "end_turn"}));
}

#[test]
fn a_question_still_waits_for_the_client_that_reconnects() {
    let mut harness = ready();
    let client = harness.subscribe_with(1, false, None, true);
    let messages = drain(&client);
    assert!(
        messages.iter().any(|message| matches!(
            message,
            ServerMessage::Welcome {
                questions: Some(QUESTIONS),
                ..
            }
        )),
        "a client that shows questions is told the program asks them"
    );
    let since = position(&messages);
    let id = ask(&mut harness, 45);
    assert!(harness.transcript().is_blocked());
    // The connection drops before the client applied the question.
    harness.input(Input::Detach(ConnId(1)));

    let client = harness.subscribe_with(1, false, since, true);
    let messages = drain(&client);
    assert!(
        messages.iter().any(|message| matches!(
            message,
            ServerMessage::Change { change: Change::QuestionAsked { question }, .. }
                if question.id == id
        )),
        "the reattached client is shown the question it missed"
    );
    harness.input(Input::Detach(ConnId(1)));

    let client = harness.subscribe_with(1, false, None, true);
    assert!(
        drain(&client).iter().any(|message| matches!(
            message,
            ServerMessage::Snapshot { transcript, .. }
                if transcript.questions.iter().any(|question| question.id == id)
        )),
        "a snapshot carries the question still waiting"
    );
    assert_eq!(answer(&mut harness, 1, id, chosen("staging")), None);
    assert!(harness.transcript().questions.is_empty());
    assert_eq!(answered(&mut harness, 45).len(), 1);
}

#[test]
fn a_client_that_shows_no_questions_is_not_shown_one_in_a_snapshot() {
    let mut harness = ready();
    harness.subscribe_with(1, false, None, true);
    ask(&mut harness, 46);
    let watching = harness.subscribe(2, false, None);
    let mut snapshot = None;
    for message in drain(&watching) {
        match message {
            ServerMessage::Snapshot { transcript, .. } => snapshot = Some(transcript),
            ServerMessage::Welcome { questions, .. } => {
                assert_eq!(questions, None, "the program asks this client nothing")
            }
            _ => {}
        }
    }
    let snapshot = snapshot.unwrap();
    assert!(snapshot.questions.is_empty());
    assert!(!snapshot.is_blocked());
    assert_eq!(
        harness.transcript().questions.len(),
        1,
        "the session still waits for the client that shows it"
    );
}

#[test]
fn a_client_that_shows_no_questions_cannot_answer_one() {
    let mut harness = ready();
    let _answering = harness.subscribe_with(1, false, None, true);
    let _watching = harness.subscribe(2, false, None);
    let id = ask(&mut harness, 47);
    assert_eq!(
        answer(&mut harness, 2, id, chosen("staging")),
        Some(Rejection::NoQuestions)
    );
    assert_eq!(harness.transcript().questions.len(), 1);
    assert!(answered(&mut harness, 47).is_empty());
    assert_eq!(answer(&mut harness, 1, id, chosen("staging")), None);
}

#[test]
fn cancelling_the_turn_withdraws_the_question_and_a_late_answer_is_refused() {
    let mut harness = ready();
    let _client = harness.subscribe_with(1, false, None, true);
    prompt(&mut harness, 1, "deploy");
    let id = ask(&mut harness, 48);
    harness.command(1, Command::Cancel);
    assert!(harness.transcript().questions.is_empty());
    assert_eq!(
        harness.session.handled.back().unwrap().1,
        None,
        "the cancel itself succeeded"
    );
    let settled = answered(&mut harness, 48);
    assert_eq!(settled.len(), 1);
    assert_eq!(settled[0]["result"], json!({"action": "cancel"}));
    assert_eq!(
        answer(&mut harness, 1, id, chosen("staging")),
        Some(Rejection::UnknownQuestion)
    );
    assert!(answered(&mut harness, 48).is_empty(), "settled once");
}

#[test]
fn a_question_is_withdrawn_when_its_turn_ends() {
    let mut harness = ready();
    let _answering = harness.subscribe_with(1, false, None, true);
    let turn = prompt(&mut harness, 1, "deploy");
    ask(&mut harness, 49);
    harness.respond(turn, json!({"stopReason": "end_turn"}));
    assert!(harness.transcript().questions.is_empty());
    assert_eq!(
        answered(&mut harness, 49)[0]["result"],
        json!({"action": "cancel"})
    );
}

#[test]
fn a_reset_withdraws_the_question_so_a_late_answer_is_refused() {
    let mut harness = ready();
    let _answering = harness.subscribe_with(1, false, None, true);
    let id = ask(&mut harness, 50);
    let crate::harness::Out::Session(inbound) =
        crate::harness::reset::reset("s1", Some("b9d639a6-cea2-4263-878e-dac17ed4a3a7"))
    else {
        panic!("a reset goes to the session");
    };
    harness.input(Input::Agent(inbound));
    assert!(harness.transcript().questions.is_empty());
    let settled = answered(&mut harness, 50);
    assert_eq!(settled.len(), 1);
    assert_eq!(settled[0]["result"], json!({"action": "cancel"}));
    assert_eq!(
        answer(&mut harness, 1, id, chosen("staging")),
        Some(Rejection::UnknownQuestion)
    );
    assert!(answered(&mut harness, 50).is_empty(), "settled once");
}

#[test]
fn an_answer_that_does_not_fit_the_question_is_refused_and_the_question_stays() {
    let mut harness = ready();
    let _answering = harness.subscribe_with(1, false, None, true);
    let id = ask(&mut harness, 51);
    let missing = Answer::Submit {
        answers: vec![FieldAnswer {
            field: "note".to_owned(),
            value: QuestionValue::Text {
                text: "because".to_owned(),
            },
        }],
    };
    assert_eq!(
        answer(&mut harness, 1, id, missing),
        Some(Rejection::InvalidAnswer)
    );
    assert_eq!(
        answer(&mut harness, 1, id, chosen("elsewhere")),
        Some(Rejection::InvalidAnswer)
    );
    let wrong_kind = Answer::Submit {
        answers: vec![FieldAnswer {
            field: "host".to_owned(),
            value: QuestionValue::Text {
                text: "staging".to_owned(),
            },
        }],
    };
    assert_eq!(
        answer(&mut harness, 1, id, wrong_kind),
        Some(Rejection::InvalidAnswer)
    );
    assert_eq!(harness.transcript().questions.len(), 1);
    assert!(
        answered(&mut harness, 51).is_empty(),
        "nothing reached the agent"
    );
    assert_eq!(answer(&mut harness, 1, id, chosen("staging")), None);
}

#[test]
fn a_question_this_chat_cannot_show_is_refused_rather_than_guessed_at() {
    let mut harness = ready();
    let _answering = harness.subscribe_with(1, false, None, true);
    let mut numbered = form();
    numbered["requestedSchema"]["properties"]["count"] =
        json!({"type": "integer", "title": "How many?"});
    harness.input(Input::Agent(Inbound::Request {
        id: wire::RequestId::Number(52),
        method: "elicitation/create".to_owned(),
        params: numbered,
    }));
    assert!(harness.transcript().questions.is_empty());
    let refused = answered(&mut harness, 52);
    assert_eq!(refused.len(), 1);
    assert_eq!(refused[0]["error"]["code"], -32601);
    let (level, text) = harness.notices().last().unwrap().clone();
    assert_eq!(level, NoticeLevel::Warning);
    assert!(text.contains("cannot show (count)"), "{text}");
}

#[test]
fn a_request_outside_this_session_or_its_form_is_refused() {
    let mut harness = ready();
    let _answering = harness.subscribe_with(1, false, None, true);
    let mut elsewhere = form();
    elsewhere["sessionId"] = json!("another");
    harness.input(Input::Agent(Inbound::Request {
        id: wire::RequestId::Number(53),
        method: "elicitation/create".to_owned(),
        params: elsewhere,
    }));
    let mut url = json!({"mode": "url", "sessionId": "s1",
        "elicitationId": "e1", "url": "https://example.test", "message": "Sign in"});
    harness.input(Input::Agent(Inbound::Request {
        id: wire::RequestId::Number(54),
        method: "elicitation/create".to_owned(),
        params: url.take(),
    }));
    harness.input(Input::Agent(Inbound::Request {
        id: wire::RequestId::Number(55),
        method: "elicitation/create".to_owned(),
        params: json!({"mode": "form"}),
    }));
    let responses = harness.sent();
    for request in [53, 54, 55] {
        let response: Vec<&Value> = responses
            .iter()
            .filter(|message| message["id"] == request)
            .collect();
        assert_eq!(response.len(), 1, "request {request} is answered once");
        assert_eq!(response[0]["error"]["code"], -32602, "{response:?}");
    }
    assert!(harness.transcript().questions.is_empty());
}

#[test]
fn a_harness_marks_the_field_it_shows_over_several_lines() {
    let mut harness = ready();
    let _answering = harness.subscribe_with(1, false, None, true);
    harness.input(Input::Agent(Inbound::Request {
        id: wire::RequestId::Number(56),
        method: "elicitation/create".to_owned(),
        params: json!({
            "mode": "form",
            "sessionId": "s1",
            "message": "Edit the note",
            "requestedSchema": {
                "type": "object",
                "properties": {
                    "note": {"type": "string", "title": "Note"},
                    "draft": {
                        "type": "string",
                        "title": "Draft",
                        "maxLength": 64,
                        "_meta": {crate::harness::out::EDITOR: true},
                    },
                },
                "required": ["draft"],
            },
        }),
    }));
    let question = harness.transcript().questions[0].clone();
    let draft = question.field("draft").unwrap();
    assert_eq!(
        draft.kind,
        QuestionKind::Editor {
            max_length: Some(64)
        }
    );
    assert!(draft.required);
    assert_eq!(
        question.field("note").unwrap().kind,
        QuestionKind::Text { max_length: None },
        "a string field with no marker asks one line"
    );
    assert_eq!(
        answer(
            &mut harness,
            1,
            question.id,
            Answer::Submit {
                answers: vec![FieldAnswer {
                    field: "draft".to_owned(),
                    value: QuestionValue::Text {
                        text: "one\ntwo".to_owned(),
                    },
                }],
            },
        ),
        None
    );
    assert_eq!(
        answered(&mut harness, 56)[0]["result"],
        json!({"action": "accept", "content": {"draft": "one\ntwo"}})
    );
}
