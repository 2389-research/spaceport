//! A hit the transcript no longer supports: an evicted entry, a rewritten one,
//! a conversation that changed and a generation that changed each refuse the
//! step and offer an explicit Refresh instead of a stale hit or a neighbour.

use super::*;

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
fn a_conversation_no_longer_named_never_shows_the_old_answer(cx: &mut TestAppContext) {
    let (view, _peer, program, mut stream, cx) = opened(cx, tall(20, &[(2, "needle")]));
    scroll_to(&view, 0, 0., cx);
    open_search(&view, cx);
    poll(&view, &program, cx);
    type_term(&view, "needle", cx);
    wait_for_answer(&view, &program, cx);
    assert_eq!(shown(&view, cx).hits, 1);
    assert_eq!(
        shown(&view, cx).count,
        Some(fl!("chat-search-found", total = 1))
    );

    // The transcript on screen stops naming a conversation, so nothing can be
    // searched for now: the answer the first term found is not what the bar
    // answers with, and no later tick brings it back.
    send(
        &mut stream,
        &conversation(
            cursor(1, 1),
            tall(20, &[(2, "needle")]),
            Status::Idle,
            false,
            None,
        ),
    );
    wait_for_transcript(
        &view,
        &program,
        |transcript| transcript.session.is_none(),
        cx,
    );
    poll(&view, &program, cx);
    redraw(&view, cx);
    let lost = shown(&view, cx);
    assert_eq!(lost.hits, 0);
    assert_eq!(lost.count, None);
    assert_eq!(lost.refresh, Some(Refresh::Conversation));
    assert_eq!(lost.notice, Some(fl!("chat-search-refresh-conversation")));

    // A new term over a conversation nothing names is refused the same way,
    // rather than answered from the copy the first term read.
    type_term(&view, "wording", cx);
    poll(&view, &program, cx);
    redraw(&view, cx);
    let asked = shown(&view, cx);
    assert_eq!(asked.hits, 0);
    assert_eq!(asked.count, None);
    assert_eq!(asked.refresh, Some(Refresh::Conversation));
}

#[gpui::test]
fn escape_follows_the_reading_entry_after_the_program_dropped_older_ones(cx: &mut TestAppContext) {
    let (view, _peer, program, mut stream, cx) = opened(cx, tall(20, &[(19, "needle")]));
    scroll_to(&view, 10, 7., cx);
    let anchor = place(&view, cx);
    assert_eq!((anchor.item_ix, anchor.offset_in_item), (10, px(7.)));
    open_search(&view, cx);
    poll(&view, &program, cx);
    type_term(&view, "needle", cx);
    wait_for_answer(&view, &program, cx);

    // The program drops the oldest ten entries while the bar is open: the entry
    // the person was reading is still listed, at the top now, and the saved row
    // names the end of a list that is no longer that long.
    send(
        &mut stream,
        &conversation(
            cursor(1, 1),
            tall(20, &[(19, "needle")])[10..].to_vec(),
            Status::Idle,
            true,
            Some(CONVERSATION),
        ),
    );
    wait_for_transcript(
        &view,
        &program,
        |transcript| transcript.entries.len() == 10,
        cx,
    );
    redraw(&view, cx);

    cx.simulate_keystrokes("escape");
    redraw(&view, cx);
    let back = place(&view, cx);
    assert_eq!(back.item_ix, 0, "the entry the person was reading");
    assert_eq!(back.offset_in_item, px(7.), "at the offset into it");
}

#[gpui::test]
fn a_search_opened_on_an_empty_conversation_walks_after_a_refresh(cx: &mut TestAppContext) {
    // A named conversation whose list holds nothing yet: the bar opens with no
    // entry the person was reading.
    let (view, _peer, program, mut stream, cx) =
        opened_with(cx, Vec::new(), Status::Idle, false, Some(CONVERSATION));
    open_search(&view, cx);
    poll(&view, &program, cx);
    type_term(&view, "needle", cx);
    wait_for_answer(&view, &program, cx);
    assert_eq!(shown(&view, cx).hits, 0);

    // The replies arrive while the bar is open, and an explicit Refresh reads
    // the wording they brought.
    send(
        &mut stream,
        &conversation(
            cursor(1, 1),
            tall(20, &[(2, "needle"), (12, "needle")]),
            Status::Idle,
            false,
            Some(CONVERSATION),
        ),
    );
    wait_for_transcript(
        &view,
        &program,
        |transcript| transcript.entries.len() == 20,
        cx,
    );
    view.update(cx, |view, cx| view.refresh_chat_search(PANE, cx));
    wait_for_answer(&view, &program, cx);
    redraw(&view, cx);
    let found = shown(&view, cx);
    assert_eq!(found.hits, 2);
    assert_eq!(found.count, Some(fl!("chat-search-found", total = 2)));

    // Next and Previous walk the hits the Refresh found, rather than doing
    // nothing for want of an entry to begin at.
    cx.simulate_keystrokes("enter");
    redraw(&view, cx);
    let stepped = shown(&view, cx);
    assert_eq!(stepped.shown, Some(EntryId(12)));
    assert_eq!(
        stepped.count,
        Some(fl!("chat-search-match", current = 2, total = 2))
    );
    assert_eq!(place(&view, cx).item_ix, 11);
}

#[gpui::test]
fn a_new_term_after_new_replies_searches_the_copy_read_now(cx: &mut TestAppContext) {
    let (view, _peer, program, mut stream, cx) = opened(cx, tall(20, &[(2, "needle")]));
    scroll_to(&view, 0, 0., cx);
    open_search(&view, cx);
    poll(&view, &program, cx);
    type_term(&view, "needle", cx);
    wait_for_answer(&view, &program, cx);
    assert_eq!(shown(&view, cx).hits, 1);

    // A reply arrives carrying wording the copy read when the bar opened never
    // saw.
    let mut entries = tall(20, &[(2, "needle")]);
    entries.push(said(21, "One more answer holds a walnut."));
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
        |transcript| transcript.entries.len() == 21,
        cx,
    );
    redraw(&view, cx);

    // The new term searches the conversation as it is now, without the person
    // having to ask for a Refresh first.
    type_term(&view, "walnut", cx);
    wait_for_answer(&view, &program, cx);
    redraw(&view, cx);
    let found = shown(&view, cx);
    assert_eq!(found.hits, 1, "the reply that arrived is searched");
    assert_eq!(found.count, Some(fl!("chat-search-found", total = 1)));
}
