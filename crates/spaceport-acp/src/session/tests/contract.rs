// ABOUTME: Characterizes the conversation contract at its failure seams.
// ABOUTME: Proves submitted payloads, acknowledgements and epochs across refusal, loss and reconnect.
mod trace;

use super::*;
use spaceport_chat_core::session::Refusal;
use spaceport_chat_protocol::{MAX_PROMPT_SIZE, Rejection};
use trace::{
    EXPORT_LINE, Signal, TRACE_BYTES, TRACE_EVENTS, Trace, Wire, framed, line, record_client,
    record_delivered, record_dispatched, record_provider, request_id, script,
};

/// A prompt with no attachments, as the composer sends one.
fn prompt_command(text: &str) -> Command {
    Command::Prompt {
        text: text.to_owned(),
        attachments: Vec::new(),
    }
}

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

// The traced journeys below run the same seams again through `trace`, which
// records provider bytes, re-encoded client messages, session dispatches
// and the faults the fixture injected. They add no new behavior: each asserts
// what the journey above it pins, with the bytes and the count beside it.

/// The harness delivers typed messages; the trace records their protocol encoding.
#[test]
fn a_refused_prompt_records_the_encoded_frame_and_one_dispatch() {
    let mut host = ready();
    let mut client = host.connect(1, UNDELIVERED);
    let mut trace = Trace::default();
    let message = client.send(Command::Prompt {
        text: "x".repeat(MAX_PROMPT_SIZE + 1),
        attachments: Vec::new(),
    });
    record_client(&mut trace, &message);
    let written = framed(&message);
    let ClientMessage::Command { id, .. } = &message else {
        panic!("a command");
    };
    let id = *id;
    client.write(&mut host, message);
    record_dispatched(&mut trace, &host);
    record_provider(&mut trace, &host);
    record_delivered(&mut trace, &client.pump());

    let ack = ServerMessage::Ack {
        id,
        rejected: Some(Rejection::PromptTooLong),
    };
    assert_eq!(
        trace.frames(Wire::Delivery),
        [framed(&ack)],
        "the delivered acknowledgement encodes as expected"
    );
    assert_eq!(
        trace.lengths(Wire::Command),
        [written.len()],
        "the trace retains the encoded length even when it drops the tail"
    );
    assert_eq!(
        trace.frames(Wire::Command),
        [written[..TRACE_BYTES].to_vec()],
        "a frame past the bound keeps its head"
    );
    assert!(
        trace.frames(Wire::Request).is_empty(),
        "a refused prompt never reaches the provider"
    );
    assert_eq!(trace.dispatches(), [(id, Some(Rejection::PromptTooLong))]);
    assert_eq!(
        trace.dispatches().len(),
        host.session.handled.len(),
        "one dispatch, counted once"
    );
}

/// An acknowledgement lost with the connection leaves one dispatch in the
/// trace, and the reconnect that follows dispatches nothing.
#[test]
fn a_lost_acknowledgement_is_traced_once_and_not_dispatched_again() {
    let mut host = ready();
    let mut client = host.connect(1, UNDELIVERED);
    let mut trace = Trace::default();
    let asked = text();
    let message = client.send(prompt_command(&asked));
    record_client(&mut trace, &message);
    let written = framed(&message);
    let ClientMessage::Command { id, .. } = &message else {
        panic!("a command");
    };
    let id = *id;
    client.write(&mut host, message);
    record_dispatched(&mut trace, &host);
    record_provider(&mut trace, &host);
    // The turn started; its acknowledgement was on the connection that ended.
    client.lost(&mut host);
    trace.signal(Signal::LostAcknowledgement);
    client.reconnect(&mut host, UNDELIVERED);
    record_provider(&mut trace, &host);

    assert_eq!(
        trace.frames(Wire::Command),
        [written],
        "the encoded prompt is complete"
    );
    assert_eq!(trace.dispatches(), [(id, None)]);
    assert_eq!(trace.dispatches().len(), host.session.handled.len());
    let requests = trace.frames(Wire::Request);
    assert_eq!(requests.len(), 1, "the provider ran it once");
    let prompt: Value = serde_json::from_slice(&requests[0]).expect("a prompt line");
    assert_eq!(
        requests[0],
        line(&json!({
            "jsonrpc": "2.0",
            "id": prompt["id"],
            "method": "session/prompt",
            "params": {"sessionId": "s1", "prompt": [{"type": "text", "text": asked}]},
        })),
        "the bytes the provider read are the fixture's, request id and all"
    );
    assert_eq!(trace.signals(), [Signal::LostAcknowledgement]);
    assert!(
        client.outbox().is_empty(),
        "a command that may have run is never resent"
    );
}

