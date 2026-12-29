//! Searching a chat's retained conversation: stepping, refresh, and return.
//! The keys, the jump and the wording are the view's; the walk itself is the
//! shared core's.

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
fn an_evicted_hit_offers_refresh_and_never_jumps_to_a_neighbour(cx: &mut TestAppContext) {
    let (view, _peer, program, mut stream, cx) =
        opened(cx, tall(20, &[(2, "needle"), (12, "needle")]));
    scroll_to(&view, 0, 0., cx);
    open_search(&view, cx);
    poll(&view, &program, cx);
    type_term(&view, "needle", cx);
    wait_for_answer(&view, &program, cx);
    redraw(&view, cx);
    assert_eq!(shown(&view, cx).hits, 2);

    // The program drops the oldest entry the answer found, as a bounded
    // transcript does when it truncates.
    let kept: Vec<Entry> = tall(20, &[(2, "needle"), (12, "needle")])
        .into_iter()
        .filter(|entry| entry.id != EntryId(2))
        .collect();
    send(
        &mut stream,
        &conversation(
            cursor(1, 1),
            kept.clone(),
            Status::Idle,
            true,
            Some(CONVERSATION),
        ),
    );
    wait_for_transcript(
        &view,
        &program,
        |transcript| transcript.entries.len() == kept.len(),
        cx,
    );
    redraw(&view, cx);

    cx.simulate_keystrokes("enter");
    redraw(&view, cx);
    let refused = shown(&view, cx);
    assert_eq!(refused.refresh, Some(Refresh::Evicted(EntryId(2))));
    assert_eq!(refused.notice, Some(fl!("chat-search-refresh-evicted")));
    assert_eq!(refused.shown, None);
    assert_eq!(refused.count, Some(fl!("chat-search-found", total = 2)));
    assert_eq!(
        place(&view, cx).item_ix,
        0,
        "the step did not jump to the neighbour the answer still lists"
    );
    assert!(cx.debug_bounds("chat-search-refresh").is_some());
    assert!(cx.debug_bounds("chat-search-notice").is_some());

    // Enter on the Refresh notice asks the same term again, never stepping.
    cx.simulate_keystrokes("enter");
    wait_for_answer(&view, &program, cx);
    redraw(&view, cx);
    let refreshed = shown(&view, cx);
    assert_eq!(refreshed.term, "needle");
    assert_eq!(refreshed.hits, 1);
    assert_eq!(refreshed.refresh, None);
    assert_eq!(refreshed.shown, None, "refresh did not step");
    assert_eq!(place(&view, cx).item_ix, 0, "refresh did not scroll");
    assert_eq!(refreshed.count, Some(fl!("chat-search-found", total = 1)));
    // The rebuilt copy came from the truncated transcript, so the answer says
    // what it could not read beside the hit it found.
    assert_eq!(refreshed.notice, Some(fl!("chat-search-cutoff-evicted")));
    assert!(cx.debug_bounds("chat-search-refresh").is_none());

    // Only the person's next step moves, and it lands on the hit still found.
    cx.simulate_keystrokes("enter");
    redraw(&view, cx);
    let stepped = shown(&view, cx);
    assert_eq!(stepped.shown, Some(EntryId(12)));
    assert_eq!(
        stepped.count,
        Some(fl!("chat-search-match", current = 1, total = 1))
    );
    assert_eq!(place(&view, cx).item_ix, 10);
}

