//! A queue that a stop or a sign-in holds: what the chat says about it, and
//! the buttons that resume it or drop it.

use super::{
    overlay::{attach_with, open, poll},
    view, *,
};
use gpui::{Modifiers, TestAppContext};
use spaceport_chat_core::status::Primary;
use spaceport_chat_protocol::{Command, CommandId, QueueHold, Queued};
use spaceport_client::ConnectTarget;

/// A chat that holds one queued prompt for `hold`.
fn held(hold: QueueHold) -> ServerMessage {
    let mut transcript = Transcript::new("Claude");
    transcript.status = Status::Idle;
    transcript.hold = Some(hold);
    transcript.queued = vec![Queued {
        attachments: Vec::new(),
        id: CommandId::random(),
        text: "next".to_owned(),
    }];
    ServerMessage::Snapshot {
        cursor: cursor(1, 0),
        transcript: Box::new(transcript),
    }
}

fn next_command(stream: &mut Peer) -> Command {
    match read(stream) {
        Some(ClientMessage::Command { command, .. }) => command,
        other => panic!("a command, got {other:?}"),
    }
}

#[gpui::test]
fn a_stopped_queue_says_paused_and_resumes(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, held(QueueHold::Stopped), cx);
    poll(&view, &program, cx);
    assert!(cx.debug_bounds("chat-queue-hold").is_some());
    assert!(
        cx.debug_bounds("chat-unqueue-0").is_some(),
        "one prompt waits"
    );
    let resume = cx.debug_bounds("chat-queue-resume").unwrap();
    cx.simulate_click(resume.center(), Modifiers::default());
    assert_eq!(next_command(&mut stream), Command::ResumeQueue);
}

#[gpui::test]
fn a_signed_out_agent_says_why_and_clears_the_queue(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, held(QueueHold::SignIn), cx);
    poll(&view, &program, cx);
    assert!(cx.debug_bounds("chat-queue-hold").is_some());
    let clear = cx.debug_bounds("chat-queue-clear").unwrap();
    cx.simulate_click(clear.center(), Modifiers::default());
    assert_eq!(next_command(&mut stream), Command::ClearQueue);
}

#[::std::prelude::v1::test]
fn a_turn_a_client_stopped_reads_as_stopping_until_it_settles() {
    let mut transcript = Transcript::new("Claude");
    transcript.status = Status::Working;
    transcript.hold = Some(QueueHold::Stopped);
    let primary = Primary::of(&transcript, false, false);
    assert_eq!(view::status_text(&primary, transcript.turn), "Stopping");
    transcript.status = Status::Idle;
    let primary = Primary::of(&transcript, false, false);
    assert_eq!(view::status_text(&primary, transcript.turn), "Idle");
}
