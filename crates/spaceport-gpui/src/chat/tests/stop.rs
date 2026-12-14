//! The composer's round buttons: Stop while the agent works, kept beside
//! Send once something is written, so stopping never costs the draft and
//! sending never costs the stop.

use super::{
    overlay::{attach_with, open, poll},
    *,
};
use crate::chat::chats::ComposerButtons;
use gpui::{Modifiers, TestAppContext};
use spaceport_chat_protocol::Command;
use spaceport_client::ConnectTarget;

fn working() -> ServerMessage {
    let mut transcript = Transcript::new("Claude");
    transcript.status = Status::Working;
    transcript.entries = vec![agent(1, "Thinking.")];
    ServerMessage::Snapshot {
        cursor: cursor(1, 0),
        transcript: Box::new(transcript),
    }
}

fn buttons(
    view: &gpui::Entity<crate::SpaceportWindow>,
    cx: &mut gpui::VisualTestContext,
) -> ComposerButtons {
    view.read_with(cx, |view, _| view.chats.panes().next().unwrap().buttons)
}

fn next_command(stream: &mut Peer) -> Command {
    match read(stream) {
        Some(ClientMessage::Command { command, .. }) => command,
        other => panic!("a command, got {other:?}"),
    }
}

#[gpui::test]
fn the_stop_button_stops_a_running_turn(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, working(), cx);
    poll(&view, &program, cx);
    assert!(cx.debug_bounds("chat-send").is_none());
    let stop = cx.debug_bounds("chat-stop").unwrap();
    cx.simulate_click(stop.center(), Modifiers::default());
    assert_eq!(next_command(&mut stream), Command::Stop);
}

#[gpui::test]
fn a_draft_keeps_both_stop_and_send(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, working(), cx);
    poll(&view, &program, cx);
    assert!(cx.debug_bounds("chat-stop").is_some());

    cx.simulate_input("next");
    poll(&view, &program, cx);
    // Stopping stays reachable, and the draft stays written.
    assert!(cx.debug_bounds("chat-stop").is_some());
    assert!(cx.debug_bounds("chat-send").is_some());
    assert_eq!(
        buttons(&view, cx),
        ComposerButtons {
            can_send: true,
            show_send: true,
            show_stop: true,
        }
    );

    // Sending queues the draft behind the running turn.
    let send = cx.debug_bounds("chat-send").unwrap();
    cx.simulate_click(send.center(), Modifiers::default());
    match next_command(&mut stream) {
        Command::Prompt { text, .. } => assert_eq!(text, "next"),
        other => panic!("the prompt, got {other:?}"),
    }

    // Taking text back, or stopping, leaves Stop where it was.
    cx.simulate_input("more");
    poll(&view, &program, cx);
    let stop = cx.debug_bounds("chat-stop").unwrap();
    cx.simulate_click(stop.center(), Modifiers::default());
    assert_eq!(next_command(&mut stream), Command::Stop);
}

#[gpui::test]
fn send_stays_off_until_something_is_written(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut idle = Transcript::new("Claude");
    idle.status = Status::Idle;
    let snapshot = ServerMessage::Snapshot {
        cursor: cursor(1, 0),
        transcript: Box::new(idle),
    };
    let mut stream = attach_with(&view, &program, snapshot, cx);
    poll(&view, &program, cx);
    assert_eq!(
        buttons(&view, cx),
        ComposerButtons {
            can_send: false,
            show_send: true,
            show_stop: false,
        }
    );
    assert!(cx.debug_bounds("chat-stop").is_none());
    // Blank text is nothing to send either.
    cx.simulate_input("  ");
    poll(&view, &program, cx);
    assert!(!buttons(&view, cx).can_send);
    let send = cx.debug_bounds("chat-send").unwrap();
    cx.simulate_click(send.center(), Modifiers::default());

    cx.simulate_input("hi");
    poll(&view, &program, cx);
    assert!(buttons(&view, cx).can_send);
    cx.simulate_click(send.center(), Modifiers::default());
    // The first command the program sees is the written prompt, so the
    // click while off sent nothing.
    match next_command(&mut stream) {
        Command::Prompt { text, .. } => assert_eq!(text.trim(), "hi"),
        other => panic!("the prompt, got {other:?}"),
    }
}
