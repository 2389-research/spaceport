// ABOUTME: Exercises Briefing's question draft: multi-select, text, editor, unsupported and retention.
// ABOUTME: Pins limits, UTF-8 byte bounds, field order, terminal survival and that nothing is sent.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use super::question::{
    chat_target, choice, key_of, open_view, picked, replace_transcript, transcript,
};
use super::surface::{draw as draw_surface, open_surface, surface_snapshot};
use super::*;
use crate::{
    NavigationTarget, SpaceportWindow,
    briefing::question::{Act, Block, Draft, Pick},
    chat::Route,
};
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext};
use spaceport_chat_protocol::{Question, QuestionField, QuestionId, QuestionKind, Transcript};
use spaceport_client::protocol::AgentStatus;

/// A multi-select field asking which checks to run, with a limit of two.
pub(super) fn checks_question() -> Question {
    Question {
        call_id: None,
        fields: vec![QuestionField {
            id: "checks".into(),
            kind: QuestionKind::MultiSelect {
                options: vec![
                    choice("lint", "Lint", None),
                    choice("test", "Test", None),
                    choice("fmt", "Format", None),
                ],
                max: Some(2),
            },
            label: "Which checks should run?".into(),
            required: true,
        }],
        id: QuestionId(1),
        message: "Tell me what to do.".into(),
    }
}

/// A required single-line field and an optional editor, each bounded to four
/// UTF-8 bytes.
pub(super) fn text_and_editor_question() -> Question {
    Question {
        call_id: None,
        fields: vec![
            QuestionField {
                id: "name".into(),
                kind: QuestionKind::Text {
                    max_length: Some(4),
                },
                label: "Your name".into(),
                required: true,
            },
            QuestionField {
                id: "notes".into(),
                kind: QuestionKind::Editor {
                    max_length: Some(4),
                },
                label: "Notes for the reviewer".into(),
                required: false,
            },
        ],
        id: QuestionId(1),
        message: "Tell me who you are.".into(),
    }
}

/// One single choice and one field this window cannot show.
fn unsupported_question() -> Question {
    Question {
        call_id: None,
        fields: vec![
            QuestionField {
                id: "speed".into(),
                kind: QuestionKind::Select {
                    options: vec![
                        choice("fast", "Fast", None),
                        choice("thorough", "Thorough", None),
                    ],
                },
                label: "How should it run?".into(),
                required: true,
            },
            QuestionField {
                id: "colour".into(),
                kind: QuestionKind::Unsupported {
                    kind: "color".into(),
                },
                label: "Pick a colour".into(),
                required: false,
            },
        ],
        id: QuestionId(1),
        message: "Tell me what to do.".into(),
    }
}

/// Four fields in question order: select, multi-select, text and editor.
fn ordered_question() -> Question {
    Question {
        call_id: None,
        fields: vec![
            QuestionField {
                id: "first".into(),
                kind: QuestionKind::Select {
                    options: vec![choice("alpha", "Alpha", None), choice("beta", "Beta", None)],
                },
                label: "First choice".into(),
                required: true,
            },
            QuestionField {
                id: "second".into(),
                kind: QuestionKind::MultiSelect {
                    options: vec![choice("x", "Xray", None), choice("y", "Yankee", None)],
                    max: Some(1),
                },
                label: "Second checks".into(),
                required: false,
            },
            QuestionField {
                id: "third".into(),
                kind: QuestionKind::Text { max_length: None },
                label: "Third line".into(),
                required: false,
            },
            QuestionField {
                id: "fourth".into(),
                kind: QuestionKind::Editor { max_length: None },
                label: "Fourth notes".into(),
                required: false,
            },
        ],
        id: QuestionId(1),
        message: "Fill these in order.".into(),
    }
}

/// One multi-select and one required text field, for the row and terminal
/// round-trip.
fn mixed_question(message: &str) -> Question {
    Question {
        call_id: None,
        fields: vec![
            QuestionField {
                id: "checks".into(),
                kind: QuestionKind::MultiSelect {
                    options: vec![choice("lint", "Lint", None), choice("test", "Test", None)],
                    max: Some(2),
                },
                label: "Which checks should run?".into(),
                required: true,
            },
            QuestionField {
                id: "name".into(),
                kind: QuestionKind::Text { max_length: None },
                label: "Your name".into(),
                required: true,
            },
        ],
        id: QuestionId(1),
        message: message.into(),
    }
}

