//! A read-only pane that is not a discovered agent, such as a
//! `[chat.mirrors]` entry, takes its status from the daemon too. An observed
//! agent's own question stays in its terminal, and the daemon's blocked report
//! is the attention the chat shows for it.

use super::terminal_input::observed;
use super::{
    overlay::{attach_with, open, poll},
    *,
};
use gpui::TestAppContext;
use spaceport_chat_core::status::Primary;
use spaceport_client::{ConnectTarget, protocol::AgentStatus};
use std::sync::Arc;

#[gpui::test]
fn a_mirrored_pane_follows_the_daemons_agent_status(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut transcript = snapshot(cursor(1, 0), vec![agent(1, "Mirrored")]);
    if let ServerMessage::Snapshot { transcript, .. } = &mut transcript {
        transcript.read_only = true;
        transcript.status = Status::Starting;
    }
    let _stream = attach_with(&view, &program, transcript, cx);
    let status = |view: &gpui::Entity<crate::SpaceportWindow>, cx: &mut gpui::VisualTestContext| {
        view.read_with(cx, |view, _| {
            let pane = view.chats.pane("w1:p1").unwrap();
            assert!(matches!(pane.target.source, Source::Program(_)));
            pane.session.transcript().status.clone()
        })
    };
    for (reported, expected) in [
        (AgentStatus::Working, Status::Working),
        (AgentStatus::Idle, Status::Idle),
    ] {
        view.update(cx, |view, _| {
            let snapshot = Arc::make_mut(view.live.snapshot.as_mut().unwrap());
            snapshot.agents[0].agent_status = reported;
        });
        poll(&view, &program, cx);
        assert_eq!(status(&view, cx), expected);
    }
}

/// What the window keeps of an observed agent's report: the daemon's own
/// status, and the transcript status it reads from it, which an observed
/// pane's mirrored transcript cannot say for itself.
fn report(
    view: &gpui::Entity<crate::SpaceportWindow>,
    cx: &mut gpui::VisualTestContext,
    reported: AgentStatus,
    status: Status,
) {
    view.update(cx, |view, _| {
        let pane = view.chats.pane_mut("w1:p1").unwrap();
        pane.session.set_observed_status(status);
        let snapshot = Arc::make_mut(view.live.snapshot.as_mut().unwrap());
        snapshot.agents[0].agent_status = reported;
    });
    cx.update(|window, cx| {
        crate::sidebar::layout_tests::full_draw(window, cx).clear(cx);
    });
}

#[gpui::test]
fn an_observed_agent_waiting_in_its_terminal_is_the_attention(cx: &mut TestAppContext) {
    let (view, _peer, _program, _stream, cx) = observed(cx);
    let primary = |view: &gpui::Entity<crate::SpaceportWindow>,
                   cx: &mut gpui::VisualTestContext| {
        view.read_with(cx, |view, _| {
            let pane = view.chats.pane("w1:p1").unwrap();
            assert!(matches!(pane.target.source, Source::Observed(_)));
            view.chat_primary(pane)
        })
    };
    report(&view, cx, AgentStatus::Working, Status::Working);
    assert_eq!(primary(&view, cx), Primary::Working);
    assert!(cx.debug_bounds("chat-working").is_some());
    // The question is in the agent's own terminal, so the daemon's blocked
    // report is what the chat says instead of working.
    report(&view, cx, AgentStatus::Blocked, Status::Working);
    assert_eq!(primary(&view, cx), Primary::NeedsAnswer);
    assert!(
        cx.debug_bounds("chat-working").is_none(),
        "an agent waiting on its terminal is not working"
    );
    report(&view, cx, AgentStatus::Idle, Status::Idle);
    assert_eq!(primary(&view, cx), Primary::Settled(Status::Idle));
    assert!(cx.debug_bounds("chat-working").is_none());
}