#[gpui::test]
fn a_rewritten_hit_asks_for_refresh(cx: &mut TestAppContext) {
    let (view, _peer, program, mut stream, cx) = opened(cx, tall(20, &[(2, "needle")]));
    scroll_to(&view, 0, 0., cx);
    open_search(&view, cx);
    poll(&view, &program, cx);
    type_term(&view, "needle", cx);
    wait_for_answer(&view, &program, cx);
    redraw(&view, cx);
    assert_eq!(shown(&view, cx).hits, 1);

    // The program rewrites the entry so the hit's offsets no longer fit.
    let mut entries = tall(20, &[]);
    entries[1] = said(2, "rewritten");
    send(
        &mut stream,
        &conversation(
            cursor(1, 1),
            entries,
            Status::Idle,
            false,
            Some(CONVERSATION),
        ),
    );
    wait_for_transcript(
        &view,
        &program,
        |transcript| {
            matches!(
                &transcript.entries[1].kind,
                EntryKind::Agent { text } if text == "rewritten"
            )
        },
        cx,
    );
    redraw(&view, cx);

    cx.simulate_keystrokes("enter");
    redraw(&view, cx);
    let refused = shown(&view, cx);
    assert_eq!(refused.refresh, Some(Refresh::Rewritten(EntryId(2))));
    assert_eq!(refused.notice, Some(fl!("chat-search-refresh-rewritten")));
    assert_eq!(refused.shown, None);
    assert_eq!(place(&view, cx).item_ix, 0);
    assert!(cx.debug_bounds("chat-search-refresh").is_some());
}

#[gpui::test]
fn a_changed_conversation_refuses_every_step_until_refreshed(cx: &mut TestAppContext) {
    let (view, _peer, program, mut stream, cx) =
        opened(cx, tall(20, &[(2, "needle"), (12, "needle")]));
    scroll_to(&view, 0, 0., cx);
    open_search(&view, cx);
    poll(&view, &program, cx);
    type_term(&view, "needle", cx);
    wait_for_answer(&view, &program, cx);
    assert_eq!(shown(&view, cx).hits, 2);

    // The pane now names another conversation at the same place.
    send(
        &mut stream,
        &conversation(
            cursor(1, 1),
            tall(20, &[(2, "needle"), (12, "needle")]),
            Status::Idle,
            false,
            Some("conversation-2"),
        ),
    );
    wait_for_transcript(
        &view,
        &program,
        |transcript| {
            transcript
                .session
                .as_ref()
                .is_some_and(|session| session.id == "conversation-2")
        },
        cx,
    );
    redraw(&view, cx);
    let changed = shown(&view, cx);
    assert_eq!(changed.refresh, Some(Refresh::Conversation));
    assert_eq!(
        changed.notice,
        Some(fl!("chat-search-refresh-conversation"))
    );
    assert_eq!(changed.shown, None);

    for command in [Command::FindNext, Command::FindPrevious] {
        cx.update(|window, cx| {
            view.update(cx, |view, cx| view.command(command, window, cx));
        });
        redraw(&view, cx);
        let refused = shown(&view, cx);
        assert_eq!(refused.refresh, Some(Refresh::Conversation), "{command:?}");
        assert_eq!(refused.shown, None, "{command:?}");
        assert_eq!(place(&view, cx).item_ix, 0, "{command:?}");
    }

    // Refresh rebuilds the Owner and asks the same term from the same reading
    // anchor.
    cx.simulate_keystrokes("enter");
    wait_for_answer(&view, &program, cx);
    redraw(&view, cx);
    let refreshed = shown(&view, cx);
    assert_eq!(refreshed.refresh, None);
    assert_eq!(refreshed.notice, Some(fl!("chat-search-cutoff-unobserved")));
    assert_eq!(refreshed.hits, 2);
    assert_eq!(refreshed.count, Some(fl!("chat-search-found", total = 2)));
    assert_eq!(place(&view, cx).item_ix, 0);

    cx.simulate_keystrokes("enter");
    redraw(&view, cx);
    assert_eq!(shown(&view, cx).shown, Some(EntryId(2)));
    assert_eq!(place(&view, cx).item_ix, 1);
}