/// A provider line that stopped partway through is one dispatch the trace
/// never shows twice, and the session says the write's fate is unknown.
#[test]
fn a_partial_write_is_traced_as_one_dispatch_and_no_replay() {
    let mut host = ready();
    let mut client = host.connect(1, UNDELIVERED);
    let mut trace = Trace::default();
    let message = client.send(prompt_command("go"));
    record_client(&mut trace, &message);
    let ClientMessage::Command { id, .. } = &message else {
        panic!("a command");
    };
    let id = *id;
    client.write(&mut host, message);
    record_dispatched(&mut trace, &host);
    record_provider(&mut trace, &host);
    record_delivered(&mut trace, &client.pump());

    trace.signal(Signal::PartialWrite);
    host.input(Input::Agent(Inbound::Closed(Some(
        crate::Error::AgentWrite {
            partial: true,
            source: std::io::ErrorKind::BrokenPipe.into(),
        },
    ))));
    record_delivered(&mut trace, &client.pump());

    client.lost(&mut host);
    trace.signal(Signal::Disconnect);
    client.reconnect(&mut host, UNDELIVERED);
    record_provider(&mut trace, &host);

    assert_eq!(trace.dispatches(), [(id, None)], "dispatched once");
    assert_eq!(trace.dispatches().len(), host.session.handled.len());
    assert_eq!(
        trace.lengths(Wire::Request).len(),
        1,
        "the provider saw one line, whole or not"
    );
    assert_eq!(trace.signals(), [Signal::PartialWrite, Signal::Disconnect]);
    assert!(
        client.outbox().is_empty(),
        "a half-written command is never resent"
    );
    let Status::Failed { message } = &host.transcript().status else {
        panic!("expected a failure");
    };
    assert!(message.contains("what it read is unknown"), "{message}");
}

/// A provider that refuses the sign-in is scripted byte for byte, and the
/// prompt that follows is one refused dispatch that reaches no provider.
#[test]
fn authentication_failure_records_provider_bytes_and_rejects_the_prompt() {
    let mut host = harness_with(config());
    let mut trace = Trace::default();
    host.session.start();
    record_provider(&mut trace, &host);
    let initialize = request_id(&trace, "initialize");
    script(
        &mut trace,
        &mut host,
        &json!({
            "jsonrpc": "2.0",
            "id": initialize,
            "result": {"protocolVersion": 1, "agentCapabilities": {}},
        }),
    );
    record_provider(&mut trace, &host);
    let opened = request_id(&trace, "session/new");
    let refusal = json!({"jsonrpc": "2.0", "id": opened, "error": wire::Error::auth_required()});
    trace.signal(Signal::AuthRefused);
    script(&mut trace, &mut host, &refusal);

    let mut client = host.connect(1, UNDELIVERED);
    let message = client.send(prompt_command(&text()));
    record_client(&mut trace, &message);
    let ClientMessage::Command { id, .. } = &message else {
        panic!("a command");
    };
    let id = *id;
    client.write(&mut host, message);
    record_dispatched(&mut trace, &host);
    record_provider(&mut trace, &host);
    record_delivered(&mut trace, &client.pump());

    let answers = trace.frames(Wire::Answer);
    assert_eq!(answers.len(), 2, "the handshake and its refusal");
    assert_eq!(
        answers[1],
        line(&refusal),
        "the refusal is the fixture's bytes"
    );
    let requests = trace.frames(Wire::Request);
    assert_eq!(requests.len(), 2, "a refused prompt adds no provider line");
    let asked: Value = serde_json::from_slice(&requests[1]).expect("a session/new line");
    assert_eq!(asked["id"], opened);
    assert_eq!(asked["params"]["cwd"], "/work");
    let Status::Failed { message } = &host.transcript().status else {
        panic!("expected a failure");
    };
    assert_eq!(
        message,
        "Claude needs you to sign in: run `claude` and use /login"
    );
    assert_eq!(trace.dispatches(), [(id, Some(Rejection::NotReady))]);
    assert_eq!(trace.dispatches().len(), host.session.handled.len());
    assert_eq!(trace.signals(), [Signal::AuthRefused]);
}

