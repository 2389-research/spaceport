// ABOUTME: Exercises the payloads a chat keeps for the prompts it submitted.
// ABOUTME: Covers delivery evidence, the retention bound, and pane reconciliation.
use super::*;
use crate::chat::{
    chats::MAX_RETAINED,
    outgoing::{MAX_UNANSWERED, Outbox},
    session::Delivery,
};
use spaceport_chat_protocol::{Attachment, CommandId, Rejection};

fn prompt(text: &str, files: &[&str]) -> Command {
    Command::Prompt {
        text: text.into(),
        attachments: files
            .iter()
            .map(|path| Attachment {
                path: (*path).into(),
            })
            .collect(),
    }
}

/// Every prompt `p1` still holds a payload for, with its delivery state.
fn held(chats: &Chats) -> Vec<(String, Delivery)> {
    chats
        .pane("p1")
        .unwrap()
        .outbox
        .submissions
        .iter()
        .map(|submission| (submission.text.clone(), submission.delivery))
        .collect()
}

fn kept(text: &str, delivery: Delivery) -> (String, Delivery) {
    (text.to_owned(), delivery)
}

/// Reads the command a submit wrote and answers it with `rejected`.
fn refuse(stream: &mut Peer, rejected: Rejection) {
    let Some(ClientMessage::Command { id, .. }) = read(stream) else {
        panic!("a command")
    };
    send(
        stream,
        &ServerMessage::Ack {
            id,
            rejected: Some(rejected),
        },
    );
}

#[test]
fn a_refused_prompt_keeps_the_payload_and_target_it_was_sent_with() {
    let mut harness = Harness::new();
    let mut stream = harness.attach(cursor(1, 0), Vec::new());
    harness
        .chats
        .pane_mut("p1")
        .unwrap()
        .send(prompt("Keep me", &["/work/notes.md"]))
        .unwrap();
    assert_eq!(held(&harness.chats), [kept("Keep me", Delivery::Pending)]);
    refuse(&mut stream, Rejection::NotReady);
    harness.poll_until(|chats| {
        chats
            .pane("p1")
            .unwrap()
            .outbox
            .submissions
            .iter()
            .all(|submission| submission.delivery != Delivery::Pending)
    });
    let pane = harness.chats.pane("p1").unwrap();
    let kept = pane.outbox.submissions.front().unwrap();
    assert_eq!(
        kept.delivery,
        Delivery::Refused(Refusal::Remote(Rejection::NotReady))
    );
    assert_eq!(kept.text, "Keep me");
    assert_eq!(
        kept.attachments,
        vec![Attachment {
            path: "/work/notes.md".into()
        }]
    );
    assert_eq!(kept.target, target("p1", A));
    assert_eq!(kept.epoch, Some(epoch(1)));
}

#[test]
fn an_accepted_prompt_leaves_no_payload_behind() {
    let mut harness = Harness::new();
    let mut stream = harness.attach(cursor(1, 0), Vec::new());
    harness
        .chats
        .pane_mut("p1")
        .unwrap()
        .send(prompt("Thanks", &[]))
        .unwrap();
    let Some(ClientMessage::Command { id, .. }) = read(&mut stream) else {
        panic!("a prompt")
    };
    send(&mut stream, &ServerMessage::Ack { id, rejected: None });
    harness.poll_until(|chats| chats.pane("p1").unwrap().outbox.submissions.is_empty());
    assert!(held(&harness.chats).is_empty());
}

#[test]
fn two_refused_prompts_are_taken_back_one_at_a_time() {
    let mut harness = Harness::new();
    let mut stream = harness.attach(cursor(1, 0), Vec::new());
    for (text, path) in [("first", "/work/one.md"), ("second", "/work/two.png")] {
        harness
            .chats
            .pane_mut("p1")
            .unwrap()
            .send(prompt(text, &[path]))
            .unwrap();
        refuse(&mut stream, Rejection::NotReady);
    }
    harness.poll_until(|chats| {
        chats
            .pane("p1")
            .unwrap()
            .outbox
            .submissions
            .iter()
            .all(|submission| submission.delivery != Delivery::Pending)
    });
    let pane = harness.chats.pane_mut("p1").unwrap();
    // Recalling one prompt's words offers only the files it carried.
    let second = pane
        .outbox
        .recalled_text(&pane.target, "second")
        .expect("its payload");
    assert_eq!(second.files, [PathBuf::from("/work/two.png")]);
    assert!(pane.outbox.discard(second.id));
    let first = pane
        .outbox
        .recalled_text(&pane.target, "first")
        .expect("its payload");
    assert_eq!(first.files, [PathBuf::from("/work/one.md")]);
    assert!(pane.outbox.discard(first.id));
    assert!(pane.outbox.submissions.is_empty());
    // A payload is taken once, and a prompt that never failed offers none.
    assert_eq!(pane.outbox.recalled_text(&pane.target, "first"), None);
}

#[test]
fn a_payload_is_discarded_only_when_it_is_asked_for() {
    let mut harness = Harness::new();
    let mut stream = harness.attach(cursor(1, 0), Vec::new());
    harness
        .chats
        .pane_mut("p1")
        .unwrap()
        .send(prompt("Let this go", &[]))
        .unwrap();
    let Some(ClientMessage::Command { id, .. }) = read(&mut stream) else {
        panic!("a prompt")
    };
    send(
        &mut stream,
        &ServerMessage::Ack {
            id,
            rejected: Some(Rejection::NotReady),
        },
    );
    harness.poll_until(|chats| {
        chats
            .pane("p1")
            .unwrap()
            .outbox
            .submissions
            .iter()
            .all(|submission| submission.delivery != Delivery::Pending)
    });
    let pane = harness.chats.pane_mut("p1").unwrap();
    assert!(!pane.outbox.discard(CommandId::random()));
    assert!(pane.outbox.discard(id));
    assert!(pane.outbox.submissions.is_empty());
    assert_eq!(pane.outbox.recalled_text(&pane.target, "Let this go"), None);
}

