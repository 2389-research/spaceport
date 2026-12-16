//! The adverse-case matrix for one conversation: a scripted provider, channels
//! and the real client half, with no running provider, socket, daemon or sleep.
//! Every cell asserts the same invariants: no lost input, no wrong-target
//! mutation, no blind replay, no duplicate turn or approval, no stuck
//! `Working`, and a state a client can recover from or read as uncertain
//! truthfully.
//!
//! The matrix is the deterministic half of the #572 qualification record; the
//! journeys above it stay by name, including the #266, #371, #452, #459, #466,
//! #468, #469, #471, #519 and #523 regressions.
//!
//! | Cell | Test |
//! | --- | --- |
//! | Missing binary, spawn refusal | `a_missing_provider_binary_is_refused_before_it_starts`, `a_restart_the_provider_will_not_start_is_refused_and_leaves_the_chat_recoverable` |
//! | Missing or refused auth | `a_sign_in_without_a_hint_still_explains_itself_and_refuses_prompts` |
//! | Auth refusal with queued work | `an_auth_refusal_with_queued_work_names_each_prompt_and_sends_none` |
//! | Slow startup | `a_prompt_sent_before_the_session_opens_goes_out_once_when_it_does` |
//! | Provider read failure | `a_read_failure_ends_the_turn_and_withdraws_its_question` |
//! | Provider complete write failure | `a_complete_write_failure_fails_the_session_without_claiming_unknown_input` |
//! | Provider partial write | `a_partial_write_fails_the_turn_and_never_replays_the_prompt` |
//! | Flush failure | `a_flush_failure_reaches_the_session_as_an_unknown_write` |
//! | Provider exit mid-turn | `an_exit_mid_turn_ends_the_turn_and_keeps_the_queued_prompt_once` |
//! | Missing acknowledgement | `a_write_whose_receipt_never_came_is_never_replayed` |
//! | Answer before the write receipt | `an_acknowledgement_before_the_write_receipt_settles_the_command` |
//! | Late response | `a_response_after_the_turn_failed_changes_nothing` |
//! | Oversized and malformed frames | `an_oversized_or_malformed_line_never_reaches_the_session` |
//! | Queue saturation by count | `the_queue_refuses_a_prompt_past_its_count` |
//! | Queue saturation by text | `the_queue_refuses_a_prompt_past_its_text_budget` |
//! | Two clients sending | `two_clients_sending_at_once_run_and_queue_each_prompt_once` |
//! | Two clients answering | `two_clients_racing_to_answer_one_question_send_one_response` |
//! | Slow subscriber drop and replay | `a_slow_client_is_dropped_and_replays_the_running_turn_once` |
//! | Stale epoch | `a_replacement_session_refuses_the_old_epoch_and_mutates_nothing` |
//! | Stale provider session identity | `a_notification_for_the_old_session_lands_nowhere_after_a_reset` |

use super::*;
use spaceport_chat_core::session::Refusal;
use spaceport_chat_protocol::MAX_PROMPT_SIZE;

use crate::session::{MAX_QUEUED, MAX_QUEUED_TEXT};

/// What the last command was answered with: `None` when it was accepted.
pub(super) fn last_ack(host: &Harness) -> Option<Rejection> {
    host.session
        .handled
        .back()
        .copied()
        .expect("a command was handled")
        .1
}

/// The prompts the provider received, in order.
pub(super) fn provider_prompts(host: &Harness) -> Vec<Value> {
    host.sent()
        .into_iter()
        .filter(|message| message["method"] == "session/prompt")
        .collect()
}

/// The text of each prompt the provider received, in order.
pub(super) fn prompt_texts(host: &Harness) -> Vec<String> {
    provider_prompts(host)
        .iter()
        .filter_map(|message| {
            message["params"]["prompt"][0]["text"]
                .as_str()
                .map(str::to_owned)
        })
        .collect()
}

