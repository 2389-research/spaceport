// ABOUTME: Counts the edits a question draft accepts, which a review records.
// ABOUTME: Proves typing, ticking and undoing all move the count, and a
// ABOUTME: replaced or spent draft names no reviewed revision.
//!
//! A review of a structured answer is written down with the revision of the
//! draft it read. These cases drive the real form, so the count is the form's
//! own: none of them compares the answer's words to guess one, which is how a
//! draft that was edited and put back would pass for an untouched one.

use super::*;
use crate::chat::question_form::{Card, Edits, Forms};
use crate::i18n::fl;
use spaceport_settings::{Config, Theme};

/// The revision the form's first draft would hand a review of it, panicking
/// when the form holds no draft at all.
fn revision(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> Option<u64> {
    let card = view.read_with(cx, |view, _| {
        view.chats
            .pane("w1:p1")
            .and_then(|pane| pane.questions.card(0))
            .map(Card::edit_revision)
    });
    card.unwrap_or_else(|| panic!("the form holds no draft"))
}

/// One multi-select that takes a single tick, so a second one is refused.
fn one_tick() -> Question {
    Question {
        call_id: None,
        fields: vec![QuestionField {
            id: "checks".into(),
            kind: QuestionKind::MultiSelect {
                options: vec![choice("lint", "Lint"), choice("test", "Test")],
                max: Some(1),
            },
            label: "Which check should run?".into(),
            required: true,
        }],
        id: QuestionId(1),
        message: "Pick one check.".into(),
    }
}

#[gpui::test]
fn typing_and_ticking_each_count_an_edit(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = attach_with(&view, &program, asking(vec![two_fields()]), cx);
    assert_eq!(revision(&view, cx), Some(0), "a fresh draft is unreviewed");

    click("chat-question-option-0-0-0", cx);
    assert_eq!(revision(&view, cx), Some(1), "a tick is an edit");

    click("chat-question-input-0-1", cx);
    cx.simulate_input("run");
    assert_eq!(
        revision(&view, cx),
        Some(4),
        "each keystroke the field reports is one edit"
    );
}

#[gpui::test]
fn a_moved_cursor_and_a_tab_count_no_edit(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = attach_with(&view, &program, asking(vec![two_fields()]), cx);
    click("chat-question-option-0-0-0", cx);
    assert_eq!(revision(&view, cx), Some(1));

    // The arrow moves a multi-select's cursor without ticking anything, and
    // Tab walks the form: neither leaves a draft a review has to reread.
    cx.simulate_keystrokes("down");
    assert_eq!(
        revision(&view, cx),
        Some(1),
        "a cursor move answers nothing"
    );
    cx.simulate_keystrokes("tab");
    assert_eq!(revision(&view, cx), Some(1), "Tab does not edit the draft");
}

#[gpui::test]
fn a_tick_the_limit_refuses_counts_no_edit(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = attach_with(&view, &program, asking(vec![one_tick()]), cx);
    click("chat-question-option-0-0-0", cx);
    assert_eq!(revision(&view, cx), Some(1));

    click("chat-question-option-0-0-1", cx);
    assert_eq!(
        revision(&view, cx),
        Some(1),
        "the tick the field refused changed nothing"
    );
    assert!(
        cx.debug_bounds("chat-question-error-0-0").is_some(),
        "the refusal is still the form's own reason"
    );
}

#[gpui::test]
fn an_undone_choice_and_an_erased_answer_still_count(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = attach_with(&view, &program, asking(vec![two_fields()]), cx);

    click("chat-question-option-0-0-0", cx);
    click("chat-question-option-0-0-0", cx);
    assert_eq!(
        revision(&view, cx),
        Some(2),
        "a tick and the undo of it are two edits, not none"
    );
    assert!(
        !view.read_with(cx, |view, _| {
            view.chats
                .pane("w1:p1")
                .and_then(|pane| pane.questions.card(0))
                .is_some_and(|card| card.checked(0, 0))
        }),
        "the draft is back where the review read it"
    );

    click("chat-question-input-0-1", cx);
    cx.simulate_input("on");
    cx.simulate_keystrokes("backspace");
    cx.simulate_keystrokes("backspace");
    assert_eq!(
        revision(&view, cx),
        Some(6),
        "two keystrokes and the two that erased them"
    );
    assert_eq!(
        view.read_with(cx, |view, cx| {
            view.chats
                .pane("w1:p1")
                .and_then(|pane| pane.questions.card(0))
                .and_then(|card| card.typed(1, cx))
        }),
        Some(String::new()),
        "the field is empty again, and the count is not"
    );
}

#[gpui::test]
fn a_reworded_request_replaces_the_draft_and_its_count(cx: &mut TestAppContext) {
    let mut forms = Forms::default();
    let font = Config::default().ui;
    let theme = Theme::default();
    cx.update(|cx| forms.sync(&[two_fields()], None, &font, &theme, cx));
    cx.update(|_| {
        forms
            .card_mut(0)
            .unwrap_or_else(|| panic!("missing original draft"))
            .toggle(0, 0);
    });
    let reviewed = forms.card(0).and_then(Card::edit_revision);
    assert_eq!(reviewed, Some(1));

    // The source re-asks under the same id with other words: a replacement,
    // which carries neither the draft nor the revision a review named.
    let mut reworded = two_fields();
    reworded.message = "Pick the checks only.".into();
    let changed =
        cx.update(|cx| forms.sync(std::slice::from_ref(&reworded), None, &font, &theme, cx));
    assert!(changed, "the replacement is not the draft in hand");
    let replacement = forms
        .card(0)
        .unwrap_or_else(|| panic!("missing replacement"));
    assert_eq!(
        replacement.edit_revision(),
        Some(0),
        "a replaced draft starts a count of its own"
    );
    assert_ne!(
        replacement.edit_revision(),
        reviewed,
        "the reviewed revision cannot survive the replacement"
    );
    assert!(!replacement.checked(0, 0), "nor do the old draft's ticks");

    // The same request read again is the draft the person was editing.
    cx.update(|_| {
        forms
            .card_mut(0)
            .unwrap_or_else(|| panic!("missing replacement draft"))
            .toggle(0, 1);
    });
    let kept = cx.update(|cx| forms.sync(&[reworded], None, &font, &theme, cx));
    assert!(!kept, "the same request keeps its draft");
    assert_eq!(
        forms.card(0).and_then(Card::edit_revision),
        Some(1),
        "and the count it had accepted"
    );
}

#[gpui::test]
fn a_spent_count_names_no_revision_and_the_form_does_not_send(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = attach_with(&view, &program, asking(vec![two_fields()]), cx);
    view.update(cx, |view, _| {
        let card = view
            .chats
            .pane_mut("w1:p1")
            .and_then(|pane| pane.questions.card_mut(0))
            .unwrap_or_else(|| panic!("missing question form"));
        card.count_edits(Edits::Counted(u64::MAX));
    });

    click("chat-question-option-0-0-0", cx);
    assert_eq!(
        revision(&view, cx),
        None,
        "an edit past the last revision names none"
    );
    click("chat-question-option-0-0-1", cx);
    assert_eq!(revision(&view, cx), None, "a spent count stays spent");

    // A spent count names no reviewed revision, so the form records no review
    // and sends nothing; the draft stays with the person.
    click("chat-question-submit-0", cx);
    assert!(
        cx.debug_bounds("chat-review-0-submit").is_none(),
        "a spent draft records no review"
    );
    assert_eq!(
        view.read_with(cx, |view, _| view
            .chats
            .pane("w1:p1")
            .and_then(|pane| pane.error.clone())),
        Some(fl!("chat-question-review-unavailable"))
    );
    assert!(
        view.read_with(cx, |view, _| view
            .chats
            .pane("w1:p1")
            .is_some_and(|pane| pane.answers.answering(QuestionId(1)).is_none())),
        "nothing is in flight"
    );
    assert!(
        view.read_with(cx, |view, _| view
            .chats
            .pane("w1:p1")
            .is_some_and(|pane| !pane.questions.card(0).is_some_and(Card::sending))),
        "nothing waits for an acknowledgement"
    );
}
