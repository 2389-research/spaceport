//! A queue that a stop or a sign-in holds: what the chat says about it, and
//! the buttons that resume it, drop one prompt, or drop them all.

use super::{
    overlay::{attach_with, open, poll},
    view, *,
};
use crate::chat::Refusal;
use gpui::{Modifiers, TestAppContext};
use spaceport_chat_core::status::Primary;
use spaceport_chat_protocol::{Command, CommandId, QueueHold, Queued, Rejection};
use spaceport_client::ConnectTarget;

/// A queued prompt with a stable ID, so a test can name the one it removes.
fn queued(id: u128, text: &str) -> Queued {
    Queued {
        attachments: Vec::new(),
        id: CommandId(uuid::Uuid::from_u128(id)),
        text: text.to_owned(),
    }
}

/// The two prompts waiting behind the running turn.
fn waiting() -> Vec<Queued> {
    vec![queued(1, "first waiting"), queued(2, "second waiting")]
}

/// A chat whose turn runs with `queued` prompts behind it.
fn running(queued: Vec<Queued>) -> ServerMessage {
    let mut transcript = Transcript::new("Claude");
    transcript.status = Status::Working;
    transcript.entries = vec![agent(1, "Thinking.")];
    transcript.queued = queued;
    ServerMessage::Snapshot {
        cursor: cursor(1, 0),
        transcript: Box::new(transcript),
    }
}

/// A settled chat holding `queued` prompts for `hold`, as of `at`.
fn holding(hold: QueueHold, at: Cursor, queued: Vec<Queued>) -> ServerMessage {
    let mut transcript = Transcript::new("Claude");
    transcript.status = Status::Idle;
    transcript.hold = Some(hold);
    transcript.queued = queued;
    ServerMessage::Snapshot {
        cursor: at,
        transcript: Box::new(transcript),
    }
}

/// A chat that holds one queued prompt for `hold`.
fn held(hold: QueueHold) -> ServerMessage {
    holding(hold, cursor(1, 0), vec![queued(1, "next")])
}

/// What the chat's composer holds, as a person reads it.
fn draft(view: &gpui::Entity<crate::SpaceportWindow>, cx: &mut gpui::VisualTestContext) -> String {
    view.read_with(cx, |view, cx| {
        view.chats
            .panes()
            .next()
            .and_then(|pane| pane.composer.clone())
            .map(|input| input.read(cx).text().to_owned())
            .unwrap_or_default()
    })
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
    poll(&view, &program, cx);
    // Clearing a held queue asks once more, naming what it would drop, so a
    // stray click on a sign-in hold does not take the prompts with it.
    assert!(cx.debug_bounds("chat-queue-clear").is_none());
    assert!(cx.debug_bounds("chat-queue-clear-keep").is_some());
    let confirm = cx.debug_bounds("chat-queue-clear-confirm").unwrap();
    cx.simulate_click(confirm.center(), Modifiers::default());
    assert_eq!(next_command(&mut stream), Command::ClearQueue);
}

/// A hold with nothing waiting offers Resume alone: there is no queue to
/// drop, and a Clear button would say otherwise.
#[gpui::test]
fn a_hold_with_nothing_queued_offers_only_resume(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(
        &view,
        &program,
        holding(QueueHold::Stopped, cursor(1, 0), Vec::new()),
        cx,
    );
    poll(&view, &program, cx);
    assert!(cx.debug_bounds("chat-queue-hold").is_some());
    assert!(cx.debug_bounds("chat-queue-clear").is_none());
    let resume = cx.debug_bounds("chat-queue-resume").unwrap();
    cx.simulate_click(resume.center(), Modifiers::default());
    assert_eq!(next_command(&mut stream), Command::ResumeQueue);
}

/// Stopping keeps both the draft and every queued prompt, and Resume sends
/// one command for the queue rather than replaying what waits in it.
#[gpui::test]
fn stopping_keeps_the_draft_and_both_queued_prompts(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, running(waiting()), cx);
    poll(&view, &program, cx);
    cx.simulate_input("hold this draft");
    poll(&view, &program, cx);
    assert!(cx.debug_bounds("chat-unqueue-0").is_some());
    assert!(cx.debug_bounds("chat-unqueue-1").is_some());
    let stop = cx.debug_bounds("chat-stop").unwrap();
    cx.simulate_click(stop.center(), Modifiers::default());
    assert_eq!(next_command(&mut stream), Command::Stop);
    assert_eq!(
        draft(&view, cx),
        "hold this draft",
        "stopping never costs the draft"
    );
    // The program holds the queue, which the view says and still lists whole.
    send(
        &mut stream,
        &holding(QueueHold::Stopped, cursor(1, 1), waiting()),
    );
    wait_until(|| {
        poll(&view, &program, cx);
        cx.debug_bounds("chat-queue-hold").is_some()
    });
    assert!(cx.debug_bounds("chat-unqueue-1").is_some());
    let resume = cx.debug_bounds("chat-queue-resume").unwrap();
    cx.simulate_click(resume.center(), Modifiers::default());
    assert_eq!(next_command(&mut stream), Command::ResumeQueue);
}

