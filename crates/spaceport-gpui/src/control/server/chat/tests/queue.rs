// ABOUTME: Checks `chat stop`, `chat resume`, and `chat clear-queue` against an attached chat.
// ABOUTME: Each hands the program its own command, so no older program sees `Cancel`.
use super::*;
use crate::chat::tests::{Peer, core_panes::attached};
use spaceport_chat_protocol::{ClientMessage, Command, read_frame};

/// What the command line puts in `Caller.pane_id` inside a herdr-core
/// terminal: `HC_TERMINAL_ID`, that terminal's address.
fn core_caller(pane: &str) -> Caller {
    Caller {
        pane_id: Some(pane.into()),
        ..Caller::default()
    }
}

/// The next command the program reads.
fn next_command(stream: &mut Peer) -> Command {
    match read_frame(stream) {
        Ok(Some(ClientMessage::Command { command, .. })) => command,
        other => panic!("a command, got {other:?}"),
    }
}

#[gpui::test]
fn a_queue_request_reaches_the_program_as_its_own_command(cx: &mut gpui::TestAppContext) {
    let (_view, mut stream, _program, cx) = attached(cx);
    // The pane is named as `chat status` prints it: a herdr-core chat's key.
    let pane = Some("core:t1".to_owned());
    for (op, command) in [
        (ChatOp::Stop { pane: pane.clone() }, Command::Stop),
        (
            ChatOp::ResumeQueue { pane: pane.clone() },
            Command::ResumeQueue,
        ),
        (
            ChatOp::ClearQueue { pane: pane.clone() },
            Command::ClearQueue,
        ),
    ] {
        let response = cx.cx.update(|cx| {
            serve(
                Call {
                    caller: core_caller("t1"),
                    op: op.clone(),
                },
                cx,
            )
        });
        assert_eq!(next_command(&mut stream), command, "{op:?}");
        assert!(
            matches!(response, Response::Done { ref message } if message.starts_with("Asked the chat in core:t1")),
            "{op:?} answered {response:?}"
        );
    }
}