/// Click the drawn control at `selector` and let the window process the click.
pub(super) fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let bounds = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} is drawn"));
    cx.simulate_click(bounds.center(), Modifiers::default());
    cx.run_until_parked();
}

/// Whether Briefing's own draft can be submitted as it stands.
fn answerable(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> bool {
    view.read_with(cx, |view, cx| view.briefing_draft.answerable(cx))
}

/// The ids of the options ticked in the draft's multi-select `field`.
fn checked_ids(
    view: &Entity<SpaceportWindow>,
    cx: &mut VisualTestContext,
    field: &str,
) -> Vec<String> {
    view.read_with(cx, |view, _| {
        view.briefing_draft.checked_ids_for_test(field)
    })
}

/// What the draft's text or editor field `field` holds.
pub(super) fn draft_text(
    view: &Entity<SpaceportWindow>,
    cx: &mut VisualTestContext,
    field: &str,
) -> Option<String> {
    view.read_with(cx, |view, cx| view.briefing_draft.text_for_test(field, cx))
}

/// The field ids the draft would answer, in the question's field order.
fn answered_fields(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> Vec<String> {
    view.read_with(cx, |view, cx| {
        view.briefing_draft.answered_fields_for_test(cx)
    })
}

/// Asserts that filling the draft touched no chat draft, answer, outbox, send
/// queue or terminal navigation.
pub(super) fn assert_nothing_sent(
    view: &Entity<SpaceportWindow>,
    cx: &mut VisualTestContext,
    before: &Transcript,
) {
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.pending_navigation, None,
            "filling the question opens no terminal"
        );
    });
    view.update(cx, |view, _| {
        let pane = view.chats.pane_mut("p0").expect("the chat");
        assert_eq!(
            pane.session.transcript(),
            before,
            "the chat transcript is untouched"
        );
        assert!(
            pane.questions.cards().is_empty(),
            "no chat form draft was created or changed"
        );
        assert!(
            pane.answers.answering(QuestionId(1)).is_none(),
            "no answer is in flight"
        );
        assert_eq!(
            pane.outbox.held().count(),
            0,
            "no command payload was queued"
        );
        assert!(
            pane.session.resend().is_empty(),
            "nothing was queued to send"
        );
    });
}

/// Seeds the attached chat of pane `p0` and returns the transcript it holds.
pub(super) fn seed_p0(
    view: &Entity<SpaceportWindow>,
    cx: &mut VisualTestContext,
    question: Question,
) -> Transcript {
    let asking = transcript(vec![question]);
    view.update(cx, |view, _| {
        view.chats
            .seed_attached_for_test(chat_target("p0", Route::Local), asking.clone())
            .expect("the seeded chat");
    });
    asking
}

/// Opens the two-row Briefing with the same mixed question on both chats, and
/// returns the transcript both hold.
fn open_mixed(
    cx: &mut TestAppContext,
) -> (Entity<SpaceportWindow>, &mut VisualTestContext, Transcript) {
    let listing = surface_snapshot(&[
        ("p0", "Mira", AgentStatus::Working, 4),
        ("p1", "Sol", AgentStatus::Blocked, 11),
    ]);
    let (view, cx) = open_view(cx, listing, "p0");
    let asking = transcript(vec![mixed_question("Tell me what to do.")]);
    for pane in ["p0", "p1"] {
        view.update(cx, |view, _| {
            view.chats
                .seed_attached_for_test(chat_target(pane, Route::Local), asking.clone())
                .expect("the seeded chat");
        });
    }
    draw(cx);
    draw(cx);
    (view, cx, asking)
}

/// Ticks one check and types a name into the mixed question.
fn fill_mixed(cx: &mut VisualTestContext, option: &'static str, name: &str) {
    click(cx, option);
    click(cx, "briefing-question-input-1");
    cx.simulate_input(name);
    cx.run_until_parked();
    draw(cx);
}

