//! What the session says when its way to the agent fails: a command it never
//! delivered is rejected, a turn nobody can answer is failed, and nothing is
//! sent again on a connection that may hold half a message.

use super::*;

/// Breaks the way to the agent, as a writer whose input closed does: every line
/// after this fails to reach it.
fn break_agent(harness: &mut Harness) {
    let (outbox, ended) = bounded(1);
    drop(ended);
    harness.session.outbox = Outbox(outbox);
}

/// The failure a writer reports when the agent's input stops taking lines
/// partway through one.
fn partial_write() -> crate::Error {
    crate::Error::AgentWrite {
        partial: true,
        source: std::io::Error::from(std::io::ErrorKind::BrokenPipe),
    }
}

fn acks(receiver: &Receiver<ServerMessage>) -> Vec<(CommandId, Option<Rejection>)> {
    drain(receiver)
        .into_iter()
        .filter_map(|message| match message {
            ServerMessage::Ack { id, rejected } => Some((id, rejected)),
            _ => None,
        })
        .collect()
}

#[test]
fn a_prompt_that_cannot_reach_the_agent_is_rejected() {
    let mut harness = ready();
    let client = harness.subscribe(1, false, None);
    break_agent(&mut harness);

    let id = harness.command(
        1,
        Command::Prompt {
            text: "hello".to_owned(),
            attachments: Vec::new(),
        },
    );

    assert_eq!(acks(&client), [(id, Some(Rejection::AgentUnavailable))]);
    assert!(matches!(harness.transcript().status, Status::Failed { .. }));
    assert!(
        harness
            .transcript()
            .entries
            .iter()
            .all(|entry| !matches!(entry.kind, EntryKind::User { .. })),
        "a prompt the agent never got is not shown as sent"
    );
}

#[test]
fn a_write_the_agent_never_took_fails_the_running_turn() {
    let mut harness = ready();
    let client = harness.subscribe(1, false, None);
    harness.command(
        1,
        Command::Prompt {
            text: "first".to_owned(),
            attachments: Vec::new(),
        },
    );
    let turn = harness.last_request("session/prompt")["id"]
        .as_i64()
        .unwrap();
    assert_eq!(harness.transcript().status, Status::Working);
    assert!(harness.transcript().turn.is_some());
    drain(&client);

    // The agent's input stops taking lines partway through one, which the
    // session hears rather than waiting for a reply that cannot come.
    harness.input(Input::Agent(Inbound::Closed(Some(partial_write()))));

    assert!(matches!(harness.transcript().status, Status::Failed { .. }));
    assert!(harness.transcript().turn.is_none());
    assert!(
        harness
            .notices()
            .iter()
            .any(|(level, text)| *level == NoticeLevel::Error
                && text.contains("what it read is unknown")),
        "{:?}",
        harness.notices()
    );
    // The turn's request is forgotten, so a late reply cannot start it again.
    harness.respond(turn, json!({"stopReason": "end_turn"}));
    assert!(matches!(harness.transcript().status, Status::Failed { .. }));
    assert!(harness.transcript().turn.is_none());
    // And nothing goes out on a way to the agent that cannot take it.
    let again = harness.command(
        1,
        Command::Prompt {
            text: "again".to_owned(),
            attachments: Vec::new(),
        },
    );
    assert_eq!(acks(&client), [(again, Some(Rejection::NotReady))]);
    assert!(harness.transcript().queued.is_empty());
}

#[test]
fn a_queued_prompt_a_broken_way_to_the_agent_never_sent_is_named() {
    let mut harness = ready();
    let first = prompt(&mut harness, 1, "first");
    harness.command(
        1,
        Command::Prompt {
            text: "second".to_owned(),
            attachments: Vec::new(),
        },
    );
    assert_eq!(harness.transcript().queued.len(), 1);
    break_agent(&mut harness);

    // The turn ends, so the queued prompt is dispatched -- onto a way to the
    // agent that fails, which must name the prompt rather than lose it.
    harness.respond(first, json!({"stopReason": "end_turn"}));

    assert!(matches!(harness.transcript().status, Status::Failed { .. }));
    assert!(harness.transcript().queued.is_empty());
    assert!(
        harness
            .notices()
            .iter()
            .any(|(level, text)| *level == NoticeLevel::Warning
                && text.contains("second")
                && text.contains("not sent")),
        "{:?}",
        harness.notices()
    );
}

#[test]
fn an_answer_the_agent_never_got_is_rejected() {
    let mut harness = ready();
    let client = harness.subscribe(1, false, None);
    prompt(&mut harness, 1, "run the tests");
    let permission = ask_permission(&mut harness, 900);
    drain(&client);
    break_agent(&mut harness);

    let id = harness.command(
        1,
        Command::Answer {
            option: "allow".to_owned(),
            permission,
        },
    );

    assert_eq!(acks(&client), [(id, Some(Rejection::AgentUnavailable))]);
    assert!(
        harness.transcript().permissions.is_empty(),
        "the question is closed rather than left waiting for an answer nobody got"
    );
}
