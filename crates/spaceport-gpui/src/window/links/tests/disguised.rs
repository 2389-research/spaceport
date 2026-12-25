// ABOUTME: Clicks links whose text names another site, and answers the question they ask.
// ABOUTME: Checks that the hurried answers open nothing and honest links never ask.
use super::*;
use crate::menu::Page;

const TEXT: &str = "github.com/login";

/// A window showing `text` as an explicit hyperlink to `target`.
fn linked<'a>(
    text: &str,
    target: &str,
    cx: &'a mut gpui::TestAppContext,
) -> (
    Entity<SpaceportWindow>,
    &'a mut VisualTestContext,
    Point<Pixels>,
) {
    let peer = MockPeer::new();
    let (view, cx) = window(&peer, false, cx);
    let mut surface = wrapped(2);
    let frame = &mut Arc::make_mut(&mut surface).frame;
    frame.hyperlinks = vec![target.to_owned()];
    let length = text.chars().count();
    let glyphs = text.chars().chain(std::iter::repeat(' '));
    for (index, (cell, glyph)) in frame.cells.iter_mut().zip(glyphs).enumerate() {
        cell.symbol = glyph.to_string();
        cell.hyperlink = (index < length).then_some(0);
    }
    view.update(cx, |view, _| view.live.surface = Some(surface));
    cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
    let link = at(&view, cx, 2, 0);
    (view, cx, link)
}

fn page(view: &Entity<SpaceportWindow>, cx: &VisualTestContext) -> Option<Page> {
    view.read_with(cx, |view, _| view.menu.page)
}

#[gpui::test]
fn a_disguised_link_opens_only_from_its_own_button(cx: &mut gpui::TestAppContext) {
    let (view, cx, link) = linked(TEXT, "https://example.net/login", cx);
    let modifiers = spaceport_keymap::secondary_key();
    for key in ["enter", "escape"] {
        cx.simulate_click(link, modifiers);
        assert_eq!(page(&view, cx), Some(Page::OpenLink));
        cx.simulate_keystrokes(key);
        assert_eq!(page(&view, cx), None, "{key}");
        assert!(cx.opened_url().is_none(), "{key}");
    }
    for (button, opened) in [
        ("open-link-no", None),
        ("open-link-yes", Some("https://example.net/login")),
    ] {
        cx.simulate_click(link, modifiers);
        cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
        assert!(cx.debug_bounds("open-link-site").is_some());
        let position = cx.debug_bounds(button).unwrap().center();
        cx.simulate_click(position, Modifiers::default());
        assert_eq!(cx.opened_url().as_deref(), opened);
        assert_eq!(page(&view, cx), None);
    }
}

#[gpui::test]
fn an_honest_link_and_a_label_open_without_a_question(cx: &mut gpui::TestAppContext) {
    for (text, target) in [
        (TEXT, "https://github.com/login"),
        ("docs", "https://example.net/login"),
    ] {
        let (view, cx, link) = linked(text, target, cx);
        cx.simulate_click(link, spaceport_keymap::secondary_key());
        assert_eq!(page(&view, cx), None, "{text}");
        assert_eq!(cx.opened_url().as_deref(), Some(target));
    }
}

#[gpui::test]
fn a_very_long_address_keeps_its_site_and_buttons_in_view(cx: &mut gpui::TestAppContext) {
    let target = format!(
        "https://{}@example.net/{}",
        "a".repeat(3000),
        "b".repeat(3000)
    );
    let (_, cx, link) = linked(TEXT, &target, cx);
    cx.simulate_click(link, spaceport_keymap::secondary_key());
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
    let height = cx.update(|window, _| window.viewport_size().height);
    for part in ["open-link-site", "open-link-no", "open-link-yes"] {
        assert!(cx.debug_bounds(part).unwrap().bottom() <= height, "{part}");
    }
}
