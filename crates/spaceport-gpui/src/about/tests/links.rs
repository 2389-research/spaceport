//! The links the document always had: each opens its own address with the
//! pointer, and the page's keyboard opens the same address from the stop it
//! holds.

use super::*;

/// Draws the box on the ordinary route at the reference's size.
fn draw(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) {
    cx.simulate_resize(size(px(505.), px(627.)));
    open_document(view, cx);
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

/// Every link the reading area draws, with the address it opens.
fn links() -> [(&'static str, String); 5] {
    [
        ("about-repository", REPOSITORY.to_owned()),
        ("about-website", WEBSITE.to_owned()),
        ("about-upstream-repository", UPSTREAM_REPOSITORY.to_owned()),
        ("about-license", LICENSE_URL.to_owned()),
        ("about-notices", NOTICE.to_owned()),
    ]
}

/// Pressing a link opens its own address, and leaves the box open behind the
/// browser.
#[gpui::test]
fn a_press_opens_the_address_the_row_names(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    draw(&view, cx);
    for (selector, url) in links() {
        let link = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is not drawn"));
        cx.simulate_click(link.center(), Modifiers::default());
        assert_eq!(cx.opened_url(), Some(url), "{selector}");
        view.read_with(cx, |view, _| assert_eq!(view.menu.page, Some(Page::About)));
    }
}

/// The page's keyboard opens the same address the row does: a link that only
/// answers a pointer is not a link a keyboard user has.
#[gpui::test]
fn the_keyboard_opens_the_same_addresses(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    draw(&view, cx);
    let stops = [
        (Field::Repository, REPOSITORY),
        (Field::Website, WEBSITE),
        (Field::Upstream, UPSTREAM_REPOSITORY),
        (Field::License, LICENSE_URL),
        (Field::Notices, NOTICE),
    ];
    for (stop, url) in stops {
        view.update(cx, |view, cx| {
            view.about.focused = stop;
            cx.notify();
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.simulate_keystrokes("enter");
        assert_eq!(cx.opened_url(), Some(url.to_owned()), "{stop:?}");
    }
}

/// The stop the keyboard holds is drawn on the row it holds: the link keeps the
/// underline the pointer would give it, so a keyboard user can see where they
/// are.
#[gpui::test]
fn the_held_link_is_drawn_as_held(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    draw(&view, cx);
    view.update(cx, |view, cx| {
        view.about.focused = Field::License;
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let reading = cx.debug_bounds("about-reading").expect("the document");
    let license = cx.debug_bounds("about-license").expect("the license link");
    assert!(license.left() >= reading.left() && license.right() <= reading.right());
    // The ring is the page's own, so the stop is also where Enter lands.
    view.read_with(cx, |view, _| assert_eq!(view.about.focused, Field::License));
}
