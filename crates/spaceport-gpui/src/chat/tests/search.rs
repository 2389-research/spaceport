//! Searching a chat's retained conversation: stepping, refresh, and return.
//! The keys, the jump and the wording are the view's; the walk itself is the
//! shared core's. Each topic has its own module: `refresh` for a hit the
//! transcript no longer supports, `notices` for what the bar says when the
//! answer is not simply a hit, and `keys` for the keys the bar takes.

use super::{
    overlay::{attach_with, open, poll, reconnect},
    *,
};
use crate::{SpaceportWindow, controls::Command, i18n::fl, window::MockPeer};
use gpui::{Entity, ListOffset, TestAppContext, VisualTestContext, px};
use spaceport_chat_core::briefing_search::{MAX_HITS, MAX_TERM_CHARS, Refresh};
use spaceport_chat_protocol::SessionInfo;
use spaceport_client::{
    ConnectTarget,
    protocol::{ClientMessage as HerdrMessage, ClientPaneInputEvent},
};

mod controls;
mod keys;
mod notices;
mod refresh;

const PANE: &str = "w1:p1";
const CONVERSATION: &str = "conversation-1";

/// One reply carrying `text`, which a search reads.
fn said(id: u64, text: &str) -> Entry {
    Entry {
        id: EntryId(id),
        kind: EntryKind::Agent { text: text.into() },
    }
}

/// A conversation that fills more than the pane's list: `count` entries of
/// three lines each, with `marks`' extra wording on the entries they name.
fn tall(count: u64, marks: &[(u64, &str)]) -> Vec<Entry> {
    (1..=count)
        .map(|id| {
            let extra: String = marks
                .iter()
                .filter(|(at, _)| *at == id)
                .map(|(_, term)| format!(" and {term}"))
                .collect();
            said(
                id,
                &format!(
                    "Entry {id} line one.\nEntry {id} line two.\nEntry {id} line three{extra}."
                ),
            )
        })
        .collect()
}

/// A snapshot of `entries` read at `at`, with the given status, truncated
/// mark, and the conversation its session names.
fn conversation(
    at: Cursor,
    entries: Vec<Entry>,
    status: Status,
    truncated: bool,
    session: Option<&str>,
) -> ServerMessage {
    let mut transcript = Transcript::new("Claude");
    transcript.entries = entries;
    transcript.status = status;
    transcript.truncated = truncated;
    transcript.session = session.map(|id| SessionInfo {
        cwd: None,
        id: id.into(),
        title: None,
    });
    ServerMessage::Snapshot {
        cursor: at,
        transcript: Box::new(transcript),
    }
}

/// A chat attached to a stand-in program, over `entries` for one named
/// conversation.
fn opened(
    cx: &mut TestAppContext,
    entries: Vec<Entry>,
) -> (
    Entity<SpaceportWindow>,
    MockPeer,
    Program,
    Peer,
    &mut VisualTestContext,
) {
    opened_with(cx, entries, Status::Idle, false, Some(CONVERSATION))
}

fn opened_with<'a>(
    cx: &'a mut TestAppContext,
    entries: Vec<Entry>,
    status: Status,
    truncated: bool,
    session: Option<&str>,
) -> (
    Entity<SpaceportWindow>,
    MockPeer,
    Program,
    Peer,
    &'a mut VisualTestContext,
) {
    let (view, peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let stream = attach_with(
        &view,
        &program,
        conversation(cursor(1, 0), entries, status, truncated, session),
        cx,
    );
    (view, peer, program, stream, cx)
}

fn redraw(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) {
    view.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
}

fn open_search(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.command(Command::Find, window, cx));
    });
}

/// Puts the list at `item_ix`, `offset` pixels into the entry, as a scroll
/// leaves it.
fn scroll_to(
    view: &Entity<SpaceportWindow>,
    item_ix: usize,
    offset: f32,
    cx: &mut VisualTestContext,
) {
    view.update(cx, |view, cx| {
        let pane = view.chats.pane_mut(PANE).unwrap();
        pane.list.scroll_to(ListOffset {
            item_ix,
            offset_in_item: px(offset),
        });
        pane.glide.user_scrolled();
        cx.notify();
    });
    redraw(view, cx);
}

