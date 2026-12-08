//! An agent that exited starts again with the next prompt, continuing its
//! own session.
use super::*;

fn exit(harness: &mut Harness, code: i32) {
    harness.input(Input::AgentExited {
        code: Some(code),
        stderr: Vec::new(),
    });
}

fn send(harness: &mut Harness, text: &str) {
    harness.command(
        1,
        Command::Prompt {
            text: text.to_owned(),
            attachments: Vec::new(),
        },
    );
}

/// What the last command was answered with: `None` when it was accepted.
fn last_ack(harness: &Harness) -> Option<Rejection> {
    harness
        .session
        .handled
        .back()
        .expect("a command was handled")
        .1
}

#[test]
fn a_prompt_starts_an_exited_agent_again_in_its_own_session() {
    let mut harness = ready();
    let turn = prompt(&mut harness, 1, "hello");
    harness.agent_says("Hi there");
    harness.respond(turn, json!({"stopReason": "end_turn"}));
    exit(&mut harness, 143);
    let Status::Exited { restarts, .. } = &harness.transcript().status else {
        panic!("the agent exited");
    };
    assert!(restarts);
    assert!(harness.transcript().status.accepts_prompts());

    send(&mut harness, "keep going");
    assert_eq!(last_ack(&harness), None);
    // The conversation stays, and the prompt waits for the agent.
    assert_eq!(harness.transcript().status, Status::Starting);
    assert!(
        harness
            .transcript()
            .entries
            .iter()
            .any(|entry| matches!(&entry.kind, EntryKind::User { text, .. } if text == "hello"))
    );
    assert_eq!(harness.transcript().queued.len(), 1);
    assert!(
        harness
            .notices()
            .iter()
            .any(|(_, text)| text == "Starting Claude again.")
    );

    // It continues the session it had open.
    assert_eq!(harness.again(), Some(Some("s1".to_owned())));
    let initialize = harness.last_request("initialize");
    harness.respond(
        initialize["id"].as_i64().unwrap(),
        json!({"protocolVersion": 1, "agentCapabilities": {"loadSession": true}}),
    );
    let load = harness.last_request("session/load");
    assert_eq!(load["params"]["sessionId"], "s1");
    harness.respond(load["id"].as_i64().unwrap(), json!({}));

    // The prompt arrives once, and on its own, without the conversation
    // the session already holds.
    let prompts: Vec<Value> = harness
        .sent()
        .into_iter()
        .filter(|message| message["method"] == "session/prompt")
        .collect();
    assert_eq!(prompts.len(), 1);
    let blocks = prompts[0]["params"]["prompt"].as_array().unwrap();
    assert_eq!(blocks.len(), 1);
    assert_eq!(blocks[0]["text"], "keep going");
    let asked = harness
        .transcript()
        .entries
        .iter()
        .filter(|entry| matches!(&entry.kind, EntryKind::User { text, .. } if text == "keep going"))
        .count();
    assert_eq!(asked, 1);
    assert!(harness.transcript().queued.is_empty());
    assert_eq!(harness.transcript().status, Status::Working);
}

#[test]
fn an_agent_the_chat_cannot_start_again_stays_closed() {
    // A headless chat ends with its agent.
    let mut harness = harness_with(Config {
        exit_with_agent: true,
        ..config()
    });
    harness.session.start();
    exit(&mut harness, 1);
    let Status::Exited { restarts, .. } = &harness.transcript().status else {
        panic!("the agent exited");
    };
    assert!(!restarts);
    assert!(!harness.transcript().status.accepts_prompts());

    send(&mut harness, "keep going");
    assert_eq!(last_ack(&harness), Some(Rejection::NotReady));
    assert_eq!(harness.again(), None);
    assert!(harness.transcript().queued.is_empty());
}
