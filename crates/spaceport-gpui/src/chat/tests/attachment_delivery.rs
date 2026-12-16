// ABOUTME: Proves an attached file survives a prompt the program refused and one whose reply was lost.
// ABOUTME: Keeps the payload and a newer draft in the window, and dispatches each prompt once.
//! The window's half of the #588 regression: what its record keeps, and that
//! it writes one command and no more. The provider boundary those commands
//! reach — the exact blocks an agent is asked for, and none at all when a
//! prompt is refused — is counted in
//! `crates/spaceport-acp/src/session/tests/lost_reply.rs`.
use super::{
    overlay::{attach_with, open, poll, reconnect},
    *,
};
use crate::{SpaceportWindow, chat::session::Delivery};
use gpui::{Entity, TestAppContext, VisualTestContext};
use spaceport_chat_protocol::{Attachment, Command, Rejection};
use spaceport_client::ConnectTarget;
use std::path::{Path, PathBuf};

/// A conversation with nothing said in it yet, as a program greets a client.
fn quiet() -> ServerMessage {
    snapshot(cursor(1, 0), vec![agent(1, "Ready.")])
}

fn pane_id(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> String {
    view.read_with(cx, |view, _| {
        view.chats.panes().next().unwrap().target.pane_id.clone()
    })
}

/// What the chat's composer holds, as a person reads it.
fn draft(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> String {
    view.read_with(cx, |view, cx| {
        view.chats
            .panes()
            .next()
            .and_then(|pane| pane.composer.clone())
            .map(|input| input.read(cx).text().to_owned())
            .unwrap_or_default()
    })
}

/// The files the chat would send with its next prompt.
fn files(view: &Entity<SpaceportWindow>, pane: &str, cx: &mut VisualTestContext) -> Vec<PathBuf> {
    view.read_with(cx, |view, _| {
        view.chats.pane(pane).unwrap().attachments.clone()
    })
}

/// The payloads the window still holds for its unanswered prompts, oldest
/// first: their words, their files, and how far each delivery got.
fn held(
    view: &Entity<SpaceportWindow>,
    pane: &str,
    cx: &mut VisualTestContext,
) -> Vec<(String, Vec<Attachment>, Delivery)> {
    view.read_with(cx, |view, _| {
        view.chats
            .pane(pane)
            .unwrap()
            .outbox
            .submissions
            .iter()
            .map(|held| (held.text.clone(), held.attachments.clone(), held.delivery))
            .collect()
    })
}

/// Whether every prompt the chat holds has settled with the program.
fn settled(view: &Entity<SpaceportWindow>, pane: &str, cx: &mut VisualTestContext) -> bool {
    view.read_with(cx, |view, _| {
        view.chats.pane(pane).is_some_and(|pane| {
            !pane.outbox.submissions.is_empty()
                && pane
                    .outbox
                    .submissions
                    .iter()
                    .all(|held| held.delivery != Delivery::Pending)
        })
    })
}

/// Whether the chat's connection is live again.
fn attached(view: &Entity<SpaceportWindow>, pane: &str, cx: &mut VisualTestContext) -> bool {
    view.read_with(cx, |view, _| {
        view.chats.pane(pane).is_some_and(|pane| pane.attached())
    })
}

/// The exact prompt a submit writes for `text` and the file at `path`.
fn payload(text: &str, path: &Path) -> Command {
    Command::Prompt {
        text: text.to_owned(),
        attachments: vec![attachment(path)],
    }
}

fn attachment(path: &Path) -> Attachment {
    Attachment {
        path: path.to_string_lossy().into_owned(),
    }
}

/// Attaches a file to the chat's next prompt, as dropping one on the pane
/// does.
fn attach_file(
    view: &Entity<SpaceportWindow>,
    pane: &str,
    path: PathBuf,
    cx: &mut VisualTestContext,
) {
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.attach_chat_files(pane, vec![path], window, cx);
        });
    });
}

