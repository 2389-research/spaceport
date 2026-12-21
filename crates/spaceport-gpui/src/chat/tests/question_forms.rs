// ABOUTME: Exercises the native structured question form and its drafts.
// ABOUTME: Proves answers match the shared model, validation names a field,
// ABOUTME: drafts survive a disconnect, and every control has a name.
//!
//! The form is drawn from the chat's own draft state and sends only
//! `Command::AnswerQuestion`; no fixture here starts an agent.

use super::{
    overlay::{attach_with, open, poll, reconnect},
    *,
};
use crate::SpaceportWindow;
use crate::chat::identity::{Host, Incarnation, Session as ProviderSession};
use crate::chat::question_form::{Control, TextControl};
use crate::config::ChatLayoutMode;
use gpui::{Entity, EntityInputHandler as _, Modifiers, TestAppContext, VisualTestContext, px};
use spaceport_chat_core::status::Primary;
use spaceport_chat_protocol::{
    Answer, Change, Command, FieldAnswer, Question, QuestionField, QuestionId, QuestionKind,
    QuestionOption, QuestionValue, SessionInfo,
};
use spaceport_client::ConnectTarget;
use spaceport_client::session_key::{Location, SessionKey};

mod delivery_result;
mod edits;
mod handoff;
mod receipts;
mod review_render;
mod review_send;
mod reviewed;
mod reviews;
mod stage;

fn choice(id: &str, label: &str) -> QuestionOption {
    QuestionOption {
        description: None,
        id: id.into(),
        label: label.into(),
    }
}

/// One provider process the fixture reviews were made in, by process id.
fn fixture_incarnation(pid: u32) -> Incarnation {
    Incarnation::Observed {
        pid,
        started_ticks: 0,
    }
}

/// The fixture session key in pane `pane` on `host`, holding `c0ffee`.
fn fixture_key_on(host: &str, pane: &str) -> ProviderSession {
    let place = Location::herdr(Host::Ssh(host.into()), "boot-1", pane)
        .expect("the fixture pane names a place");
    SessionKey::new(place, Some("c0ffee".into())).expect("the fixture key names a conversation")
}

/// The fixture session key in pane `pane` on `host-1`, holding `c0ffee`.
fn fixture_key(pane: &str) -> ProviderSession {
    fixture_key_on("host-1", pane)
}

/// One multi-select and one free-text field, as the handoff's two-question
/// walkthrough asks them.
fn two_fields() -> Question {
    Question {
        call_id: Some("call-1".into()),
        fields: vec![
            QuestionField {
                id: "checks".into(),
                kind: QuestionKind::MultiSelect {
                    options: vec![choice("lint", "Lint"), choice("test", "Test")],
                    max: None,
                },
                label: "Which checks should run?".into(),
                required: true,
            },
            QuestionField {
                id: "notes".into(),
                kind: QuestionKind::Text { max_length: None },
                label: "Notes for the reviewer".into(),
                required: false,
            },
        ],
        id: QuestionId(1),
        message: "Pick the checks and add notes.".into(),
    }
}

fn single_select() -> Question {
    Question {
        call_id: None,
        fields: vec![QuestionField {
            id: "speed".into(),
            kind: QuestionKind::Select {
                options: vec![choice("fast", "Fast"), choice("thorough", "Thorough")],
            },
            label: "How should it run?".into(),
            required: false,
        }],
        id: QuestionId(1),
        message: "Choose a speed.".into(),
    }
}

fn unsupported() -> Question {
    Question {
        call_id: None,
        fields: vec![
            QuestionField {
                id: "colour".into(),
                kind: QuestionKind::Unsupported {
                    kind: "color".into(),
                },
                label: "Pick a colour".into(),
                required: true,
            },
            QuestionField {
                id: "notes".into(),
                kind: QuestionKind::Text { max_length: None },
                label: "Notes".into(),
                required: false,
            },
        ],
        id: QuestionId(1),
        message: "A question with a field this window cannot show.".into(),
    }
}

/// One optional editor field, for the keys an editor owns.
fn editor_question() -> Question {
    Question {
        call_id: None,
        fields: vec![QuestionField {
            id: "notes".into(),
            kind: QuestionKind::Editor { max_length: None },
            label: "Notes for the reviewer".into(),
            required: false,
        }],
        id: QuestionId(1),
        message: "Add notes.".into(),
    }
}

