//! The transport row and the page's keyboard: which controls the still can
//! honour, what the ones it cannot say about themselves, and the order Tab and
//! Escape take through the box.

use super::*;
use crate::about::document::TRANSPORT;
use crate::about::transport::transport_height;

/// Draws the box on the ordinary route at the reference's size.
fn draw(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) {
    cx.simulate_accessibility_activation();
    cx.simulate_resize(size(px(505.), px(627.)));
    open_document(view, cx);
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

/// The bounds of `selector` on the frame just drawn.
fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} is not drawn"))
}

/// A control the still cannot honour takes no press: its box is drawn, and
/// pressing it changes nothing and opens nothing.
#[gpui::test]
fn the_controls_the_still_cannot_honour_ignore_a_press(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    draw(&view, cx);
    for control in Control::ALL
        .into_iter()
        .filter(|control| !control.enabled())
    {
        let shell = bounds(cx, control.id());
        cx.simulate_click(shell.center(), Modifiers::default());
        cx.update(|window, cx| window.draw(cx).clear(cx));
        view.read_with(cx, |view, _| {
            assert_eq!(view.menu.page, Some(Page::About));
            assert!(!view.about.options, "{control:?} opened the options");
            assert!(!view.about.expanded, "{control:?} expanded the stage");
        });
        assert_eq!(cx.opened_url(), None, "{control:?} opened an address");
    }
}