#[gpui::test]
fn a_changed_generation_refuses_every_step(cx: &mut TestAppContext) {
    let (view, _peer, program, stream, cx) = opened(cx, tall(20, &[(2, "needle"), (12, "needle")]));
    scroll_to(&view, 0, 0., cx);
    open_search(&view, cx);
    poll(&view, &program, cx);
    type_term(&view, "needle", cx);
    wait_for_answer(&view, &program, cx);
    assert_eq!(shown(&view, cx).hits, 2);

    // The connection ends and starts again: a new generation reads the same
    // pane, so the old walk can never show its hits there.
    drop(stream);
    let (_stream, _hello) = reconnect(&view, &program, cx);
    redraw(&view, cx);
    let changed = shown(&view, cx);
    assert_eq!(changed.refresh, Some(Refresh::Conversation));
    assert_eq!(
        changed.notice,
        Some(fl!("chat-search-refresh-conversation"))
    );
    assert_eq!(changed.shown, None);

    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.command(Command::FindNext, window, cx));
    });
    redraw(&view, cx);
    let refused = shown(&view, cx);
    assert_eq!(refused.refresh, Some(Refresh::Conversation));
    assert_eq!(refused.shown, None);
    assert_eq!(place(&view, cx).item_ix, 0);
}

#[gpui::test]
fn zero_hits_with_a_cutoff_says_what_was_not_searched(cx: &mut TestAppContext) {
    // No wording at all: nothing was ever read of the conversation.
    let (view, _peer, program, mut stream, cx) = opened(cx, Vec::new());
    open_search(&view, cx);
    poll(&view, &program, cx);
    type_term(&view, "needle", cx);
    wait_for_answer(&view, &program, cx);
    redraw(&view, cx);
    let no_record = shown(&view, cx);
    assert_eq!(no_record.hits, 0);
    assert_eq!(no_record.count, None);
    assert_eq!(no_record.notice, Some(fl!("chat-search-cutoff-no-record")));
    assert_ne!(no_record.notice, Some(fl!("chat-search-no-match")));

    // Older history the program dropped is its own sentence too, never "no
    // match".
    cx.simulate_keystrokes("escape");
    redraw(&view, cx);
    let entries: Vec<Entry> = (1..=5)
        .map(|id| said(id, &format!("Entry {id} words with no term.")))
        .collect();
    send(
        &mut stream,
        &conversation(
            cursor(1, 1),
            entries,
            Status::Idle,
            true,
            Some(CONVERSATION),
        ),
    );
    wait_for_transcript(
        &view,
        &program,
        |transcript| transcript.entries.len() == 5,
        cx,
    );
    redraw(&view, cx);
    open_search(&view, cx);
    poll(&view, &program, cx);
    type_term(&view, "needle", cx);
    wait_for_answer(&view, &program, cx);
    redraw(&view, cx);
    let evicted = shown(&view, cx);
    assert_eq!(evicted.hits, 0);
    assert_eq!(evicted.count, None);
    assert_eq!(evicted.notice, Some(fl!("chat-search-cutoff-evicted")));
    assert_ne!(evicted.notice, Some(fl!("chat-search-no-match")));
}

#[gpui::test]
fn a_clipped_answer_says_it_stopped_at_the_limit(cx: &mut TestAppContext) {
    let marks: Vec<(u64, &str)> = (1..=70).map(|id| (id, "needle")).collect();
    let (view, _peer, program, _stream, cx) = opened(cx, tall(70, &marks));
    open_search(&view, cx);
    poll(&view, &program, cx);
    type_term(&view, "needle", cx);
    wait_for_answer(&view, &program, cx);
    redraw(&view, cx);
    let clipped = shown(&view, cx);
    assert_eq!(clipped.hits, MAX_HITS);
    assert_eq!(
        clipped.notice,
        Some(format!(
            "{} {}",
            fl!("chat-search-cutoff-unobserved"),
            fl!("chat-search-clipped", count = MAX_HITS)
        ))
    );
    assert_eq!(
        clipped.count,
        Some(fl!("chat-search-found", total = MAX_HITS))
    );
}

