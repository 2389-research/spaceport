// ABOUTME: Drives the desktop answer path through review, confirm and delivery.
// ABOUTME: Proves one write, uncertain loss without retry, a late ack clearing nothing, and a stale generation refusal.

use super::*;
use crate::chat::question_form::Card;
use crate::chat::session::Delivery;
use spaceport_chat_core::briefing_confirmation::Error as ConfirmationError;
use spaceport_chat_protocol::{CommandId, ServerMessage};

/// The next answer command the program reads, without acknowledging it.
fn next_answer(stream: &mut Peer) -> (CommandId, QuestionId, Answer) {
    match read_frame::<_, ClientMessage>(stream) {
        Ok(Some(ClientMessage::Command {
            command: Command::AnswerQuestion { answer, question },
            id,
        })) => (id, question, answer),
        Ok(Some(other)) => panic!("an answer command, got {other:?}"),
        Ok(None) => panic!("the peer closed before the answer"),
        Err(error) => panic!("no answer arrived: {error}"),
    }
}

/// Picks the fixture question's first choice and records its review.
fn review_first_choice(cx: &mut VisualTestContext) {
    click("chat-question-option-0-0-0", cx);
    click("chat-question-submit-0", cx);
}

/// The delivery outcome recorded for the fixture's first draft, when one is.
fn receipt_delivery(
    view: &Entity<SpaceportWindow>,
    cx: &mut VisualTestContext,
) -> Option<Delivery> {
    view.read_with(cx, |view, _| {
        let pane = view.chats.pane("w1:p1")?;
        let card = pane.questions.card(0)?;
        Some(pane.receipts.receipt(card)?.delivery())
    })
}

#[gpui::test]
fn a_reviewed_answer_is_written_once_after_its_confirmation(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, asking(vec![two_fields()]), cx);

    review_first_choice(cx);
    assert!(
        cx.debug_bounds("chat-review-0-submit").is_some(),
        "the typed answer enters the review"
    );
    assert_eq!(
        view.read_with(cx, |view, _| view
            .chats
            .pane("w1:p1")
            .map(|pane| pane.answers.answering(QuestionId(1)))),
        Some(None),
        "nothing is handed over before the person confirms"
    );
    assert!(
        view.read_with(cx, |view, _| view
            .chats
            .pane("w1:p1")
            .is_some_and(|pane| !pane.questions.card(0).is_some_and(Card::sending))),
        "the form does not wait on an acknowledgement before confirmation"
    );

    confirm(cx);
    let (command, question, answer) = next_answer(&mut stream);
    assert_eq!(question, QuestionId(1));
    assert_eq!(
        answer,
        Answer::Submit {
            answers: vec![FieldAnswer {
                field: "checks".into(),
                value: QuestionValue::Choices {
                    ids: vec!["lint".into()],
                },
            }],
        },
        "the reviewed answer reaches the session whole"
    );
    assert_eq!(
        view.read_with(cx, |view, _| view
            .chats
            .pane("w1:p1")
            .and_then(|pane| pane.answers.answering(QuestionId(1)))),
        Some(command),
        "the window holds the one answer it handed over"
    );
    assert_eq!(
        view.update(cx, |view, _| view
            .chats
            .pane_mut("w1:p1")
            .map(|pane| pane.session.resend().len())),
        Some(0),
        "the answer is written once and not queued again"
    );
    assert!(
        view.read_with(cx, |view, _| view
            .chats
            .pane("w1:p1")
            .is_some_and(|pane| pane.questions.card(0).is_some_and(Card::sending))),
        "the form waits for the program's answer"
    );

    send(
        &mut stream,
        &ServerMessage::Ack {
            id: command,
            rejected: None,
        },
    );
    wait_until(|| {
        poll(&view, &program, cx);
        receipt_delivery(&view, cx) == Some(Delivery::Accepted)
    });
    assert!(
        cx.debug_bounds("chat-delivery-0-accepted").is_some(),
        "the accepted result is drawn beside the draft"
    );
}

#[gpui::test]
fn a_lost_acknowledgement_becomes_uncertain_and_is_never_retried(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, asking(vec![two_fields()]), cx);

    review_first_choice(cx);
    confirm(cx);
    let _ = next_answer(&mut stream);

    // The connection ends after the program read the answer and before it
    // acknowledged it.
    drop(stream);
    wait_until(|| {
        poll(&view, &program, cx);
        view.read_with(cx, |view, _| {
            view.chats
                .pane("w1:p1")
                .is_some_and(|pane| !pane.attached())
        })
    });
    assert_eq!(
        receipt_delivery(&view, cx),
        Some(Delivery::Uncertain),
        "an answer a writer took without acknowledgement may have run"
    );
    assert!(
        cx.debug_bounds("chat-delivery-0-uncertain").is_some(),
        "the uncertain result renders beside the draft"
    );

    // The connection returns to the same conversation and waits on the same
    // request: nothing is written again on its own.
    let (mut stream, _greeting) = reconnect(&view, &program, cx);
    send(&mut stream, &welcome());
    send(&mut stream, &asking(vec![two_fields()]));
    wait_until(|| {
        poll(&view, &program, cx);
        view.read_with(cx, |view, _| {
            view.chats.pane("w1:p1").is_some_and(|pane| pane.attached())
        })
    });
    assert_eq!(
        view.read_with(cx, |view, _| view
            .chats
            .pane("w1:p1")
            .and_then(|pane| pane.answers.answering(QuestionId(1)))),
        None,
        "no answer is in flight on the connection that came back"
    );
    assert_eq!(
        view.update(cx, |view, _| view
            .chats
            .pane_mut("w1:p1")
            .map(|pane| pane.session.resend().len())),
        Some(0),
        "the connection that comes back writes nothing"
    );
    assert_eq!(
        receipt_delivery(&view, cx),
        Some(Delivery::Uncertain),
        "the uncertain outcome stays uncertain"
    );
}

