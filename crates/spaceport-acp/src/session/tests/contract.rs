// ABOUTME: Characterizes the conversation contract at its failure seams.
// ABOUTME: Proves submitted payloads, acknowledgements and epochs across refusal, loss and reconnect.
use super::*;
use spaceport_chat_core::session::Refusal;
use spaceport_chat_protocol::{MAX_PROMPT_SIZE, Rejection};

/// A prompt whose bytes must survive the wire unchanged: two lines, a tab,
/// and text outside ASCII.
fn text() -> String {
    "line one\n\tline two — ünïcode".to_owned()
}

/// The provider prompts the session sent, in order.
fn provider_prompts(host: &Harness) -> Vec<Value> {
    host.sent()
        .into_iter()
        .filter(|message| message["method"] == "session/prompt")
        .collect()
}

/// What the transcript says the user asked, in order.
fn user_text(host: &Harness) -> Vec<String> {
    host.transcript()
        .entries
        .iter()
        .filter_map(|entry| match &entry.kind {
            EntryKind::User { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

/// The acknowledgements a client took, in the order they arrived.
fn acks(delivered: &[ServerMessage]) -> Vec<(CommandId, Option<Rejection>)> {
    delivered
        .iter()
        .filter_map(|message| match message {
            ServerMessage::Ack { id, rejected } => Some((*id, *rejected)),
            _ => None,
        })
        .collect()
}

/// A prompt the program refuses is still the whole prompt that crossed the
/// wire, and the refusal the client shows is the program's own.
#[test]
fn a_refused_prompt_crosses_whole_and_keeps_its_identity() {
    let mut host = ready();
    let mut client = host.connect(1, UNDELIVERED);
    let submitted = Command::Prompt {
        text: "x".repeat(MAX_PROMPT_SIZE + 1),
        attachments: Vec::new(),
    };
    let message = client.send(submitted.clone());
    let ClientMessage::Command { command, id } = message.clone() else {
        panic!("a command");
    };
    assert_eq!(command, submitted, "the client sends what was submitted");

    client.write(&mut host, message);
    let delivered = client.pump();

    assert_eq!(
        host.session.handled.back().copied(),
        Some((id, Some(Rejection::PromptTooLong))),
        "the program answered this command id"
    );
    assert_eq!(acks(&delivered), [(id, Some(Rejection::PromptTooLong))]);
    assert_eq!(
        client.session.rejection(),
        Some(Refusal::Remote(Rejection::PromptTooLong))
    );
    assert!(client.outbox().is_empty(), "a refused command is settled");
    assert!(
        provider_prompts(&host).is_empty(),
        "a refused prompt never reaches the provider"
    );
}

/// An acknowledgement lost with the connection leaves the command uncertain:
/// it may have run, so it is reported and never replayed.
#[test]
fn a_lost_acknowledgement_is_uncertain_and_never_replayed() {
    let mut host = ready();
    let mut client = host.connect(1, UNDELIVERED);
    let asked = text();
    let message = client.send(Command::Prompt {
        text: asked.clone(),
        attachments: Vec::new(),
    });
    client.write(&mut host, message);
    // The frame reached the program and the turn started; its answer was on
    // the connection that ended.
    client.lost(&mut host);

    assert_eq!(
        client.session.rejection(),
        Some(Refusal::DeliveryUnconfirmed)
    );
    client.reconnect(&mut host, UNDELIVERED);
    assert!(
        client.outbox().is_empty(),
        "a command that may have run is never resent"
    );
    assert_eq!(
        client.session.rejection(),
        Some(Refusal::DeliveryUnconfirmed),
        "a reconnect keeps saying it is uncertain"
    );
    assert_eq!(provider_prompts(&host).len(), 1, "the provider saw it once");
    assert_eq!(user_text(&host), [asked]);
}

/// A provider whose output stops being readable ends the turn and withdraws
/// the question it asked; the next prompt is refused rather than queued.
#[test]
fn a_provider_read_failure_ends_the_turn_and_withdraws_its_question() {
    let mut host = ready();
    let mut client = host.connect(1, UNDELIVERED);
    prompt(&mut host, 1, "run the tests");
    ask_permission(&mut host, 77);
    assert_eq!(host.reports.borrow().last(), Some(&Activity::Blocked));

    host.agent_read_failed("the agent's output could not be read");
    client.pump();

    let Status::Failed { message } = &host.transcript().status else {
        panic!("expected a failure");
    };
    assert!(!message.is_empty(), "the failure says why");
    assert_eq!(
        host.notices().last().map(|notice| notice.0),
        Some(NoticeLevel::Error)
    );
    assert!(host.transcript().permissions.is_empty());
    assert_eq!(host.transcript().turn, None);
    assert_eq!(host.reports.borrow().last(), Some(&Activity::Idle));

    let message = client.send(Command::Prompt {
        text: text(),
        attachments: Vec::new(),
    });
    let ClientMessage::Command { id, .. } = message.clone() else {
        panic!("a command");
    };
    client.write(&mut host, message);
    assert_eq!(acks(&client.pump()), [(id, Some(Rejection::NotReady))]);
}

/// A provider whose input is gone fails the session instead of waiting, and
/// the command that needed it is answered rather than dropped.
#[test]
fn a_provider_write_failure_fails_the_session_and_answers_the_command() {
    let mut host = ready();
    let mut client = host.connect(1, UNDELIVERED);
    prompt(&mut host, 1, "run the tests");
    host.stop_reading();

    let cancelled = client.send(Command::Cancel);
    let ClientMessage::Command { id, .. } = cancelled.clone() else {
        panic!("a command");
    };
    client.write(&mut host, cancelled);

    assert_eq!(
        acks(&client.pump()).last(),
        Some(&(id, Some(Rejection::AgentUnavailable))),
        "the client is told the provider could not take it"
    );
    let Status::Failed { message } = &host.transcript().status else {
        panic!("expected a failure");
    };
    assert!(message.contains("stopped reading"), "{message}");
    assert_eq!(host.transcript().turn, None);
}

/// A sign-in the provider demands is explained instead of shown as a raw
/// error, and prompts stay refused until it is done.
#[test]
fn an_authentication_failure_explains_the_sign_in_and_refuses_prompts() {
    let mut host = harness_with(config());
    host.session.start();
    let mut client = host.connect(1, UNDELIVERED);
    let initialize = host.last_request("initialize")["id"].as_i64().unwrap();
    host.respond(
        initialize,
        json!({"protocolVersion": 1, "agentCapabilities": {}}),
    );
    let opened = host.last_request("session/new")["id"].as_i64().unwrap();
    host.fail(opened, wire::Error::auth_required());
    client.pump();

    let Status::Failed { message } = &host.transcript().status else {
        panic!("expected a failure");
    };
    assert_eq!(
        message,
        "Claude needs you to sign in: run `claude` and use /login"
    );

    let asked = text();
    let message = client.send(Command::Prompt {
        text: asked.clone(),
        attachments: Vec::new(),
    });
    let ClientMessage::Command { command, id } = message.clone() else {
        panic!("a command");
    };
    assert_eq!(
        command,
        Command::Prompt {
            text: asked,
            attachments: Vec::new(),
        }
    );
    client.write(&mut host, message);
    assert_eq!(acks(&client.pump()), [(id, Some(Rejection::NotReady))]);
    assert!(provider_prompts(&host).is_empty());
}

/// A prompt composed for one conversation is refused by another, even though
/// its frames never reached a writer: the epoch, not the text, decides.
#[test]
fn a_prompt_composed_for_an_older_conversation_is_refused() {
    let mut first = ready();
    let mut client = first.connect(1, UNDELIVERED);
    let epoch = first.session.epoch;
    // Composed while the connection is down, so no frame reaches a writer.
    client.lost(&mut first);
    let queued = client
        .session
        .submit(Command::Prompt {
            text: text(),
            attachments: Vec::new(),
        })
        .unwrap();
    assert!(first.session.handled.is_empty());
    // The program started a new conversation: its cursors belong to a new
    // epoch, so nothing written for the old one is applied to it.
    let mut second = ready();
    assert_ne!(
        second.session.epoch, epoch,
        "a new conversation carries a new epoch"
    );
    client.reconnect(&mut second, UNDELIVERED);

    assert_eq!(client.session.rejection(), Some(Refusal::SessionChanged));
    assert!(
        client.outbox().is_empty(),
        "a command of another epoch is never sent"
    );
    assert!(provider_prompts(&second).is_empty());
    assert!(user_text(&second).is_empty());
    // Refused, the command keeps the identity the client would resend.
    assert!(matches!(queued, ClientMessage::Command { .. }));
}

/// A prompt that never reached a writer goes out whole on the same epoch's
/// next connection, and the provider sees it once.
#[test]
fn a_prompt_kept_across_a_disconnect_goes_out_whole_once() {
    let mut host = ready();
    let mut client = host.connect(1, UNDELIVERED);
    client.lost(&mut host);
    let asked = text();
    let queued = client
        .session
        .submit(Command::Prompt {
            text: asked.clone(),
            attachments: Vec::new(),
        })
        .unwrap();
    assert!(
        provider_prompts(&host).is_empty(),
        "nothing was written away"
    );

    client.reconnect(&mut host, UNDELIVERED);
    let resent = client.outbox();
    assert_eq!(
        resent,
        vec![queued],
        "the command whose frames never reached a writer is resent"
    );
    for message in resent {
        client.write(&mut host, message);
    }
    client.pump();

    let prompts = provider_prompts(&host);
    assert_eq!(prompts.len(), 1, "the provider saw the prompt once");
    assert_eq!(prompts[0]["params"]["sessionId"], "s1");
    assert_eq!(
        prompts[0]["params"]["prompt"],
        json!([{ "type": "text", "text": asked }])
    );
    assert_eq!(user_text(&host), [asked]);
    assert_eq!(client.session.rejection(), None);
}

/// Two clients share one conversation, and the one that falls behind its
/// cursor is dropped and catches up without losing a card.
#[test]
fn a_client_too_far_behind_is_dropped_and_catches_up() {
    let mut host = ready();
    prompt(&mut host, 0, "count the files");
    let mut watching = host.connect(1, UNDELIVERED);
    let mut behind = host.connect(2, 4);
    assert_eq!(host.transcript().clients, 2);

    // More changes than the client behind has room to hold, so the session
    // gives its connection up rather than buffer for it.
    for step in 0..40 {
        host.agent_says(&format!(" step {step}"));
    }
    watching.pump();
    assert_eq!(host.transcript().clients, 1, "the session dropped it");
    assert_eq!(watching.session.transcript(), host.transcript());

    behind.lost(&mut host);
    behind.reconnect(&mut host, UNDELIVERED);
    assert_eq!(
        behind.session.transcript(),
        host.transcript(),
        "the changes it missed come back in order"
    );
    let words: String = behind
        .session
        .transcript()
        .entries
        .iter()
        .filter_map(|entry| match &entry.kind {
            EntryKind::Agent { text } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(words.matches(" step 39").count(), 1);
}
