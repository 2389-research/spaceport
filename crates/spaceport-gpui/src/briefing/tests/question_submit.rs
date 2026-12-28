// ABOUTME: Exercises Briefing's review, confirmation, delivery results and stale-target refusals.
// ABOUTME: Pins one write per confirmation, uncertain drafts, distinct actions and no chat mutation.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use super::question::{chat_target, choice, open_view, transcript};
use super::question_draft::{assert_nothing_sent, click, draft_text, seed_p0};
use super::surface::{surface_snapshot, unread};
use super::*;
use crate::SpaceportWindow;
use crate::chat::{Route, Source};
use crate::i18n::fl;
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext};
use spaceport_chat_core::briefing_confirmation::Error as ConfirmationError;
use spaceport_chat_core::session::Refusal as SessionRefusal;
use spaceport_chat_protocol::{
    Answer, Change, ClientMessage, Command, CommandId, Cursor, EndpointId, FieldAnswer, Question,
    QuestionField, QuestionId, QuestionKind, QuestionValue, Rejection, ServerMessage, SessionInfo,
    Transcript,
};
use spaceport_client::protocol::AgentStatus;
use spaceport_client::session_key::Match;

/// One multi-select and one required text field, so a review shows a choice
/// and typed words together.
fn mixed_question() -> Question {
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
        message: "Tell me what to do.".into(),
    }
}

/// One question with a field this window cannot show.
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

/// The Briefing surface open on `p0` with `question` waiting in its chat.
fn open_with(
    cx: &mut TestAppContext,
    question: Question,
) -> (Entity<SpaceportWindow>, &mut VisualTestContext, Transcript) {
    let listing = surface_snapshot(&[("p0", "Mira", AgentStatus::Working, 4)]);
    let (view, cx) = open_view(cx, listing, "p0");
    let asking = seed_p0(&view, cx, question);
    draw(cx);
    draw(cx);
    (view, cx, asking)
}

/// Ticks Lint and types Ada into the mixed question.
fn fill_mixed(cx: &mut VisualTestContext) {
    click(cx, "briefing-question-option-0-0");
    click(cx, "briefing-question-input-1");
    cx.simulate_input("Ada");
    cx.run_until_parked();
    draw(cx);
}