/// The drawn field groups appear top to bottom in question order.
fn assert_field_order(cx: &mut VisualTestContext) {
    let mut previous: Option<f32> = None;
    for selector in [
        "briefing-question-field-0",
        "briefing-question-field-1",
        "briefing-question-field-2",
        "briefing-question-field-3",
    ] {
        let bounds = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is drawn"));
        if let Some(previous) = previous {
            assert!(
                f32::from(bounds.origin.y) > previous,
                "{selector} draws below the field before it"
            );
        }
        previous = Some(f32::from(bounds.origin.y));
    }
}

/// Asserts the draft holds the fixtures' edits, whether or not a frame draws it.
fn assert_kept_mixed_draft(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext, what: &str) {
    assert_eq!(
        checked_ids(view, cx, "checks"),
        ["lint"],
        "{what}: the ticked option stays"
    );
    assert_eq!(
        draft_text(view, cx, "name").as_deref(),
        Some("Ada"),
        "{what}: the typed name stays"
    );
    assert!(answerable(view, cx), "{what}: the kept draft is complete");
}

/// Asserts the draft holds the fixtures' edits, through the draft and the
/// drawn frame.
fn assert_kept_mixed_edits(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext, what: &str) {
    assert_kept_mixed_draft(view, cx, what);
    let tree = drawn_tree(cx);
    assert_eq!(
        named(&tree, "Lint")["aria"]["toggled"].as_str(),
        Some("True"),
        "{what}: the checkbox stays ticked"
    );
    assert_eq!(
        named(&tree, "Your name")["aria"]["value"].as_str(),
        Some("Ada"),
        "{what}: the input keeps its text"
    );
}

/// Waits a frame for the restored Briefing surface to draw its question.
fn draw_restored(cx: &mut VisualTestContext) {
    draw_surface(cx);
    draw_surface(cx);
}

#[gpui::test]
fn a_multi_select_ticks_within_max_and_refuses_past_it(cx: &mut TestAppContext) {
    let listing = surface_snapshot(&[("p0", "Mira", AgentStatus::Working, 4)]);
    let (view, cx) = open_view(cx, listing, "p0");
    let before = seed_p0(&view, cx, checks_question());
    draw(cx);
    draw(cx);

    let tree = drawn_tree(cx);
    let lint = named(&tree, "Lint");
    assert_eq!(lint["aria"]["role"], "CheckBox");
    assert_eq!(lint["aria"]["toggled"].as_str(), Some("False"));
    named(
        &tree,
        &fl!(
            "briefing-question-required",
            field = "Which checks should run?"
        ),
    );
    assert_eq!(
        announced(&tree, &fl!("chat-question-limit", max = 2usize)),
        1,
        "the field states its limit"
    );
    assert!(
        !answerable(&view, cx),
        "an empty required multi-select is not answerable"
    );

    click(cx, "briefing-question-option-0-0");
    draw(cx);
    assert_eq!(checked_ids(&view, cx, "checks"), ["lint"]);
    assert_eq!(
        named(&drawn_tree(cx), "Lint")["aria"]["toggled"].as_str(),
        Some("True")
    );
    assert!(answerable(&view, cx), "one tick answers the required field");

    click(cx, "briefing-question-option-0-1");
    draw(cx);
    assert_eq!(checked_ids(&view, cx, "checks"), ["lint", "test"]);
    assert!(answerable(&view, cx));

    click(cx, "briefing-question-option-0-2");
    draw(cx);
    assert_eq!(
        checked_ids(&view, cx, "checks"),
        ["lint", "test"],
        "a tick past the limit changes no option"
    );
    let tree = drawn_tree(cx);
    assert_eq!(
        named(&tree, "Format")["aria"]["toggled"].as_str(),
        Some("False"),
        "the refused option stays clear"
    );
    assert_eq!(
        announced(
            &tree,
            &fl!(
                "chat-question-error-too-many",
                field = "Which checks should run?",
                max = 2usize
            )
        ),
        1,
        "the refusal names the field and its limit"
    );
    assert!(
        answerable(&view, cx),
        "the two options kept inside the limit still answer the field"
    );

    click(cx, "briefing-question-option-0-0");
    draw(cx);
    assert_eq!(
        checked_ids(&view, cx, "checks"),
        ["test"],
        "clearing a ticked option is always allowed"
    );
    assert_eq!(
        announced(
            &drawn_tree(cx),
            &fl!(
                "chat-question-error-too-many",
                field = "Which checks should run?",
                max = 2usize
            )
        ),
        0,
        "an accepted toggle clears the refusal notice"
    );
    assert!(answerable(&view, cx));

    click(cx, "briefing-question-option-0-1");
    draw(cx);
    assert!(checked_ids(&view, cx, "checks").is_empty());
    assert!(
        !answerable(&view, cx),
        "clearing the last tick leaves the required field empty"
    );

    assert_nothing_sent(&view, cx, &before);

    // The review marker was not advanced by these edits.
    view.update(cx, |view, cx| view.review_briefing_row(cx));
    draw(cx);
    named(&drawn_tree(cx), &fl!("briefing-review-done", name = "Mira"));
}

