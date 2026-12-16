//! The deadline a reviewed request carries, and when it is named.

use super::*;
use crate::briefing_confirmation::Refusal as ConfirmationRefusal;

/// The fixture survey read in generation 4, dying at `expires_at_ms`.
fn request_expiring(expires_at_ms: u64) -> BriefingRequest {
    BriefingRequest::new(survey(), 4, Some(expires_at_ms)).expect("the fixture survey fits")
}

/// The fixture survey under the id `id`, with no deadline.
fn request_named(id: QuestionId) -> BriefingRequest {
    BriefingRequest::new(Question { id, ..survey() }, 4, None).expect("the fixture survey fits")
}

#[test]
fn a_dead_request_is_named_before_the_question_is_withdrawn() {
    // The source moved on to another question, and the reviewed request is also
    // past its deadline: a dead request takes nothing, so the deadline is the
    // fact that ends the review.
    let request = request_expiring(20);
    let answer = answered();
    let key = session_key();
    let mut session = chat(Question {
        id: QuestionId(8),
        ..survey()
    });
    let refused = Answers::default()
        .answer(
            &mut session,
            held(request.clone(), answer.clone()),
            target(&key, Some(&request), &answer),
            20,
        )
        .unwrap_err();
    assert!(
        matches!(
            refused,
            Refusal::Confirmation(ConfirmationRefusal::Expired { expires_at_ms })
                if expires_at_ms == 20
        ),
        "the request died at its deadline, whatever the source asks now"
    );
    assert!(nothing_queued(&mut session));
}

#[test]
fn a_dead_request_is_named_before_it_is_replaced() {
    // The session still waits on the reviewed question and the detail now holds
    // another one; the deadline is asked first all the same.
    let request = request_expiring(20);
    let answer = answered();
    let key = session_key();
    let replacement = request_named(QuestionId(8));
    let mut session = chat(survey());
    let mut live = target(&key, Some(&request), &answer);
    live.request = Some(&replacement);
    let refused = Answers::default()
        .answer(
            &mut session,
            held(request.clone(), answer.clone()),
            live,
            20,
        )
        .unwrap_err();
    assert!(matches!(
        refused,
        Refusal::Confirmation(ConfirmationRefusal::Expired { expires_at_ms }) if expires_at_ms == 20
    ));
    assert!(nothing_queued(&mut session));
}

#[test]
fn a_deadline_still_ahead_hands_the_answer_over() {
    let request = request_expiring(20);
    let answer = answered();
    let key = session_key();
    let mut session = chat(survey());
    let message = Answers::default()
        .answer(
            &mut session,
            held(request.clone(), answer.clone()),
            target(&key, Some(&request), &answer),
            19,
        )
        .expect("the deadline is the moment the request dies, not the moment before it");
    let ClientMessage::Command { command, .. } = message else {
        panic!("an answer is a command");
    };
    assert_eq!(
        command,
        Command::AnswerQuestion {
            answer,
            question: QuestionId(7),
        }
    );
    assert_eq!(session.resend().len(), 1, "the answer is written once");
}