fn asking(questions: Vec<Question>) -> ServerMessage {
    let mut transcript = Transcript::new("Claude");
    transcript.entries = vec![agent(1, "Ready.")];
    transcript.session = Some(SessionInfo {
        cwd: None,
        id: "c0ffee".into(),
        title: None,
    });
    transcript.status = Status::Working;
    transcript.questions = questions;
    ServerMessage::Snapshot {
        cursor: cursor(1, 0),
        transcript: Box::new(transcript),
    }
}

fn answered(stream: &mut Peer, which: &str) -> (QuestionId, Answer) {
    let message = match read_frame::<_, ClientMessage>(stream) {
        Ok(Some(message)) => message,
        Ok(None) => panic!("the peer closed before the {which}"),
        Err(error) => panic!("no {which} arrived: {error}"),
    };
    match message {
        ClientMessage::Command {
            command: Command::AnswerQuestion { answer, question },
            id,
        } => {
            // The program acknowledges each answer, as the real one does.
            send(stream, &ServerMessage::Ack { id, rejected: None });
            (question, answer)
        }
        other => panic!("the {which}, got {other:?}"),
    }
}

fn click(selector: &'static str, cx: &mut VisualTestContext) {
    let bounds = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} is drawn"));
    cx.simulate_click(bounds.center(), Modifiers::default());
}

/// Confirms the review of the fixture's one question, as its confirm control
/// does.
fn confirm(cx: &mut VisualTestContext) {
    click("chat-review-confirm-0", cx);
}

fn sent(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> bool {
    view.read_with(cx, |view, _| {
        view.chats
            .pane("w1:p1")
            .and_then(|pane| pane.questions.card(0))
            .is_some_and(|card| card.sending())
    })
}

#[gpui::test]
fn a_two_field_answer_matches_the_shared_model(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, asking(vec![two_fields()]), cx);

    click("chat-question-option-0-0-0", cx);
    click("chat-question-option-0-0-1", cx);
    click("chat-question-input-0-1", cx);
    cx.simulate_input("Run both.");
    click("chat-question-submit-0", cx);
    confirm(cx);

    let (question, answer) = answered(&mut stream, "answer");
    assert_eq!(question, QuestionId(1));
    assert_eq!(
        answer,
        Answer::Submit {
            answers: vec![
                FieldAnswer {
                    field: "checks".into(),
                    value: QuestionValue::Choices {
                        ids: vec!["lint".into(), "test".into()],
                    },
                },
                FieldAnswer {
                    field: "notes".into(),
                    value: QuestionValue::Text {
                        text: "Run both.".into(),
                    },
                },
            ],
        }
    );
    assert!(sent(&view, cx), "the card waits for the program to answer");
}

#[gpui::test]
fn a_required_field_blocks_submit_and_names_itself(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = attach_with(&view, &program, asking(vec![two_fields()]), cx);

    click("chat-question-submit-0", cx);
    assert!(!sent(&view, cx), "nothing was submitted");
    let reason = cx
        .debug_bounds("chat-question-error-0-0")
        .expect("the missing field's reason is drawn");
    assert!(reason.size.width > px(0.));
    let text = view.read_with(cx, |view, _| {
        view.chats
            .pane("w1:p1")
            .and_then(|pane| pane.questions.card(0))
            .and_then(|card| card.error().map(|error| error.message(card.question())))
    });
    let plain = text
        .unwrap_or_default()
        .replace(['\u{2068}', '\u{2069}'], "");
    assert_eq!(
        plain,
        "Which checks should run?: choose at least one option"
    );

    // Choosing the field lets the form go, and the reason is gone.
    click("chat-question-option-0-0-0", cx);
    assert!(
        cx.debug_bounds("chat-question-error-0-0").is_none(),
        "an edit clears the reason"
    );
}