#[gpui::test]
fn text_keeps_typing_and_bounds_utf8_bytes(cx: &mut TestAppContext) {
    let listing = surface_snapshot(&[("p0", "Mira", AgentStatus::Working, 4)]);
    let (view, cx) = open_view(cx, listing, "p0");
    let before = seed_p0(&view, cx, text_and_editor_question());
    draw(cx);
    draw(cx);

    assert_eq!(draft_text(&view, cx, "name").as_deref(), Some(""));
    assert!(
        !answerable(&view, cx),
        "a required text field left empty is not answerable"
    );

    // Type two two-byte characters: four bytes, exactly the limit.
    click(cx, "briefing-question-input-0");
    cx.simulate_input("éé");
    cx.run_until_parked();
    draw(cx);
    assert_eq!(draft_text(&view, cx, "name").as_deref(), Some("éé"));
    assert_eq!(
        named(&drawn_tree(cx), "Your name")["aria"]["value"].as_str(),
        Some("éé")
    );
    assert!(
        answerable(&view, cx),
        "four UTF-8 bytes reach the limit exactly"
    );

    // A third two-byte character is six bytes: kept as typed, over the limit.
    cx.simulate_input("é");
    cx.run_until_parked();
    draw(cx);
    assert_eq!(
        draft_text(&view, cx, "name").as_deref(),
        Some("ééé"),
        "over-limit text is kept as typed, not split or dropped"
    );
    assert_eq!(
        named(&drawn_tree(cx), "Your name")["aria"]["value"].as_str(),
        Some("ééé")
    );
    assert!(
        !answerable(&view, cx),
        "six UTF-8 bytes are past the four-byte limit"
    );
    assert_eq!(
        announced(
            &drawn_tree(cx),
            &fl!(
                "chat-question-error-too-long",
                field = "Your name",
                max = 4usize
            )
        ),
        1,
        "the notice names the field and its byte limit"
    );

    view.update(cx, |view, cx| {
        view.briefing_draft.set_text_for_test("name", "éé", cx)
    });
    draw(cx);
    assert_eq!(
        announced(
            &drawn_tree(cx),
            &fl!(
                "chat-question-error-too-long",
                field = "Your name",
                max = 4usize
            )
        ),
        0,
        "returning inside the limit clears the notice"
    );
    assert!(answerable(&view, cx));

    // Whitespace is no answer, as in the chat form.
    view.update(cx, |view, cx| {
        view.briefing_draft.set_text_for_test("name", "   ", cx)
    });
    draw(cx);
    assert!(
        !answerable(&view, cx),
        "a whitespace-only required text field is empty"
    );
    assert_nothing_sent(&view, cx, &before);

    view.update(cx, |view, cx| view.review_briefing_row(cx));
    draw(cx);
    named(&drawn_tree(cx), &fl!("briefing-review-done", name = "Mira"));
}

