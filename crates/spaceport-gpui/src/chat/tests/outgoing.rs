// ABOUTME: Exercises recovering a prompt this window could not confirm.
// ABOUTME: Recalling its words brings its files back, and a draft is never lost.
use super::{
    overlay::{attach_with, open, poll},
    *,
};
use crate::{SpaceportWindow, chat::session::Delivery};
use gpui::{Entity, TestAppContext, VisualTestContext};
use spaceport_chat_protocol::Rejection;
use spaceport_client::ConnectTarget;
use std::path::PathBuf;

fn idle() -> ServerMessage {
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

/// Attaches one file to the chat's next prompt.
fn attach_file(view: &Entity<SpaceportWindow>, pane: &str, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.attach_chat_files(pane, vec![PathBuf::from("/work/notes.md")], window, cx);
        });
    });
}

/// Sends what the composer holds and answers it with `rejected`, until the
/// chat has taken that answer.
fn submit_and_refuse(
    view: &Entity<SpaceportWindow>,
    program: &Program,
    stream: &mut Peer,
    pane: &str,
    cx: &mut VisualTestContext,
) {
    cx.simulate_keystrokes("enter");
    let Some(ClientMessage::Command { id, .. }) = read(stream) else {
        panic!("a prompt")
    };
    send(
        stream,
        &ServerMessage::Ack {
            id,
            rejected: Some(Rejection::NotReady),
        },
    );
    wait_until(|| {
        poll(view, program, cx);
        view.read_with(cx, |view, _| {
            view.chats.pane(pane).is_some_and(|pane| {
                pane.outbox
                    .submissions
                    .iter()
                    .all(|held| held.delivery != Delivery::Pending)
            })
        })
    });
}

#[gpui::test]
fn recalling_an_unconfirmed_prompt_brings_back_its_words_and_files(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, idle(), cx);
    let pane = pane_id(&view, cx);
    attach_file(&view, &pane, cx);
    cx.simulate_input("Keep this prompt");
    submit_and_refuse(&view, &program, &mut stream, &pane, cx);
    // The program refused it, so neither the words nor the files are a draft.
    assert_eq!(draft(&view, cx), "");
    assert!(files(&view, &pane, cx).is_empty());
    // Recalling its words brings the whole prompt back, files and all.
    cx.simulate_keystrokes("up");
    poll(&view, &program, cx);
    assert_eq!(draft(&view, cx), "Keep this prompt");
    assert_eq!(files(&view, &pane, cx), [PathBuf::from("/work/notes.md")]);
    assert!(cx.debug_bounds("chat-attachment-0").is_some());
}

#[gpui::test]
fn a_draft_written_after_a_refusal_keeps_its_place(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, idle(), cx);
    let pane = pane_id(&view, cx);
    attach_file(&view, &pane, cx);
    cx.simulate_input("Keep this prompt");
    submit_and_refuse(&view, &program, &mut stream, &pane, cx);
    // The next draft is the person's own, and recalling an older prompt
    // leaves it alone.
    cx.simulate_input("A newer draft");
    cx.simulate_keystrokes("up");
    poll(&view, &program, cx);
    assert_eq!(draft(&view, cx), "A newer draft");
    assert!(files(&view, &pane, cx).is_empty());
    // The refused prompt is still held, exactly as it was sent.
    let held = view
        .read_with(cx, |view, _| {
            view.chats
                .pane(&pane)
                .unwrap()
                .outbox
                .submissions
                .front()
                .cloned()
        })
        .expect("the refused prompt");
    assert_eq!(held.text, "Keep this prompt");
    assert_eq!(
        held.attachments,
        vec![spaceport_chat_protocol::Attachment {
            path: "/work/notes.md".into()
        }]
    );
}

#[gpui::test]
fn a_draft_survives_its_pane_leaving_and_returning(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = attach_with(&view, &program, idle(), cx);
    let pane = pane_id(&view, cx);
    attach_file(&view, &pane, cx);
    cx.simulate_input("Half a thought");
    // The daemon stops reporting the pane, so its chat leaves the window.
    let snapshot = cx.update(|_, cx| view.update(cx, |view, _| view.live.snapshot.take()));
    poll(&view, &program, cx);
    assert!(view.read_with(cx, |view, _| view.chats.pane(&pane).is_none()));
    // The same pane, program, and conversation come back.
    cx.update(|_, cx| {
        view.update(cx, |view, _| view.live.snapshot = snapshot);
    });
    poll(&view, &program, cx);
    assert_eq!(draft(&view, cx), "Half a thought");
    assert_eq!(files(&view, &pane, cx), [PathBuf::from("/work/notes.md")]);
}