#[gpui::test]
fn decline_and_cancel_are_separate_outcomes(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, asking(vec![two_fields()]), cx);

    click("chat-question-decline-0", cx);
    confirm(cx);
    assert_eq!(answered(&mut stream, "decline").1, Answer::Decline);

    // A fresh request with the same shape carries the other outcome.
    send(
        &mut stream,
        &change(Change::QuestionResolved { id: QuestionId(1) }, cursor(1, 1)),
    );
    send(
        &mut stream,
        &change(
            Change::QuestionAsked {
                question: two_fields(),
            },
            cursor(1, 2),
        ),
    );
    // Wait for both changes to apply: the new card is not the submitted one.
    wait_until(|| {
        poll(&view, &program, cx);
        let applied = view.read_with(cx, |view, _| {
            let Some(pane) = view.chats.pane("w1:p1") else {
                return false;
            };
            pane.session.since().map(|cursor| cursor.seq) == Some(2)
                && !pane.questions.card(0).is_some_and(|card| card.sending())
        });
        applied && cx.debug_bounds("chat-question-cancel-0").is_some()
    });
    click("chat-question-cancel-0", cx);
    confirm(cx);
    assert_eq!(answered(&mut stream, "cancel").1, Answer::Cancel);
}

#[gpui::test]
fn a_resolved_question_clears_its_draft(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, asking(vec![two_fields()]), cx);
    assert!(cx.debug_bounds("chat-question-0").is_some());

    send(
        &mut stream,
        &change(Change::QuestionResolved { id: QuestionId(1) }, cursor(1, 1)),
    );
    wait_until(|| {
        poll(&view, &program, cx);
        view.read_with(cx, |view, _| {
            view.chats
                .pane("w1:p1")
                .is_some_and(|pane| pane.questions.cards().is_empty())
        })
    });
    assert!(cx.debug_bounds("chat-question-0").is_none());
}

#[gpui::test]
fn a_draft_survives_a_disconnect_and_a_new_request_starts_blank(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let stream = attach_with(&view, &program, asking(vec![two_fields()]), cx);
    click("chat-question-input-0-1", cx);
    cx.simulate_input("Half typed");
    assert_eq!(
        view.read_with(cx, |view, cx| {
            view.chats
                .pane("w1:p1")
                .and_then(|pane| pane.questions.card(0))
                .and_then(|card| card.typed(1, cx))
        }),
        Some("Half typed".into())
    );

    // The connection drops; the same conversation answers with the same
    // question, and the typed text is still there.
    drop(stream);
    let (mut stream, greeting) = reconnect(&view, &program, cx);
    assert!(
        matches!(
            greeting,
            ClientMessage::Hello {
                questions: true,
                ..
            }
        ),
        "the window declares that it answers questions: {greeting:?}"
    );
    send(&mut stream, &welcome());
    send(&mut stream, &asking(vec![two_fields()]));
    wait_until(|| {
        poll(&view, &program, cx);
        view.read_with(cx, |view, _| {
            view.chats.pane("w1:p1").is_some_and(|pane| pane.attached())
        })
    });
    assert_eq!(
        view.read_with(cx, |view, cx| {
            view.chats
                .pane("w1:p1")
                .and_then(|pane| pane.questions.card(0))
                .and_then(|card| card.typed(1, cx))
        }),
        Some("Half typed".into()),
        "the draft is kept across the reconnect"
    );

    // A restarted program reuses the number in a new epoch: the new request
    // starts blank rather than restoring the old answer over it.
    drop(stream);
    let (mut stream, _greeting) = reconnect(&view, &program, cx);
    send(&mut stream, &welcome());
    let mut restarted = Transcript::new("Claude");
    restarted.status = Status::Working;
    restarted.questions = vec![two_fields()];
    send(
        &mut stream,
        &ServerMessage::Snapshot {
            cursor: cursor(2, 0),
            transcript: Box::new(restarted),
        },
    );
    wait_until(|| {
        poll(&view, &program, cx);
        view.read_with(cx, |view, cx| {
            view.chats
                .pane("w1:p1")
                .and_then(|pane| pane.questions.card(0))
                .and_then(|card| card.typed(1, cx))
                .is_none_or(|text| text.is_empty())
        })
    });
    assert_eq!(
        view.read_with(cx, |view, cx| {
            view.chats
                .pane("w1:p1")
                .and_then(|pane| pane.questions.card(0))
                .and_then(|card| card.typed(1, cx))
        }),
        Some(String::new()),
        "a new request in another epoch is blank"
    );
}