/// Where the list's top is.
fn place(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> ListOffset {
    view.read_with(cx, |view, _| {
        view.chats.pane(PANE).unwrap().list.logical_scroll_top()
    })
}

/// What the open search shows now.
struct Shown {
    count: Option<String>,
    excerpt: Option<String>,
    hits: usize,
    notice: Option<String>,
    refresh: Option<Refresh>,
    shown: Option<EntryId>,
    term: String,
}

fn shown(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> Shown {
    view.read_with(cx, |view, _| {
        let search = &view.chats.pane(PANE).unwrap().search;
        Shown {
            count: search.count(),
            excerpt: search.excerpt(),
            hits: search.hit_count(),
            notice: search.notice(),
            refresh: search.refresh_reason(),
            shown: search.shown_entry(),
            term: search.term().to_owned(),
        }
    })
}

/// Types `term` into the open search field, replacing what it held.
fn type_term(view: &Entity<SpaceportWindow>, term: &str, cx: &mut VisualTestContext) {
    let input = view.read_with(cx, |view, _| {
        view.chats.pane(PANE).unwrap().search.input().cloned()
    });
    let input = input.expect("the search bar is open");
    cx.update(|_, cx| input.update(cx, |input, cx| input.set_text_selected(term, cx)));
}

/// Polls the window until the newest ask has an answer or a refusal.
fn wait_for_answer(view: &Entity<SpaceportWindow>, program: &Program, cx: &mut VisualTestContext) {
    wait_until(|| {
        poll(view, program, cx);
        view.read_with(cx, |view, _| {
            let search = &view.chats.pane(PANE).unwrap().search;
            !search.is_searching() && search.answered()
        })
    });
}

fn wait_for_transcript(
    view: &Entity<SpaceportWindow>,
    program: &Program,
    done: impl Fn(&Transcript) -> bool,
    cx: &mut VisualTestContext,
) {
    wait_until(|| {
        poll(view, program, cx);
        view.read_with(cx, |view, _| {
            done(view.chats.pane(PANE).unwrap().session.transcript())
        })
    });
}

#[gpui::test]
fn the_first_step_lands_on_the_hit_nearest_the_reading_position(cx: &mut TestAppContext) {
    let (view, _peer, program, _stream, cx) = opened(
        cx,
        tall(20, &[(4, "needle"), (9, "needle"), (14, "needle")]),
    );
    scroll_to(&view, 5, 0., cx);
    open_search(&view, cx);
    poll(&view, &program, cx);
    assert!(cx.debug_bounds("chat-search").is_some());
    assert!(cx.debug_bounds("chat-search-field").is_some());
    type_term(&view, "needle", cx);
    wait_for_answer(&view, &program, cx);
    redraw(&view, cx);
    let before = shown(&view, cx);
    assert_eq!(before.hits, 3);
    assert_eq!(before.count, Some(fl!("chat-search-found", total = 3)));
    assert_eq!(before.excerpt, None);
    // The copy is what this client read of the conversation, and says so.
    assert_eq!(before.notice, Some(fl!("chat-search-cutoff-unobserved")));

    cx.simulate_keystrokes("enter");
    redraw(&view, cx);
    let hit = shown(&view, cx);
    assert_eq!(hit.shown, Some(EntryId(9)), "nearest at or after entry 6");
    assert_eq!(
        hit.count,
        Some(fl!("chat-search-match", current = 2, total = 3))
    );
    assert_eq!(hit.notice, Some(fl!("chat-search-cutoff-unobserved")));
    assert!(
        hit.excerpt.unwrap_or_default().contains("needle"),
        "the hit's own line"
    );
    assert_eq!(place(&view, cx).item_ix, 8, "the list moved to the hit");
    assert!(cx.debug_bounds("chat-search-count").is_some());
    assert!(cx.debug_bounds("chat-search-excerpt").is_some());
}

#[gpui::test]
fn next_and_previous_step_one_hit_at_a_time_and_stop_at_the_ends(cx: &mut TestAppContext) {
    let (view, _peer, program, _stream, cx) = opened(
        cx,
        tall(20, &[(4, "needle"), (9, "needle"), (14, "needle")]),
    );
    scroll_to(&view, 8, 0., cx);
    open_search(&view, cx);
    poll(&view, &program, cx);
    type_term(&view, "needle", cx);
    wait_for_answer(&view, &program, cx);
    redraw(&view, cx);

    cx.simulate_keystrokes("enter");
    redraw(&view, cx);
    let mut state = shown(&view, cx);
    assert_eq!(state.shown, Some(EntryId(9)));
    assert_eq!(
        state.count,
        Some(fl!("chat-search-match", current = 2, total = 3))
    );
    assert_eq!(place(&view, cx).item_ix, 8);

    cx.simulate_keystrokes("enter");
    redraw(&view, cx);
    state = shown(&view, cx);
    assert_eq!(state.shown, Some(EntryId(14)));
    assert_eq!(
        state.count,
        Some(fl!("chat-search-match", current = 3, total = 3))
    );
    assert_eq!(place(&view, cx).item_ix, 13);

    // The newest hit is the end: the step leaves the place where it was.
    cx.simulate_keystrokes("enter");
    redraw(&view, cx);
    state = shown(&view, cx);
    assert_eq!(state.shown, Some(EntryId(14)));
    assert_eq!(
        state.count,
        Some(fl!("chat-search-match", current = 3, total = 3))
    );
    assert_eq!(place(&view, cx).item_ix, 13);

    cx.simulate_keystrokes("shift-enter");
    redraw(&view, cx);
    state = shown(&view, cx);
    assert_eq!(state.shown, Some(EntryId(9)));
    assert_eq!(
        state.count,
        Some(fl!("chat-search-match", current = 2, total = 3))
    );
    assert_eq!(place(&view, cx).item_ix, 8);

    cx.simulate_keystrokes("shift-enter");
    redraw(&view, cx);
    state = shown(&view, cx);
    assert_eq!(state.shown, Some(EntryId(4)));
    assert_eq!(
        state.count,
        Some(fl!("chat-search-match", current = 1, total = 3))
    );
    assert_eq!(place(&view, cx).item_ix, 3);

    // The oldest hit is the other end.
    cx.simulate_keystrokes("shift-enter");
    redraw(&view, cx);
    state = shown(&view, cx);
    assert_eq!(state.shown, Some(EntryId(4)));
    assert_eq!(place(&view, cx).item_ix, 3);
}

#[gpui::test]
fn escape_restores_the_exact_reading_position_and_closes_the_search(cx: &mut TestAppContext) {
    let (view, _peer, program, _stream, cx) = opened_with(
        cx,
        tall(20, &[(4, "needle"), (9, "needle"), (14, "needle")]),
        Status::Working,
        false,
        Some(CONVERSATION),
    );
    scroll_to(&view, 5, 18., cx);
    let anchor = place(&view, cx);
    assert_eq!((anchor.item_ix, anchor.offset_in_item), (5, px(18.)));
    view.update(cx, |view, _| {
        let pane = view.chats.pane_mut(PANE).unwrap();
        pane.selection.select_all(pane.prepared.text());
    });
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            let focus = view
                .chats
                .pane_mut(PANE)
                .unwrap()
                .text_focus
                .get_or_insert_with(|| cx.focus_handle())
                .clone();
            window.focus(&focus, cx);
        });
    });
    cx.run_until_parked();

    open_search(&view, cx);
    poll(&view, &program, cx);
    type_term(&view, "needle", cx);
    wait_for_answer(&view, &program, cx);
    cx.simulate_keystrokes("enter");
    redraw(&view, cx);
    assert_eq!(place(&view, cx).item_ix, 8, "stepped away first");

    // One Escape closes the search and returns to the captured reading
    // position, leaving the selection and the running turn alone.
    cx.simulate_keystrokes("escape");
    redraw(&view, cx);
    assert!(cx.debug_bounds("chat-search").is_none());
    assert!(!view.read_with(cx, |view, _| {
        view.chats.pane(PANE).unwrap().search.is_open()
    }));
    assert_eq!(place(&view, cx), anchor);
    let (selected, stopping) = view.read_with(cx, |view, _| {
        let pane = view.chats.pane(PANE).unwrap();
        (!pane.selection.is_empty(), pane.session.stopping())
    });
    assert!(selected, "the selection is left alone");
    assert!(!stopping, "the running turn is not stopped");

    // A second Escape reaches the composer, as before.
    cx.simulate_keystrokes("escape");
    assert!(view.read_with(cx, |view, _| {
        view.chats.pane(PANE).unwrap().session.stopping()
    }));
}

