//! Every layout shows, under the conversation, that the agent is still on
//! a turn, and stops once the turn ends. A turn the program still calls
//! running shows nothing while it waits on the user.

use super::{
    overlay::{attach_with, open, poll},
    timeline::conversation,
    *,
};
use crate::config::ChatLayoutMode;
use gpui::{Modifiers, TestAppContext};
use spaceport_chat_core::status::Primary;
use spaceport_chat_protocol::{
    Permission, PermissionId, PermissionKind, PermissionOption, Tool, ToolKind, ToolStatus,
};
use spaceport_client::ConnectTarget;
use std::time::Instant;

fn running() -> ServerMessage {
    let mut transcript = Transcript::new("Claude");
    transcript.status = Status::Working;
    transcript.entries = vec![Entry {
        id: EntryId(1),
        kind: EntryKind::User {
            text: "Fix it".into(),
            files: 0,
        },
    }];
    ServerMessage::Snapshot {
        cursor: cursor(1, 0),
        transcript: Box::new(transcript),
    }
}

#[gpui::test]
fn every_layout_shows_the_agent_working(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = attach_with(&view, &program, running(), cx);
    for &layout in ChatLayoutMode::ALL {
        view.update(cx, |view, cx| {
            view.set_chat_layout_with(layout, |_| Ok(()), cx)
        });
        poll(&view, &program, cx);
        // iMessage says it its own way, as Messages does.
        let sign = if layout == ChatLayoutMode::IMessage {
            "chat-typing"
        } else {
            "chat-working"
        };
        let working = cx
            .debug_bounds(sign)
            .unwrap_or_else(|| panic!("{layout:?}"));
        let composer = cx.debug_bounds("chat-composer").unwrap();
        assert!(
            working.bottom() <= composer.top(),
            "{layout:?}: above the composer"
        );
    }
}

#[gpui::test]
fn the_sign_is_gone_between_turns(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = attach_with(&view, &program, conversation(false), cx);
    for &layout in ChatLayoutMode::ALL {
        view.update(cx, |view, cx| {
            view.set_chat_layout_with(layout, |_| Ok(()), cx)
        });
        poll(&view, &program, cx);
        assert!(cx.debug_bounds("chat-working").is_none(), "{layout:?}");
        assert!(cx.debug_bounds("chat-typing").is_none(), "{layout:?}");
    }
}

fn running_steps(count: u64) -> ServerMessage {
    let mut transcript = Transcript::new("Claude");
    transcript.status = Status::Working;
    transcript.entries = (1..=count)
        .map(|id| Entry {
            id: EntryId(id),
            kind: EntryKind::Tool(Tool {
                call_id: format!("call-{id}"),
                content: Vec::new(),
                kind: ToolKind::Execute,
                locations: Vec::new(),
                parent: None,
                started_ms: None,
                status: ToolStatus::InProgress,
                title: "sed -i one\nsed -i two".into(),
                detail: None,
            }),
        })
        .collect();
    ServerMessage::Snapshot {
        cursor: cursor(1, 0),
        transcript: Box::new(transcript),
    }
}

#[gpui::test]
fn the_row_opens_and_closes_the_steps_in_full(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = attach_with(&view, &program, running_steps(1), cx);
    assert!(cx.debug_bounds("chat-steps").is_none());
    let row = cx.debug_bounds("chat-working").unwrap();
    cx.simulate_click(row.center(), Modifiers::default());
    // Once it has grown all the way in: the time is read before the frame
    // is drawn, so the frame checked is one drawn after the growth ended.
    let opened = Instant::now();
    wait_until(|| {
        let grown = opened.elapsed() > crate::motion::ENTER * 2;
        poll(&view, &program, cx);
        grown && cx.debug_bounds("chat-step-0").is_some()
    });
    let step = cx.debug_bounds("chat-step-0").unwrap();
    assert!(
        step.size.height > row.size.height,
        "both lines of the command show"
    );
    let composer = cx.debug_bounds("chat-composer").unwrap();
    assert!(step.bottom() <= composer.top());
    assert!(cx.debug_bounds("chat-steps-hidden").is_none());
    let row = cx.debug_bounds("chat-working").unwrap();
    cx.simulate_click(row.center(), Modifiers::default());
    wait_until(|| {
        poll(&view, &program, cx);
        cx.debug_bounds("chat-steps").is_none()
    });
}

#[gpui::test]
fn the_list_says_when_it_has_no_room_for_every_step(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = attach_with(&view, &program, running_steps(40), cx);
    let row = cx.debug_bounds("chat-working").unwrap();
    cx.simulate_click(row.center(), Modifiers::default());
    wait_until(|| {
        poll(&view, &program, cx);
        cx.debug_bounds("chat-steps-hidden").is_some()
    });
}

