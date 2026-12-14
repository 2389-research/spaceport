//! Where the reader is in a long conversation: a held selection keeps the
//! place while a reply streams, the keys move it, and a screen reader is told
//! what the region and its controls are.

use super::{
    overlay::{attach_with, open, poll},
    *,
};
use crate::i18n::fl;
use crate::{SpaceportWindow, window::MockPeer};
use gpui::{Entity, Pixels, TestAppContext, VisualTestContext};
use spaceport_client::ConnectTarget;

/// A conversation taller than the list, so a place in it can be held.
const REPLY: &str = "A line of an earlier reply.";

fn redraw(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) {
    view.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
}

/// How far the list's top is above its end, in pixels.
fn behind(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> f32 {
    view.read_with(cx, |view, _| {
        let list = &view.chats.pane("w1:p1").unwrap().list;
        f32::from(list.max_offset_for_scrollbar().y + list.scroll_px_offset_for_scrollbar().y)
    })
}

/// Where the list's top is, in pixels.
fn top(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> Pixels {
    view.read_with(cx, |view, _| {
        view.chats
            .pane("w1:p1")
            .unwrap()
            .list
            .scroll_px_offset_for_scrollbar()
            .y
    })
}

/// Gives the reader the keyboard, as a click on its text does.
fn focus_reader(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            let focus = view
                .chats
                .pane_mut("w1:p1")
                .unwrap()
                .text_focus
                .get_or_insert_with(|| cx.focus_handle())
                .clone();
            window.focus(&focus, cx);
        });
    });
    cx.run_until_parked();
}

/// A wheel scroll of `delta` pixels over the chat: down is toward the end, as
/// the platform sends it.
fn wheel(delta: f32, cx: &mut VisualTestContext) {
    let chat = cx.debug_bounds("chat-view").unwrap();
    cx.simulate_event(gpui::ScrollEvent {
        position: chat.center(),
        delta: gpui::ScrollDelta::Pixels(gpui::point(gpui::px(0.), gpui::px(delta))),
        ..Default::default()
    });
}

/// Opens a conversation of `entries` replies and draws it at its end.
fn opened(
    cx: &mut TestAppContext,
    entries: u64,
) -> (
    Entity<SpaceportWindow>,
    MockPeer,
    Program,
    Peer,
    &mut VisualTestContext,
) {
    let (view, peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let entries = (1..=entries).map(|id| agent(id, REPLY)).collect();
    let stream = attach_with(&view, &program, snapshot(cursor(1, 0), entries), cx);
    redraw(&view, cx);
    assert!(behind(&view, cx) <= 1., "opens at its end");
    (view, peer, program, stream, cx)
}

#[gpui::test]
fn a_held_selection_keeps_the_reader_place_while_a_reply_streams(cx: &mut TestAppContext) {
    let (view, _peer, program, mut stream, cx) = opened(cx, 40);
    // The reader scrolls back and holds a selection over what they are
    // reading.
    wheel(200., cx);
    redraw(&view, cx);
    assert!(behind(&view, cx) > 100., "scrolled back");
    view.update(cx, |view, _| {
        let pane = view.chats.pane_mut("w1:p1").unwrap();
        pane.selection.select_all(pane.prepared.text());
    });
    redraw(&view, cx);
    let held = top(&view, cx);

    // The reply at the end grows, twice, with a frame drawn for each.
    for seq in 1..=2 {
        let text = format!("\n\nAnother paragraph as it streams in, {seq}.");
        send(&mut stream, &change(append(40, &text), cursor(1, seq)));
        wait_until(|| {
            poll(&view, &program, cx);
            view.read_with(cx, |view, _| {
                let entries = &view
                    .chats
                    .pane("w1:p1")
                    .unwrap()
                    .session
                    .transcript()
                    .entries;
                matches!(&entries[39].kind, EntryKind::Agent { text } if text.ends_with(&format!("{seq}.")))
            })
        });
        for _ in 0..5 {
            redraw(&view, cx);
        }
        assert_eq!(top(&view, cx), held, "the reader's place holds");
        assert!(
            view.read_with(cx, |view, _| view
                .chats
                .pane("w1:p1")
                .unwrap()
                .glide
                .stopped()),
            "the selection holds the list where the reader left it"
        );
    }
    assert!(
        cx.debug_bounds("chat-jump").is_some(),
        "going to the latest message is one action the reader takes"
    );

    // Letting the selection go leaves the reader where they are: the scroll
    // they made is theirs until they go back to the end themselves.
    view.update(cx, |view, _| {
        view.chats.pane_mut("w1:p1").unwrap().selection.clear();
    });
    for _ in 0..5 {
        redraw(&view, cx);
    }
    assert_eq!(top(&view, cx), held, "releasing a selection does not jump");
    assert!(
        behind(&view, cx) > 100.,
        "the reader is still back in the reply"
    );
}

#[gpui::test]
fn the_keys_move_through_the_conversation_from_the_oldest_entry_to_the_latest(
    cx: &mut TestAppContext,
) {
    let (view, _peer, _program, _stream, cx) = opened(cx, 40);
    focus_reader(&view, cx);

    // Home goes to the oldest entry kept, not to the end.
    cx.simulate_keystrokes("home");
    redraw(&view, cx);
    assert_eq!(
        view.read_with(cx, |view, _| view
            .chats
            .pane("w1:p1")
            .unwrap()
            .list
            .logical_scroll_top()
            .item_ix),
        0,
        "home is the oldest entry"
    );
    assert!(
        view.read_with(cx, |view, _| view
            .chats
            .pane("w1:p1")
            .unwrap()
            .glide
            .stopped()),
        "a key that leaves the end is the reader's, not the stream's"
    );

    // A page down moves a screen, and End returns to the end and following.
    let before = top(&view, cx);
    cx.simulate_keystrokes("pagedown");
    redraw(&view, cx);
    assert!(top(&view, cx) < before, "a page moves toward the end");
    cx.simulate_keystrokes("end");
    redraw(&view, cx);
    assert!(behind(&view, cx) <= 1., "end is the latest message");
    assert!(
        !view.read_with(cx, |view, _| view
            .chats
            .pane("w1:p1")
            .unwrap()
            .glide
            .stopped()),
        "the end follows the reply again"
    );
}

#[gpui::test]
fn the_transcript_and_its_controls_have_names_for_a_screen_reader(cx: &mut TestAppContext) {
    let (view, _peer, _program, _stream, cx) = opened(cx, 40);
    cx.simulate_accessibility_activation();
    redraw(&view, cx);
    let Some(tree) = cx.update(|window, _| window.debug_a11y_tree_json()) else {
        panic!("a screen reader asked for the window and no tree was built");
    };
    // The transcript is a named region, and each icon-only control in the
    // header says what it does.
    // Fluent wraps a placeable in bidi isolates, which the tree keeps.
    let plain = |text: &str| text.replace(['\u{2068}', '\u{2069}'], "");
    let tree = plain(&tree);
    let named = |label: &str| tree.contains(&format!("\"label\": \"{}\"", plain(label)));
    assert!(
        named(&fl!("chat-transcript")),
        "the transcript is named: {tree}"
    );
    assert!(
        named(&fl!("chat-show-terminal")),
        "the terminal button is named: {tree}"
    );
    let layout = view.read_with(cx, |view, _| {
        crate::config::Label::label(view.config.chat.layout)
    });
    assert!(
        named(&fl!("chat-layout-switch", layout = layout)),
        "the layout button names the layout shown: {tree}"
    );
}
