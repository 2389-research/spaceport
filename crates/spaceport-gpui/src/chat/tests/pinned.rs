//! The prompt pinned over the conversation: there once it scrolls away, in
//! every layout, and one click from the prompt itself.

use super::{
    overlay::{attach_with, open, poll},
    *,
};
use crate::{SpaceportWindow, config::ChatLayoutMode};
use gpui::{Entity, ListOffset, Modifiers, TestAppContext, VisualTestContext, px};
use spaceport_client::ConnectTarget;

fn redraw(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) {
    view.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
}

/// A prompt, then a reply too long for the window.
fn opened(view: &Entity<SpaceportWindow>, program: &Program, cx: &mut VisualTestContext) -> Peer {
    let entries = std::iter::once(prompt(1, "Why does the sidebar flicker?"))
        .chain((2..=40).map(|id| agent(id, "A line of the reply.")))
        .collect();
    let stream = attach_with(view, program, snapshot(cursor(1, 0), entries), cx);
    redraw(view, cx);
    stream
}

fn prompt(id: u64, text: &str) -> Entry {
    Entry {
        id: EntryId(id),
        kind: EntryKind::User {
            text: text.into(),
            files: 0,
        },
    }
}

/// Two turns, each too long for the window.
fn two_turns(
    view: &Entity<SpaceportWindow>,
    program: &Program,
    cx: &mut VisualTestContext,
) -> Peer {
    let entries = std::iter::once(prompt(1, "Why does the sidebar flicker?"))
        .chain((2..=20).map(|id| agent(id, "A line of the first reply.")))
        .chain(std::iter::once(prompt(21, "And the turn after it?")))
        .chain((22..=40).map(|id| agent(id, "A line of the second reply.")))
        .collect();
    let stream = attach_with(view, program, snapshot(cursor(1, 0), entries), cx);
    redraw(view, cx);
    stream
}

/// What the pin reads: whether the last layout left the list at its end.
fn following(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> bool {
    view.read_with(cx, |view, _| {
        view.chats.pane("w1:p1").unwrap().glide.following()
    })
}

/// Whether a scroll still waits on the layout to judge it.
fn stopped(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> bool {
    view.read_with(cx, |view, _| {
        view.chats.pane("w1:p1").unwrap().glide.stopped()
    })
}

#[gpui::test]
fn every_layout_pins_the_prompt_it_scrolled_past(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = opened(&view, &program, cx);
    for &mode in ChatLayoutMode::ALL {
        view.update(cx, |view, cx| {
            view.set_chat_layout_with(mode, |_| Ok(()), cx)
        });
        poll(&view, &program, cx);
        redraw(&view, cx);
        assert!(cx.debug_bounds("chat-pinned").is_some(), "{mode:?}");
        assert!(cx.debug_bounds("chat-pinned-text").is_some(), "{mode:?}");
    }
}

#[gpui::test]
fn the_pin_sits_on_top_of_the_list(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = opened(&view, &program, cx);
    let pin = cx.debug_bounds("chat-pinned").unwrap();
    let list = view.read_with(cx, |view, _| {
        view.chats.pane("w1:p1").unwrap().list.viewport_bounds()
    });
    assert!(pin.top() <= list.top());
    assert_eq!(pin.size.width, list.size.width);
}

#[gpui::test]
fn clicking_the_pin_goes_to_the_prompt_and_the_pin_leaves(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = opened(&view, &program, cx);

    let pin = cx.debug_bounds("chat-pinned").unwrap();
    cx.simulate_click(pin.center(), Modifiers::default());
    redraw(&view, cx);

    let top = view.read_with(cx, |view, _| {
        view.chats.pane("w1:p1").unwrap().list.logical_scroll_top()
    });
    assert_eq!(top.item_ix, 0);
    assert!(cx.debug_bounds("chat-pinned").is_none());
}

#[gpui::test]
fn a_short_chat_shows_no_pin(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = attach_with(&view, &program, timeline::conversation(false), cx);
    redraw(&view, cx);
    assert!(cx.debug_bounds("chat-pinned").is_none());
}

#[gpui::test]
fn a_scroll_at_the_end_leaves_the_pin_where_it_was(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = opened(&view, &program, cx);
    assert!(following(&view, cx), "opens at its end");
    assert!(cx.debug_bounds("chat-pinned").is_some());

    // Asking for the end again, as End does while already there: the scroll
    // waits on the layout, while following as it stands has left the end.
    let (pending, reads) = view.update(cx, |view, cx| {
        let pane = view.chats.pane_mut("w1:p1").unwrap();
        pane.list.scroll_to(ListOffset {
            item_ix: pane.list.item_count(),
            offset_in_item: px(0.),
        });
        pane.glide.user_scrolled();
        let state = (pane.glide.stopped(), pane.glide.following());
        cx.notify();
        state
    });
    assert!(pending, "the layout has still to judge it");
    assert!(reads, "so the pin keeps the last layout's");

    redraw(&view, cx);
    assert!(!stopped(&view, cx) && following(&view, cx), "still its end");
    assert!(
        cx.debug_bounds("chat-pinned").is_some(),
        "and the pin stays"
    );
}

#[gpui::test]
fn paging_up_with_text_selected_pins_the_turn_being_read(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = two_turns(&view, &program, cx);
    assert!(following(&view, cx), "opens at its end");
    assert!(cx.debug_bounds("chat-pinned").is_some());

    // A selection holds the list, so the scroll Home makes stays unsettled
    // and the list still follows; the pin reads the turn at the top anyway.
    view.update(cx, |view, cx| {
        let pane = view.chats.pane_mut("w1:p1").unwrap();
        pane.selection.select_all(pane.prepared.text());
        pane.list.scroll_to(ListOffset {
            item_ix: 0,
            offset_in_item: px(0.),
        });
        pane.glide.user_scrolled();
        cx.notify();
    });
    redraw(&view, cx);
    assert!(!following(&view, cx), "the pin reads the turn being read");
    assert!(
        cx.debug_bounds("chat-pinned").is_none(),
        "a prompt at the very top of the list needs no pin"
    );
}
