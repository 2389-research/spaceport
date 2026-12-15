//! The request a confirmation answers: withdrawn, replaced, or changed since
//! the person read it — and the action and payload it holds.

use super::*;

#[test]
fn a_withdrawn_request_ends_the_confirmation() {
    let live = Live {
        request: None,
        ..Live::agreeing()
    };
    assert_eq!(check(confirmation(), &live, 10), Err(Refusal::Withdrawn));
}

#[test]
fn another_request_standing_in_its_place_ends_the_confirmation() {
    let live = Live {
        request: Some(request_read(QuestionId(8), 4, None)),
        ..Live::agreeing()
    };
    assert_eq!(check(confirmation(), &live, 10), Err(Refusal::Replaced));
}

#[test]
fn a_request_read_again_in_another_connection_ends_the_confirmation() {
    let live = Live {
        request: Some(request_read(QuestionId(7), 5, None)),
        ..Live::agreeing()
    };
    assert_eq!(check(confirmation(), &live, 10), Err(Refusal::Replaced));
}

#[test]
fn a_request_whose_wording_changed_ends_the_confirmation() {
    let live = Live {
        request: Some(request_rewritten()),
        ..Live::agreeing()
    };
    assert_eq!(check(confirmation(), &live, 10), Err(Refusal::Edited));
}

#[test]
fn a_request_whose_deadline_changed_ends_the_confirmation() {
    let live = Live {
        request: Some(request_expiring(1_760_019_600_000)),
        ..Live::agreeing()
    };
    assert_eq!(check(confirmation(), &live, 10), Err(Refusal::Edited));
}

#[test]
fn another_action_ends_the_confirmation() {
    let live = Live {
        action: Step::Message,
        ..Live::agreeing()
    };
    assert_eq!(check(confirmation(), &live, 10), Err(Refusal::Action));
}

#[test]
fn another_payload_ends_the_confirmation() {
    let live = Live {
        payload: "go on!".to_owned(),
        ..Live::agreeing()
    };
    assert_eq!(check(confirmation(), &live, 10), Err(Refusal::Payload));
}

#[test]
fn another_request_is_named_before_the_payload_changed() {
    let live = Live {
        payload: "go on!".to_owned(),
        request: Some(request_read(QuestionId(8), 4, None)),
        ..Live::agreeing()
    };
    assert_eq!(check(confirmation(), &live, 10), Err(Refusal::Replaced));
}