#[gpui::test]
fn a_second_ask_replaces_the_first_and_keeps_the_escape_anchor(cx: &mut TestAppContext) {
    let (view, _peer, program, _stream, cx) = opened(
        cx,
        tall(
            20,
            &[(4, "needle"), (9, "needle"), (12, "wrench"), (16, "wrench")],
        ),
    );
    scroll_to(&view, 5, 10., cx);
    let anchor = place(&view, cx);
    open_search(&view, cx);
    poll(&view, &program, cx);
    type_term(&view, "needle", cx);
    wait_for_answer(&view, &program, cx);
    redraw(&view, cx);
    cx.simulate_keystrokes("enter");
    redraw(&view, cx);
    assert_eq!(shown(&view, cx).shown, Some(EntryId(9)));
    assert_eq!(place(&view, cx).item_ix, 8);

    type_term(&view, "wrench", cx);
    wait_for_answer(&view, &program, cx);
    redraw(&view, cx);
    let second = shown(&view, cx);
    assert_eq!(second.term, "wrench");
    assert_eq!(second.hits, 2);
    assert_eq!(second.shown, None);
    assert_eq!(second.count, Some(fl!("chat-search-found", total = 2)));
    assert_eq!(
        place(&view, cx).item_ix,
        8,
        "asking another term does not move the list"
    );

    cx.simulate_keystrokes("escape");
    redraw(&view, cx);
    assert_eq!(
        place(&view, cx),
        anchor,
        "Escape returns to the anchor captured before the first ask"
    );
}