/// Leaves the window's pane, as a daemon that stops reporting it does, which
/// closes the chat's connection so its program reads no more frames.
fn leave_window(
    view: &Entity<SpaceportWindow>,
    program: &Program,
    pane: &str,
    cx: &mut VisualTestContext,
) {
    drop(cx.update(|_, cx| view.update(cx, |view, _| view.live.snapshot.take())));
    poll(view, program, cx);
    assert!(view.read_with(cx, |view, _| view.chats.pane(pane).is_none()));
}

/// A prompt refused before it is enqueued keeps its file and its words, and
/// a draft typed after it stays the person's own.
#[gpui::test]
fn a_refused_prompt_keeps_its_file_and_a_newer_draft(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, quiet(), cx);
    let pane = pane_id(&view, cx);
    let dir = tempfile::tempdir().unwrap();
    let notes = dir.path().join("notes.md");
    std::fs::write(&notes, "# Notes\n").unwrap();
    attach_file(&view, &pane, notes.clone(), cx);
    cx.simulate_input("Keep this prompt");
    cx.simulate_keystrokes("enter");
    // The whole prompt crosses as one command: its words and the file's own
    // path, which is what the record keeps.
    let Some(ClientMessage::Command { id, command }) = read(&mut stream) else {
        panic!("a prompt")
    };
    assert_eq!(command, payload("Keep this prompt", &notes));
    // The program refuses it before it enqueues anything behind a turn.
    send(
        &mut stream,
        &ServerMessage::Ack {
            id,
            rejected: Some(Rejection::NotReady),
        },
    );
    wait_until(|| {
        poll(&view, &program, cx);
        settled(&view, &pane, cx)
    });
    assert_eq!(
        held(&view, &pane, cx),
        [(
            "Keep this prompt".to_owned(),
            vec![attachment(&notes)],
            Delivery::Refused(Refusal::Remote(Rejection::NotReady)),
        )]
    );
    // Nothing waits for the wire, so a refused prompt is never sent again.
    assert!(
        view.update(cx, |view, _| {
            view.chats
                .pane_mut(&pane)
                .unwrap()
                .session
                .resend()
                .is_empty()
        }),
        "a refused prompt is never written twice"
    );
    // A newer draft typed afterwards is the person's own.
    cx.simulate_input("A newer draft");
    assert_eq!(draft(&view, cx), "A newer draft");
    assert!(files(&view, &pane, cx).is_empty());
    // The connection closes with nothing written after the one command.
    leave_window(&view, &program, &pane, cx);
    assert_eq!(
        read(&mut stream),
        None,
        "the refusal was the last word sent"
    );
}

/// A prompt written once whose reply is lost keeps its file, leaves a newer
/// draft alone, and is never dispatched again on the reconnect.
#[gpui::test]
fn a_lost_reply_keeps_its_payload_and_is_never_sent_again(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, quiet(), cx);
    let pane = pane_id(&view, cx);
    let dir = tempfile::tempdir().unwrap();
    let notes = dir.path().join("notes.md");
    std::fs::write(&notes, "# Notes\n").unwrap();
    attach_file(&view, &pane, notes.clone(), cx);
    cx.simulate_input("Keep this prompt");
    cx.simulate_keystrokes("enter");
    // One complete write: the whole prompt crossed, once.
    let Some(ClientMessage::Command { command, .. }) = read(&mut stream) else {
        panic!("a prompt")
    };
    assert_eq!(command, payload("Keep this prompt", &notes));
    // The reply was on the connection that ended, so nothing proves it ran.
    drop(stream);
    wait_until(|| {
        poll(&view, &program, cx);
        settled(&view, &pane, cx)
    });
    assert_eq!(
        held(&view, &pane, cx),
        [(
            "Keep this prompt".to_owned(),
            vec![attachment(&notes)],
            Delivery::Uncertain,
        )]
    );
    // A newer draft typed after the lost reply keeps its own place.
    cx.simulate_input("A newer draft");
    assert_eq!(draft(&view, cx), "A newer draft");
    // Reconnecting resumes from the cursor it had, and writes nothing.
    let (mut again, greeting) = reconnect(&view, &program, cx);
    assert_eq!(greeting, hello(Some(cursor(1, 0))));
    send(&mut again, &welcome());
    send(
        &mut again,
        &snapshot(cursor(1, 0), vec![agent(1, "Ready.")]),
    );
    wait_until(|| {
        poll(&view, &program, cx);
        attached(&view, &pane, cx)
    });
    assert_eq!(draft(&view, cx), "A newer draft");
    assert!(
        view.update(cx, |view, _| {
            view.chats
                .pane_mut(&pane)
                .unwrap()
                .session
                .resend()
                .is_empty()
        }),
        "an unconfirmed prompt is never resent"
    );
    assert_eq!(
        held(&view, &pane, cx),
        [(
            "Keep this prompt".to_owned(),
            vec![attachment(&notes)],
            Delivery::Uncertain,
        )]
    );
    // The new connection closes without a second dispatch.
    leave_window(&view, &program, &pane, cx);
    assert_eq!(read(&mut again), None, "the write was the only dispatch");
}