#[test]
fn a_chat_keeps_a_bounded_number_of_unanswered_payloads() {
    let mut harness = Harness::new();
    let mut stream = harness.attach(cursor(1, 0), Vec::new());
    for index in 0..MAX_UNANSWERED + 1 {
        harness
            .chats
            .pane_mut("p1")
            .unwrap()
            .send(prompt(&index.to_string(), &[]))
            .unwrap();
        assert!(matches!(
            read(&mut stream),
            Some(ClientMessage::Command { .. })
        ));
    }
    harness
        .poll_until(|chats| chats.pane("p1").unwrap().outbox.submissions.len() == MAX_UNANSWERED);
    // The oldest payload a person has not taken back went first.
    assert_eq!(
        held(&harness.chats).first().map(|(text, _)| text.as_str()),
        Some("1")
    );
}

#[test]
fn a_chat_that_leaves_the_window_takes_back_its_draft_and_payloads() {
    let mut harness = Harness::new();
    let mut stream = harness.attach(cursor(1, 0), Vec::new());
    let pane = harness.chats.pane_mut("p1").unwrap();
    pane.attachments.push(PathBuf::from("/work/draft.md"));
    pane.send(prompt("Keep me", &["/work/notes.md"])).unwrap();
    assert!(matches!(
        read(&mut stream),
        Some(ClientMessage::Command { .. })
    ));
    drop(stream);
    // The daemon stops listing the pane, so its chat leaves the window.
    harness.reconcile(Vec::new());
    assert!(harness.chats.pane("p1").is_none());
    // The same pane, program, host, and surface come back.
    harness.reconcile(vec![target("p1", A)]);
    let pane = harness.chats.pane("p1").unwrap();
    assert_eq!(pane.attachments, [PathBuf::from("/work/draft.md")]);
    // Nothing can see the answer any more, so the prompt waits for a person.
    assert_eq!(held(&harness.chats), [kept("Keep me", Delivery::Uncertain)]);
}

#[test]
fn a_replacement_program_in_the_same_pane_never_receives_a_left_draft() {
    let mut harness = Harness::new();
    let mut stream = harness.attach(cursor(1, 0), Vec::new());
    let pane = harness.chats.pane_mut("p1").unwrap();
    pane.attachments.push(PathBuf::from("/work/draft.md"));
    pane.send(prompt("Keep me", &[])).unwrap();
    assert!(matches!(
        read(&mut stream),
        Some(ClientMessage::Command { .. })
    ));
    drop(stream);
    harness.reconcile(Vec::new());
    // Another program in the same pane: a replacement, not a return.
    harness.reconcile(vec![target("p1", B)]);
    let pane = harness.chats.pane("p1").unwrap();
    assert!(pane.attachments.is_empty());
    assert!(pane.outbox.submissions.is_empty());
    // What the first chat left is still kept for the target it was made for.
    harness.reconcile(Vec::new());
    harness.reconcile(vec![target("p1", A)]);
    let pane = harness.chats.pane("p1").unwrap();
    assert_eq!(pane.attachments, [PathBuf::from("/work/draft.md")]);
    assert_eq!(held(&harness.chats), [kept("Keep me", Delivery::Uncertain)]);
}

#[test]
fn a_payload_is_never_taken_back_for_another_target() {
    let mut outbox = Outbox::default();
    let id = CommandId::random();
    let sent = target("p1", A);
    outbox.hold(
        &sent,
        Some(epoch(1)),
        id,
        "Keep me".into(),
        vec![Attachment {
            path: "/work/notes.md".into(),
        }],
        1_000,
    );
    outbox.apply(vec![(id, Delivery::Uncertain)]);
    // Another program in the same pane counts as another target, however
    // exactly the words match.
    let replacement = target("p1", B);
    assert_eq!(outbox.recalled_text(&replacement, "Keep me"), None);
    assert_eq!(outbox.submissions.len(), 1);
    let kept = outbox.recalled_text(&sent, "Keep me").expect("its payload");
    assert_eq!(kept.files, [PathBuf::from("/work/notes.md")]);
    assert!(outbox.discard(kept.id));
    assert!(outbox.submissions.is_empty());
}

#[test]
fn an_untouched_pane_leaving_never_takes_a_retained_draft_with_it() {
    let mut chats = Chats::default();
    let now = Instant::now();
    let mut refusing =
        |_: &Target, _: Option<Cursor>| Err(Error::Attach(spaceport_chat_core::Error::Closed));
    let targets: Vec<Target> = (0..=MAX_RETAINED)
        .map(|index| target(&format!("p{index}"), A))
        .collect();
    chats.reconcile(targets.clone(), now, &mut refusing);
    // Every chat but the last holds a draft file its person had not sent.
    for target in &targets[..MAX_RETAINED] {
        chats
            .pane_mut(&target.pane_id)
            .unwrap()
            .attachments
            .push(PathBuf::from("/work/draft.md"));
    }
    // They all leave the window, the untouched chat last, so the shelf is
    // full by the time it goes.
    chats.reconcile(Vec::new(), now, &mut refusing);
    assert!(chats.pane("p0").is_none());
    // The chat holding a draft comes back with it, so the untouched chat took
    // no place of its own and evicted nothing.
    chats.reconcile(vec![targets[0].clone()], now, &mut refusing);
    assert_eq!(
        chats.pane("p0").unwrap().attachments,
        [PathBuf::from("/work/draft.md")]
    );
}