/// A command composed for a conversation that has since been replaced is
/// refused, and the next conversation's trace holds no dispatch and no
/// provider frame.
#[test]
fn a_stale_epoch_is_traced_with_nothing_on_the_next_conversation() {
    let mut first = ready();
    let mut client = first.connect(1, UNDELIVERED);
    let mut trace = Trace::default();
    client.lost(&mut first);
    trace.signal(Signal::Disconnect);
    let queued = client
        .session
        .submit(prompt_command(&text()))
        .expect("a command while away is held");
    assert!(matches!(queued, ClientMessage::Command { .. }));
    let epoch = first.session.epoch;

    let mut second = ready();
    assert_ne!(
        second.session.epoch, epoch,
        "a new conversation carries a new epoch"
    );
    client.reconnect(&mut second, UNDELIVERED);
    trace.signal(Signal::StaleEpoch);
    record_dispatched(&mut trace, &second);
    record_provider(&mut trace, &second);

    assert_eq!(client.session.rejection(), Some(Refusal::SessionChanged));
    assert!(
        client.outbox().is_empty(),
        "a command of another epoch is never sent"
    );
    assert!(
        trace.frames(Wire::Command).is_empty(),
        "nothing crossed for it"
    );
    assert!(
        trace.dispatches().is_empty(),
        "the new conversation dispatched nothing"
    );
    assert_eq!(trace.dispatches().len(), second.session.handled.len());
    assert!(
        trace.frames(Wire::Request).is_empty(),
        "and the provider saw nothing"
    );
    assert_eq!(trace.signals(), [Signal::Disconnect, Signal::StaleEpoch]);
}

/// A prompt composed while the connection is down is traced once when the same
/// epoch's next connection takes it, and never a second time.
#[test]
fn a_prompt_kept_across_a_disconnect_is_traced_once() {
    let mut host = ready();
    let mut client = host.connect(1, UNDELIVERED);
    let mut trace = Trace::default();
    client.lost(&mut host);
    trace.signal(Signal::Disconnect);
    let asked = text();
    let queued = client
        .session
        .submit(prompt_command(&asked))
        .expect("a command while away is held");
    let ClientMessage::Command { id, .. } = &queued else {
        panic!("a command");
    };
    let id = *id;
    assert!(
        trace.lengths(Wire::Request).is_empty(),
        "nothing was written away"
    );

    client.reconnect(&mut host, UNDELIVERED);
    for message in client.outbox() {
        assert_eq!(
            message, queued,
            "the command whose frames never reached a writer is resent"
        );
        record_client(&mut trace, &message);
        client.write(&mut host, message);
    }
    record_dispatched(&mut trace, &host);
    record_provider(&mut trace, &host);

    assert_eq!(trace.signals(), [Signal::Disconnect]);
    assert_eq!(
        trace.frames(Wire::Command),
        [framed(&queued)],
        "one frame, written once"
    );
    assert_eq!(
        trace.lengths(Wire::Request).len(),
        1,
        "the provider saw it once"
    );
    assert_eq!(trace.dispatches(), [(id, None)]);
    assert_eq!(trace.dispatches().len(), host.session.handled.len());
    assert_eq!(client.session.rejection(), None);
}

/// Two clients sending at once are two command frames and two
/// acknowledgements; the provider sees the first prompt once and the second
/// waits behind it.
#[test]
fn two_clients_are_traced_with_two_dispatches_and_one_provider_line() {
    let mut host = ready();
    let mut first = host.connect(1, UNDELIVERED);
    let mut second = host.connect(2, UNDELIVERED);
    let mut trace = Trace::default();
    let one = first.send(prompt_command("one"));
    let two = second.send(prompt_command("two"));
    record_client(&mut trace, &one);
    record_client(&mut trace, &two);
    let written = [framed(&one), framed(&two)];
    let ClientMessage::Command { id: first_id, .. } = &one else {
        panic!("a command");
    };
    let ClientMessage::Command { id: second_id, .. } = &two else {
        panic!("a command");
    };
    let (first_id, second_id) = (*first_id, *second_id);
    first.write(&mut host, one);
    second.write(&mut host, two);
    record_dispatched(&mut trace, &host);
    record_provider(&mut trace, &host);
    record_delivered(&mut trace, &first.pump());
    record_delivered(&mut trace, &second.pump());

    assert_eq!(
        trace.frames(Wire::Command),
        written,
        "both clients' re-encoded command frames match"
    );
    let delivered = trace.frames(Wire::Delivery);
    for id in [first_id, second_id] {
        let ack = framed(&ServerMessage::Ack { id, rejected: None });
        assert!(
            delivered.contains(&ack),
            "each client's acknowledgement is kept whole"
        );
    }
    assert_eq!(trace.dispatches(), [(first_id, None), (second_id, None)]);
    assert_eq!(trace.dispatches().len(), host.session.handled.len());
    let requests = trace.frames(Wire::Request);
    assert_eq!(requests.len(), 1, "the second prompt waits behind the turn");
    let sent: Value = serde_json::from_slice(&requests[0]).expect("a prompt line");
    assert_eq!(sent["params"]["prompt"][0]["text"], "one");
}

