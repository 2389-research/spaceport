// ABOUTME: Exercises the Briefing question draft's inputs by keyboard: Enter in the editor, Tab to a field.
// ABOUTME: Pins that a new chat session asking the same question starts with an empty draft.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use super::question::{key_of, open_view};
use super::question_draft::{
    assert_nothing_sent, checks_question, click, draft_text, seed_p0, text_and_editor_question,
};
use super::surface::{draw, surface_snapshot};
use crate::briefing::question::{Act, Block, Draft, Pick};
use gpui::TestAppContext;
use spaceport_client::protocol::AgentStatus;

/// The editor's field leaves Enter to its owner, as the chat form does: the
/// block writes the line break, and the Briefing surface takes no action.
#[gpui::test]
fn enter_in_the_editor_writes_one_line_break_and_closes_nothing(cx: &mut TestAppContext) {
    let listing = surface_snapshot(&[("p0", "Mira", AgentStatus::Working, 4)]);
    let (view, cx) = open_view(cx, listing, "p0");
    let before = seed_p0(&view, cx, text_and_editor_question());
    draw(cx);
    draw(cx);
    click(cx, "briefing-question-input-1");
    cx.simulate_input("one");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    cx.simulate_input("two");
    cx.run_until_parked();
    draw(cx);
    assert_eq!(
        draft_text(&view, cx, "notes").as_deref(),
        Some("one\ntwo"),
        "Enter writes one line break in the editor, not none and not two"
    );
    assert!(
        view.read_with(cx, |view, _| view.briefing_surface.is_some()),
        "Enter in the editor leaves Briefing open"
    );
    assert_nothing_sent(&view, cx, &before);
}

/// The text and editor inputs are tab stops like the option rows: the
/// Briefing surface's own Tab lands on them and typing gets in.
#[gpui::test]
fn tab_from_the_surface_reaches_the_text_field_and_typing_lands(cx: &mut TestAppContext) {
    let listing = surface_snapshot(&[("p0", "Mira", AgentStatus::Working, 4)]);
    let (view, cx) = open_view(cx, listing, "p0");
    let before = seed_p0(&view, cx, text_and_editor_question());
    draw(cx);
    draw(cx);
    let name = view
        .read_with(cx, |view, cx| {
            view.briefing_draft.focus_for_test("name", cx)
        })
        .expect("the name field's input exists");
    let mut reached = false;
    cx.update(|window, cx| {
        window.activate_window();
        window.blur(cx);
        for _ in 0..40 {
            window.focus_next(cx);
            if name.is_focused(window) {
                reached = true;
                break;
            }
        }
    });
    assert!(reached, "Tab reaches the text field");
    cx.simulate_input("hello");
    cx.run_until_parked();
    draw(cx);
    assert_eq!(draft_text(&view, cx, "name").as_deref(), Some("hello"));
    assert_nothing_sent(&view, cx, &before);
}

/// A new chat session asking the same question in the same pane is not the
/// session the draft was filled for: the draft clears.
#[test]
fn a_draft_does_not_follow_a_new_chat_session_asking_the_same_question() {
    let mut block = Block {
        row: key_of("p0"),
        session: Some("session-one".into()),
        question: checks_question(),
    };
    let mut draft = Draft::default();
    draft.show("local", Some(&block));
    let toggle = Act::Toggle(Pick {
        row: block.row.clone(),
        question: block.question.id,
        field: "checks".into(),
        option: "lint".into(),
    });
    assert!(draft.act(&toggle));
    assert_eq!(draft.checked_ids_for_test("checks"), ["lint"]);
    block.session = Some("session-two".into());
    draft.show("local", Some(&block));
    assert!(
        draft.checked_ids_for_test("checks").is_empty(),
        "another session's identical question starts with an empty draft"
    );
}
