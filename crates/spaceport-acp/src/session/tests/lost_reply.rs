// ABOUTME: Proves one attached file survives a refusal and a lost reply.
// ABOUTME: Counts the provider's dispatches across a lost acknowledgement, dedupe eviction and reconnect.
//! The program's half of the #588 regression: the exact blocks an agent is
//! asked for, and that a refused prompt asks it for nothing. The window that
//! keeps the payload those answers settle — and a draft typed beside it — is
//! proved in `crates/spaceport-gpui/src/chat/tests/attachment_delivery.rs`.
use super::*;
use spaceport_chat_core::session::{Delivery, Refusal};
use spaceport_chat_protocol::{Attachment, Rejection};
use url::Url;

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

/// A disposable file a prompt carries, and its attachment as the composer
/// holds it.
fn attached() -> (tempfile::TempDir, Attachment) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("notes.md");
    std::fs::write(&path, "# Notes\n").unwrap();
    let attachment = Attachment {
        path: path.display().to_string(),
    };
    (dir, attachment)
}

/// What the transcript shows the user asked: the words, then a line naming
/// the file the prompt carried.
fn shown(text: &str, file: &Attachment) -> String {
    format!(
        "{text}\n{}{}",
        spaceport_chat_protocol::ATTACHED,
        file.name()
    )
}

/// What the provider is asked for one prompt: its words, then the attached
/// file as the link an agent opens itself.
fn blocks(text: &str, file: &Attachment) -> Value {
    json!([
        {"type": "text", "text": text},
        {
            "type": "resource_link",
            "name": file.name(),
            "uri": Url::from_file_path(&file.path).unwrap().to_string(),
        }
    ])
}

/// A prompt the program refuses before it can be sent writes nothing at all,
/// and the client is told so in a way that keeps its whole payload.
#[test]
fn a_prompt_refused_before_enqueue_never_reaches_the_provider() {
    let mut host = ready();
    let mut client = host.connect(1, UNDELIVERED);
    // The provider's output stopped being readable, so nothing can be
    // enqueued behind a turn.
    host.agent_read_failed("the agent's output could not be read");
    client.pump();
    let (_dir, file) = attached();
    let asked = text();
    let submitted = Command::Prompt {
        text: asked.clone(),
        attachments: vec![file.clone()],
    };
    let message = client.send(submitted.clone());
    let ClientMessage::Command { command, id } = message.clone() else {
        panic!("a command");
    };
    // The whole payload is one command, so the record keeps what the composer
    // held: its words and the file's exact path.
    assert_eq!(command, submitted);

    client.write(&mut host, message);

    assert!(
        provider_prompts(&host).is_empty(),
        "a prompt refused before enqueue is never written to the agent"
    );
    assert_eq!(acks(&client.pump()), [(id, Some(Rejection::NotReady))]);
    // Refused, not uncertain: the window keeps the payload for a person to
    // take back, and never sends it again on its own.
    assert_eq!(
        client.session.take_concluded(),
        [(id, Delivery::Refused(Refusal::Remote(Rejection::NotReady)))]
    );
    client.lost(&mut host);
    client.reconnect(&mut host, UNDELIVERED);
    assert!(
        client.outbox().is_empty(),
        "a refused prompt has nothing left on the wire"
    );
    assert!(provider_prompts(&host).is_empty());
}

/// One complete write the provider took, whose acknowledgement is lost, is
/// never dispatched a second time: not by the reconnect, and not by the
/// session forgetting the command it already answered.
#[test]
fn a_prompt_written_once_is_never_dispatched_again_after_a_lost_reply() {
    let mut host = ready();
    let mut client = host.connect(1, UNDELIVERED);
    let (_dir, file) = attached();
    let asked = text();
    let submitted = Command::Prompt {
        text: asked.clone(),
        attachments: vec![file.clone()],
    };
    let message = client.send(submitted.clone());
    let ClientMessage::Command { command, id } = message.clone() else {
        panic!("a command");
    };
    assert_eq!(command, submitted, "the whole payload is one command");

    // The one complete write: the provider is asked for the words and the
    // file, exactly as they were submitted.
    client.write(&mut host, message);
    let prompts = provider_prompts(&host);
    assert_eq!(prompts.len(), 1, "the provider saw it once");
    assert_eq!(prompts[0]["params"]["sessionId"], "s1");
    assert_eq!(prompts[0]["params"]["prompt"], blocks(&asked, &file));
    let mut dispatched = prompts.len();
    assert_eq!(user_text(&host), [shown(&asked, &file)]);

    // The reply was on the connection that ended, so nothing proves it ran.
    client.lost(&mut host);
    assert_eq!(
        client.session.rejection(),
        Some(Refusal::DeliveryUnconfirmed)
    );
    assert_eq!(client.session.take_concluded(), [(id, Delivery::Uncertain)]);

    // The history that would answer a resent command forgets it, so nothing
    // but the client's own restraint keeps it from running twice.
    assert!(
        host.session
            .handled
            .iter()
            .any(|(handled, _)| *handled == id),
        "the session answered this command"
    );
    for _ in 0..HANDLED {
        host.command(0, Command::ClearQueue);
    }
    assert!(
        host.session
            .handled
            .iter()
            .all(|(handled, _)| *handled != id),
        "the session no longer remembers the command"
    );

    client.reconnect(&mut host, UNDELIVERED);

    assert!(
        client.outbox().is_empty(),
        "a command that may have run is never resent"
    );
    dispatched += provider_prompts(&host).len();
    assert_eq!(
        dispatched, 1,
        "one write is one dispatch, after the reconnect as before it"
    );
    assert_eq!(
        user_text(&host),
        [shown(&asked, &file)],
        "the turn shows once"
    );
}