/// What the transcript says the user asked, in order.
pub(super) fn user_text(host: &Harness) -> Vec<String> {
    host.transcript()
        .entries
        .iter()
        .filter_map(|entry| match &entry.kind {
            EntryKind::User { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

/// The agent's words a transcript holds, joined as the chat shows them.
pub(super) fn said(transcript: &Transcript) -> String {
    transcript
        .entries
        .iter()
        .filter_map(|entry| match &entry.kind {
            EntryKind::Agent { text } => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

pub(super) fn queued_text(host: &Harness) -> Vec<&str> {
    host.transcript()
        .queued
        .iter()
        .map(|queued| queued.text.as_str())
        .collect()
}

pub(super) fn acks(delivered: &[ServerMessage]) -> Vec<(CommandId, Option<Rejection>)> {
    delivered
        .iter()
        .filter_map(|message| match message {
            ServerMessage::Ack { id, rejected } => Some((*id, *rejected)),
            _ => None,
        })
        .collect()
}

pub(super) fn prompt_command(text: &str) -> Command {
    Command::Prompt {
        text: text.to_owned(),
        attachments: Vec::new(),
    }
}

/// Tells the session its provider started its conversation over, as a harness
/// reports a `/clear`.
pub(super) fn reset(host: &mut Harness, session: &str, new: Option<&str>) {
    let crate::harness::Out::Session(inbound) = crate::harness::reset::reset(session, new) else {
        panic!("a reset is a session notification");
    };
    host.input(Input::Agent(inbound));
}

/// The provider's input, which takes every line and fails the flush after it,
/// as a broken pipe leaves a fully written line of unknown fate.
struct FlushFails;

impl std::io::Write for FlushFails {
    fn write(&mut self, out: &[u8]) -> std::io::Result<usize> {
        Ok(out.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Err(std::io::ErrorKind::BrokenPipe.into())
    }
}

#[test]
fn a_missing_provider_binary_is_refused_before_it_starts() {
    let program = std::ffi::OsString::from(format!("spaceport-fixture-{}", Uuid::new_v4()));
    let started = crate::process::spawn(&program, &[], &[], &std::env::temp_dir());

    let Err(crate::Error::AgentSpawn { program: named, .. }) = started else {
        panic!("a binary that does not exist is refused");
    };
    assert_eq!(named, program.to_string_lossy());
}

#[test]
fn a_restart_the_provider_will_not_start_is_refused_and_leaves_the_chat_recoverable() {
    let mut host = ready();
    host.input(Input::AgentExited {
        code: Some(1),
        stderr: Vec::new(),
    });
    // The program cannot start the agent again: the binary is gone.
    host.session.relaunch = Box::new(|_| {
        Err(crate::Error::AgentSpawn {
            program: "missing-agent".to_owned(),
            source: std::io::Error::from(std::io::ErrorKind::NotFound),
        })
    });

    host.command(1, prompt_command("go"));

    assert_eq!(
        last_ack(&host),
        Some(Rejection::AgentUnavailable),
        "the client is told the provider could not take the prompt"
    );
    assert!(
        matches!(
            host.transcript().status,
            Status::Exited { restarts: true, .. }
        ),
        "the chat stays where a later prompt can start the provider again"
    );
    assert!(host.transcript().turn.is_none());
    assert!(host.transcript().queued.is_empty());
    assert!(provider_prompts(&host).is_empty());
    assert!(
        user_text(&host).is_empty(),
        "a prompt no provider took is not shown as sent"
    );
    assert_eq!(
        host.reports.borrow().last(),
        Some(&Activity::Idle),
        "nothing is left Working"
    );
    assert!(host.again().is_none(), "nothing was started to reach");
}

#[test]
fn a_sign_in_without_a_hint_still_explains_itself_and_refuses_prompts() {
    let mut host = harness_with(Config {
        login_hint: None,
        ..config()
    });
    host.session.start();
    let initialize = host.last_request("initialize")["id"].as_i64().unwrap();
    host.respond(
        initialize,
        json!({"protocolVersion": 1, "agentCapabilities": {}}),
    );
    let opened = host.last_request("session/new")["id"].as_i64().unwrap();
    host.fail(opened, wire::Error::auth_required());

    let Status::Failed { message } = &host.transcript().status else {
        panic!("a refused sign-in fails the session");
    };
    assert_eq!(message, "Claude needs you to sign in first.");

    host.command(1, prompt_command("hello"));
    assert_eq!(last_ack(&host), Some(Rejection::NotReady));
    assert!(provider_prompts(&host).is_empty());
}

#[test]
fn an_auth_refusal_with_queued_work_names_each_prompt_and_sends_none() {
    let mut host = harness_with(config());
    host.session.start();
    for text in ["first", "second"] {
        host.command(1, prompt_command(text));
        assert_eq!(
            last_ack(&host),
            None,
            "{text} waits while the session opens"
        );
    }
    assert_eq!(queued_text(&host), ["first", "second"]);

    let initialize = host.last_request("initialize")["id"].as_i64().unwrap();
    host.respond(
        initialize,
        json!({"protocolVersion": 1, "agentCapabilities": {}}),
    );
    let opened = host.last_request("session/new")["id"].as_i64().unwrap();
    host.fail(opened, wire::Error::auth_required());

    assert!(host.transcript().queued.is_empty());
    let warnings: Vec<String> = host
        .notices()
        .into_iter()
        .filter(|(level, _)| *level == NoticeLevel::Warning)
        .map(|(_, text)| text)
        .collect();
    for text in ["first", "second"] {
        assert!(
            warnings
                .iter()
                .any(|warning| warning.contains(text) && warning.contains("not sent")),
            "{text} is named: {warnings:?}"
        );
    }
    assert!(provider_prompts(&host).is_empty());
    assert!(
        user_text(&host).is_empty(),
        "a prompt the provider never got is not shown as sent"
    );
}

#[test]
fn a_prompt_sent_before_the_session_opens_goes_out_once_when_it_does() {
    let mut host = harness_with(config());
    host.session.start();
    host.command(1, prompt_command("early"));
    assert_eq!(queued_text(&host), ["early"]);
    assert_eq!(host.transcript().status, Status::Starting);

    let initialize = host.last_request("initialize");
    host.respond(
        initialize["id"].as_i64().unwrap(),
        json!({"protocolVersion": 1, "agentCapabilities": {}}),
    );
    let sent = host.sent();
    assert!(
        sent.iter()
            .all(|message| message["method"] != "session/prompt"),
        "the handshake alone opens no session"
    );
    let opened = sent
        .iter()
        .find(|message| message["method"] == "session/new")
        .expect("the session is asked for");
    host.respond(opened["id"].as_i64().unwrap(), json!({"sessionId": "s1"}));

    assert_eq!(prompt_texts(&host), ["early"]);
    assert!(host.transcript().queued.is_empty());
    assert_eq!(user_text(&host), ["early"]);
    assert_eq!(host.transcript().status, Status::Working);
}

#[test]
fn a_read_failure_ends_the_turn_and_withdraws_its_question() {
    let mut host = ready();
    prompt(&mut host, 1, "run the tests");
    host.command(1, prompt_command("after the failure"));
    ask_permission(&mut host, 77);
    assert_eq!(host.reports.borrow().last(), Some(&Activity::Blocked));

    host.agent_read_failed("the agent's output could not be read");

    let Status::Failed { message } = &host.transcript().status else {
        panic!("an unreadable provider fails the session");
    };
    assert!(!message.is_empty(), "the failure says why");
    assert!(host.transcript().turn.is_none());
    assert!(host.transcript().permissions.is_empty());
    assert!(host.transcript().queued.is_empty());
    let notices = host.notices();
    assert!(
        notices
            .iter()
            .any(|(level, text)| *level == NoticeLevel::Warning
                && text.contains("after the failure")),
        "{notices:?}"
    );
    assert_eq!(
        notices.last().map(|(level, _)| *level),
        Some(NoticeLevel::Error)
    );
    assert_eq!(
        host.reports.borrow().last(),
        Some(&Activity::Idle),
        "no stuck Working"
    );
    assert!(
        provider_prompts(&host).is_empty(),
        "the failed turn is not replayed"
    );
    assert_eq!(user_text(&host), ["run the tests"], "shown once, not again");

    host.command(1, prompt_command("later"));
    assert_eq!(last_ack(&host), Some(Rejection::NotReady));
}

#[test]
fn a_complete_write_failure_fails_the_session_without_claiming_unknown_input() {
    let mut host = ready();
    prompt(&mut host, 1, "go");

    host.input(Input::Agent(Inbound::Closed(Some(
        crate::Error::AgentWrite {
            partial: false,
            source: std::io::ErrorKind::BrokenPipe.into(),
        },
    ))));

    let Status::Failed { message } = &host.transcript().status else {
        panic!("a provider that takes no line fails the session");
    };
    assert_eq!(message, "could not write to the agent");
    assert!(
        !message.contains("unknown"),
        "no part reached it, so nothing is uncertain"
    );
    assert!(host.transcript().turn.is_none());
    assert_eq!(host.reports.borrow().last(), Some(&Activity::Idle));
    assert!(
        provider_prompts(&host).is_empty(),
        "a failed line is never tried again"
    );
    assert_eq!(user_text(&host), ["go"]);

    host.command(1, prompt_command("again"));
    assert_eq!(last_ack(&host), Some(Rejection::NotReady));
}

#[test]
fn a_partial_write_fails_the_turn_and_never_replays_the_prompt() {
    let mut host = ready();
    let mut client = host.connect(1, UNDELIVERED);
    host.command(1, prompt_command("go"));
    client.pump();

    host.input(Input::Agent(Inbound::Closed(Some(
        crate::Error::AgentWrite {
            partial: true,
            source: std::io::ErrorKind::BrokenPipe.into(),
        },
    ))));

    let Status::Failed { message } = &host.transcript().status else {
        panic!("a half-written line fails the session");
    };
    assert!(message.contains("what it read is unknown"), "{message}");
    assert!(host.transcript().turn.is_none());

    client.lost(&mut host);
    client.reconnect(&mut host, UNDELIVERED);
    assert!(
        client.outbox().is_empty(),
        "a command whose frame may be half-written is never resent"
    );
    assert_eq!(prompt_texts(&host), ["go"], "the provider saw it once");
    assert_eq!(user_text(&host), ["go"]);
}

#[test]
fn a_flush_failure_reaches_the_session_as_an_unknown_write() {
    let mut host = ready();
    host.command(1, prompt_command("go"));

    // The line is handed over whole, then the flush fails: what the provider
    // read cannot be known, and the writer reports that rather than retrying.
    let (reported, failures) = bounded(1);
    let (outbox, writer) = rpc::spawn_writer(FlushFails, move |error| {
        let _ = reported.send(error);
    })
    .unwrap();
    outbox.notify("session/cancel", &json!({})).unwrap();
    drop(outbox);
    writer.join().unwrap();
    let error = failures
        .try_recv()
        .expect("the writer reports the flush failure");
    assert!(matches!(
        error,
        crate::Error::AgentWrite { partial: true, .. }
    ));

    host.input(Input::Agent(Inbound::Closed(Some(error))));

    let Status::Failed { message } = &host.transcript().status else {
        panic!("an unknown write fails the session");
    };
    assert!(message.contains("what it read is unknown"), "{message}");
    assert!(host.transcript().turn.is_none());
    assert_eq!(host.reports.borrow().last(), Some(&Activity::Idle));
    assert_eq!(
        prompt_texts(&host),
        ["go"],
        "the line crossed once and is not replayed"
    );
}

#[test]
fn an_exit_mid_turn_ends_the_turn_and_keeps_the_queued_prompt_once() {
    let mut host = ready();
    prompt(&mut host, 1, "first");
    host.command(1, prompt_command("second"));
    ask_permission(&mut host, 77);

    host.input(Input::AgentExited {
        code: Some(143),
        stderr: Vec::new(),
    });

    assert!(matches!(
        host.transcript().status,
        Status::Exited { restarts: true, .. }
    ));
    assert!(host.transcript().turn.is_none());
    assert!(host.transcript().permissions.is_empty());
    assert_eq!(queued_text(&host), ["second"], "the queued prompt is kept");
    assert_eq!(
        user_text(&host),
        ["first"],
        "the interrupted turn is not shown again"
    );
    assert!(host.again().is_none(), "an exit alone starts nothing");

    // The next prompt starts the agent again; the prompt that waited goes out
    // once its session opens, before the new one.
    host.command(1, prompt_command("third"));
    assert_eq!(host.again(), Some(Some("s1".to_owned())));
    let initialize = host.last_request("initialize")["id"].as_i64().unwrap();
    host.respond(
        initialize,
        json!({"protocolVersion": 1, "agentCapabilities": {"loadSession": true}}),
    );
    let load = host.last_request("session/load")["id"].as_i64().unwrap();
    host.respond(load, json!({}));

    let sent = host.sent();
    let prompts: Vec<&Value> = sent
        .iter()
        .filter(|message| message["method"] == "session/prompt")
        .collect();
    assert_eq!(prompts.len(), 1, "one waiting prompt goes out");
    assert_eq!(prompts[0]["params"]["prompt"][0]["text"], "second");
    let turn = prompts[0]["id"].as_i64().unwrap();
    host.respond(turn, json!({"stopReason": "end_turn"}));

    let request = host.last_request("session/prompt");
    assert_eq!(request["params"]["prompt"][0]["text"], "third");
    let turn = request["id"].as_i64().unwrap();
    host.respond(turn, json!({"stopReason": "end_turn"}));

    assert_eq!(user_text(&host), ["first", "second", "third"]);
    assert_eq!(host.transcript().status, Status::Idle);
}

#[test]
fn a_write_whose_receipt_never_came_is_never_replayed() {
    let mut host = ready();
    let mut client = host.connect(1, UNDELIVERED);
    let message = client.send(prompt_command("only once"));
    let ClientMessage::Command { command, id } = message else {
        panic!("only commands follow the greeting");
    };
    // The frame reached the program, but the link's writer could not tell
    // whether it did.
    host.command_with(1, id, command);
    assert!(client.session.delivered(WriteOutcome::Uncertain(id)));
    assert_eq!(
        client.session.rejection(),
        Some(Refusal::DeliveryUnconfirmed)
    );

    client.lost(&mut host);
    client.reconnect(&mut host, UNDELIVERED);

    assert!(
        client.outbox().is_empty(),
        "a command that may have run is never sent again"
    );
    assert_eq!(
        client.session.rejection(),
        Some(Refusal::DeliveryUnconfirmed),
        "the uncertainty survives the reconnect"
    );
    assert_eq!(prompt_texts(&host), ["only once"]);
    assert_eq!(user_text(&host), ["only once"]);
}

#[test]
fn an_acknowledgement_before_the_write_receipt_settles_the_command() {
    let mut host = ready();
    let mut client = host.connect(1, UNDELIVERED);
    let message = client.send(prompt_command("hello"));
    let ClientMessage::Command { command, id } = message else {
        panic!("only commands follow the greeting");
    };
    // The program answers before the link's writer reports the frame written.
    host.command_with(1, id, command);
    assert_eq!(acks(&client.pump()), [(id, None)]);
    assert!(
        !client.session.delivered(WriteOutcome::Written(id)),
        "the receipt arrives after the answer and changes nothing"
    );
    assert_eq!(client.session.rejection(), None);
    assert!(
        client.outbox().is_empty(),
        "a settled command is not sent again"
    );
    assert_eq!(prompt_texts(&host), ["hello"]);
    assert_eq!(user_text(&host), ["hello"]);
}

#[test]
fn a_response_after_the_turn_failed_changes_nothing() {
    let mut host = ready();
    let turn = prompt(&mut host, 1, "go");
    host.agent_read_failed("the agent's output could not be read");
    let entries = host.transcript().entries.len();
    let status = host.transcript().status.clone();

    host.respond(turn, json!({"stopReason": "end_turn"}));
    host.agent_says("late words");

    assert_eq!(host.transcript().status, status);
    assert!(matches!(host.transcript().status, Status::Failed { .. }));
    assert!(host.transcript().turn.is_none());
    assert_eq!(
        host.transcript().entries.len(),
        entries,
        "a reply to a forgotten turn adds nothing"
    );
    assert!(said(host.transcript()).is_empty(), "and no late words");
}

#[test]
fn an_oversized_or_malformed_line_never_reaches_the_session() {
    let mut host = ready();
    let turn = prompt(&mut host, 1, "go");
    let long = json!({"jsonrpc": "2.0", "method": "session/update",
        "params": {"sessionId": "s1", "update": {"sessionUpdate": "agent_message_chunk",
            "content": {"type": "text", "text": " done"}}}});
    let short = json!({"jsonrpc": "2.0", "method": "session/update",
        "params": {"sessionId": "s1", "update": {"sessionUpdate": "agent_message_chunk",
            "content": {"type": "text", "text": " again"}}}});
    let mut input = b"{\"jsonrpc\":\"2.0\",\"method\":\n".to_vec();
    input.extend_from_slice(serde_json::to_string(&long).unwrap().as_bytes());
    // Trailing whitespace makes the whole line longer than the reader buffers.
    input.extend_from_slice(&vec![b' '; rpc::BUFFERED_LINE + 16]);
    input.push(b'\n');
    input.extend_from_slice(b"not json\n[1,2]\n");
    input.extend_from_slice(serde_json::to_string(&short).unwrap().as_bytes());
    input.push(b'\n');

    let (sender, receiver) = bounded(4);
    let reader = rpc::spawn_reader(std::io::Cursor::new(input), move |inbound| {
        sender.send(inbound).is_ok()
    })
    .unwrap();
    reader.join().unwrap();
    let mut delivered = 0;
    for inbound in receiver.try_iter() {
        if matches!(inbound, Inbound::Notification { .. }) {
            delivered += 1;
        }
        host.input(Input::Agent(inbound));
    }

    assert_eq!(delivered, 2, "only the two whole messages were messages");
    assert_eq!(
        host.transcript().status,
        Status::Working,
        "a bad line never ends the turn"
    );
    assert_eq!(said(host.transcript()), " done again");
    host.respond(turn, json!({"stopReason": "end_turn"}));
    assert_eq!(host.transcript().status, Status::Idle);
    assert!(
        !host
            .notices()
            .iter()
            .any(|(level, _)| *level == NoticeLevel::Error)
    );
}

#[test]
fn the_queue_refuses_a_prompt_past_its_count() {
    let mut host = ready();
    let turn = prompt(&mut host, 1, "running");
    for n in 0..MAX_QUEUED {
        host.command(1, prompt_command(&format!("queued {n}")));
        assert_eq!(last_ack(&host), None, "queued {n} waits behind the turn");
    }
    assert_eq!(host.transcript().queued.len(), MAX_QUEUED);

    host.command(1, prompt_command("over the count"));
    assert_eq!(last_ack(&host), Some(Rejection::QueueFull));
    assert_eq!(
        host.transcript().queued.len(),
        MAX_QUEUED,
        "the refused prompt is not queued"
    );
    assert!(
        provider_prompts(&host).is_empty(),
        "a waiting prompt is not sent early"
    );

    host.respond(turn, json!({"stopReason": "end_turn"}));
    assert_eq!(prompt_texts(&host), ["queued 0"], "the oldest waits first");
    assert_eq!(host.transcript().queued.len(), MAX_QUEUED - 1);
}

#[test]
fn the_queue_refuses_a_prompt_past_its_text_budget() {
    assert_eq!(
        MAX_QUEUED_TEXT % MAX_PROMPT_SIZE,
        0,
        "the text budget is a whole number of prompts"
    );
    let fits = MAX_QUEUED_TEXT / MAX_PROMPT_SIZE;
    assert!(fits < MAX_QUEUED, "the text budget fills before the count");
    let mut host = ready();
    prompt(&mut host, 1, "running");
    let block = "x".repeat(MAX_PROMPT_SIZE);
    for n in 0..fits {
        host.command(1, prompt_command(&block));
        assert_eq!(last_ack(&host), None, "block {n} fits the text budget");
    }
    assert_eq!(host.transcript().queued.len(), fits);

    host.command(1, prompt_command(&block));
    assert_eq!(last_ack(&host), Some(Rejection::QueueFull));
    assert_eq!(host.transcript().queued.len(), fits);
    assert!(
        provider_prompts(&host).is_empty(),
        "a waiting prompt is not sent early"
    );
    assert_eq!(user_text(&host), ["running"]);
}

#[test]
fn two_clients_sending_at_once_run_and_queue_each_prompt_once() {
    let mut host = ready();
    let mut first = host.connect(1, UNDELIVERED);
    let mut second = host.connect(2, UNDELIVERED);
    let one = first.send(prompt_command("one"));
    let two = second.send(prompt_command("two"));
    let ClientMessage::Command { id: first_id, .. } = one.clone() else {
        panic!("only commands follow the greeting");
    };
    let ClientMessage::Command { id: second_id, .. } = two.clone() else {
        panic!("only commands follow the greeting");
    };
    first.write(&mut host, one);
    second.write(&mut host, two);
    assert_eq!(acks(&first.pump()), [(first_id, None)]);
    assert_eq!(acks(&second.pump()), [(second_id, None)]);

    let request = host.last_request("session/prompt");
    assert_eq!(request["params"]["prompt"][0]["text"], "one");
    assert_eq!(queued_text(&host), ["two"], "the second prompt waits");
    assert_eq!(user_text(&host), ["one"], "and is not shown as sent");

    let turn = request["id"].as_i64().unwrap();
    host.respond(turn, json!({"stopReason": "end_turn"}));
    first.pump();
    second.pump();
    let request = host.last_request("session/prompt");
    assert_eq!(request["params"]["prompt"][0]["text"], "two");
    let turn = request["id"].as_i64().unwrap();
    host.respond(turn, json!({"stopReason": "end_turn"}));
    first.pump();
    second.pump();

    assert_eq!(user_text(&host), ["one", "two"], "each prompt once");
    assert_eq!(host.transcript().status, Status::Idle);
    assert_eq!(first.session.transcript(), host.transcript());
    assert_eq!(second.session.transcript(), host.transcript());
}

#[test]
fn two_clients_racing_to_answer_one_question_send_one_response() {
    let mut host = ready();
    let mut first = host.connect(1, UNDELIVERED);
    let mut second = host.connect(2, UNDELIVERED);
    prompt(&mut host, 1, "test");
    let permission = ask_permission(&mut host, 77);
    first.pump();
    second.pump();

    let allow = first.send(Command::Answer {
        option: "allow".to_owned(),
        permission,
    });
    let deny = second.send(Command::Answer {
        option: "deny".to_owned(),
        permission,
    });
    let ClientMessage::Command { id: allow_id, .. } = allow.clone() else {
        panic!("only commands follow the greeting");
    };
    let ClientMessage::Command { id: deny_id, .. } = deny.clone() else {
        panic!("only commands follow the greeting");
    };
    first.write(&mut host, allow);
    second.write(&mut host, deny);

    assert_eq!(acks(&first.pump()), [(allow_id, None)]);
    assert_eq!(
        acks(&second.pump()),
        [(deny_id, Some(Rejection::UnknownPermission))],
        "the losing answer changes nothing"
    );
    let responses: Vec<Value> = host
        .sent()
        .into_iter()
        .filter(|message| message["id"] == 77)
        .collect();
    assert_eq!(responses.len(), 1, "the provider is told once");
    assert!(host.transcript().permissions.is_empty());
    assert_eq!(
        host.reports.borrow().last(),
        Some(&Activity::Working),
        "no stuck Blocked"
    );
}

#[test]
fn a_slow_client_is_dropped_and_replays_the_running_turn_once() {
    let mut host = ready();
    prompt(&mut host, 0, "count the files");
    let mut watching = host.connect(1, UNDELIVERED);
    let mut behind = host.connect(2, 4);

    for step in 0..40 {
        host.agent_says(&format!(" step {step}"));
    }
    watching.pump();
    assert_eq!(host.transcript().clients, 1, "the slow client was dropped");

    behind.lost(&mut host);
    behind.reconnect(&mut host, UNDELIVERED);

    assert_eq!(
        behind.session.transcript(),
        host.transcript(),
        "the cursor replay brings the running turn back whole"
    );
    assert_eq!(
        behind.session.transcript().status,
        Status::Working,
        "and it is not left Idle or stuck"
    );
    assert_eq!(said(behind.session.transcript()), said(host.transcript()));
    assert_eq!(
        said(host.transcript()).matches(" step 39").count(),
        1,
        "no card arrives twice"
    );
}

#[test]
fn a_replacement_session_refuses_the_old_epoch_and_mutates_nothing() {
    let mut first = ready();
    let mut client = first.connect(1, UNDELIVERED);
    let epoch = first.session.epoch;
    // Composed while the connection is down, so no frame reaches a writer.
    client.lost(&mut first);
    let queued = client
        .session
        .submit(prompt_command("old"))
        .expect("a command while away is held");
    // The program started another conversation with its own epoch.
    let mut second = ready();
    assert_ne!(second.session.epoch, epoch);

    client.reconnect(&mut second, UNDELIVERED);

    assert_eq!(client.session.rejection(), Some(Refusal::SessionChanged));
    assert!(client.outbox().is_empty(), "the old command is never sent");
    assert!(matches!(queued, ClientMessage::Command { .. }));
    assert!(second.transcript().entries.is_empty(), "nothing landed");
    assert_eq!(second.transcript().status, Status::Idle);
    assert!(prompt_texts(&second).is_empty());

    // The refusal does not poison the client for the conversation it is on.
    let message = client.send(prompt_command("new"));
    client.write(&mut second, message);
    assert_eq!(prompt_texts(&second), ["new"]);
    assert_eq!(user_text(&second), ["new"]);
}

#[test]
fn a_notification_for_the_old_session_lands_nowhere_after_a_reset() {
    let mut host = ready();
    let turn = prompt(&mut host, 1, "hello");
    let epoch = host.session.epoch;

    reset(&mut host, "s1", Some("s2"));
    assert_eq!(host.transcript().session.as_ref().unwrap().id, "s2");
    assert_eq!(
        host.session.epoch, epoch,
        "a reset in place keeps the conversation epoch"
    );

    // A late report naming the provider session the agent left belongs to a
    // conversation this chat no longer holds.
    host.agent_says("stale");
    assert!(
        !said(host.transcript()).contains("stale"),
        "no word lands on the wrong conversation"
    );
    host.input(Input::Agent(Inbound::Notification {
        method: "session/update".to_owned(),
        params: json!({"sessionId": "s2", "update": {"sessionUpdate": "agent_message_chunk",
            "content": {"type": "text", "text": " fresh"}}}),
    }));
    assert_eq!(said(host.transcript()), " fresh");

    host.respond(turn, json!({"stopReason": "end_turn"}));
    assert_eq!(host.transcript().status, Status::Idle);
    assert_eq!(
        said(host.transcript()).matches(" fresh").count(),
        1,
        "the replacement session's words are shown once"
    );
}
