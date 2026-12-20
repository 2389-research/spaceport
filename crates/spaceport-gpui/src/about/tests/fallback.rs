//! When a frame cannot draw, the box falls back to the plain document: the
//! credits alone, with OK and Escape still closing the box, and the renderer
//! tried again only when the box opens anew.

use super::*;
use crate::about::handoff::Injected;

/// Asks the stage to answer its next draw with `injected` rather than drawing.
fn inject(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext, injected: Injected) {
    view.update(cx, |view, cx| {
        view.about_frame
            .update(cx, |frame, _| frame.inject(injected));
    });
}

/// Draws one window frame and asserts the box is on the plain credits, with
/// every row of the NFO still readable and no stage drawn.
fn assert_plain(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.draw(cx).clear(cx));
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.about.route,
            Route::Plain,
            "the box did not fall back to the plain document"
        );
    });
    assert!(
        cx.debug_bounds("about-stage").is_none(),
        "the stage is still drawn"
    );
    assert!(
        cx.debug_bounds("about-reading").is_none(),
        "the 1.0 reading area is still drawn"
    );
    for row in ROWS {
        assert!(
            cx.debug_bounds(row).is_some(),
            "the plain credits are missing {row}"
        );
    }
}

/// A frame that comes back as a failure falls back to the plain document; OK
/// still closes the box; and reopening tries the renderer again.
#[gpui::test]
fn a_failed_frame_falls_back_to_the_plain_document(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    open_the_box(&view, cx);
    inject(&view, cx, Injected::Error);
    display_frame(&view, cx);
    settle(cx);
    // The window's next display frame notices the failure and falls back.
    display_frame(&view, cx);
    assert_plain(&view, cx);

    // OK is the plain credits' own control and closes the box directly.
    let close = cx.debug_bounds("about-close").expect("OK is drawn");
    cx.simulate_click(close.center(), Modifiers::default());
    view.read_with(cx, |view, _| {
        assert!(view.menu.page.is_none(), "OK did not close the box");
    });

    // A reopen starts a new stage and asks the renderer again.
    open_the_box(&view, cx);
    display_frame(&view, cx);
    settle(cx);
    view.read_with(cx, |view, _| assert_eq!(view.about.route, Route::Document));
    assert!(
        showing(&view, cx).is_some(),
        "the reopened stage never drew a picture"
    );
}

/// A scene that panics while drawing is the same failure, and Escape still
/// closes the plain box in one step.
#[gpui::test]
fn a_panicking_draw_falls_back_and_escape_still_closes(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    open_the_box(&view, cx);
    display_frame(&view, cx);
    settle(cx);
    assert!(showing(&view, cx).is_some(), "the first frame never drew");

    inject(&view, cx, Injected::Panic);
    // A direct state change asks for a new picture, which fails.
    cx.simulate_keystrokes("v");
    display_frame(&view, cx);
    settle(cx);
    display_frame(&view, cx);
    assert_plain(&view, cx);

    cx.simulate_keystrokes("escape");
    view.read_with(cx, |view, _| {
        assert!(
            view.menu.page.is_none(),
            "Escape did not close the plain box"
        );
    });
}
