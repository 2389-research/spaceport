//! What the bar says when the answer is not simply "found": a stretch it could
//! not read, an answer it clipped, a reading with no fresh answer, a chat that
//! names no conversation, and a term that is empty or too long.

use super::*;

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
fn an_empty_answer_says_what_it_could_not_read_rather_than_no_match(cx: &mut TestAppContext) {
    // The whole conversation retained, with the term nowhere in it. The copy a
    // desktop keeps is never read from the start of the conversation, so an
    // answer that found nothing still states the stretch it covers rather than
    // claiming the conversation holds no such wording.
    let (view, _peer, program, _stream, cx) = opened(cx, tall(20, &[]));
    scroll_to(&view, 0, 0., cx);
    open_search(&view, cx);
    poll(&view, &program, cx);
    type_term(&view, "needle", cx);
    wait_for_answer(&view, &program, cx);
    redraw(&view, cx);
    let none = shown(&view, cx);
    assert_eq!(none.hits, 0);
    assert_eq!(none.count, None);
    assert_eq!(none.notice, Some(fl!("chat-search-cutoff-unobserved")));
    assert_ne!(none.notice, Some(fl!("chat-search-no-match")));
}

#[gpui::test]
fn a_term_asked_under_another_generation_states_why_the_copy_cannot_be_read(
    cx: &mut TestAppContext,
) {
    let (view, _peer, program, stream, cx) = opened(cx, tall(20, &[(2, "needle")]));
    scroll_to(&view, 0, 0., cx);
    open_search(&view, cx);
    poll(&view, &program, cx);
    type_term(&view, "needle", cx);
    wait_for_answer(&view, &program, cx);
    assert_eq!(shown(&view, cx).hits, 1);

    // The connection ends and starts again: the copy at hand was retained in
    // the generation that ended, so a term asked now cannot be read over it.
    drop(stream);
    let (_stream, _hello) = reconnect(&view, &program, cx);
    redraw(&view, cx);
    type_term(&view, "wording", cx);
    poll(&view, &program, cx);
    redraw(&view, cx);
    let refused = shown(&view, cx);
    assert_eq!(refused.hits, 0);
    assert_eq!(refused.notice, Some(fl!("chat-search-range-generation")));
}

#[gpui::test]
fn a_term_asked_after_the_daemon_restarted_states_that_the_place_moved(cx: &mut TestAppContext) {
    let (view, _peer, program, _stream, cx) = opened(cx, tall(20, &[(2, "needle")]));
    scroll_to(&view, 0, 0., cx);
    open_search(&view, cx);
    poll(&view, &program, cx);
    type_term(&view, "needle", cx);
    wait_for_answer(&view, &program, cx);
    assert_eq!(shown(&view, cx).hits, 1);

    // The daemon starts again on the same pane: the place the chat names is a
    // place in another boot now, so the copy at hand, read in the boot that
    // ended, may not be read over for a term asked now.
    view.update(cx, |view, _| {
        let snapshot = Arc::make_mut(view.live.snapshot.as_mut().unwrap());
        snapshot.boot_id = "boot-2".into();
    });
    type_term(&view, "wording", cx);
    poll(&view, &program, cx);
    redraw(&view, cx);
    let refused = shown(&view, cx);
    assert_eq!(refused.hits, 0);
    assert_eq!(refused.notice, Some(fl!("chat-search-range-elsewhere")));
}

#[gpui::test]
fn a_term_asked_for_another_conversation_states_the_copy_is_not_its_own(cx: &mut TestAppContext) {
    let (view, _peer, program, mut stream, cx) = opened(cx, tall(20, &[(2, "needle")]));
    scroll_to(&view, 0, 0., cx);
    open_search(&view, cx);
    poll(&view, &program, cx);
    type_term(&view, "needle", cx);
    wait_for_answer(&view, &program, cx);
    assert_eq!(shown(&view, cx).hits, 1);

    // The pane names another conversation at the same place, so the copy the
    // first term read is not this conversation's to search.
    send(
        &mut stream,
        &conversation(
            cursor(1, 1),
            tall(20, &[(2, "needle")]),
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
    type_term(&view, "wording", cx);
    poll(&view, &program, cx);
    redraw(&view, cx);
    let refused = shown(&view, cx);
    assert_eq!(refused.hits, 0);
    assert_eq!(refused.notice, Some(fl!("chat-search-range-conversation")));
}

#[gpui::test]
fn a_search_whose_ask_stopped_says_so_rather_than_that_nothing_matched(cx: &mut TestAppContext) {
    let (view, _peer, program, _stream, cx) = opened(cx, tall(20, &[(2, "needle")]));
    scroll_to(&view, 0, 0., cx);
    open_search(&view, cx);
    poll(&view, &program, cx);
    type_term(&view, "needle", cx);
    wait_for_answer(&view, &program, cx);
    assert_eq!(shown(&view, cx).hits, 1);

    // The search stops without an answer, which no fixture can force: the bar
    // states that, rather than claiming a search that found nothing. (A real
    // stopped ask has no answer in hand; this one is left over from the answer
    // before it, so the count beside the field is not what this pins.)
    view.update(cx, |view, _| {
        view.chats.pane_mut(PANE).unwrap().search.stop_for_test();
    });
    redraw(&view, cx);
    let stopped = shown(&view, cx);
    assert_eq!(stopped.notice, Some(fl!("chat-search-stopped")));
    assert_ne!(stopped.notice, Some(fl!("chat-search-no-match")));
}

#[::std::prelude::v1::test]
fn every_refusal_reason_keeps_its_own_sentence() {
    // Exactly the arms `refusal_text` matches: the two term refusals, and the
    // five range reasons the shared ranges module can raise. Two of the range
    // reasons cannot be reached from this view — `Boot` (a copy is only retained
    // under the boot the reading names at that moment, so a boot that moved
    // draws the place-moved sentence first) and `EmptyRange` (an empty copy
    // answers with `Cutoff::NoRecord` instead) — and they stay mapped and
    // distinct so a later cleanup cannot quietly hand the reader a sentence
    // about something else.
    use crate::chat::search::refusal_text;
    use spaceport_chat_core::briefing_search::Refused;
    use spaceport_client::briefing_ranges::Refusal;

    let sentences: Vec<String> = [
        Refused::EmptyTerm,
        Refused::LongTerm { chars: 1 },
        Refused::Range(Refusal::Boot),
        Refused::Range(Refusal::Conversation),
        Refused::Range(Refusal::Elsewhere),
        Refused::Range(Refusal::EmptyRange),
        Refused::Range(Refusal::Generation),
    ]
    .into_iter()
    .map(|refused| refusal_text(&refused))
    .collect();
    for sentence in &sentences {
        assert!(!sentence.is_empty(), "every refusal keeps a sentence");
    }
    let mut distinct = sentences.clone();
    distinct.sort();
    distinct.dedup();
    assert_eq!(
        distinct.len(),
        sentences.len(),
        "two refusal reasons share one sentence: {sentences:?}"
    );
}
