// ABOUTME: Checks chat links whose label names another site ask before opening.
// ABOUTME: Covers bold and code labels, honest links, and the question's answer.
use super::*;
use crate::{SpaceportWindow, menu::Page};
use gpui::{Entity, Modifiers, Pixels, Point, TestAppContext, VisualTestContext, point, px};
use spaceport_client::ConnectTarget;

/// A window showing `source` as an agent message, with its prose drawn.
fn shown<'a>(
    source: &str,
    cx: &'a mut TestAppContext,
) -> (
    Entity<SpaceportWindow>,
    crate::window::MockPeer,
    Program,
    Peer,
    &'a mut VisualTestContext,
) {
    let (view, peer, cx) = overlay::open(cx, ConnectTarget::Local);
    let program = Program::new();
    let stream = overlay::attach_with(
        &view,
        &program,
        snapshot(cursor(1, 0), vec![agent(1, source)]),
        cx,
    );
    cx.run_until_parked();
    (view, peer, program, stream, cx)
}

fn page(view: &Entity<SpaceportWindow>, cx: &VisualTestContext) -> Option<Page> {
    view.read_with(cx, |view, _| view.menu.page)
}

/// The first character of the chat's prose, where a link at its start sits.
fn first_character(cx: &mut VisualTestContext) -> Point<Pixels> {
    let prose = cx.debug_bounds("chat-prose").unwrap();
    point(prose.origin.x + px(8.), prose.center().y)
}

/// Clicks the link at the start of `source` and answers the question it asks.
fn asks_first(source: &str, cx: &mut TestAppContext) {
    let (view, _peer, _program, _stream, cx) = shown(source, cx);
    let link = first_character(cx);
    assert!(cx.opened_url().is_none(), "{source}: drawing opens nothing");
    cx.simulate_click(link, Modifiers::default());
    assert_eq!(page(&view, cx), Some(Page::OpenLink), "{source}");
    assert!(cx.opened_url().is_none(), "{source}: nothing opens yet");
    // A hurried Enter cancels, so nothing opens.
    cx.simulate_keystrokes("enter");
    assert_eq!(page(&view, cx), None, "{source}");
    assert!(
        cx.opened_url().is_none(),
        "{source}: cancelling opens nothing"
    );
    cx.simulate_click(link, Modifiers::default());
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
    assert!(cx.debug_bounds("open-link-site").is_some(), "{source}");
    let open = cx.debug_bounds("open-link-yes").unwrap().center();
    cx.simulate_click(open, Modifiers::default());
    assert_eq!(
        cx.opened_url().as_deref(),
        Some("https://example.net/login"),
        "{source}"
    );
    assert_eq!(page(&view, cx), None, "{source}");
}

#[gpui::test]
fn a_chat_link_whose_text_names_another_site_asks_first(cx: &mut TestAppContext) {
    asks_first("[github.com/login](https://example.net/login)", cx);
}

#[gpui::test]
fn a_chat_link_with_bold_text_asks_with_its_shown_text(cx: &mut TestAppContext) {
    asks_first("[github.**com**/login](https://example.net/login)", cx);
}

#[gpui::test]
fn a_chat_link_with_code_text_asks_with_its_shown_text(cx: &mut TestAppContext) {
    asks_first("[github.`com`/login](https://example.net/login)", cx);
}

#[gpui::test]
fn an_honest_chat_link_opens_without_a_question(cx: &mut TestAppContext) {
    let source = "[github.com/login](https://github.com/login)";
    let (view, _peer, _program, _stream, cx) = shown(source, cx);
    let link = first_character(cx);
    cx.simulate_click(link, Modifiers::default());
    assert_eq!(page(&view, cx), None);
    assert_eq!(cx.opened_url().as_deref(), Some("https://github.com/login"));
}
