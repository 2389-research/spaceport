//! The request a confirmation answers: withdrawn, replaced, or changed since
//! the person read it — and the action and payload it holds.

use super::*;

#[test]
fn a_withdrawn_request_ends_the_confirmation() {
    let live = Live {
        request: None,
        ..Live::agreeing()
    };
    assert_eq!(check(confirmation(), &live), Err(Refusal::Withdrawn));
}

#[test]
fn a_transcript_that_waits_on_no_question_ends_the_confirmation() {
    let live = Live {
        question: None,
        ..Live::agreeing()
    };
    assert_eq!(check(confirmation(), &live), Err(Refusal::Withdrawn));
}

#[test]
fn another_request_standing_in_its_place_ends_the_confirmation() {
    let live = Live {
        request: Some(request_read(QuestionId(8), 4)),
        ..Live::agreeing()
    };
    assert_eq!(check(confirmation(), &live), Err(Refusal::Replaced));
}

#[test]
fn a_request_read_again_in_another_connection_ends_the_confirmation() {
    let live = Live {
        request: Some(request_read(QuestionId(7), 5)),
        ..Live::agreeing()
    };
    assert_eq!(check(confirmation(), &live), Err(Refusal::Replaced));
}

#[test]
fn a_request_whose_wording_changed_ends_the_confirmation() {
    let live = Live {
        request: Some(request_rewritten()),
        ..Live::agreeing()
    };
    assert_eq!(check(confirmation(), &live), Err(Refusal::Edited));
}

#[test]
fn a_question_the_transcript_replaced_under_the_same_id_ends_the_confirmation() {
    let mut revised = survey();
    revised.message = "Fixture survey, revised".into();
    let live = Live {
        question: Some(revised),
        ..Live::agreeing()
    };
    assert_eq!(check(confirmation(), &live), Err(Refusal::Edited));
}

#[test]
fn another_action_ends_the_confirmation() {
    let live = Live {
        action: Outcome::Decline,
        ..Live::agreeing()
    };
    assert_eq!(check(confirmation(), &live), Err(Refusal::Action));
}

#[test]
fn another_payload_ends_the_confirmation() {
    let live = Live {
        payload: Answer::Decline,
        ..Live::agreeing()
    };
    assert_eq!(check(confirmation(), &live), Err(Refusal::Payload));
}

#[test]
fn another_request_is_named_before_the_payload_changed() {
    let live = Live {
        payload: Answer::Decline,
        request: Some(request_read(QuestionId(8), 4)),
        ..Live::agreeing()
    };
    assert_eq!(check(confirmation(), &live), Err(Refusal::Replaced));
}