#[gpui::test]
fn a_reading_without_a_fresh_answer_says_so(cx: &mut TestAppContext) {
    let (view, _peer, program, stream, cx) = opened(cx, tall(20, &[(2, "needle")]));
    // The connection is briefly gone while the transcript stays on screen: the
    // copy is retained from a reading with no fresh answer.
    drop(stream);
    wait_until(|| {
        poll(&view, &program, cx);
        view.read_with(cx, |view, _| !view.chats.pane(PANE).unwrap().attached())
    });
    open_search(&view, cx);
    poll(&view, &program, cx);
    type_term(&view, "needle", cx);
    wait_for_answer(&view, &program, cx);
    redraw(&view, cx);
    let answer = shown(&view, cx);
    assert_eq!(answer.hits, 1);
    assert_eq!(
        answer.notice,
        Some(format!(
            "{} {}",
            fl!("chat-search-cutoff-unobserved"),
            fl!("chat-search-no-answer")
        ))
    );
    assert_ne!(answer.notice, Some(fl!("chat-search-no-match")));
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
fn the_field_takes_printable_keys_and_no_command_reaches_the_composer_or_terminal(
    cx: &mut TestAppContext,
) {
    let (view, mut peer, program, _stream, cx) = opened(cx, tall(20, &[(2, "needle")]));
    scroll_to(&view, 0, 0., cx);
    open_search(&view, cx);
    poll(&view, &program, cx);
    assert!(cx.update(|window, cx| view.read(cx).chat_focused(window, cx)));
    cx.simulate_input("needle");
    wait_for_answer(&view, &program, cx);
    cx.simulate_keystrokes("enter");
    cx.simulate_keystrokes("shift-enter");
    redraw(&view, cx);

    let (field, draft, outbox, stopping) = view.read_with(cx, |view, cx| {
        let pane = view.chats.pane(PANE).unwrap();
        let field = pane
            .search
            .input()
            .map(|input| input.read(cx).text().to_owned());
        let draft = pane
            .composer
            .as_ref()
            .map(|input| input.read(cx).text().to_owned());
        (
            field,
            draft,
            pane.outbox.submissions.is_empty(),
            pane.session.stopping(),
        )
    });
    assert_eq!(
        field.as_deref(),
        Some("needle"),
        "the field kept the typing"
    );
    assert_eq!(draft.as_deref(), Some(""), "the composer kept its draft");
    assert!(outbox, "no prompt or command was submitted");
    assert!(!stopping, "no stop was sent");
    assert!(
        cx.update(|window, cx| !view.read(cx).focus.is_focused(window)),
        "the hidden terminal does not hold the keyboard"
    );

    // A real daemon peer proves no typed key preceded this sentinel.
    view.read_with(cx, |view, _| {
        crate::connection::ConnectionBridge::send_input(
            view.endpoints[0].connection.handle.as_ref().unwrap(),
            &view.live.snapshot.as_ref().unwrap().boot_id,
            &crate::terminal::InputTarget::Pane(PANE.into()),
            ClientPaneInputEvent::TextCommit("sentinel".into()),
        )
        .unwrap();
    });
    loop {
        if let HerdrMessage::ClientShellPaneInput { events, .. } = peer.receive() {
            assert_eq!(
                events,
                [ClientPaneInputEvent::TextCommit("sentinel".into())]
            );
            break;
        }
    }
}

#[gpui::test]
fn a_chat_without_a_conversation_cannot_be_searched(cx: &mut TestAppContext) {
    let (view, _peer, program, _stream, cx) =
        opened_with(cx, tall(20, &[(2, "needle")]), Status::Idle, false, None);
    scroll_to(&view, 0, 0., cx);
    let before = place(&view, cx);
    open_search(&view, cx);
    poll(&view, &program, cx);
    redraw(&view, cx);
    let empty = shown(&view, cx);
    assert_eq!(empty.notice, Some(fl!("chat-search-no-conversation")));
    assert_eq!(empty.count, None);

    type_term(&view, "needle", cx);
    redraw(&view, cx);
    let typed = shown(&view, cx);
    assert_eq!(typed.term, "needle");
    assert_eq!(typed.hits, 0);
    assert_eq!(typed.notice, Some(fl!("chat-search-no-conversation")));
    assert_eq!(typed.count, None);

    // No step jumps anywhere, and no hit is invented for a pane.
    cx.simulate_keystrokes("enter");
    redraw(&view, cx);
    assert_eq!(place(&view, cx), before);
    assert_eq!(
        shown(&view, cx).notice,
        Some(fl!("chat-search-no-conversation"))
    );
}

#[gpui::test]
fn empty_and_over_long_terms_say_why(cx: &mut TestAppContext) {
    let (view, _peer, program, _stream, cx) = opened(cx, tall(20, &[(2, "needle")]));
    open_search(&view, cx);
    poll(&view, &program, cx);
    redraw(&view, cx);
    assert_eq!(shown(&view, cx).notice, Some(fl!("chat-search-term-empty")));

    type_term(&view, "needle", cx);
    wait_for_answer(&view, &program, cx);
    redraw(&view, cx);
    assert_eq!(
        shown(&view, cx).notice,
        Some(fl!("chat-search-cutoff-unobserved"))
    );

    // Clearing the term explains it rather than claiming no match.
    type_term(&view, "", cx);
    redraw(&view, cx);
    let empty = shown(&view, cx);
    assert_eq!(empty.notice, Some(fl!("chat-search-term-empty")));
    assert_eq!(empty.count, None);

    // Past the character ceiling the refusal names both counts.
    let long = "a".repeat(MAX_TERM_CHARS + 1);
    type_term(&view, &long, cx);
    redraw(&view, cx);
    let refused = shown(&view, cx);
    assert_eq!(
        refused.notice,
        Some(fl!(
            "chat-search-term-long",
            chars = MAX_TERM_CHARS + 1,
            limit = MAX_TERM_CHARS
        ))
    );
    assert_eq!(refused.count, None);
    assert!(!view.read_with(cx, |view, _| {
        view.chats.pane(PANE).unwrap().search.is_searching()
    }));
}

#[gpui::test]
fn the_find_commands_open_and_step_the_chat_search_then_fall_back_to_the_terminal(
    cx: &mut TestAppContext,
) {
    let (view, _peer, program, _stream, cx) = opened(cx, tall(20, &[(4, "needle"), (9, "needle")]));
    scroll_to(&view, 5, 0., cx);
    open_search(&view, cx);
    poll(&view, &program, cx);
    assert!(cx.debug_bounds("chat-search").is_some());
    type_term(&view, "needle", cx);
    wait_for_answer(&view, &program, cx);
    redraw(&view, cx);

    // The find shortcuts step the chat search while it is open.
    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.command(Command::FindNext, window, cx));
    });
    redraw(&view, cx);
    assert_eq!(shown(&view, cx).shown, Some(EntryId(9)));
    assert_eq!(place(&view, cx).item_ix, 8);

    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.command(Command::FindPrevious, window, cx)
        });
    });
    redraw(&view, cx);
    assert_eq!(shown(&view, cx).shown, Some(EntryId(4)));
    assert_eq!(place(&view, cx).item_ix, 3);

    // With the chat turned back to its terminal, Find is the terminal bar
    // again rather than a second chat search.
    cx.simulate_keystrokes("escape");
    redraw(&view, cx);
    view.update(cx, |view, _| view.live.supports_copy_search = true);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.set_chat_raw(PANE, true, window, cx);
        });
    });
    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.command(Command::Find, window, cx));
    });
    assert!(
        view.read_with(cx, |view, _| view.find.is_some()),
        "the terminal find bar opened instead"
    );
    assert!(!view.read_with(cx, |view, _| {
        view.chats.pane(PANE).unwrap().search.is_open()
    }));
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