#[gpui::test]
fn editor_bounds_utf8_bytes_even_when_optional(cx: &mut TestAppContext) {
    let listing = surface_snapshot(&[("p0", "Mira", AgentStatus::Working, 4)]);
    let (view, cx) = open_view(cx, listing, "p0");
    let before = seed_p0(&view, cx, text_and_editor_question());
    draw(cx);
    draw(cx);
    view.update(cx, |view, cx| {
        view.briefing_draft.set_text_for_test("name", "éé", cx)
    });

    // The multi-line editor obeys the same byte bound, even when optional.
    click(cx, "briefing-question-input-1");
    cx.simulate_input("日本");
    cx.run_until_parked();
    draw(cx);
    assert_eq!(draft_text(&view, cx, "notes").as_deref(), Some("日本"));
    assert!(
        !answerable(&view, cx),
        "an over-limit editor blocks the answer even though the field is optional"
    );
    assert_eq!(
        announced(
            &drawn_tree(cx),
            &fl!(
                "chat-question-error-too-long",
                field = "Notes for the reviewer",
                max = 4usize
            )
        ),
        1
    );

    view.update(cx, |view, cx| {
        view.briefing_draft.set_text_for_test("notes", "日", cx)
    });
    draw(cx);
    assert!(
        answerable(&view, cx),
        "three UTF-8 bytes fit the four-byte editor limit"
    );
    view.update(cx, |view, cx| {
        view.briefing_draft.set_text_for_test("notes", "éé", cx)
    });
    draw(cx);
    assert!(
        answerable(&view, cx),
        "four UTF-8 bytes reach the editor limit exactly"
    );
    assert_nothing_sent(&view, cx, &before);
}

#[gpui::test]
fn an_unsupported_field_keeps_its_note_and_blocks_answerability(cx: &mut TestAppContext) {
    let listing = surface_snapshot(&[("p0", "Mira", AgentStatus::Working, 4)]);
    let (view, cx) = open_view(cx, listing, "p0");
    let before = seed_p0(&view, cx, unsupported_question());
    draw(cx);
    draw(cx);

    let tree = drawn_tree(cx);
    assert_eq!(
        announced(&tree, &fl!("briefing-question-unsupported", kind = "color")),
        1,
        "the kind this window cannot show keeps its own note"
    );
    named(&tree, "Pick a colour");
    assert_eq!(named(&tree, "Fast")["aria"]["role"], "RadioButton");

    click(cx, "briefing-question-option-0-0");
    draw(cx);
    assert_eq!(picked(&view, cx, "speed").as_deref(), Some("fast"));
    assert!(
        !answerable(&view, cx),
        "a question holding an unsupported field is never answerable, even with its other fields filled"
    );
    assert_eq!(
        announced(
            &drawn_tree(cx),
            &fl!("briefing-question-unsupported", kind = "color")
        ),
        1
    );
    assert_nothing_sent(&view, cx, &before);

    // A pick naming a field or option the question does not hold changes
    // nothing, and an act of the wrong kind for the field is refused.
    let foreign_field = Pick {
        row: key_of("p0"),
        question: QuestionId(1),
        field: "ghost".into(),
        option: "fast".into(),
    };
    let unknown_option = Pick {
        field: "speed".into(),
        option: "teleport".into(),
        ..foreign_field.clone()
    };
    let toggle_single = Act::Toggle(Pick {
        field: "speed".into(),
        option: "fast".into(),
        ..foreign_field.clone()
    });
    view.update(cx, |view, _| {
        assert!(
            !view.briefing_draft.act(&Act::Choose(foreign_field)),
            "an unknown field changes nothing"
        );
        assert!(
            !view.briefing_draft.act(&Act::Choose(unknown_option)),
            "an unknown option changes nothing"
        );
        assert!(
            !view.briefing_draft.act(&toggle_single),
            "a single select is not toggled"
        );
    });
    assert_eq!(picked(&view, cx, "speed").as_deref(), Some("fast"));
}

