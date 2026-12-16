//! What a check that agrees everywhere clears, and the request it names.

use super::*;

#[test]
fn a_review_that_agrees_everywhere_is_cleared() {
    assert_eq!(
        check(confirmation(), &Live::agreeing(), 10),
        Ok(Confirmed {
            action: Step::Steer,
            payload: "go on".to_owned(),
            request: QuestionId(7),
        })
    );
}

#[test]
fn the_cleared_value_carries_the_confirmed_action_payload_and_request() {
    let cleared = check(confirmation(), &Live::agreeing(), 10)
        .expect("the agreeing reading clears the confirmation");
    assert_eq!(cleared.action(), &Step::Steer);
    assert_eq!(cleared.payload(), "go on");
    assert_eq!(cleared.request(), QuestionId(7));
}