#[gpui::test]
fn a_late_acknowledgement_clears_no_newer_draft(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, asking(vec![two_fields()]), cx);

    review_first_choice(cx);
    confirm(cx);
    let (command, _, _) = next_answer(&mut stream);
    drop(stream);
    wait_until(|| {
        poll(&view, &program, cx);
        view.read_with(cx, |view, _| {
            view.chats
                .pane("w1:p1")
                .is_some_and(|pane| !pane.attached())
        })
    });
    assert_eq!(receipt_delivery(&view, cx), Some(Delivery::Uncertain));

    // The program resolves the request and asks it again under the same id, so
    // the form starts a newer draft.
    let (mut stream, _greeting) = reconnect(&view, &program, cx);
    send(&mut stream, &welcome());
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
    wait_until(|| {
        poll(&view, &program, cx);
        view.read_with(cx, |view, _| {
            view.chats.pane("w1:p1").is_some_and(|pane| {
                pane.attached()
                    && pane.session.since().map(|cursor| cursor.seq) == Some(2)
                    && pane.questions.card(0).is_some()
            })
        })
    });
    assert!(
        view.read_with(cx, |view, _| view.chats.pane("w1:p1").is_some_and(|pane| {
            pane.receipts
                .receipt(pane.questions.card(0).unwrap())
                .is_none()
        })),
        "the older answer belongs to no newer draft"
    );

    // The old command's acknowledgement arrives late, on the new connection.
    send(
        &mut stream,
        &ServerMessage::Ack {
            id: command,
            rejected: None,
        },
    );
    poll(&view, &program, cx);
    assert!(
        view.read_with(cx, |view, _| view.chats.pane("w1:p1").is_some_and(
            |pane| pane.questions.card(0).is_some()
                && !pane.questions.card(0).is_some_and(Card::sending)
                && pane
                    .questions
                    .card(0)
                    .is_some_and(|card| card.stage().held().is_none())
        )),
        "a late acknowledgement clears and changes no newer draft"
    );
    assert!(
        cx.debug_bounds("chat-delivery-0-accepted").is_none(),
        "the late acknowledgement is no result for the newer draft"
    );
}

#[gpui::test]
fn a_replaced_generation_refuses_the_confirmation(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let stream = attach_with(&view, &program, asking(vec![two_fields()]), cx);

    review_first_choice(cx);
    assert!(cx.debug_bounds("chat-review-0-submit").is_some());
    drop(stream);
    wait_until(|| {
        poll(&view, &program, cx);
        view.read_with(cx, |view, _| {
            view.chats
                .pane("w1:p1")
                .is_some_and(|pane| !pane.attached())
        })
    });

    // A reconnection is another connection generation, while the reviewed
    // question and its draft are still in hand.
    let (mut stream, _greeting) = reconnect(&view, &program, cx);
    send(&mut stream, &welcome());
    send(&mut stream, &asking(vec![two_fields()]));
    wait_until(|| {
        poll(&view, &program, cx);
        view.read_with(cx, |view, _| {
            view.chats.pane("w1:p1").is_some_and(|pane| pane.attached())
        })
    });
    assert!(
        cx.debug_bounds("chat-review-0-submit").is_some(),
        "the unreviewed generation's panel is still drawn before confirmation"
    );

    confirm(cx);
    assert!(
        view.read_with(cx, |view, _| view.chats.pane("w1:p1").is_some_and(|pane| {
            pane.error.as_deref() == Some(ConfirmationError::Generation.to_string().as_str())
                && pane.answers.answering(QuestionId(1)).is_none()
                && pane
                    .questions
                    .card(0)
                    .is_some_and(|card| !card.sending() && card.stage().held().is_none())
        })),
        "the new generation refuses the old review and writes nothing"
    );
    assert!(
        cx.debug_bounds("chat-review-0-submit").is_none(),
        "the refused review returns the form to editing"
    );
    assert_eq!(
        view.update(cx, |view, _| view
            .chats
            .pane_mut("w1:p1")
            .map(|pane| pane.session.resend().len())),
        Some(0),
        "nothing is queued after the refusal"
    );
}