#[gpui::test]
fn question_fields_stay_in_order_through_edits_and_a_terminal_trip(cx: &mut TestAppContext) {
    let listing = surface_snapshot(&[("p0", "Mira", AgentStatus::Working, 4)]);
    let (view, cx) = open_view(cx, listing, "p0");
    seed_p0(&view, cx, ordered_question());
    draw(cx);
    draw(cx);
    assert_field_order(cx);
    assert!(answered_fields(&view, cx).is_empty());

    // Edit every field, then check the drawn order and the answer's order.
    click(cx, "briefing-question-option-0-0");
    click(cx, "briefing-question-option-1-0");
    view.update(cx, |view, cx| {
        view.briefing_draft.set_text_for_test("third", "three", cx);
        view.briefing_draft.set_text_for_test("fourth", "four", cx);
    });
    draw(cx);
    assert_field_order(cx);
    assert_eq!(
        answered_fields(&view, cx),
        ["first", "second", "third", "fourth"],
        "the answer keeps the question's field order"
    );
    assert!(answerable(&view, cx));

    // Leaving for the terminal and returning keeps order and edits.
    click(cx, "briefing-terminal");
    view.read_with(cx, |view, _| {
        assert!(
            view.briefing_surface.is_none(),
            "the surface is dropped for the terminal"
        );
    });
    view.update(cx, |view, _| view.pending_navigation = None);
    open_surface(&view, "p0", cx);
    draw_restored(cx);
    assert_field_order(cx);
    assert_eq!(
        answered_fields(&view, cx),
        ["first", "second", "third", "fourth"],
        "the returned draft keeps the field order"
    );
    assert_eq!(picked(&view, cx, "first").as_deref(), Some("alpha"));
    assert_eq!(checked_ids(&view, cx, "second"), ["x"]);
    assert_eq!(draft_text(&view, cx, "third").as_deref(), Some("three"));
    assert_eq!(draft_text(&view, cx, "fourth").as_deref(), Some("four"));
    assert!(answerable(&view, cx));
}

#[gpui::test]
fn draft_edits_survive_a_terminal_trip_and_clear_on_row_change(cx: &mut TestAppContext) {
    let (view, cx, asking) = open_mixed(cx);
    fill_mixed(cx, "briefing-question-option-0-0", "Ada");
    assert_kept_mixed_edits(&view, cx, "before leaving");
    assert_nothing_sent(&view, cx, &asking);

    // Leave for the chosen row's terminal: the surface is dropped and the
    // draft stays on the window.
    click(cx, "briefing-terminal");
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.pending_navigation,
            Some(NavigationTarget::Pane("p0".into())),
            "Terminal opens the chosen row's exact pane"
        );
        assert!(
            view.briefing_surface.is_none(),
            "the surface is dropped for the terminal"
        );
        assert_eq!(view.pending_input.len(), 0, "no input is written or queued");
    });
    assert_eq!(checked_ids(&view, cx, "checks"), ["lint"]);
    assert_eq!(draft_text(&view, cx, "name").as_deref(), Some("Ada"));
    view.update(cx, |view, _| view.pending_navigation = None);

    // Returning to the same row and question brings the edits back.
    open_surface(&view, "p0", cx);
    draw_restored(cx);
    assert_kept_mixed_edits(&view, cx, "after returning");
    assert_nothing_sent(&view, cx, &asking);

    // Choosing another row clears the draft, even with the same question.
    click(cx, "briefing-roster-row-1");
    draw(cx);
    draw(cx);
    assert!(
        checked_ids(&view, cx, "checks").is_empty(),
        "another row clears the ticks"
    );
    assert_eq!(
        draft_text(&view, cx, "name").as_deref(),
        Some(""),
        "another row clears the typed text"
    );
    assert!(
        !answerable(&view, cx),
        "the cleared draft is not answerable"
    );
    let tree = drawn_tree(cx);
    assert_eq!(
        named(&tree, "Lint")["aria"]["toggled"].as_str(),
        Some("False")
    );
}

#[gpui::test]
fn leaving_the_draft_unsubmitted_keeps_it_across_closing_briefing(cx: &mut TestAppContext) {
    let (view, cx, asking) = open_mixed(cx);
    fill_mixed(cx, "briefing-question-option-0-0", "Ada");
    assert_kept_mixed_edits(&view, cx, "before closing");
    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.close_briefing(window, cx));
    });
    view.read_with(cx, |view, _| {
        assert!(view.briefing_surface.is_none(), "closing drops the surface");
    });
    assert_kept_mixed_draft(&view, cx, "on the window while closed");
    assert_nothing_sent(&view, cx, &asking);

    open_surface(&view, "p0", cx);
    draw_restored(cx);
    assert_kept_mixed_edits(&view, cx, "after reopening");
    assert_nothing_sent(&view, cx, &asking);
}