/// A turn the program still reports running waits on the user: the permission
/// is what the chat shows, in the header and everywhere a working sign would
/// be.
fn waiting_on_a_permission() -> ServerMessage {
    let mut transcript = Transcript::new("Claude");
    transcript.status = Status::Working;
    transcript.entries = vec![Entry {
        id: EntryId(1),
        kind: EntryKind::User {
            text: "Run the tests".into(),
            files: 0,
        },
    }];
    transcript.permissions = vec![Permission {
        call_id: None,
        id: PermissionId(1),
        options: vec![PermissionOption {
            id: "allow".into(),
            kind: PermissionKind::AllowOnce,
            name: "Allow".into(),
        }],
        title: "Run the tests?".into(),
    }];
    ServerMessage::Snapshot {
        cursor: cursor(1, 0),
        transcript: Box::new(transcript),
    }
}

fn primary(
    view: &gpui::Entity<crate::SpaceportWindow>,
    cx: &mut gpui::VisualTestContext,
) -> Primary {
    view.read_with(cx, |view, _| {
        view.chat_primary(view.chats.pane("w1:p1").unwrap())
    })
}

/// The header's status text, without the isolation marks a localized value
/// carries.
fn header_status(
    view: &gpui::Entity<crate::SpaceportWindow>,
    cx: &mut gpui::VisualTestContext,
) -> String {
    view.read_with(cx, |view, _| {
        let pane = view.chats.pane("w1:p1").unwrap();
        view::status_text(&view.chat_primary(pane), pane.session.transcript().turn)
            .replace(['\u{2068}', '\u{2069}'], "")
    })
}

#[gpui::test]
fn a_pending_permission_is_the_status_over_a_running_turn(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = attach_with(&view, &program, waiting_on_a_permission(), cx);
    poll(&view, &program, cx);
    assert_eq!(primary(&view, cx), Primary::NeedsAnswer);
    assert_eq!(header_status(&view, cx), "Needs input");
    // The permission is drawn, and no layout says the agent is still thinking.
    assert!(cx.debug_bounds("chat-permission").is_some());
    for &layout in ChatLayoutMode::ALL {
        view.update(cx, |view, cx| {
            view.set_chat_layout_with(layout, |_| Ok(()), cx)
        });
        poll(&view, &program, cx);
        assert!(
            cx.debug_bounds("chat-working").is_none(),
            "{layout:?}: a turn waiting on the user is not working"
        );
        assert!(cx.debug_bounds("chat-typing").is_none(), "{layout:?}");
    }
}

#[gpui::test]
fn a_stop_the_program_has_not_answered_is_the_status(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = attach_with(&view, &program, running(), cx);
    poll(&view, &program, cx);
    assert_eq!(primary(&view, cx), Primary::Working);
    assert!(cx.debug_bounds("chat-working").is_some());
    let stop = cx.debug_bounds("chat-stop").unwrap();
    cx.simulate_click(stop.center(), Modifiers::default());
    poll(&view, &program, cx);
    assert_eq!(primary(&view, cx), Primary::Stopping);
    assert_eq!(header_status(&view, cx), "Stopping");
    assert!(
        cx.debug_bounds("chat-working").is_none(),
        "a turn being ended is not working"
    );
}

/// A connection that ends keeps the last execution state the program reported;
/// only the freshness changes, and it is said apart from the status.
#[gpui::test]
fn a_lost_connection_keeps_the_running_turn(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let stream = attach_with(&view, &program, running(), cx);
    poll(&view, &program, cx);
    assert_eq!(header_status(&view, cx), "Working");
    assert!(cx.debug_bounds("chat-reconnecting").is_none());
    drop(stream);
    wait_until(|| {
        poll(&view, &program, cx);
        !view.read_with(cx, |view, _| view.chats.pane("w1:p1").unwrap().attached())
    });
    assert!(cx.debug_bounds("chat-reconnecting").is_some());
    assert_eq!(
        primary(&view, cx),
        Primary::Working,
        "the last execution state stays"
    );
    assert_eq!(header_status(&view, cx), "Working");
    assert!(cx.debug_bounds("chat-working").is_some());
}

/// Every status the header can write: what needs the user first, then the
/// turn, then how the program settled.
#[::std::prelude::v1::test]
fn the_header_names_every_status() {
    for (primary, label) in [
        (Primary::NeedsAnswer, "Needs input"),
        (Primary::Stopping, "Stopping"),
        (Primary::Working, "Working"),
        (Primary::Settled(Status::Starting), "Starting"),
        (Primary::Settled(Status::Idle), "Idle"),
        (
            Primary::Settled(Status::Failed {
                message: "no answer".into(),
            }),
            "Failed",
        ),
        (
            Primary::Settled(Status::Exited {
                message: "gone".into(),
                restarts: true,
            }),
            "Exited",
        ),
    ] {
        assert_eq!(
            view::status_text(&primary, None).replace(['\u{2068}', '\u{2069}'], ""),
            label,
            "{primary:?}"
        );
    }
}