/// The refused prompt and the one whose reply was lost are taken back one at
/// a time, each with its own words and its own file.
#[gpui::test]
fn both_unanswered_payloads_come_back_one_at_a_time(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, quiet(), cx);
    let pane = pane_id(&view, cx);
    let dir = tempfile::tempdir().unwrap();
    let first = dir.path().join("first.md");
    let second = dir.path().join("second.md");
    std::fs::write(&first, "# First\n").unwrap();
    std::fs::write(&second, "# Second\n").unwrap();
    // The program refuses one prompt before it enqueues anything.
    attach_file(&view, &pane, first.clone(), cx);
    cx.simulate_input("first prompt");
    cx.simulate_keystrokes("enter");
    let Some(ClientMessage::Command { id, command }) = read(&mut stream) else {
        panic!("a prompt")
    };
    assert_eq!(command, payload("first prompt", &first));
    send(
        &mut stream,
        &ServerMessage::Ack {
            id,
            rejected: Some(Rejection::NotReady),
        },
    );
    wait_until(|| {
        poll(&view, &program, cx);
        settled(&view, &pane, cx)
    });
    // The next prompt is written once, and its reply is lost.
    attach_file(&view, &pane, second.clone(), cx);
    cx.simulate_input("second prompt");
    cx.simulate_keystrokes("enter");
    let Some(ClientMessage::Command { command, .. }) = read(&mut stream) else {
        panic!("a prompt")
    };
    assert_eq!(command, payload("second prompt", &second));
    drop(stream);
    wait_until(|| {
        poll(&view, &program, cx);
        settled(&view, &pane, cx) && held(&view, &pane, cx).len() == 2
    });
    assert_eq!(
        held(&view, &pane, cx),
        [
            (
                "first prompt".to_owned(),
                vec![attachment(&first)],
                Delivery::Refused(Refusal::Remote(Rejection::NotReady)),
            ),
            (
                "second prompt".to_owned(),
                vec![attachment(&second)],
                Delivery::Uncertain,
            ),
        ]
    );
    // Each comes back whole with the words of its own prompt.
    let (second_back, first_back) = view.update(cx, |view, _| {
        let chat = view.chats.pane_mut(&pane).unwrap();
        let second_back = chat.outbox.recalled_text(&chat.target, "second prompt");
        let first_back = chat.outbox.recalled_text(&chat.target, "first prompt");
        for recalled in [second_back.as_ref(), first_back.as_ref()]
            .into_iter()
            .flatten()
        {
            chat.outbox.discard(recalled.id);
        }
        (second_back, first_back)
    });
    assert_eq!(
        second_back.map(|recalled| recalled.files),
        Some(vec![second])
    );
    assert_eq!(first_back.map(|recalled| recalled.files), Some(vec![first]));
    // Each payload is taken once, and taking the last leaves none behind.
    assert!(held(&view, &pane, cx).is_empty());
    assert_eq!(
        view.update(cx, |view, _| {
            let chat = view.chats.pane_mut(&pane).unwrap();
            chat.outbox.recalled_text(&chat.target, "first prompt")
        }),
        None
    );
}
