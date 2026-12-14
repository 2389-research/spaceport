//! A conversation the program trimmed: the boundary above the oldest entry it
//! kept says so, and a conversation whole from its start shows none.

use super::{
    overlay::{attach_with, open, poll},
    *,
};
use crate::{SpaceportWindow, window::MockPeer};
use gpui::{Entity, TestAppContext, VisualTestContext, px};
use spaceport_client::ConnectTarget;

/// The oldest entries of a conversation longer than the transcript's budget.
fn trimmed() -> ServerMessage {
    let mut message = snapshot(
        cursor(1, 0),
        vec![
            agent(1, "An answer from earlier."),
            agent(2, "Another answer from earlier."),
            agent(3, "The answer kept at the top."),
        ],
    );
    if let ServerMessage::Snapshot { transcript, .. } = &mut message {
        transcript.truncated = true;
    }
    message
}

fn redraw(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) {
    view.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
}

/// Opens the chat with `message` and draws it.
fn opened(
    cx: &mut TestAppContext,
    message: ServerMessage,
) -> (Entity<SpaceportWindow>, MockPeer, &mut VisualTestContext) {
    let (view, peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = attach_with(&view, &program, message, cx);
    redraw(&view, cx);
    (view, peer, cx)
}

#[gpui::test]
fn a_trimmed_conversation_says_so_above_the_oldest_entry_it_kept(cx: &mut TestAppContext) {
    let (_view, _peer, cx) = opened(cx, trimmed());
    let boundary = cx
        .debug_bounds("chat-history-boundary")
        .expect("the boundary shows");
    let oldest = cx.debug_bounds("chat-prose").expect("an entry");
    assert!(
        boundary.size.height > px(0.),
        "the boundary takes its own line: {boundary:?}"
    );
    assert!(
        boundary.bottom() <= oldest.top(),
        "the boundary sits above the oldest entry kept: {boundary:?} {oldest:?}"
    );
    let transcript = cx.debug_bounds("chat-transcript").expect("the transcript");
    assert!(
        boundary.top() >= transcript.top() && boundary.bottom() <= transcript.bottom(),
        "the boundary scrolls with the conversation: {boundary:?} {transcript:?}"
    );
}

#[gpui::test]
fn a_conversation_whole_from_its_start_shows_no_boundary(cx: &mut TestAppContext) {
    let (_view, _peer, cx) = opened(
        cx,
        snapshot(
            cursor(1, 0),
            vec![agent(1, "The first thing said."), agent(2, "The answer.")],
        ),
    );
    assert!(
        cx.debug_bounds("chat-history-boundary").is_none(),
        "nothing was dropped, so nothing is stated"
    );
}

#[gpui::test]
fn the_boundary_appears_where_the_oldest_entries_are_dropped(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let entries = (1..=6)
        .map(|id| agent(id, "An answer kept so far."))
        .collect();
    let mut stream = attach_with(&view, &program, snapshot(cursor(1, 0), entries), cx);
    redraw(&view, cx);
    assert!(
        cx.debug_bounds("chat-history-boundary").is_none(),
        "the conversation still starts at its first entry"
    );
    // The program trims the transcript while the reader keeps it open.
    send(
        &mut stream,
        &change(Change::Truncate { before: EntryId(5) }, cursor(1, 1)),
    );
    wait_until(|| {
        poll(&view, &program, cx);
        view.read_with(cx, |view, _| {
            view.chats
                .pane("w1:p1")
                .unwrap()
                .session
                .transcript()
                .entries
                .first()
                .is_some_and(|entry| entry.id == EntryId(5))
        })
    });
    redraw(&view, cx);
    let boundary = cx
        .debug_bounds("chat-history-boundary")
        .expect("the boundary follows the trim");
    let oldest = cx.debug_bounds("chat-prose").expect("an entry");
    assert!(
        boundary.bottom() <= oldest.top(),
        "{boundary:?} above {oldest:?}"
    );
}

#[gpui::test]
fn a_trimmed_conversation_still_opens_at_its_end_and_follows(cx: &mut TestAppContext) {
    let (view, _peer, cx) = opened(cx, trimmed());
    let behind = view.read_with(cx, |view, _| {
        let list = &view.chats.pane("w1:p1").unwrap().list;
        f32::from(list.max_offset_for_scrollbar().y + list.scroll_px_offset_for_scrollbar().y)
    });
    assert!(
        behind <= 1.,
        "the boundary does not stop the list following: {behind}"
    );
    let boundary = cx.debug_bounds("chat-history-boundary").unwrap();
    let oldest = cx.debug_bounds("chat-prose").unwrap();
    assert!(
        boundary.bottom() <= oldest.top(),
        "the oldest entry kept follows the boundary: {boundary:?} {oldest:?}"
    );
}