/// The answer the fixture question's first choice alone carries.
fn lint_only() -> Answer {
    Answer::Submit {
        answers: vec![FieldAnswer {
            field: "checks".into(),
            value: QuestionValue::Choices {
                ids: vec!["lint".into()],
            },
        }],
    }
}

#[gpui::test]
fn keyboard_enter_confirms_the_review_once(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut stream = attach_with(&view, &program, asking(vec![two_fields()]), cx);

    review_first_choice(cx);
    assert!(
        cx.debug_bounds("chat-review-0-submit").is_some(),
        "the review is drawn for the keyboard"
    );
    cx.simulate_keystrokes("enter");
    let (command, question, answer) = next_answer(&mut stream);
    assert_eq!(question, QuestionId(1));
    assert_eq!(answer, lint_only(), "Enter confirms the reviewed answer");
    assert_eq!(
        view.read_with(cx, |view, _| view
            .chats
            .pane("w1:p1")
            .and_then(|pane| pane.answers.answering(QuestionId(1)))),
        Some(command),
        "the keyboard confirmation hands the answer over once"
    );
    assert_eq!(
        view.update(cx, |view, _| view
            .chats
            .pane_mut("w1:p1")
            .map(|pane| pane.session.resend().len())),
        Some(0),
        "the confirmed answer is written once and not queued again"
    );

    // A second Enter while the answer is in flight sends nothing.
    cx.simulate_keystrokes("enter");
    assert_eq!(
        view.read_with(cx, |view, _| view
            .chats
            .pane("w1:p1")
            .and_then(|pane| pane.answers.answering(QuestionId(1)))),
        Some(command),
        "one keyboard confirmation cannot send the answer twice"
    );
    assert_eq!(
        view.update(cx, |view, _| view
            .chats
            .pane_mut("w1:p1")
            .map(|pane| pane.session.resend().len())),
        Some(0),
        "nothing else is queued by the second Enter"
    );
    assert!(cx.debug_bounds("chat-review-0-submit").is_none());
}

#[gpui::test]
fn keyboard_escape_returns_to_editing_with_the_draft(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = attach_with(&view, &program, asking(vec![two_fields()]), cx);

    click("chat-question-option-0-0-0", cx);
    click("chat-question-input-0-1", cx);
    cx.simulate_input("Keep me");
    click("chat-question-submit-0", cx);
    assert!(
        cx.debug_bounds("chat-review-0-submit").is_some(),
        "the draft enters review"
    );

    cx.simulate_keystrokes("escape");
    assert!(
        cx.debug_bounds("chat-review-0-submit").is_none(),
        "Escape leaves the review"
    );
    assert!(
        cx.debug_bounds("chat-question-0").is_some(),
        "the form returns to editing"
    );
    assert!(
        view.read_with(cx, |view, cx| view
            .chats
            .pane("w1:p1")
            .and_then(|pane| pane.questions.card(0))
            .is_some_and(|card| {
                card.stage().held().is_none()
                    && card.checked(0, 0)
                    && card.typed(1, cx).as_deref() == Some("Keep me")
            })),
        "the draft stays intact and unreviewed"
    );
    assert_eq!(
        view.read_with(cx, |view, _| view
            .chats
            .pane("w1:p1")
            .and_then(|pane| pane.answers.answering(QuestionId(1)))),
        None,
        "Escape sends nothing"
    );
    assert_eq!(
        view.update(cx, |view, _| view
            .chats
            .pane_mut("w1:p1")
            .map(|pane| pane.session.resend().len())),
        Some(0),
        "nothing is queued by leaving the review"
    );
}

#[gpui::test]
fn a_confirm_on_an_edited_draft_reports_it_as_stale(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = attach_with(&view, &program, asking(vec![two_fields()]), cx);

    review_first_choice(cx);
    assert!(cx.debug_bounds("chat-review-confirm-0").is_some());
    // The draft is edited after its review, to a form that would be an invalid
    // answer of its own; the confirmation must still name the stale review.
    view.update(cx, |view, _| {
        let card = view
            .chats
            .pane_mut("w1:p1")
            .and_then(|pane| pane.questions.card_mut(0))
            .unwrap_or_else(|| panic!("missing question form"));
        card.toggle(0, 0);
    });
    click("chat-review-confirm-0", cx);

    assert!(
        view.read_with(cx, |view, _| view.chats.pane("w1:p1").is_some_and(|pane| {
            pane.error.as_deref() == Some(ConfirmationError::Edited.to_string().as_str())
                && pane.answers.answering(QuestionId(1)).is_none()
                && pane.questions.card(0).is_some_and(|card| {
                    !card.sending() && card.error().is_none() && card.stage().held().is_none()
                })
        })),
        "the stale review is named as stale, not as a field the person must fix"
    );
    assert!(cx.debug_bounds("chat-review-0-submit").is_none());
    assert_eq!(
        view.update(cx, |view, _| view
            .chats
            .pane_mut("w1:p1")
            .map(|pane| pane.session.resend().len())),
        Some(0),
        "the stale confirmation writes nothing"
    );
}