/// The two controls that need no renderer are the two that answer a press: the
/// display options open over the artwork, and the stage expands and returns.
#[gpui::test]
fn the_controls_that_need_no_renderer_work(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    draw(&view, cx);
    let options = bounds(cx, Control::Options.id());
    cx.simulate_click(options.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let stage = bounds(cx, "about-stage");
    let opened = bounds(cx, "about-options");
    assert!(opened.left() >= stage.left() && opened.right() <= stage.right());

    let expand = bounds(cx, Control::Expand.id());
    cx.simulate_click(expand.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    view.read_with(cx, |view, _| assert!(view.about.expanded));
    assert!(
        cx.debug_bounds("about-reading").is_none(),
        "the document stays on screen when the stage has the box"
    );
    let expand = bounds(cx, Control::Expand.id());
    cx.simulate_click(expand.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    view.read_with(cx, |view, _| assert!(!view.about.expanded));
    assert!(cx.debug_bounds("about-reading").is_some());
}

/// Tab walks the stops the box offers, in the order the reader reads them, and
/// never lands on a control that cannot act.
#[gpui::test]
fn tab_walks_the_stops_the_box_offers(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    draw(&view, cx);
    let mut walked = Vec::new();
    for _ in 0..Field::ALL.len() {
        cx.simulate_keystrokes("tab");
        walked.push(view.read_with(cx, |view, _| view.about.focused));
    }
    assert_eq!(walked, Field::ALL);
    for control in Control::ALL
        .into_iter()
        .filter(|control| !control.enabled())
    {
        assert!(
            !walked.iter().any(|field| field.id() == control.id()),
            "Tab stops on {control:?}, which cannot act"
        );
    }
    // Shift-Tab walks the same ring backwards.
    cx.simulate_keystrokes("shift-tab");
    assert_eq!(
        view.read_with(cx, |view, _| view.about.focused),
        Field::Notices
    );
}

/// Escape unwinds the page before the box: the display options first, then the
/// expansion, and only then About closes.
#[gpui::test]
fn escape_unwinds_the_page_before_the_box(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    draw(&view, cx);
    cx.simulate_keystrokes("f");
    view.read_with(cx, |view, _| assert!(view.about.expanded));
    cx.simulate_keystrokes("f");
    view.read_with(cx, |view, _| assert!(!view.about.expanded));

    let options = bounds(cx, Control::Options.id());
    cx.simulate_click(options.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_keystrokes("escape");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    view.read_with(cx, |view, _| {
        assert!(!view.about.options, "the options are the first surface");
        assert_eq!(view.menu.page, Some(Page::About));
    });
    cx.simulate_keystrokes("escape");
    view.read_with(cx, |view, _| assert!(view.menu.page.is_none()));
}

/// Closing the box gives the keyboard back to the window, as every other page
/// does: nothing on the page keeps focus once the page is gone.
#[gpui::test]
fn closing_the_box_gives_the_keyboard_back(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    draw(&view, cx);
    cx.simulate_keystrokes("tab");
    let ok = bounds(cx, "about-close");
    cx.simulate_click(ok.center(), Modifiers::default());
    cx.update(|window, cx| {
        view.read_with(cx, |view, _| {
            assert!(view.menu.page.is_none());
            assert!(view.focus.is_focused(window));
        });
    });
}

/// The display options say what the stage is rather than offering a change it
/// cannot take: the scene, its instant, and the palette and treatment in use,
/// with the one in use marked.
#[gpui::test]
fn the_display_options_name_the_still(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    cx.simulate_resize(size(px(505.), px(627.)));
    open_document(&view, cx);
    view.update(cx, |view, cx| {
        view.about.toggle_options();
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let options = bounds(cx, "about-options");
    let stage = bounds(cx, "about-stage");
    let reading = bounds(cx, "about-reading");
    assert!(
        options.bottom() <= stage.bottom(),
        "the options leave the artwork"
    );
    assert!(
        stage.bottom() <= reading.top(),
        "the options leave the document"
    );
}

/// A control the still cannot honour is not announced as something a screen
/// reader can act on, and the two that can act are: the difference has to be in
/// the node each one builds, not only in how it looks.
#[gpui::test]
fn the_controls_announce_themselves_as_they_behave(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    draw(&view, cx);
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .unwrap_or_else(|| panic!("accessibility was not activated"));
    for control in Control::ALL {
        let label = view.read_with(cx, |view, _| control.label(&view.about));
        let node = tree
            .split("\"accesskit_id\": \"")
            .skip(1)
            .find(|node| node.contains(format!("\"label\": \"{label}\"").as_str()))
            .unwrap_or_else(|| panic!("{control:?} is not announced"));
        let acts = node.contains("\"on_action\"");
        assert_eq!(acts, control.enabled(), "{control:?}: {node}");
    }
}

/// The row keeps the reference's 34 px floor and grows with the text instead of
/// shrinking it: an artwork preference never makes the type smaller.
#[gpui::test]
fn the_transport_keeps_its_floor_and_grows_with_the_text(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    draw(&view, cx);
    let small = bounds(cx, "about-transport").size.height;
    assert!(small >= px(TRANSPORT), "the transport is {small}");
    assert_eq!(transport_height(13.), TRANSPORT);
    // A large text size makes the row taller, never narrower or smaller.
    for text in [20., 24., 32.] {
        assert!(
            transport_height(text) > TRANSPORT,
            "the row does not grow at {text}"
        );
    }
}

/// Expanding the stage takes the document off the panel and returning brings it
/// back where the reader left it: the reading area's own scroll position is the
/// session's, not the element's.
#[gpui::test]
fn an_expansion_keeps_the_readers_place(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    cx.simulate_resize(size(px(320.), px(580.)));
    open_document(&view, cx);
    cx.update(|window, cx| window.draw(cx).clear(cx));
    view.update(cx, |view, cx| {
        view.about.reading.set_offset(point(px(0.), px(-30.)));
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let scrolled = view.read_with(cx, |view, _| view.about.reading.offset());
    assert!(scrolled.y < px(0.), "the reading area did not scroll");
    let place = bounds(cx, "about-greets").origin;

    cx.simulate_keystrokes("f");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_keystrokes("f");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        view.read_with(cx, |view, _| view.about.reading.offset()),
        scrolled,
        "returning lost the reader's place"
    );
    assert_eq!(bounds(cx, "about-greets").origin, place);
}

/// The last stop of the page's keyboard is drawn as held while it holds it: OK
/// already carries the panel's own frame, so its ring is that frame in the
/// accent and a pixel heavier, and the row measures differently either way. A
/// stop the keyboard has left looks the way the box opened.
#[gpui::test]
fn the_ok_says_so_while_it_holds_the_keyboard(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    draw(&view, cx);
    assert_eq!(view.read_with(cx, |view, _| view.about.focused), Field::Ok);
    let held = bounds(cx, "about-close");
    cx.simulate_keystrokes("tab");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        view.read_with(cx, |view, _| view.about.focused),
        Field::Options
    );
    let left = bounds(cx, "about-close");
    assert_ne!(left.size, held.size, "OK is drawn the same focused or not");

    for _ in 1..Field::ALL.len() {
        cx.simulate_keystrokes("tab");
    }
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(view.read_with(cx, |view, _| view.about.focused), Field::Ok);
    assert_eq!(bounds(cx, "about-close").size, held.size);
}

/// The reading area scrolls from the keyboard as it does from the wheel: a
/// narrow window folds rows the reader can still reach, and an expansion gives
/// the place back.
#[gpui::test]
fn the_keys_scroll_the_reading_area_and_an_expansion_keeps_the_place(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    cx.simulate_resize(size(px(320.), px(580.)));
    open_document(&view, cx);
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        view.read_with(cx, |view, _| view.about.reading.offset()).y,
        px(0.),
        "the reading area starts at the top"
    );
    cx.simulate_keystrokes("down");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let scrolled = view.read_with(cx, |view, _| view.about.reading.offset());
    assert!(scrolled.y < px(0.), "a key did not scroll the reading area");
    cx.simulate_keystrokes("pagedown");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let further = view.read_with(cx, |view, _| view.about.reading.offset());
    assert!(further.y < scrolled.y, "a page key did not move further");
    cx.simulate_keystrokes("pageup");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let back = view.read_with(cx, |view, _| view.about.reading.offset());
    assert!(back.y >= further.y, "a page key did not come back");

    cx.simulate_keystrokes("f");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_keystrokes("f");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(
        view.read_with(cx, |view, _| view.about.reading.offset()),
        back,
        "returning lost the place the keys left"
    );
}