#[gpui::test]
fn a_superseded_ask_is_never_counted_or_stepped(cx: &mut TestAppContext) {
    let (view, _peer, program, _stream, cx) = opened(
        cx,
        tall(
            20,
            &[(4, "needle"), (9, "needle"), (12, "wrench"), (16, "wrench")],
        ),
    );
    scroll_to(&view, 5, 0., cx);
    open_search(&view, cx);
    poll(&view, &program, cx);
    type_term(&view, "needle", cx);
    wait_for_answer(&view, &program, cx);
    redraw(&view, cx);
    cx.simulate_keystrokes("enter");
    redraw(&view, cx);
    assert_eq!(shown(&view, cx).shown, Some(EntryId(9)));

    // A second term is asked and nothing has read the worker yet: the previous
    // term's count, row wash and walk are gone at the ask, so neither the bar
    // nor a step can draw or jump for the old answer while the new one scans.
    type_term(&view, "wrench", cx);
    let midway = shown(&view, cx);
    assert_eq!(midway.term, "wrench");
    assert_eq!(midway.count, None);
    assert_eq!(midway.excerpt, None);
    assert_eq!(midway.shown, None);
    assert_eq!(midway.hits, 0);
    let before = place(&view, cx);
    view.update(cx, |view, cx| {
        view.step_chat_search(PANE, ChatStep::Previous, cx);
    });
    assert_eq!(shown(&view, cx).shown, None);
    assert_eq!(place(&view, cx), before);

    wait_for_answer(&view, &program, cx);
    redraw(&view, cx);
    let after = shown(&view, cx);
    assert_eq!(after.hits, 2);
    assert_eq!(after.shown, None);
    assert_eq!(after.count, Some(fl!("chat-search-found", total = 2)));
}
