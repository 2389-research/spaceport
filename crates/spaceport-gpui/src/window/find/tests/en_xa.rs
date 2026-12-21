//! The `en-XA` leak test for the find bar and copy mode: the bar's field,
//! its count, a failed search, and copy mode's corner label draw only
//! messages, apart from the query typed and the failed search's error
//! Display.
use super::*;
use crate::i18n::leak_tests::{assert_no_leaks, assert_translated, draw, under_en_xa};

#[test]
fn the_find_bar_and_copy_mode_draw_only_messages() {
    under_en_xa("find en-XA leak", |cx, recorder| {
        let (view, mut peer, cx) = open(cx, &["pane.copy_search", "pane.scroll"]);
        view.update(cx, |view, _| view.live.supports_copy_motion = true);
        recorder.take();

        find(&view, cx);
        assert_translated("Empty find bar", &recorder.take_uncut(), &[]);

        cx.simulate_keystrokes("x");
        let request = next_request(&mut peer);
        answer(
            &view,
            &mut peer,
            cx,
            &request,
            matches(&[(110, 0, 1)], 0, 0, 3),
        );
        cx.update(|window, _| window.refresh());
        draw(cx);
        assert_translated("Find count", &recorder.take_uncut(), &["x".to_owned()]);

        answer_none(&view, &mut peer, cx);
        assert_translated("No results", &recorder.take_uncut(), &["xy".to_owned()]);

        // A search the client could not queue says why, as the error's Display.
        view.update(cx, |view, cx| {
            if let Some(bar) = view.find.as_mut() {
                bar.search.send_failed(&spaceport_client::Error::Full);
            }
            cx.notify();
        });
        draw(cx);
        let shown = recorder.take_uncut();
        let error = spaceport_client::Error::Full.to_string();
        assert!(
            shown.iter().any(|line| line.trim() == error),
            "Failed search did not show its error: {shown:#?}"
        );
        assert_no_leaks(
            "Failed search",
            &shown,
            &["xy".to_owned(), error.to_owned()],
        );

        cx.simulate_keystrokes("escape");
        cx.update(|window, cx| view.update(cx, |view, cx| view.enter_copy_mode(window, cx)));
        cx.update(|window, _| window.refresh());
        draw(cx);
        assert_translated("Copy mode", &recorder.take_uncut(), &[]);
    });
}

/// Types another letter and answers that it matches nothing.
fn answer_none(view: &Entity<SpaceportWindow>, peer: &mut MockPeer, cx: &mut VisualTestContext) {
    cx.simulate_keystrokes("y");
    let request = next_request(peer);
    answer(view, peer, cx, &request, matches(&[], 0, 0, 0));
    cx.update(|window, _| window.refresh());
    draw(cx);
}
