use super::*;
use crate::sidebar::layout_tests::fixture_window;
use gpui::{TestAppContext, px};

mod wrapping;

#[gpui::test]
fn a_flash_fades_in_takes_new_text_in_place_and_fades_out(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_window);
    view.update(cx, |view, cx| {
        assert!(view.flash_shown().is_none());
        view.show_flash(Flash::success("copied"), cx);
        let (_, shown) = view.flash_shown().expect("a flash shows");
        assert!(shown < 1., "{shown}");
        assert!(view.flash_moving());

        // A second gesture answered while one is up does not fade again.
        let since = view.flash_motion.since;
        view.show_flash(Flash::warning("nothing to copy"), cx);
        assert_eq!(view.flash_motion.since, since);

        let expires = view.flash.as_ref().map(|(_, expires)| *expires);
        assert!(view.tick_flash(expires.unwrap_or_else(Instant::now)));
        assert!(view.flash.is_none());
        let (flash, shown) = view.flash_shown().expect("it fades out");
        assert_eq!(flash.text, "nothing to copy");
        assert!(shown > 0.9, "{shown}");
        assert!(view.flash_moving());

        // A new one cancels the fading copy.
        view.show_flash(Flash::hint("try this"), cx);
        assert!(view.flash_motion.leaving.is_none());
    });
}

/// The flash wears the toast card's chrome — the panel's padding, the shared
/// round badge at the left — while keeping its own timer, queue and placement.
#[gpui::test]
fn a_flash_wears_the_toast_cards_chrome(cx: &mut TestAppContext) {
    use crate::sidebar::layout_tests::full_draw;
    let (view, cx) = cx.add_window_view(fixture_window);
    view.update(cx, |view, cx| {
        view.show_flash(Flash::warning("nothing to copy"), cx);
        view.flash_motion.since = None;
    });
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    let card = cx.debug_bounds("flash").expect("the flash drew");
    let badge = cx
        .debug_bounds("flash-badge")
        .expect("the card's badge drew");
    assert_eq!(badge.size.width, px(28.));
    assert_eq!(badge.size.height, px(28.));
    // The card's ten-pixel padding and its one-pixel edge.
    assert_eq!(badge.left() - card.left(), px(11.));
    assert_eq!(badge.top() - card.top(), px(11.));
}