/// Escape is the keyboard's Stop: the turn ends, and both the draft and the
/// queued prompts stay exactly where they were.
#[gpui::test]
fn escape_stops_the_turn_and_keeps_the_draft_and_the_queue(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, running(waiting()), cx);
    poll(&view, &program, cx);
    cx.simulate_input("keep me");
    cx.simulate_keystrokes("escape");
    assert_eq!(next_command(&mut stream), Command::Stop);
    assert_eq!(draft(&view, cx), "keep me");
    poll(&view, &program, cx);
    assert!(
        cx.debug_bounds("chat-unqueue-1").is_some(),
        "both prompts still wait"
    );
}

/// One prompt's own remove button withdraws that prompt alone: it is not an
/// interruption, and it leaves the rest of the queue and the turn alone.
#[gpui::test]
fn removing_one_queued_prompt_withdraws_only_that_prompt(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, running(waiting()), cx);
    poll(&view, &program, cx);
    let remove = cx.debug_bounds("chat-unqueue-0").unwrap();
    cx.simulate_click(remove.center(), Modifiers::default());
    assert_eq!(
        next_command(&mut stream),
        Command::Unqueue {
            id: CommandId(uuid::Uuid::from_u128(1)),
        }
    );
    assert!(
        cx.debug_bounds("chat-stop").is_some(),
        "the turn still runs"
    );
}

/// Arming Clear and then keeping the queue sends nothing at all: the click
/// that keeps it is an answer to the first, not a command.
#[gpui::test]
fn keeping_an_armed_queue_sends_nothing(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, held(QueueHold::Stopped), cx);
    poll(&view, &program, cx);
    let clear = cx.debug_bounds("chat-queue-clear").unwrap();
    cx.simulate_click(clear.center(), Modifiers::default());
    poll(&view, &program, cx);
    let keep = cx.debug_bounds("chat-queue-clear-keep").unwrap();
    cx.simulate_click(keep.center(), Modifiers::default());
    poll(&view, &program, cx);
    assert!(cx.debug_bounds("chat-queue-clear").is_some());
    // The first command the program reads is the one asked for after this,
    // so neither click reached it.
    let remove = cx.debug_bounds("chat-unqueue-0").unwrap();
    cx.simulate_click(remove.center(), Modifiers::default());
    assert_eq!(
        next_command(&mut stream),
        Command::Unqueue {
            id: CommandId(uuid::Uuid::from_u128(1)),
        }
    );
}

/// An older program knows no Stop, so it refuses it. The app shows that
/// refusal and never falls back to `Cancel`, which would drop the queue.
#[gpui::test]
fn an_older_program_refuses_stop_without_ending_the_queue(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, running(waiting()), cx);
    poll(&view, &program, cx);
    let stop = cx.debug_bounds("chat-stop").unwrap();
    cx.simulate_click(stop.center(), Modifiers::default());
    let Some(ClientMessage::Command { command, id }) = read(&mut stream) else {
        panic!("a stop")
    };
    assert_eq!(command, Command::Stop);
    send(
        &mut stream,
        &ServerMessage::Ack {
            id,
            rejected: Some(Rejection::Unsupported),
        },
    );
    wait_until(|| {
        poll(&view, &program, cx);
        view.read_with(cx, |view, _| {
            view.chats.panes().next().unwrap().session.rejection()
                == Some(Refusal::Remote(Rejection::Unsupported))
        })
    });
    assert!(cx.debug_bounds("chat-problem").is_some());
    // The next command the program reads is the user's own: were the app
    // substituting `Cancel`, it would come first.
    cx.simulate_input("still here");
    cx.simulate_keystrokes("enter");
    assert!(
        matches!(next_command(&mut stream), Command::Prompt { text, .. } if text == "still here")
    );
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
