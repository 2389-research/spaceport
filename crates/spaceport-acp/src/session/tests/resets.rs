//! An agent that drops its conversation in place, as Claude Code does on
//! `/clear`: the chat says so, its meter empties, and the session it
//! continues in is the one kept and resumed.

use super::*;

const CLEARED: &str = "b9d639a6-cea2-4263-878e-dac17ed4a3a7";

fn reset(harness: &mut Harness, session: &str, new: Option<&str>) {
    let crate::harness::Out::Session(inbound) = crate::harness::reset::reset(session, new) else {
        panic!("a reset goes to the session");
    };
    harness.input(Input::Agent(inbound));
}

/// A ready session that took one turn, so its context meter has a size.
fn talked() -> Harness {
    let mut harness = ready();
    let id = prompt(&mut harness, 0, "hello");
    harness.update(json!({"sessionUpdate": "usage_update", "used": 50000, "size": 200000}));
    harness.respond(id, json!({"stopReason": "end_turn"}));
    harness
}

#[test]
fn a_clear_marks_the_chat_and_moves_it_to_the_new_session() {
    let mut harness = talked();
    let id = prompt(&mut harness, 0, "/clear");
    reset(&mut harness, "s1", Some(CLEARED));
    harness.respond(id, json!({"stopReason": "end_turn"}));
    let (level, text) = harness.notices().last().unwrap().clone();
    assert_eq!(level, NoticeLevel::Info);
    assert!(text.starts_with("Context cleared"), "{text}");
    let usage = harness.transcript().usage.clone().unwrap();
    assert_eq!((usage.used, usage.size), (0, 200_000));
    assert_eq!(harness.transcript().session.as_ref().unwrap().id, CLEARED);
    // The agent's words now come under the new session.
    harness.input(Input::Agent(Inbound::Notification {
        method: "session/update".to_owned(),
        params: json!({"sessionId": CLEARED, "update": {"sessionUpdate": "agent_message_chunk",
            "content": {"type": "text", "text": "fresh"}}}),
    }));
    assert!(
        harness
            .transcript()
            .entries
            .iter()
            .any(|entry| matches!(&entry.kind, EntryKind::Agent { text, .. } if text == "fresh"))
    );
    // A resume continues the session it cleared into, not the discarded one.
    harness.input(Input::AgentExited {
        code: Some(0),
        stderr: Vec::new(),
    });
    harness.command(
        0,
        Command::Prompt {
            text: "again".to_owned(),
            attachments: Vec::new(),
        },
    );
    assert_eq!(harness.again(), Some(Some(CLEARED.to_owned())));
}

#[test]
fn a_reset_in_the_same_session_keeps_its_id() {
    let mut harness = talked();
    reset(&mut harness, "s1", None);
    let (_, text) = harness.notices().last().unwrap().clone();
    assert!(text.starts_with("Context cleared"), "{text}");
    assert_eq!(harness.transcript().session.as_ref().unwrap().id, "s1");
    assert_eq!(harness.transcript().usage.as_ref().unwrap().used, 0);
}

#[test]
fn a_reset_of_another_session_is_ignored() {
    let mut harness = talked();
    let notices = harness.notices().len();
    let usage = harness.transcript().usage.clone();
    reset(&mut harness, "elsewhere", Some(CLEARED));
    assert_eq!(harness.notices().len(), notices);
    assert_eq!(harness.transcript().session.as_ref().unwrap().id, "s1");
    assert_eq!(harness.transcript().usage, usage);
}

#[test]
fn a_reset_that_does_not_decode_is_ignored() {
    let mut harness = talked();
    let notices = harness.notices().len();
    harness.input(Input::Agent(Inbound::Notification {
        method: crate::harness::reset::METHOD.to_owned(),
        params: json!({"sessionId": "s1", "newSessionId": 4}),
    }));
    assert_eq!(harness.notices().len(), notices);
    assert_eq!(harness.transcript().session.as_ref().unwrap().id, "s1");
}
