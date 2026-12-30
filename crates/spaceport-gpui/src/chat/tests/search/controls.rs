//! The bar's own controls by mouse: Previous, Next, and the Refresh the bar
//! offers when the copy no longer supports a hit it found.

use super::*;
use gpui::Modifiers;

#[gpui::test]
fn the_mouse_steps_the_hits_and_asks_again_from_the_bars_controls(cx: &mut TestAppContext) {
    let (view, _peer, program, mut stream, cx) =
        opened(cx, tall(20, &[(2, "needle"), (12, "needle")]));
    scroll_to(&view, 0, 0., cx);
    open_search(&view, cx);
    poll(&view, &program, cx);
    type_term(&view, "needle", cx);
    wait_for_answer(&view, &program, cx);
    redraw(&view, cx);
    assert_eq!(
        shown(&view, cx).count,
        Some(fl!("chat-search-found", total = 2))
    );

    // Next by mouse lands on the hit nearest the reading place and jumps the
    // list to it, without the click reaching the reader underneath.
    let next = cx.debug_bounds("chat-search-next").unwrap();
    cx.simulate_click(next.center(), Modifiers::default());
    redraw(&view, cx);
    assert_eq!(shown(&view, cx).shown, Some(EntryId(2)));
    assert_eq!(
        shown(&view, cx).count,
        Some(fl!("chat-search-match", current = 1, total = 2))
    );
    assert_eq!(place(&view, cx).item_ix, 1);

    // Previous by mouse walks back to the hit before the place now.
    cx.simulate_click(next.center(), Modifiers::default());
    redraw(&view, cx);
    assert_eq!(shown(&view, cx).shown, Some(EntryId(12)));
    let previous = cx.debug_bounds("chat-search-previous").unwrap();
    cx.simulate_click(previous.center(), Modifiers::default());
    redraw(&view, cx);
    assert_eq!(shown(&view, cx).shown, Some(EntryId(2)));

    // The other hit's entry is rewritten to wording of the same length, so the
    // offsets still index it: the step refuses and the bar offers Refresh.
    let mut entries = tall(20, &[(2, "needle"), (12, "needle")]);
    entries[11] = said(
        12,
        "Entry 12 line one.\nEntry 12 line two.\nEntry 99 line three and needle.",
    );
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
            transcript.entries.iter().any(|entry| {
                entry
                    .kind
                    .text()
                    .is_some_and(|text| text.contains("Entry 99 line three"))
            })
        },
        cx,
    );
    redraw(&view, cx);
    cx.simulate_click(next.center(), Modifiers::default());
    redraw(&view, cx);
    let refused = shown(&view, cx);
    assert_eq!(refused.refresh, Some(Refresh::Rewritten(EntryId(12))));
    assert_eq!(refused.shown, None);
    assert!(cx.debug_bounds("chat-search-refresh").is_some());

    // Refresh by mouse asks the same term again over the wording at hand.
    let refresh = cx.debug_bounds("chat-search-refresh").unwrap();
    cx.simulate_click(refresh.center(), Modifiers::default());
    wait_for_answer(&view, &program, cx);
    redraw(&view, cx);
    let asked = shown(&view, cx);
    assert_eq!(asked.refresh, None);
    assert_eq!(asked.hits, 2);
}