#[gpui::test]
fn the_keyboard_walks_the_form_and_every_control_has_a_name(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = attach_with(&view, &program, asking(vec![two_fields()]), cx);

    // Clicking the first choice gives the form the keyboard.
    click("chat-question-option-0-0-0", cx);
    cx.simulate_keystrokes("tab");
    assert_eq!(
        view.read_with(cx, |view, _| view
            .chats
            .pane("w1:p1")
            .and_then(|pane| pane.questions.card(0))
            .map(|card| card.active())),
        Some(Control::Field(1)),
        "Tab goes to the next field"
    );
    cx.simulate_keystrokes("shift-tab");
    assert_eq!(
        view.read_with(cx, |view, _| view
            .chats
            .pane("w1:p1")
            .and_then(|pane| pane.questions.card(0))
            .map(|card| card.active())),
        Some(Control::Field(0)),
        "Shift-Tab goes back"
    );

    cx.simulate_keystrokes("down");
    assert_eq!(
        view.read_with(cx, |view, _| view
            .chats
            .pane("w1:p1")
            .and_then(|pane| pane.questions.card(0))
            .map(|card| card.cursor(0))),
        Some(1),
        "the arrow moves the choice cursor"
    );
    cx.simulate_keystrokes("space");
    assert!(view.read_with(cx, |view, _| {
        view.chats
            .pane("w1:p1")
            .and_then(|pane| pane.questions.card(0))
            .is_some_and(|card| card.checked(0, 1))
    }));

    cx.simulate_accessibility_activation();
    cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
    let Some(tree) = cx.update(|window, _| window.debug_a11y_tree_json()) else {
        panic!("a screen reader asked for the window and no tree was built");
    };
    let plain = tree.replace(['\u{2068}', '\u{2069}'], "");
    let named = |label: &str| plain.contains(&format!("\"label\": \"{label}\""));
    for name in [
        "Pick the checks and add notes.",
        "Which checks should run? (required)",
        "Notes for the reviewer",
        "Lint",
        "Test",
        "Submit",
        "Decline",
        "Cancel",
    ] {
        assert!(named(name), "{name:?} is named in the tree: {plain}");
    }
}

#[gpui::test]
fn a_select_changes_with_the_arrows(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, asking(vec![single_select()]), cx);

    click("chat-question-option-0-0-0", cx);
    cx.simulate_keystrokes("down");
    assert_eq!(
        view.read_with(cx, |view, _| view
            .chats
            .pane("w1:p1")
            .and_then(|pane| pane.questions.card(0))
            .and_then(|card| card.selected(0))),
        Some(1)
    );
    click("chat-question-submit-0", cx);
    confirm(cx);
    assert_eq!(
        answered(&mut stream, "answer").1,
        Answer::Submit {
            answers: vec![FieldAnswer {
                field: "speed".into(),
                value: QuestionValue::Choice {
                    id: "thorough".into(),
                },
            }],
        }
    );
}

#[gpui::test]
fn an_unsupported_field_refuses_the_question_whole(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = attach_with(&view, &program, asking(vec![unsupported()]), cx);

    assert!(cx.debug_bounds("chat-question-unsupported-0").is_some());
    // Every action is disabled, because the delivery refuses any answer to a
    // question holding a field this window cannot show. The draft stays.
    click("chat-question-submit-0", cx);
    click("chat-question-decline-0", cx);
    click("chat-question-cancel-0", cx);
    assert!(
        cx.debug_bounds("chat-review-0-submit").is_none()
            && cx.debug_bounds("chat-review-0-decline").is_none()
            && cx.debug_bounds("chat-review-0-cancel").is_none(),
        "no answer of any kind enters review"
    );
    assert!(
        view.read_with(cx, |view, _| view
            .chats
            .pane("w1:p1")
            .is_some_and(|pane| pane.answers.answering(QuestionId(1)).is_none()
                && pane.questions.card(0).is_some_and(|card| !card.sending()))),
        "no answer is handed over or sent"
    );
    assert!(
        cx.debug_bounds("chat-question-0").is_some(),
        "the form stays editable"
    );
}

#[gpui::test]
fn a_pending_question_outranks_the_working_status(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = attach_with(&view, &program, asking(vec![two_fields()]), cx);
    for &layout in ChatLayoutMode::ALL {
        view.update(cx, |view, cx| {
            view.set_chat_layout_with(layout, |_| Ok(()), cx)
        });
        poll(&view, &program, cx);
        assert_eq!(
            view.read_with(cx, |view, _| {
                let pane = view.chats.pane("w1:p1").unwrap();
                view.chat_primary(pane)
            }),
            Primary::NeedsAnswer,
            "{layout:?}"
        );
    }
}

