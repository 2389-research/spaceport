// ABOUTME: Checks chat links whose label names another site ask before opening.
// ABOUTME: Covers bold and code labels, the plain fallback, and honest links.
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

/// An answer too large to parse richly, so it draws through the plain line
/// fallback, with `line` after the words that overflow it.
fn long_answer(line: &str) -> String {
    let mut text = "a ".repeat(4096);
    text.push('\n');
    text.push_str(line);
    text
}

/// The link line at the bottom of the message's plain-text fallback.
fn link_line(cx: &mut VisualTestContext) -> Point<Pixels> {
    let line = cx.debug_bounds("chat-agent-line-1").unwrap();
    point(line.origin.x + px(8.), line.center().y)
}

/// Clicks `link` and answers the question it asks: a hurried Enter opens
/// nothing, and only the confirm button opens `expected`.
fn answers_question(
    view: &Entity<SpaceportWindow>,
    link: Point<Pixels>,
    expected: &str,
    cx: &mut VisualTestContext,
) {
    assert!(cx.opened_url().is_none(), "clicking the link opens nothing");
    cx.simulate_click(link, Modifiers::default());
    assert_eq!(page(view, cx), Some(Page::OpenLink));
    assert!(cx.opened_url().is_none(), "nothing opens yet");
    // A hurried Enter cancels, so nothing opens.
    cx.simulate_keystrokes("enter");
    assert_eq!(page(view, cx), None);
    assert!(cx.opened_url().is_none(), "cancelling opens nothing");
    cx.simulate_click(link, Modifiers::default());
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
    assert!(cx.debug_bounds("open-link-site").is_some());
    let open = cx.debug_bounds("open-link-yes").unwrap().center();
    cx.simulate_click(open, Modifiers::default());
    assert_eq!(cx.opened_url().as_deref(), Some(expected));
    assert_eq!(page(view, cx), None);
}

/// Clicks the link at the start of `source` and answers the question it asks.
fn asks_first(source: &str, cx: &mut TestAppContext) {
    let (view, _peer, _program, _stream, cx) = shown(source, cx);
    let link = first_character(cx);
    answers_question(&view, link, "https://example.net/login", cx);
}

#[gpui::test]
fn a_chat_link_whose_text_names_another_site_asks_first(cx: &mut TestAppContext) {
    asks_first("[github.com/login](https://example.net/login)", cx);
}

#[gpui::test]
fn a_chat_link_whose_label_says_more_about_the_site_asks_first(cx: &mut TestAppContext) {
    asks_first("[example.com details](https://example.net/login)", cx);
}

#[gpui::test]
fn a_chat_link_whose_label_says_more_about_its_own_site_opens(cx: &mut TestAppContext) {
    let source = "[github.com details](https://github.com/details)";
    let (view, _peer, _program, _stream, cx) = shown(source, cx);
    let link = first_character(cx);
    cx.simulate_click(link, Modifiers::default());
    assert_eq!(page(&view, cx), None);
    assert_eq!(
        cx.opened_url().as_deref(),
        Some("https://github.com/details")
    );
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

#[gpui::test]
fn a_disguised_link_in_the_plain_text_fallback_asks_first(cx: &mut TestAppContext) {
    let source = long_answer("[github.com/login](https://example.net/login)");
    let (view, _peer, _program, _stream, cx) = shown(&source, cx);
    let link = link_line(cx);
    answers_question(&view, link, "https://example.net/login", cx);
}

#[gpui::test]
fn a_bare_url_in_the_plain_text_fallback_opens_without_a_question(cx: &mut TestAppContext) {
    let source = long_answer("https://example.net/login");
    let (view, _peer, _program, _stream, cx) = shown(&source, cx);
    let link = link_line(cx);
    cx.simulate_click(link, Modifiers::default());
    assert_eq!(page(&view, cx), None);
    assert_eq!(
        cx.opened_url().as_deref(),
        Some("https://example.net/login")
    );
}

#[gpui::test]
fn a_single_label_host_spoof_in_chat_asks_first(cx: &mut TestAppContext) {
    let source = "[https://localhost](https://localhost.attacker.com/login)";
    let (view, _peer, _program, _stream, cx) = shown(source, cx);
    let link = first_character(cx);
    answers_question(&view, link, "https://localhost.attacker.com/login", cx);
}

#[gpui::test]
fn a_single_label_host_spoof_in_the_plain_text_fallback_asks_first(cx: &mut TestAppContext) {
    let source = long_answer("[https://github](https://github.attacker.com/login)");
    let (view, _peer, _program, _stream, cx) = shown(&source, cx);
    let link = link_line(cx);
    answers_question(&view, link, "https://github.attacker.com/login", cx);
}

#[gpui::test]
fn a_malformed_url_in_the_plain_text_fallback_opens_nothing(cx: &mut TestAppContext) {
    let source = long_answer("[docs](https://[bad)");
    let (view, _peer, _program, _stream, cx) = shown(&source, cx);
    let link = link_line(cx);
    cx.simulate_click(link, Modifiers::default());
    assert_eq!(page(&view, cx), None);
    assert!(cx.opened_url().is_none());
}

#[gpui::test]
fn a_chat_link_with_newline_after_bare_site_asks_first(cx: &mut TestAppContext) {
    let source = "[github.com\nlogin](https://evil.net/)";
    let (view, _peer, _program, _stream, cx) = shown(source, cx);
    let link = first_character(cx);
    answers_question(&view, link, "https://evil.net/", cx);
}

#[gpui::test]
fn a_chat_link_with_hard_break_after_bare_site_asks_first(cx: &mut TestAppContext) {
    let source = "[github.com  \nlogin](https://evil.net/)";
    let (view, _peer, _program, _stream, cx) = shown(source, cx);
    let prose = cx.debug_bounds("chat-prose").unwrap();
    let link = point(prose.origin.x + px(8.), prose.origin.y + px(8.));
    answers_question(&view, link, "https://evil.net/", cx);
}

#[gpui::test]
fn a_chat_link_with_tab_after_bare_site_asks_first(cx: &mut TestAppContext) {
    let source = "[github.com\tlogin](https://evil.net/)";
    let (view, _peer, _program, _stream, cx) = shown(source, cx);
    let link = first_character(cx);
    answers_question(&view, link, "https://evil.net/", cx);
}