/// The command the pane's answers hold in flight for the fixture question.
fn answering(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> Option<CommandId> {
    view.read_with(cx, |view, _| {
        view.chats
            .pane("p0")
            .and_then(|pane| pane.answers.answering(QuestionId(1)))
    })
}

/// The messages the seeded session would hand a writer, once.
fn queued(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> Vec<ClientMessage> {
    view.update(cx, |view, _| {
        view.chats
            .pane_mut("p0")
            .map(|pane| pane.session.resend())
            .unwrap_or_default()
    })
}

/// Delivers one protocol message to the seeded chat session, without a socket.
fn deliver(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext, message: ServerMessage) {
    view.update(cx, |view, _| {
        let pane = view.chats.pane_mut("p0").expect("the seeded chat");
        pane.session.receive(message).expect("a protocol message");
    });
}

/// The answer payload the confirmed review must carry for the filled draft.
fn filled_answer() -> Answer {
    Answer::Submit {
        answers: vec![
            FieldAnswer {
                field: "checks".into(),
                value: QuestionValue::Choices {
                    ids: vec!["lint".into()],
                },
            },
            FieldAnswer {
                field: "name".into(),
                value: QuestionValue::Text { text: "Ada".into() },
            },
        ],
    }
}

/// Opens the review and confirms it, answering with the command it wrote.
fn confirm_filled(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> CommandId {
    fill_mixed(cx);
    click(cx, "briefing-question-submit");
    draw(cx);
    assert!(cx.debug_bounds("briefing-question-review-submit").is_some());
    click(cx, "briefing-question-review-confirm");
    answering(view, cx).expect("the confirmed answer is in flight")
}

/// The network's connection-loss error, as a pane sees it.
fn connection_lost() -> spaceport_chat_core::Error {
    spaceport_chat_core::Error::Closed
}

#[gpui::test]
fn review_shows_target_selections_and_text_and_sends_nothing_until_confirm(
    cx: &mut TestAppContext,
) {
    let (view, cx, before) = open_with(cx, mixed_question());
    fill_mixed(cx);
    assert_nothing_sent(&view, cx, &before);

    click(cx, "briefing-question-submit");
    draw(cx);
    assert!(
        cx.debug_bounds("briefing-question-review-submit").is_some(),
        "Submit opens the review"
    );
    assert!(
        cx.debug_bounds("briefing-question-input-1").is_none(),
        "the review replaces the editable fields"
    );
    let tree = drawn_tree(cx);
    named(
        &tree,
        &fl!("chat-question-target", agent = "Mira", host = "Local"),
    );
    named(&tree, &fl!("chat-question-review-not-sent"));
    named(&tree, &fl!("chat-question-review-action-submit"));
    named(
        &tree,
        &fl!("chat-question-required", field = "Which checks should run?"),
    );
    named(&tree, &fl!("chat-question-required", field = "Your name"));
    named(&tree, "Lint");
    named(&tree, "Ada");
    assert_eq!(
        answering(&view, cx),
        None,
        "the review sends nothing before confirmation"
    );
    assert_nothing_sent(&view, cx, &before);

    click(cx, "briefing-question-review-confirm");
    let command = answering(&view, cx).expect("the confirmed answer is in flight");
    let sent = queued(&view, cx);
    assert_eq!(sent.len(), 1, "one confirmation writes one command");
    let ClientMessage::Command {
        id,
        command: Command::AnswerQuestion { question, answer },
    } = &sent[0]
    else {
        panic!("an answer command, got {:?}", sent[0]);
    };
    assert_eq!(*id, command);
    assert_eq!(*question, QuestionId(1));
    assert_eq!(answer, &filled_answer());
}

#[gpui::test]
fn a_double_activation_and_a_modified_click_send_once(cx: &mut TestAppContext) {
    let (view, cx, _before) = open_with(cx, mixed_question());
    fill_mixed(cx);

    // A click carrying a chord is no activation of the control it lands on.
    let submit = cx
        .debug_bounds("briefing-question-submit")
        .expect("the Submit control is drawn");
    cx.simulate_click(submit.center(), Modifiers::control());
    cx.run_until_parked();
    assert!(
        view.read_with(cx, |view, _| !view.briefing_draft.review_held()),
        "a modified click opens no review"
    );

    cx.simulate_click(submit.center(), Modifiers::default());
    cx.run_until_parked();
    // A second activation on the stale action frame reviews nothing new.
    cx.simulate_click(submit.center(), Modifiers::default());
    cx.run_until_parked();
    draw(cx);
    assert!(
        cx.debug_bounds("briefing-question-review-submit").is_some(),
        "the first activation stands as the one review"
    );
    assert_eq!(answering(&view, cx), None);

    // A modified click on the confirmation writes nothing.
    let confirm = cx
        .debug_bounds("briefing-question-review-confirm")
        .expect("the confirmation is drawn");
    cx.simulate_click(confirm.center(), Modifiers::shift());
    cx.run_until_parked();
    assert_eq!(
        answering(&view, cx),
        None,
        "a modified click is no confirmation"
    );

    cx.simulate_click(confirm.center(), Modifiers::default());
    cx.run_until_parked();
    cx.simulate_click(confirm.center(), Modifiers::default());
    cx.run_until_parked();
    let command = answering(&view, cx).expect("the first confirmation wrote");
    let sent = queued(&view, cx);
    assert_eq!(sent.len(), 1, "a second activation adds no command");
    assert!(
        matches!(&sent[0], ClientMessage::Command { id, .. } if *id == command),
        "the one command is the first confirmation's"
    );
    assert!(
        queued(&view, cx).is_empty(),
        "nothing else is queued by the second activation"
    );
}

#[gpui::test]
fn keyboard_enter_confirms_the_review_once(cx: &mut TestAppContext) {
    let (view, cx, _before) = open_with(cx, mixed_question());
    fill_mixed(cx);
    click(cx, "briefing-question-submit");
    draw(cx);
    assert!(cx.debug_bounds("briefing-question-review-submit").is_some());

    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    let command = answering(&view, cx).expect("Enter confirms the review");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(
        answering(&view, cx),
        Some(command),
        "a second Enter adds no command"
    );
    let sent = queued(&view, cx);
    assert_eq!(sent.len(), 1, "the answer is written once");
    assert!(matches!(&sent[0], ClientMessage::Command { id, .. } if *id == command));
}

#[gpui::test]
fn escape_in_the_review_goes_back_without_closing_briefing(cx: &mut TestAppContext) {
    let (view, cx, _before) = open_with(cx, mixed_question());
    fill_mixed(cx);
    click(cx, "briefing-question-submit");
    draw(cx);
    assert!(cx.debug_bounds("briefing-question-review-submit").is_some());

    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    draw(cx);
    view.read_with(cx, |view, _| {
        assert!(
            view.briefing_surface.is_some(),
            "Escape in the review keeps Briefing open"
        );
    });
    assert!(
        cx.debug_bounds("briefing-question-review-submit").is_none(),
        "Escape leaves the review"
    );
    assert!(
        cx.debug_bounds("briefing-question-input-1").is_some(),
        "the form returns to editing"
    );
    assert_eq!(
        draft_text(&view, cx, "name").as_deref(),
        Some("Ada"),
        "the draft stays with the person"
    );
    assert_eq!(answering(&view, cx), None, "Escape sends nothing");
    assert!(queued(&view, cx).is_empty(), "nothing is queued");
}

#[gpui::test]
fn a_confirmed_answer_accepts_and_draws_its_result_beside_the_draft(cx: &mut TestAppContext) {
    let (view, cx, before) = open_with(cx, mixed_question());
    let unread_before = unread(&view, cx, "p0");
    let command = confirm_filled(&view, cx);
    let sent = queued(&view, cx);
    assert_eq!(sent.len(), 1, "the confirmed answer is written once");
    draw(cx);
    assert!(
        cx.debug_bounds("briefing-question-delivery-accepted")
            .is_none()
            && cx
                .debug_bounds("briefing-question-delivery-uncertain")
                .is_none(),
        "an answer still in flight draws no result"
    );

    deliver(
        &view,
        cx,
        ServerMessage::Ack {
            id: command,
            rejected: None,
        },
    );
    draw(cx);
    assert!(
        cx.debug_bounds("briefing-question-delivery-accepted")
            .is_some(),
        "the accepted result is drawn beside the draft"
    );
    let tree = drawn_tree(cx);
    let node = named(&tree, &fl!("chat-question-delivery-accepted"));
    assert_eq!(node["aria"]["role"], "Status");
    assert_eq!(
        node["aria"]["description"],
        fl!("chat-question-delivery-accepted-detail")
    );
    assert!(
        cx.debug_bounds("briefing-question-review-submit").is_none(),
        "the spent review is not drawn again"
    );
    assert_eq!(
        draft_text(&view, cx, "name").as_deref(),
        Some("Ada"),
        "the accepted answer leaves the draft text alone"
    );
    view.read_with(cx, |view, _| {
        let pane = view.chats.pane("p0").expect("the seeded chat");
        assert_eq!(
            pane.session.transcript(),
            &before,
            "Briefing writes nothing into the chat transcript"
        );
        assert!(
            pane.questions.cards().is_empty(),
            "Briefing creates no chat form draft"
        );
        assert_eq!(
            pane.outbox.held().count(),
            0,
            "Briefing queues no chat prompt payload"
        );
        assert!(
            pane.answers.answering(QuestionId(1)).is_none(),
            "the settled answer is no longer in flight"
        );
    });
    assert_eq!(
        unread(&view, cx, "p0"),
        unread_before,
        "answering in Briefing moves no review marker"
    );
}

#[gpui::test]
fn an_uncertain_answer_keeps_the_draft_and_queues_no_retry(cx: &mut TestAppContext) {
    let (view, cx, _before) = open_with(cx, mixed_question());
    let _command = confirm_filled(&view, cx);
    assert_eq!(
        queued(&view, cx).len(),
        1,
        "the answer is written once to a writer"
    );
    view.update(cx, |view, _| {
        let pane = view.chats.pane_mut("p0").expect("the seeded chat");
        pane.session.lost(&connection_lost());
    });
    draw(cx);
    assert!(
        cx.debug_bounds("briefing-question-delivery-uncertain")
            .is_some(),
        "a lost acknowledgement is drawn as uncertain beside the draft"
    );
    let tree = drawn_tree(cx);
    let node = named(&tree, &fl!("chat-question-delivery-uncertain"));
    assert_eq!(node["aria"]["role"], "Status");
    assert_eq!(
        node["aria"]["description"],
        fl!("chat-question-delivery-uncertain-detail")
    );
    assert_eq!(
        draft_text(&view, cx, "name").as_deref(),
        Some("Ada"),
        "the typed text is preserved"
    );
    assert_eq!(
        view.read_with(cx, |view, _| {
            view.briefing_draft.checked_ids_for_test("checks")
        }),
        ["lint"],
        "the selection is preserved"
    );
    view.update(cx, |view, _| {
        let pane = view.chats.pane_mut("p0").expect("the seeded chat");
        assert_eq!(
            pane.answers.answering(QuestionId(1)),
            None,
            "the uncertain answer settled and is not retried"
        );
        assert!(
            pane.session.resend().is_empty(),
            "the connection that comes back writes nothing"
        );
    });
    draw(cx);
    assert_eq!(
        draft_text(&view, cx, "name").as_deref(),
        Some("Ada"),
        "drawing again keeps the uncertain draft"
    );
}

#[gpui::test]
fn an_unsent_answer_keeps_the_draft_and_says_so(cx: &mut TestAppContext) {
    let (view, cx, _before) = open_with(cx, mixed_question());
    fill_mixed(cx);
    click(cx, "briefing-question-submit");
    draw(cx);
    click(cx, "briefing-question-review-confirm");
    assert!(answering(&view, cx).is_some(), "the answer is queued once");
    view.update(cx, |view, _| {
        let pane = view.chats.pane_mut("p0").expect("the seeded chat");
        pane.session.lost(&connection_lost());
    });
    draw(cx);
    assert!(
        cx.debug_bounds("briefing-question-delivery-not-sent")
            .is_some(),
        "an answer no writer took draws as not sent"
    );
    let tree = drawn_tree(cx);
    let node = named(&tree, &fl!("chat-question-delivery-not-sent"));
    assert_eq!(node["aria"]["role"], "Status");
    assert_eq!(
        node["aria"]["description"],
        fl!("chat-question-delivery-not-sent-detail")
    );
    assert!((fl!("chat-question-delivery-uncertain") != fl!("chat-question-delivery-not-sent")));
    assert_eq!(
        draft_text(&view, cx, "name").as_deref(),
        Some("Ada"),
        "the draft is kept"
    );
    assert!(queued(&view, cx).is_empty(), "nothing is replayed");
}

#[gpui::test]
fn a_program_refusal_keeps_the_draft_and_reads_the_sessions_own_reason(cx: &mut TestAppContext) {
    let (view, cx, _before) = open_with(cx, mixed_question());
    let command = confirm_filled(&view, cx);
    deliver(
        &view,
        cx,
        ServerMessage::Ack {
            id: command,
            rejected: Some(Rejection::InvalidAnswer),
        },
    );
    draw(cx);
    assert!(
        cx.debug_bounds("briefing-question-delivery-refused")
            .is_some(),
        "a refused answer draws beside the draft"
    );
    let tree = drawn_tree(cx);
    let node = named(&tree, &fl!("chat-question-delivery-refused"));
    assert_eq!(node["aria"]["role"], "Alert");
    assert_eq!(
        node["aria"]["description"],
        SessionRefusal::Remote(Rejection::InvalidAnswer).to_string()
    );
    assert_eq!(
        draft_text(&view, cx, "name").as_deref(),
        Some("Ada"),
        "the draft is kept for a fresh explicit review"
    );
    assert!(
        cx.debug_bounds("briefing-question-review-submit").is_none(),
        "a refusal sends nothing on its own; the person reviews again"
    );
}

#[gpui::test]
fn decline_and_cancel_each_deliver_their_own_answer(cx: &mut TestAppContext) {
    for (selector, action, confirm_selector, answer) in [
        (
            "briefing-question-decline",
            fl!("chat-question-review-action-decline"),
            "briefing-question-review-decline",
            Answer::Decline,
        ),
        (
            "briefing-question-cancel",
            fl!("chat-question-review-action-cancel"),
            "briefing-question-review-cancel",
            Answer::Cancel,
        ),
    ] {
        let (view, cx, before) = open_with(cx, mixed_question());
        // Neither action needs the required fields filled in.
        click(cx, selector);
        draw(cx);
        assert!(
            cx.debug_bounds(confirm_selector).is_some(),
            "{selector} opens its own review"
        );
        let tree = drawn_tree(cx);
        named(&tree, &action);
        named(&tree, &fl!("chat-question-review-no-fields"));
        assert_nothing_sent(&view, cx, &before);

        click(cx, "briefing-question-review-confirm");
        let command = answering(&view, cx).expect("the action is confirmed");
        let sent = queued(&view, cx);
        assert_eq!(sent.len(), 1, "{selector} writes one command");
        let ClientMessage::Command {
            id,
            command:
                Command::AnswerQuestion {
                    question,
                    answer: sent_answer,
                },
        } = &sent[0]
        else {
            panic!("an answer command, got {:?}", sent[0]);
        };
        assert_eq!(*id, command);
        assert_eq!(*question, QuestionId(1));
        assert_eq!(sent_answer, &answer, "{selector} sends its own action");
    }
}

#[gpui::test]
fn an_unsupported_question_disables_every_action(cx: &mut TestAppContext) {
    let (view, cx, before) = open_with(cx, unsupported_question());
    click(cx, "briefing-question-option-0-0");
    draw(cx);
    for selector in [
        "briefing-question-submit",
        "briefing-question-decline",
        "briefing-question-cancel",
    ] {
        let bounds = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is drawn"));
        cx.simulate_click(bounds.center(), Modifiers::default());
        cx.run_until_parked();
        draw(cx);
        assert!(
            cx.debug_bounds("briefing-question-review-submit").is_none()
                && cx
                    .debug_bounds("briefing-question-review-decline")
                    .is_none()
                && cx.debug_bounds("briefing-question-review-cancel").is_none(),
            "{selector} on an unsupported question opens no review"
        );
    }
    assert_eq!(answering(&view, cx), None);
    assert_nothing_sent(&view, cx, &before);
}

#[gpui::test]
fn a_stale_review_refuses_with_the_core_text_and_keeps_the_draft(cx: &mut TestAppContext) {
    // An edit while the review stands leaves the reviewed revision behind.
    let (view, cx, _before) = open_with(cx, mixed_question());
    fill_mixed(cx);
    click(cx, "briefing-question-submit");
    draw(cx);
    view.update(cx, |view, cx| {
        view.briefing_draft.set_text_for_test("name", "Grace", cx)
    });
    click(cx, "briefing-question-review-confirm");
    let expected = ConfirmationError::Edited.to_string();
    assert_eq!(
        view.read_with(cx, |view, _| view
            .briefing_draft
            .refusal()
            .map(str::to_owned)),
        Some(expected.clone()),
        "an edited draft is refused with the core's own words"
    );
    draw(cx);
    named(&drawn_tree(cx), &expected);
    assert!(
        cx.debug_bounds("briefing-question-review-submit").is_none(),
        "the spent review is not drawn again"
    );
    assert_eq!(
        draft_text(&view, cx, "name").as_deref(),
        Some("Grace"),
        "the edited draft is kept"
    );
    assert_eq!(answering(&view, cx), None);
    assert!(queued(&view, cx).is_empty(), "nothing was written");
}

#[gpui::test]
fn a_changed_incarnation_refuses_the_confirmation_and_keeps_the_draft(cx: &mut TestAppContext) {
    let (view, cx, _before) = open_with(cx, mixed_question());
    fill_mixed(cx);
    click(cx, "briefing-question-submit");
    draw(cx);
    let other: EndpointId = "fedcba9876543210fedcba9876543210"
        .parse()
        .expect("a valid endpoint id");
    view.update(cx, |view, _| {
        let pane = view.chats.pane_mut("p0").expect("the seeded chat");
        pane.target.source = Source::Program(other);
    });
    click(cx, "briefing-question-review-confirm");
    let expected = ConfirmationError::Incarnation.to_string();
    assert_eq!(
        view.read_with(cx, |view, _| view
            .briefing_draft
            .refusal()
            .map(str::to_owned)),
        Some(expected.clone()),
        "another provider process refuses the review with the core's words"
    );
    draw(cx);
    named(&drawn_tree(cx), &expected);
    assert_eq!(
        draft_text(&view, cx, "name").as_deref(),
        Some("Ada"),
        "the draft is kept after the refused review"
    );
    assert_eq!(answering(&view, cx), None);
    assert!(queued(&view, cx).is_empty(), "nothing was written");
}

#[gpui::test]
fn a_changed_boot_or_session_refuses_the_confirmation(cx: &mut TestAppContext) {
    // Another daemon boot while the review stands.
    let (view, cx, _before) = open_with(cx, mixed_question());
    fill_mixed(cx);
    click(cx, "briefing-question-submit");
    draw(cx);
    let mut other_boot = surface_snapshot(&[("p0", "Mira", AgentStatus::Working, 4)]);
    other_boot.boot_id = "boot-other".into();
    view.update(cx, |view, _| {
        view.live.snapshot = Some(std::sync::Arc::new(other_boot));
    });
    click(cx, "briefing-question-review-confirm");
    let expected = ConfirmationError::Session(Match::Stale).to_string();
    assert_eq!(
        view.read_with(cx, |view, _| view
            .briefing_draft
            .refusal()
            .map(str::to_owned)),
        Some(expected.clone()),
        "another boot refuses the confirmation"
    );
    draw(cx);
    named(&drawn_tree(cx), &expected);
    assert_eq!(
        draft_text(&view, cx, "name"),
        None,
        "a stale boot's block and draft are gone; the refusal stands beside the detail"
    );
    assert_eq!(answering(&view, cx), None);
    assert!(queued(&view, cx).is_empty(), "nothing was written");

    // Another provider conversation while the review stands.
    let (view, cx, _before) = open_with(cx, mixed_question());
    fill_mixed(cx);
    click(cx, "briefing-question-submit");
    draw(cx);
    let mut other_session = mixed_transcript();
    other_session.session = Some(SessionInfo {
        cwd: None,
        id: "beef".into(),
        title: None,
    });
    let epoch = view.read_with(cx, |view, _| {
        view.chats
            .pane("p0")
            .and_then(|pane| pane.session.since())
            .map(|cursor| cursor.epoch)
            .expect("the fixture snapshot opened an epoch")
    });
    deliver(
        &view,
        cx,
        ServerMessage::Snapshot {
            cursor: Cursor { epoch, seq: 1 },
            transcript: Box::new(other_session),
        },
    );
    click(cx, "briefing-question-review-confirm");
    let expected = ConfirmationError::Identity(Match::Stale).to_string();
    assert_eq!(
        view.read_with(cx, |view, _| view
            .briefing_draft
            .refusal()
            .map(str::to_owned)),
        Some(expected.clone()),
        "another provider session refuses the confirmation"
    );
    draw(cx);
    named(&drawn_tree(cx), &expected);
    assert_eq!(
        draft_text(&view, cx, "name").as_deref(),
        Some("Ada"),
        "the draft is kept after the refused provider session"
    );
    assert_eq!(answering(&view, cx), None);
    assert!(queued(&view, cx).is_empty(), "nothing was written");
}

/// The fixture transcript with the mixed question and the fixture session id.
fn mixed_transcript() -> Transcript {
    transcript(vec![mixed_question()])
}

#[gpui::test]
fn a_reworded_question_refuses_the_confirmation_with_the_core_text(cx: &mut TestAppContext) {
    let (view, cx, _before) = open_with(cx, mixed_question());
    fill_mixed(cx);
    click(cx, "briefing-question-submit");
    draw(cx);
    let changed = mixed_question_with("Tell me something else.");
    let cursor = view.read_with(cx, |view, _| {
        view.chats
            .pane("p0")
            .and_then(|pane| pane.session.since())
            .expect("the fixture snapshot opened a cursor")
    });
    view.update(cx, |view, _| {
        let pane = view.chats.pane_mut("p0").expect("the seeded chat");
        pane.session
            .receive(ServerMessage::Change {
                change: Change::QuestionResolved { id: QuestionId(1) },
                cursor: Cursor {
                    epoch: cursor.epoch,
                    seq: cursor.seq + 1,
                },
            })
            .expect("resolving the old question fits the transcript");
        pane.session
            .receive(ServerMessage::Change {
                change: Change::QuestionAsked { question: changed },
                cursor: Cursor {
                    epoch: cursor.epoch,
                    seq: cursor.seq + 2,
                },
            })
            .expect("a question change fits the transcript");
    });
    click(cx, "briefing-question-review-confirm");
    let expected = ConfirmationError::Edited.to_string();
    assert_eq!(
        view.read_with(cx, |view, _| view
            .briefing_draft
            .refusal()
            .map(str::to_owned)),
        Some(expected.clone()),
        "a reworded question refuses the confirmation"
    );
    draw(cx);
    let tree = drawn_tree(cx);
    named(&tree, &expected);
    // The block synced to the question that is asked now, beside the refusal,
    // so the detail is not wedged behind controls the changed question disabled.
    named(&tree, "Tell me something else.");
    assert_eq!(draft_text(&view, cx, "name").as_deref(), Some(""));
    assert_eq!(answering(&view, cx), None);
    assert!(queued(&view, cx).is_empty(), "nothing was written");
    // The new question is usable: it can be filled and reviewed again.
    fill_mixed(cx);
    click(cx, "briefing-question-submit");
    draw(cx);
    assert!(
        cx.debug_bounds("briefing-question-review-submit").is_some(),
        "the re-synced question opens a review instead of staying disabled"
    );
}

/// The mixed question with another sentence.
fn mixed_question_with(message: &str) -> Question {
    let mut question = mixed_question();
    question.message = message.to_owned();
    question
}

#[gpui::test]
fn later_and_a_terminal_trip_send_nothing_and_keep_the_draft(cx: &mut TestAppContext) {
    let (view, cx, before) = open_with(cx, mixed_question());
    fill_mixed(cx);
    click(cx, "briefing-terminal");
    view.update(cx, |view, _| view.pending_navigation = None);
    assert_eq!(
        draft_text(&view, cx, "name").as_deref(),
        Some("Ada"),
        "leaving for the terminal keeps the draft"
    );
    assert_nothing_sent(&view, cx, &before);

    let (view, cx, _before) = open_with(cx, mixed_question());
    fill_mixed(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.close_briefing(window, cx));
    });
    assert_eq!(
        draft_text(&view, cx, "name").as_deref(),
        Some("Ada"),
        "closing Briefing keeps the draft locally"
    );
    assert_eq!(answering(&view, cx), None);
    assert!(queued(&view, cx).is_empty(), "Later sends nothing");
}

/// An edit after a delivery result is a new answer: the old result is no
/// longer drawn beside the draft.
#[gpui::test]
fn editing_the_draft_hides_the_old_delivery_result(cx: &mut TestAppContext) {
    let (view, cx, _before) = open_with(cx, mixed_question());
    let command = confirm_filled(&view, cx);
    deliver(
        &view,
        cx,
        ServerMessage::Ack {
            id: command,
            rejected: None,
        },
    );
    draw(cx);
    assert!(
        cx.debug_bounds("briefing-question-delivery-accepted")
            .is_some(),
        "the accepted result is drawn beside the draft"
    );
    // Tick the other check: the draft is edited after the answer settled.
    click(cx, "briefing-question-option-0-1");
    draw(cx);
    assert!(
        cx.debug_bounds("briefing-question-delivery-accepted")
            .is_none(),
        "an edit after the result hides the old outcome"
    );
    assert_eq!(
        answering(&view, cx),
        None,
        "the settled answer is no longer in flight"
    );
    assert!(
        queued(&view, cx).is_empty(),
        "the edit queues no new answer"
    );
}

/// A modified Enter is another command's key, not a confirmation: the review
/// stays open and nothing is written.
#[gpui::test]
fn a_modified_enter_does_not_confirm_the_review(cx: &mut TestAppContext) {
    let (view, cx, _before) = open_with(cx, mixed_question());
    fill_mixed(cx);
    click(cx, "briefing-question-submit");
    draw(cx);
    assert!(cx.debug_bounds("briefing-question-review-submit").is_some());
    cx.simulate_keystrokes("shift-enter");
    cx.run_until_parked();
    assert_eq!(answering(&view, cx), None, "shift-enter confirms nothing");
    assert!(queued(&view, cx).is_empty(), "nothing was written");
    draw(cx);
    assert!(
        cx.debug_bounds("briefing-question-review-submit").is_some(),
        "the review is still open"
    );
}

/// Replacing the target while reviewing: choosing another row drops the held
/// review and writes nothing.
#[gpui::test]
fn choosing_another_row_while_reviewing_drops_the_review_and_sends_nothing(
    cx: &mut TestAppContext,
) {
    let listing = surface_snapshot(&[
        ("p0", "Mira", AgentStatus::Working, 4),
        ("p1", "Sol", AgentStatus::Blocked, 11),
    ]);
    let (view, cx) = open_view(cx, listing, "p0");
    let asking = transcript(vec![mixed_question()]);
    for pane in ["p0", "p1"] {
        view.update(cx, |view, _| {
            view.chats
                .seed_attached_for_test(chat_target(pane, Route::Local), asking.clone())
                .expect("the seeded chat");
        });
    }
    draw(cx);
    draw(cx);
    fill_mixed(cx);
    click(cx, "briefing-question-submit");
    draw(cx);
    assert!(cx.debug_bounds("briefing-question-review-submit").is_some());

    click(cx, "briefing-roster-row-1");
    draw(cx);
    draw(cx);
    assert!(
        cx.debug_bounds("briefing-question-review-submit").is_none(),
        "another row drops the held review"
    );
    assert!(
        !view.read_with(cx, |view, _| view.briefing_draft.review_held()),
        "no review is held for the new row"
    );
    assert_eq!(answering(&view, cx), None, "nothing was written");
    assert!(queued(&view, cx).is_empty(), "nothing was sent");
}