/// A long stream is traced only as far as its bound, says what fell off, and
/// leaves the client's transcript whole.
#[test]
fn a_long_stream_is_traced_within_bounds_and_reports_what_it_dropped() {
    let mut host = ready();
    prompt(&mut host, 0, "count the files");
    let mut watching = host.connect(1, UNDELIVERED);
    let mut trace = Trace::default();
    let mut delivered = 0;
    for step in 0..TRACE_EVENTS + 8 {
        host.agent_says(&format!(" step {step}"));
        let pumped = watching.pump();
        delivered += pumped.len();
        record_delivered(&mut trace, &pumped);
    }
    let last = TRACE_EVENTS + 7;
    assert!(delivered > TRACE_EVENTS, "the stream outran the trace");
    assert_eq!(trace.frames(Wire::Delivery).len(), TRACE_EVENTS);
    assert_eq!(trace.dropped(), delivered - TRACE_EVENTS);

    let exported = trace.export();
    assert_eq!(
        exported.lines().count(),
        TRACE_EVENTS + 1,
        "a line per kept event, and one for what fell off"
    );
    assert!(exported.lines().all(|line| line.len() <= EXPORT_LINE));
    assert!(
        exported.contains("\"dropped\":"),
        "the export says what it lost"
    );
    assert!(
        exported.contains(&format!(" step {last}")),
        "the tail is the part that is kept"
    );

    let words: String = watching
        .session
        .transcript()
        .entries
        .iter()
        .filter_map(|entry| match &entry.kind {
            EntryKind::Agent { text } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(words.matches(&format!(" step {last}")).count(), 1);
    assert!(
        words.contains(" step 0"),
        "the client kept the whole stream"
    );
}

#[test]
fn eviction_does_not_replay_dispatches_from_the_session_ledger() {
    let mut host = ready();
    let mut client = host.connect(1, UNDELIVERED);
    let mut trace = Trace::default();
    let message = client.send(prompt_command("first"));
    client.write(&mut host, message);
    record_dispatched(&mut trace, &host);
    assert_eq!(trace.dispatches().len(), 1);
    for _ in 0..TRACE_EVENTS {
        trace.frame(Wire::Answer, b"{}\n");
    }
    record_dispatched(&mut trace, &host);
    assert!(trace.dispatches().is_empty());
    assert_eq!(trace.dropped(), 1);
}

#[test]
fn control_characters_at_the_wire_limit_export_as_bounded_json() {
    let mut trace = Trace::default();
    let bytes = line(&json!("\u{1}".repeat((TRACE_BYTES - 3) / 6)));
    assert!(bytes.len() <= TRACE_BYTES);
    trace.frame(Wire::Answer, &bytes);
    let exported = trace.export();
    assert!(exported.len() <= EXPORT_LINE);
    let event: Value = serde_json::from_str(&exported).expect("one JSON event");
    assert_eq!(event["len"], bytes.len());
}

/// Filter known synthetic markers, not arbitrary real-world credentials.
#[test]
fn redact_header_names_and_embedded_fixture_markers() {
    let mut trace = Trace::default();
    trace.frame(Wire::Answer, &line(&json!({
        "Authorization": "fixture-one", "X-Api-Key": "fixture-two",
        "details": ["key: sk-fixture-three", "read /home/fixture-four", "got bearer fixture-five"]
    })));
    let exported = trace.export();
    assert!(!exported.contains("fixture-"));
    assert_eq!(exported.matches("[redacted]").count(), 5);
}

/// A long frame exports a marker instead of a partial payload.
#[test]
fn an_export_is_redacted_and_bounded() {
    let mut trace = Trace::default();
    let answer = json!({"jsonrpc": "2.0", "id": 0, "result": {
        "authorization": "Bearer fixture",
        "home": "/Users/fixture/notes.md",
        "kept": "line one",
        "token": "sk-fixture-not-a-real-key",
    }});
    trace.frame(Wire::Answer, &line(&answer));
    trace.frame(
        Wire::Request,
        &line(&json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "session/prompt",
            "params": {"sessionId": "s1", "prompt": [
                {"type": "text", "text": "x".repeat(2 * TRACE_BYTES)}]},
        })),
    );

    let exported = trace.export();
    for secret in [
        "sk-fixture-not-a-real-key",
        "Bearer fixture",
        "/Users/fixture",
    ] {
        assert!(!exported.contains(secret), "{secret} is redacted");
    }
    assert_eq!(
        exported.matches("[redacted]").count(),
        3,
        "the token, the header and the home"
    );
    assert!(exported.contains("line one"), "a fixture's own words stay");
    assert!(
        exported.contains("[truncated]"),
        "a frame past the bound keeps its length only"
    );
    assert_eq!(exported.lines().count(), 2);
    assert!(exported.lines().all(|line| line.len() <= EXPORT_LINE));
    assert!(exported.len() <= (TRACE_EVENTS + 1) * EXPORT_LINE);
}