#[gpui::test]
fn draft_clears_when_the_question_changes_or_stops_waiting(cx: &mut TestAppContext) {
    let (view, cx, asking) = open_mixed(cx);
    fill_mixed(cx, "briefing-question-option-0-1", "Grace");
    assert_nothing_sent(&view, cx, &asking);

    // Leave for the terminal, and let the source replace the question while
    // the person is away.
    click(cx, "briefing-terminal");
    view.update(cx, |view, _| view.pending_navigation = None);
    replace_transcript(
        &view,
        cx,
        "p0",
        transcript(vec![mixed_question("Tell me something else.")]),
    );
    open_surface(&view, "p0", cx);
    draw_restored(cx);
    assert!(
        checked_ids(&view, cx, "checks").is_empty(),
        "a changed question clears the ticks"
    );
    assert_eq!(
        draft_text(&view, cx, "name").as_deref(),
        Some(""),
        "a changed question clears the typed text"
    );
    assert!(
        !answerable(&view, cx),
        "a changed question starts blank and unanswerable"
    );
    named(&drawn_tree(cx), "Tell me something else.");

    // A question that stops waiting while the surface is open clears the draft.
    fill_mixed(cx, "briefing-question-option-0-0", "Lin");
    assert!(answerable(&view, cx));
    replace_transcript(&view, cx, "p0", transcript(Vec::new()));
    draw(cx);
    draw(cx);
    assert!(!answerable(&view, cx));
    assert!(checked_ids(&view, cx, "checks").is_empty());
    assert_eq!(draft_text(&view, cx, "name"), None);
    assert!(cx.debug_bounds("briefing-question").is_none());
}

#[test]
fn a_draft_toggles_within_max_and_refuses_foreign_picks() {
    let block = Block {
        row: key_of("p0"),
        session: None,
        question: checks_question(),
    };
    let mut draft = Draft::default();
    draft.show("local", Some(&block));
    let toggle = |option: &str| {
        Act::Toggle(Pick {
            row: block.row.clone(),
            question: block.question.id,
            field: "checks".into(),
            option: option.into(),
        })
    };
    assert!(draft.act(&toggle("lint")));
    assert!(draft.act(&toggle("test")));
    assert_eq!(draft.checked_ids_for_test("checks"), ["lint", "test"]);
    assert!(
        draft.act(&toggle("fmt")),
        "a refused tick reports its notice"
    );
    assert_eq!(
        draft.checked_ids_for_test("checks"),
        ["lint", "test"],
        "a tick past the limit changes no option"
    );
    assert!(
        draft.act(&toggle("lint")),
        "clearing a ticked option is always allowed"
    );
    assert_eq!(draft.checked_ids_for_test("checks"), ["test"]);

    let wrong_kind = Act::Choose(Pick {
        row: block.row.clone(),
        question: block.question.id,
        field: "checks".into(),
        option: "lint".into(),
    });
    assert!(
        !draft.act(&wrong_kind),
        "a multi-select is not chosen like a single select"
    );
    let unknown = toggle("missing");
    assert!(
        !draft.act(&unknown),
        "an option the field does not offer is refused"
    );
    let base = Pick {
        row: block.row.clone(),
        question: block.question.id,
        field: "checks".into(),
        option: "lint".into(),
    };
    let other_question = Act::Toggle(Pick {
        question: QuestionId(2),
        ..base.clone()
    });
    assert!(
        !draft.act(&other_question),
        "an act for another question is refused"
    );
    let other_row = Act::Toggle(Pick {
        row: key_of("p1"),
        ..base
    });
    assert!(!draft.act(&other_row), "an act for another row is refused");
    assert_eq!(draft.checked_ids_for_test("checks"), ["test"]);
}