#[gpui::test]
fn enter_writes_a_line_in_an_editor(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = attach_with(&view, &program, asking(vec![editor_question()]), cx);

    click("chat-question-input-0-0", cx);
    cx.simulate_input("first");
    cx.simulate_keystrokes("enter");
    cx.simulate_keystrokes("shift-enter");
    cx.simulate_input("second");
    assert_eq!(
        view.read_with(cx, |view, cx| {
            view.chats
                .pane("w1:p1")
                .and_then(|pane| pane.questions.card(0))
                .and_then(|card| card.typed(0, cx))
        }),
        Some("first\n\nsecond".into()),
        "Enter writes a line in the editor, and Shift-Enter does too"
    );
    assert!(!sent(&view, cx), "a newline never submits");
}

#[gpui::test]
fn a_composing_field_keeps_its_keys(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = attach_with(&view, &program, asking(vec![editor_question()]), cx);

    click("chat-question-input-0-0", cx);
    let input = view.read_with(cx, |view, _| {
        let card = view
            .chats
            .pane("w1:p1")
            .and_then(|pane| pane.questions.card(0))
            .expect("the card is drawn");
        match card.text(0) {
            Some(TextControl::Area(input)) => input.clone(),
            _ => panic!("the editor is drawn"),
        }
    });
    // Each key is pressed while its own composition is active, so a key that
    // legitimately ends the composition cannot hide behind the next one.
    for key in ["enter", "tab", "shift-tab", "escape", "space"] {
        click("chat-question-input-0-0", cx);
        cx.update(|window, cx| {
            input.update(cx, |input, cx| {
                input.unmark_text(window, cx);
                input.replace_and_mark_text_in_range(None, "\u{65e5}", Some(1..1), window, cx)
            });
        });
        assert!(
            view.read_with(cx, |view, cx| {
                view.chats
                    .pane("w1:p1")
                    .and_then(|pane| pane.questions.card(0))
                    .is_some_and(|card| card.composing(Control::Field(0), cx))
            }),
            "{key}: the field composes before the key"
        );
        cx.simulate_keystrokes(key);
        assert!(!sent(&view, cx), "{key} acts on the form while composing");
        assert!(
            cx.debug_bounds("chat-question-0").is_some(),
            "{key}: the form stays"
        );
    }
    assert!(
        view.read_with(cx, |view, cx| {
            view.chats
                .pane("w1:p1")
                .and_then(|pane| pane.questions.card(0))
                .and_then(|card| card.typed(0, cx))
                .is_some_and(|text| text.contains('\u{65e5}'))
        }),
        "the composing text is untouched"
    );
}

#[gpui::test]
fn a_disconnect_unwedges_a_submitted_form(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let stream = attach_with(&view, &program, asking(vec![single_select()]), cx);

    click("chat-question-option-0-0-0", cx);
    click("chat-question-submit-0", cx);
    confirm(cx);
    let mut stream = stream;
    let _ = answered(&mut stream, "answer");
    assert!(sent(&view, cx), "the answer waits for the program");

    // The connection drops while the submission waits; the form is editable
    // again rather than wedged on a request that can never be acknowledged.
    drop(stream);
    wait_until(|| {
        poll(&view, &program, cx);
        view.read_with(cx, |view, _| {
            view.chats
                .pane("w1:p1")
                .is_some_and(|pane| !pane.attached())
        }) && !sent(&view, cx)
    });
    assert!(!sent(&view, cx), "the pending mark is cleared");

    let (mut stream, _greeting) = reconnect(&view, &program, cx);
    send(&mut stream, &welcome());
    send(&mut stream, &asking(vec![single_select()]));
    wait_until(|| {
        poll(&view, &program, cx);
        view.read_with(cx, |view, _| {
            view.chats.pane("w1:p1").is_some_and(|pane| pane.attached())
        })
    });
    click("chat-question-submit-0", cx);
    confirm(cx);
    assert_eq!(
        answered(&mut stream, "answer").1,
        Answer::Submit {
            answers: vec![FieldAnswer {
                field: "speed".into(),
                value: QuestionValue::Choice { id: "fast".into() },
            }],
        },
        "the form can submit once the chat reconnects"
    );
}
